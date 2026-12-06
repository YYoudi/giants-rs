//! Ordinary lethal constructor and sound consumers. Actual prepared contexts
//! retain their own execution/failure; callback completion is not rendered FX.
use super::*;
use giants_game::{
    attached_effect_context::{
        Creation, Pool,
        mixed::population::{self, Population},
    },
    audio_parameters::Random,
    resident_states::{
        PartialPistolDeathServices, RipperDamageService, RipperDamageState, State23Services,
    },
    ripper_health_drop,
};
pub(in crate::mission_runtime) struct WorldFrame<'a> {
    pub ticket: u64,
    pub sample: u64,
    pub seconds: f32,
    pub resources: &'a giants_game::scene_resources::SceneResources,
    pub world: &'a giants_game::WorldAsset,
    /// None selects this population's retained declared-world collider owner,
    /// also used by the Kabuto corpse callbacks; never an empty/default scene.
    pub objects: Option<&'a [giants_game::actor_environment::Collider]>,
    pub areas: &'a [giants_game::object_time::SlowArea],
}
pub(super) struct Effect {
    population: Population,
    awaiting_geometry: bool,
    reported: bool,
    failure: Option<String>,
}
pub(super) struct Services<'a> {
    pub contexts: &'a mut Pool<Id>,
    pub factory: Result<&'a ripper_health_drop::Factory, &'a String>,
    pub image: &'a giants_formats::effect_image::Image,
    pub effects: &'a mut Vec<Effect>,
    pub sounds: &'a mut Vec<crate::mission_audio::Event>,
    pub quality: f32,
    pub lite_distance: f32,
    pub camera: [f32; 3],
    pub random: Random,
}
impl Services<'_> {
    fn selection(
        &self,
        session: &Session,
        position: [f32; 3],
    ) -> Result<giants_game::effect_initialization::Selection, String> {
        Ok(giants_game::effect_initialization::Selection {
            active_objects: session
                .counts()
                .residents
                .try_into()
                .map_err(|_| "death FX object count overflow")?,
            quality: self.quality,
            lite_distance: self.lite_distance,
            camera: self.camera,
            recipient_position: position,
        })
    }
}
impl PartialPistolDeathServices for Services<'_> {
    fn check(&self, session: &Session, actor: &RipperDamageState) -> Result<(), String> {
        self.check_callback(session, actor, true)
    }
}
impl Services<'_> {
    /// Validate only services reached by the actual callback branch. A state1
    /// player skips the health-drop branch before its random selection.
    pub(super) fn check_callback(
        &self,
        session: &Session,
        actor: &RipperDamageState,
        health_drop: bool,
    ) -> Result<(), String> {
        if health_drop {
            self.factory.map_err(Clone::clone)?;
        }
        if let Some((marker, 219)) = actor.owner {
            session.check_ripper_lethal_surface_marker(actor.id, marker)?;
        }
        if actor.parent.is_some()
            || actor.owner.is_some_and(|(_, class)| class != 219)
            || actor.action == 100
            || actor
                .target
                .is_some_and(|t| matches!(t.state, 47 | 49) && t.flags & 0x8000 == 0)
        {
            return Err(format!(
                "lethal hierarchy/group/protected-target consumers remain required: parent={:?} owner={:?} action={} target={:?} group={:?} group_index={}",
                actor.parent,
                actor.owner,
                actor.action,
                actor.target,
                actor.group,
                actor.group_index
            ));
        }
        session.check_ripper_corpse_without_mana()?;
        let selection = self.selection(session, actor.position)?;
        let lite = selection.prefer_lite()?;
        let names = if actor.class == 230 {
            ["fx_ripper_death_large", "fx_ripper_large_health"]
        } else {
            ["fx_ripper_death_medium", "fx_ripper_medium_health"]
        };
        for name in names.into_iter().take(if health_drop { 2 } else { 1 }) {
            let (_, entry) = self
                .image
                .adaptive_find(name, lite)
                .map_err(|e| e.to_string())?
                .ok_or("declared lethal effect absent")?;
            let program = self
                .image
                .program(entry.offset)
                .map_err(|e| e.to_string())?;
            let mut staged = self.random;
            giants_game::effect_initialization::skip(&program, &mut staged)?;
        }
        if let Some(effect) = actor.effect {
            let context = self
                .contexts
                .get(effect)
                .ok_or("attached Ripper context absent")?;
            if context.recipient() != Some(actor.id) {
                return Err("attached Ripper context owner differs".into());
            }
            self.contexts.check_prepared_release(effect)?;
        }
        Ok(())
    }
}
struct Attach<'a>(&'a mut Pool<Id>);
impl ripper_health_drop::Effects for Attach<'_> {
    fn attach(
        &mut self,
        session: &mut Session,
        item: Id,
        name: &'static str,
        _: &mut Random,
    ) -> Result<Creation, String> {
        let flags = session
            .get(item)
            .ok_or("new health owner absent")?
            .construction_fields
            .as_ref()
            .ok_or("new health fields absent")?
            .object_flags;
        self.0.prepare(name, item, flags, u32::MAX)
    }
}
impl State23Services for Services<'_> {
    fn execute(
        &mut self,
        session: &mut Session,
        victim: &RipperDamageState,
        request: RipperDamageService,
        random: &mut Random,
    ) -> Result<(), String> {
        use crate::mission_audio::Event;
        use giants_game::state23_damage::Service;
        match request {
            Service::DestroyActor { actor } => {
                session.mark_ripper_lethal_surface_marker(victim.id, actor)?;
            }
            Service::StopAttached { actor, sound } => self.sounds.push(Event::StopActorSound {
                owner: actor,
                sound,
            }),
            Service::PlayPosition { position, sound } => {
                self.sounds.push(Event::NpcPosition { position, sound })
            }
            Service::Drop { actor, .. } => {
                let item = self.factory.map_err(Clone::clone)?.spawn(
                    session,
                    actor,
                    random,
                    &mut Attach(self.contexts),
                )?;
                println!(
                    "mission_ripper_health_born owner={actor:?} item={item:?} source_constructor=true primary_complete=false rendered=false"
                );
            }
            Service::Effect { name, position } => {
                let selection = self.selection(session, position)?;
                let (creation, _) = self
                    .contexts
                    .prepare_positional(name, position, selection, random)?;
                if let Creation::Prepared(context) = creation {
                    let mut population = Population::new(session.ticket());
                    population.adopt_prepared(session, self.contexts, context)?;
                    self.effects.push(Effect {
                        population,
                        awaiting_geometry: false,
                        reported: false,
                        failure: None,
                    });
                }
                println!(
                    "mission_ripper_death_context name={name} creation={creation:?} active_bodies_complete=false rendered=false"
                );
            }
            Service::RemoveEffect { effect } => {
                self.contexts.release_prepared(effect)?;
            }
            _ => return Err("ordinary lethal service outside preflighted owner profile".into()),
        }
        Ok(())
    }
}
impl State {
    pub(in crate::mission_runtime) fn corpse_retired(&self, id: Id) -> bool {
        self.driver.retired.contains(&id)
    }

    pub(super) fn retire_corpses(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        device: &mut impl giants_game::actor_retirement::Services,
    ) -> Result<(), String> {
        let cleared = session.clear_failed_enemy_marked_sources()?;
        if cleared != 0 {
            println!(
                "mission_ripper_failed_projectile_sources_cleared ticket={} count={cleared} impact_failures_retained=true",
                frame.ticket
            );
        }
        struct Release<'a, D> {
            contexts: &'a mut Pool<Id>,
            device: &'a mut D,
        }
        impl<D: giants_game::actor_retirement::Services> giants_game::actor_retirement::Services
            for Release<'_, D>
        {
            fn release(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
                self.contexts.release_recipient_prepared(id)?;
                self.device.release(session, id)
            }
        }
        // Preserve common-list order. A held reference grants no release; a
        // failed actual release is quarantined individually without replay.
        let owners = self
            .bound
            .as_ref()
            .ok_or("Ripper owners absent at retirement")?
            .1
            .clone();
        for id in session.list(0) {
            let Some(owner) = owners.iter().find(|owner| owner.id == id) else {
                continue;
            };
            if self.driver.actor_failures.contains_key(&id)
                || session.actor_world_flags(id)? & 0x8000 == 0
            {
                continue;
            }
            if let Err(error) = session.check_dead_ripper_retirement(id, owner.declaration.key) {
                if self.driver.retirement_holds.get(&id) != Some(&error) {
                    let incoming = session
                        .incoming_actor_references(id)?
                        .into_iter()
                        .map(|reference| {
                            let actor = session.get(reference).unwrap();
                            (reference, actor.class, actor.seed.storage.state())
                        })
                        .collect::<Vec<_>>();
                    eprintln!(
                        "mission_ripper_corpse_retirement_held ticket={} owner={id:?} reason={error} incoming_actor_class_state={incoming:?} release_started=false",
                        frame.ticket
                    );
                    self.driver.retirement_holds.insert(id, error);
                }
                continue;
            }
            let result = session.cleanup_dead_ripper(
                id,
                owner.declaration.key,
                &mut Release {
                    contexts: self
                        .contexts
                        .as_mut()
                        .ok_or("Ripper contexts absent at corpse retirement")?,
                    device,
                },
            );
            match result {
                Ok(counts) => {
                    self.driver.remove_completed(id);
                    self.driver.retired.insert(id);
                    self.driver.retirement_holds.remove(&id);
                    self.geometry.1.remove(&id);
                    println!(
                        "mission_ripper_corpse_retired ticket={} owner={id:?} residents={} payload_bytes={} registrations={} source=ordinary_completed_corpse external_owners_released=true declaration_history_retained=true",
                        frame.ticket, counts.residents, counts.payload_bytes, counts.registrations
                    );
                }
                Err(error) => {
                    eprintln!(
                        "mission_ripper_corpse_retirement_failed ticket={} owner={id:?} error={error} independent_ai_continues=true",
                        frame.ticket
                    );
                    self.driver.quarantine_actor(id, frame.step, error);
                }
            }
        }
        Ok(())
    }

    pub(super) fn advance_death_effects(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        random: &mut Random,
    ) -> Result<(), String> {
        self.advance_death_effects_world(
            session,
            WorldFrame {
                ticket: frame.ticket,
                sample: frame.sample,
                seconds: frame.seconds,
                resources: frame.resources,
                world: frame.world,
                objects: Some(frame.objects),
                areas: frame.areas,
            },
            random,
        )
    }
    /// Actual current world providers; no fabricated controlled-Mecc frame.
    pub(in crate::mission_runtime) fn advance_death_effects_world(
        &mut self,
        session: &mut Session,
        frame: WorldFrame<'_>,
        random: &mut Random,
    ) -> Result<(), String> {
        self.view(session, frame.ticket)?;
        if self.death_effects.is_empty() {
            return Ok(());
        }
        let contexts = self
            .contexts
            .as_mut()
            .ok_or("death execution context owner absent")?;
        let shared = self
            .effects
            .as_mut()
            .ok_or("death effect world owner absent")?;
        for effect in &mut self.death_effects {
            if effect.failure.is_some() || effect.population.settled() {
                continue;
            }
            let result = (|| -> Result<(), String> {
                let objects = frame.objects.unwrap_or(&shared.world.objects);
                let pubs = shared.platforms.refresh_current_pubs(session, objects)?;
                if !super::impacts::same_static_platform_projection(
                    &shared.world.objects,
                    objects,
                    &pubs,
                ) {
                    return Err("death effect requires the current declared platform owner".into());
                }
                let mut world = giants_game::cinematic_timed::world::World::new(
                    &frame.world.terrain,
                    objects,
                    &[],
                    shared.platforms.inputs(),
                    frame.seconds,
                    frame.areas,
                )?
                .with_declared_platforms(&shared.platforms)?;
                let prepared = effect.population.advance(
                    session,
                    population::Frame {
                        number: frame.sample,
                        global_seconds: frame.seconds,
                        areas: frame.areas,
                        progress:
                            giants_game::actor_finalization::PhysicalProgress::PrototypePs2Zero,
                        pc_argument: None,
                    },
                    population::Update {
                        pool: contexts,
                        resources: frame.resources,
                        random,
                        stamp: &mut self.driver.stamp,
                        world: &mut world,
                    },
                )?;
                effect.awaiting_geometry = true;
                if !effect.reported && !prepared.born.is_empty() {
                    effect.reported = true;
                    println!(
                        "mission_ripper_death_bodies ticket={} actual_bodies={} ordinary_callbacks={} geometry_pending=true full_effect_acknowledged=false",
                        frame.ticket,
                        effect.population.actors().count(),
                        prepared.callbacks.len()
                    );
                }
                Ok(())
            })();
            if let Err(error) = result {
                eprintln!(
                    "mission_ripper_death_effect_held ticket={} error={error} actual_bodies={} full_effect_acknowledged=false independent_ai_continues=true",
                    frame.ticket,
                    effect.population.actors().count()
                );
                effect.failure = Some(error);
            }
        }
        Ok(())
    }
    /// Clean this family's real expired owners only after geometry consumed the
    /// frame. A failure stays scoped to its effect, without a successful ack.
    pub(super) fn finish_death_geometry(&mut self, session: &mut Session) {
        let Some(contexts) = self.contexts.as_ref() else {
            return;
        };
        for effect in &mut self.death_effects {
            if !effect.awaiting_geometry || effect.failure.is_some() {
                continue;
            }
            match effect.population.cleanup(session, contexts) {
                Ok(retired) => {
                    effect.awaiting_geometry = false;
                    if !retired.is_empty() {
                        println!(
                            "mission_ripper_death_bodies_retired ticket={} count={} remaining={}",
                            session.ticket(),
                            retired.len(),
                            effect.population.actors().count()
                        );
                    }
                }
                Err(error) => {
                    eprintln!(
                        "mission_ripper_death_cleanup_held ticket={} error={error} acknowledged=false independent_ai_continues=true",
                        session.ticket()
                    );
                    effect.failure = Some(error);
                }
            }
        }
    }
    pub(super) fn death_geometry_pending(&self) -> bool {
        self.death_effects
            .iter()
            .any(|effect| effect.awaiting_geometry && effect.failure.is_none())
    }
    pub(in crate::mission_runtime) fn death_effect_owns(&self, id: Id) -> bool {
        self.death_effects
            .iter()
            .any(|e| e.population.actors().any(|actor| actor == id))
    }
    pub(in crate::mission_runtime) fn death_effect_observation(
        &self,
    ) -> Result<(usize, usize, bool), String> {
        for effect in &self.death_effects {
            if let Some(error) = &effect.failure {
                return Err(error.clone());
            }
        }
        Ok((
            self.death_effects.len(),
            self.death_effects
                .iter()
                .map(|e| e.population.actors().count())
                .sum(),
            self.death_geometry_pending(),
        ))
    }
    /// Axis-aligned bounds of the resident death-population bodies, for the
    /// explicit graphical pilot's observation. `None` when no body remains.
    pub(in crate::mission_runtime) fn death_effect_bounds(
        &self,
        session: &giants_game::resident_states::Session,
    ) -> Option<([f32; 3], [f32; 3])> {
        self.death_effects
            .iter()
            .flat_map(|e| e.population.actors())
            .filter_map(|actor| {
                session
                    .get(actor)
                    .and_then(|a| a.construction_fields.as_ref())
                    .map(|f| f.position)
            })
            .fold(None, |bounds: Option<([f32; 3], [f32; 3])>, position| {
                Some(match bounds {
                    None => (position, position),
                    Some((low, high)) => (
                        std::array::from_fn(|axis| low[axis].min(position[axis])),
                        std::array::from_fn(|axis| high[axis].max(position[axis])),
                    ),
                })
            })
    }
    /// How many of the supplied effect draw identities belong to an actual
    /// death population. Observation only; it neither draws nor acknowledges.
    pub(in crate::mission_runtime) fn death_draw_count(
        &self,
        ids: impl IntoIterator<Item = Id>,
    ) -> usize {
        ids.into_iter()
            .filter(|id| self.death_effect_owns(*id))
            .count()
    }
}
