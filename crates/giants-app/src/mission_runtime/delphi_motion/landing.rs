//! Actual detached landing contexts and positional-impact world consumers.
use super::*;
use giants_game::{
    attached_effect_context::{Creation, Id as ContextId, Pool},
    positional_impact,
};

#[derive(Default)]
pub(super) struct Effects {
    pending: Vec<ContextId>,
    bodies: Vec<ActorId>,
    slide: Option<ContextId>,
    sliders: Vec<(ActorId, u64)>,
    children: Vec<ContextId>,
    particles: Vec<ActorId>,
    world: Option<giants_game::cinematic_timed::world::Prepared>,
    frame: u64,
    failure: Option<String>,
}
impl Effects {
    pub fn has_work(&self) -> bool {
        !self.pending.is_empty()
            || !self.bodies.is_empty()
            || self.slide.is_some()
            || !self.sliders.is_empty()
            || !self.children.is_empty()
            || !self.particles.is_empty()
    }
    pub fn contains(&self, id: ActorId) -> bool {
        self.bodies.contains(&id)
    }
    pub fn contains_slide(&self, id: ActorId) -> bool {
        self.particles.contains(&id)
    }
    pub fn slide_particles(&self) -> &[ActorId] {
        &self.particles
    }
    pub fn slide_emitter(&self) -> Option<ActorId> {
        (self.failure.is_none() && self.slide.is_some() && self.sliders.len() == 1)
            .then(|| self.sliders[0].0)
    }
    pub fn requests(&mut self, owner: ActorId) -> Requests<'_> {
        Requests {
            pending: &mut self.pending,
            slide: &mut self.slide,
            owner,
        }
    }
    pub fn advance(
        &mut self,
        active: &mut Active,
        contexts: &mut Pool<ActorId>,
        number: u64,
        seconds: f32,
        backend: &mut (
                 impl positional_impact::Cue
                 + positional_impact::Stop
                 + giants_game::actor_retirement::Services
             ),
    ) -> Result<(), String> {
        if self.failure.is_some() || number <= self.frame {
            return Err("Delphi landing world is failed or replayed".into());
        }
        let result: Result<(), String> = (|| {
            let source = Arc::clone(active.payload.plan.resources());
            if self.world.is_none() && (!self.particles.is_empty() || !self.children.is_empty()) {
                self.world = Some(giants_game::cinematic_timed::world::Prepared::load(
                    &active.payload.plan,
                    &active.payload.world.as_ref().map_err(Clone::clone)?.terrain,
                )?);
            }
            let mut expired = vec![];
            if let Some(world) = &self.world {
                let terrain = &active.payload.world.as_ref().map_err(Clone::clone)?.terrain;
                for &id in &self.particles {
                    let fields = active
                        .resident_states
                        .get(id)
                        .and_then(|a| a.construction_fields.as_ref())
                        .ok_or("slide particle fields absent")?;
                    let local = giants_game::object_time::seconds(
                        seconds,
                        Some(giants_game::object_time::Sample {
                            owner: fields.dispatch_context,
                            position: fields.position,
                        }),
                        None,
                        &[],
                    ) as f32;
                    let context = fields.dispatch_context;
                    active.resident_states.begin_timed_positioned_frame(id)?;
                    let mut services = giants_game::cinematic_timed::world::World::new(
                        terrain,
                        &world.objects,
                        &[],
                        &world.unresolved,
                        seconds,
                        &[],
                    )?;
                    active.resident_states.prepare_timed_positioned_source(
                        id,
                        giants_game::resident_states::TimedEffectSourcePreparation {
                            seconds: local,
                            finalization_time: giants_game::actor_finalization::Time {
                                global_seconds: seconds,
                                context,
                                areas: &[],
                            },
                            // Existing preview world policy, not a fabricated
                            // historical PC stack argument or ABI equivalence.
                            progress:
                                giants_game::actor_finalization::PhysicalProgress::PrototypePs2Zero,
                            pc_argument: None,
                        },
                        &mut active.cinematic_epoch,
                        &mut services,
                    )?;
                    if active
                        .resident_states
                        .get(id)
                        .and_then(|a| a.construction_fields.as_ref())
                        .is_some_and(|f| f.object_flags & 0x8000 != 0)
                    {
                        active
                            .resident_states
                            .destroy_expired_mixed_particle(id, contexts)?;
                        expired.push(id);
                        println!(
                            "mission_delphi_slide_particle_retired ticket={} frame={number} actor={id:?}",
                            active.ticket
                        );
                    }
                }
            }
            self.particles.retain(|id| !expired.contains(id));
            let mut sliders = vec![];
            for &(id, step) in &self.sliders {
                if active.resident_states.smoke_effect_stopped(id) == Some(true) {
                    active
                        .resident_states
                        .stop_retained_emitter_audio(id, contexts, backend)?;
                    active.resident_states.destroy_stopped_smoke(id, contexts)?;
                    println!(
                        "mission_delphi_slide_retired ticket={} frame={number} actor={id:?} canonical_cleanup=true",
                        active.ticket
                    );
                    continue;
                }
                struct Guides;
                impl giants_game::mecc_smoke_effect::Guide for Guides {
                    fn point(
                        &mut self,
                        session: &giants_game::resident_states::Session,
                        actor: ActorId,
                        reference: u32,
                    ) -> Result<[f32; 3], String> {
                        giants_game::mecc_smoke_effect::guide_point(
                            session,
                            actor,
                            reference,
                            session.retained_emitter_world_matrix(actor)?,
                        )
                    }
                }
                let result = active.resident_states.advance_retained_emitter(
                    id,
                    giants_game::mecc_smoke_effect::Frame {
                        number: step + 1,
                        seconds,
                    },
                    contexts,
                    &mut active.variant_random,
                    &mut active.cinematic_epoch,
                    &mut Guides,
                )?;
                // Emission reads the preceding completed attachment; the
                // callback's ANM tail prepares this effect's own references
                // before publishing its next parent-bound world transform.
                active.resident_states.prepare_retained_emitter(id)?;
                self.children.extend(result.children);
                sliders.push((id, step + 1));
            }
            self.sliders = sliders;
            while let Some(&context) = self.children.first() {
                let id = contexts.activate_slide_particle(
                    context,
                    &mut active.resident_states,
                    &source,
                    &mut active.variant_random,
                )?;
                self.children.remove(0);
                self.particles.push(id);
                let fields = active
                    .resident_states
                    .get(id)
                    .and_then(|a| a.construction_fields.as_ref())
                    .ok_or("born slide particle fields absent")?;
                let terrain = &active.payload.world.as_ref().map_err(Clone::clone)?.terrain;
                let ground = giants_game::terrain_queries::StaticTerrainQuery::new(
                    terrain,
                    1. / terrain.spacing,
                    giants_game::arithmetic::Precision::Double53,
                )?
                .sample([fields.position[0], fields.position[1]])?
                .height;
                println!(
                    "mission_delphi_slide_particle_born ticket={} frame={number} actor={id:?} class={} position={:?} terrain_height={ground}",
                    active.ticket, fields.class, fields.position
                );
            }
            if let Some(context) = self.slide
                && contexts.get(context).is_some_and(|c| {
                    c.slide_phase()
                        == Some(giants_game::attached_effect_context::DamageSmokePhase::Prepared)
                })
            {
                let id = contexts.activate_slide_effect(
                    context,
                    &mut active.resident_states,
                    &source,
                    &mut active.variant_random,
                    backend,
                )?;
                self.sliders.push((id, 0));
                println!(
                    "mission_delphi_slide_born ticket={} frame={number} actor={id:?} preview_world_phase=true",
                    active.ticket
                );
            }
            let mut live = vec![];
            for &id in &self.bodies {
                let step = active.resident_states.advance_positional_impact(
                    id,
                    seconds,
                    &mut active.cinematic_epoch,
                    backend,
                )?;
                if step == positional_impact::Step::Marked {
                    active
                        .resident_states
                        .cleanup_positional_impact(id, backend)?;
                    println!(
                        "mission_delphi_landing_retired ticket={} frame={number} actor={id:?} canonical_cleanup=true",
                        active.ticket
                    );
                } else {
                    live.push(id);
                }
            }
            self.bodies = live;
            while let Some(&context) = self.pending.first() {
                let id = positional_impact::Factory::new(&source).activate(
                    &mut active.resident_states,
                    contexts,
                    context,
                    &mut active.variant_random,
                    backend,
                )?;
                self.pending.remove(0);
                self.bodies.push(id);
                println!(
                    "mission_delphi_landing_born ticket={} frame={number} actor={id:?} cue_provider_completed=true world_schedule_verified=false",
                    active.ticket
                );
            }
            self.frame = number;
            Ok(())
        })();
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
}
pub(super) struct Requests<'a> {
    pending: &'a mut Vec<ContextId>,
    slide: &'a mut Option<ContextId>,
    owner: ActorId,
}
impl giants_game::resident_states::DelphiLandingServices for Requests<'_> {
    fn clip_changed(
        &mut self,
        change: giants_game::resident_states::DelphiClipChange<'_>,
    ) -> Result<(), String> {
        if change.owner != self.owner || change.session.get(self.owner).is_none_or(|a| a.class != 3)
        {
            return Err("slide request requires this driver's actual Delphi owner".into());
        }
        if change.slide {
            if let Some(id) = *self.slide {
                let context = change
                    .contexts
                    .get(id)
                    .ok_or("retained slide context absent or stale")?;
                if context.recipient() != Some(self.owner) || context.slide_phase().is_none() {
                    return Err("retained slide context owner/profile differs".into());
                }
            } else {
                let (Creation::Prepared(id), _) = change.contexts.prepare_extended_invariant(
                    "FX_reaper_slide",
                    self.owner,
                    change.object_flags,
                    u32::MAX,
                    change.random,
                )?
                else {
                    return Err("slide source context absent".into());
                };
                *self.slide = Some(id);
                println!(
                    "mission_delphi_slide_prepared owner={:?} context={id:?} actual_context=true",
                    self.owner
                );
            }
        } else if let Some(id) = *self.slide {
            let context = change
                .contexts
                .get(id)
                .ok_or("slide exit context absent or stale")?;
            if context.recipient() != Some(self.owner) {
                return Err("slide exit context owner differs".into());
            }
            match context.slide_phase() {
                Some(giants_game::attached_effect_context::DamageSmokePhase::Prepared) => {
                    change.contexts.release_prepared(id)?;
                }
                Some(giants_game::attached_effect_context::DamageSmokePhase::Active) => {
                    change.contexts.release_slide_effect(id, change.session)?;
                }
                _ => return Err("slide exit requires its acquired context phase".into()),
            }
            *self.slide = None;
            println!(
                "mission_delphi_slide_released owner={:?} context={id:?}",
                self.owner
            );
        }
        Ok(())
    }
    fn authority(
        &mut self,
        _: &giants_game::resident_states::Session,
        _: ActorId,
    ) -> Result<bool, String> {
        // This driver belongs to the single-player mission runtime. Camera
        // ownership does not decide authority, and no network actor is invented.
        giants_game::world_authority::Context::offline()
            .authority()
            .map_err(str::to_owned)
    }
    fn damage(
        &mut self,
        _: &mut giants_game::resident_states::Session,
        _: giants_game::resident_states::DelphiLandingDamage,
        _: &mut f32,
    ) -> Result<(), String> {
        Err("Delphi fall-damage execution producer unprepared".into())
    }
    fn sound(
        &mut self,
        _: &giants_game::resident_states::Session,
        _: ActorId,
        _: u32,
        _: [f32; 3],
    ) -> Result<(), String> {
        Err("Delphi fall-damage owner-sound producer unprepared".into())
    }
    fn effect(
        &mut self,
        contexts: &mut Pool<ActorId>,
        random: &mut giants_game::audio_parameters::Random,
        position: [f32; 3],
    ) -> Result<(), String> {
        let before = random.0;
        let (Creation::Prepared(id), _) =
            contexts.prepare_positional_invariant("fx_mecc_hard_land", position, random)?
        else {
            return Err("Delphi landing source context absent".into());
        };
        self.pending.push(id);
        println!(
            "mission_delphi_landing_prepared position={position:?} rng_before={before} rng_after={} world_pending=true",
            random.0
        );
        Ok(())
    }
}
