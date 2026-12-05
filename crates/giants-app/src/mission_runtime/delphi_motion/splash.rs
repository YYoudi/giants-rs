//! Ticket-owned detached splash actors. The host frame advances prior bodies,
//! then activates queued contexts after the player's request/sound selection.
//! This preview phase order is not a claim of full native world cadence.
use super::*;
use giants_game::attached_effect_context::{Creation, Id as ContextId, Pool};

pub(super) struct Effects {
    pending: Vec<ContextId>,
    bodies: Vec<ActorId>,
    world: giants_game::cinematic_timed::world::Prepared,
    frame: u64,
}
impl Effects {
    pub fn prepare(active: &Active) -> Result<Self, String> {
        Ok(Self {
            pending: vec![],
            bodies: vec![],
            frame: 0,
            world: giants_game::cinematic_timed::world::Prepared::load(
                &active.payload.plan,
                &active.payload.world.as_ref().map_err(Clone::clone)?.terrain,
            )?,
        })
    }
    pub fn requests<'a>(
        &'a mut self,
        sounds: &'a mut Vec<crate::mission_audio::Event>,
    ) -> Requests<'a> {
        Requests {
            pending: &mut self.pending,
            sounds,
        }
    }
    pub fn advance(
        &mut self,
        active: &mut Active,
        contexts: &mut Pool<ActorId>,
        number: u64,
        seconds: f32,
    ) -> Result<(), String> {
        if number <= self.frame {
            return Err("Delphi splash world frame replayed".into());
        }
        let source = active.payload.plan.resources();
        let terrain = &active.payload.world.as_ref().map_err(Clone::clone)?.terrain;
        let session = &mut active.resident_states;
        let mut expired = vec![];
        for &id in &self.bodies {
            let fields = session
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .ok_or("Delphi splash world owner absent")?;
            let context = fields.dispatch_context;
            let local = giants_game::object_time::seconds(
                seconds,
                Some(giants_game::object_time::Sample {
                    owner: context,
                    position: fields.position,
                }),
                None,
                &[],
            ) as f32;
            session.begin_timed_positioned_frame(id)?;
            let mut services = giants_game::cinematic_timed::world::World::new(
                terrain,
                &self.world.objects,
                &[],
                &self.world.unresolved,
                seconds,
                &[],
            )?;
            session.prepare_timed_positioned_source(
                id,
                giants_game::resident_states::TimedEffectSourcePreparation {
                    seconds: local,
                    finalization_time: giants_game::actor_finalization::Time {
                        global_seconds: seconds,
                        context,
                        areas: &[],
                    },
                    progress: giants_game::actor_finalization::PhysicalProgress::PrototypePs2Zero,
                    pc_argument: None,
                },
                &mut active.cinematic_epoch,
                &mut services,
            )?;
            if session
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .is_some_and(|f| f.object_flags & 0x8000 != 0)
            {
                session.destroy_expired_vertical_particle(id, contexts)?;
                expired.push(id);
                println!(
                    "mission_delphi_splash_retired ticket={} frame={number} owner={:?}",
                    active.ticket, id
                );
            }
        }
        self.bodies.retain(|id| !expired.contains(id));
        while let Some(&origin) = self.pending.first() {
            let id = contexts.activate_vertical_positioned(
                origin,
                source,
                &mut active.variant_random,
                session,
            )?;
            self.pending.remove(0);
            self.bodies.push(id);
            println!(
                "mission_delphi_splash_activated ticket={} frame={number} owner={id:?} later_callback_pending=true",
                active.ticket
            );
        }
        self.frame = number;
        Ok(())
    }
}

pub(super) struct Requests<'a> {
    pending: &'a mut Vec<ContextId>,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
}
impl giants_game::delphi_water::SplashWorld for Requests<'_> {
    fn register(
        &mut self,
        _: &mut giants_game::resident_states::Session,
        contexts: &mut Pool<ActorId>,
        random: &mut giants_game::audio_parameters::Random,
        request: giants_game::delphi_water::Splash,
    ) -> Result<(), String> {
        let (Creation::Prepared(id), _) = contexts.prepare_positional_invariant(
            giants_game::delphi_water::Splash::EFFECT,
            request.position,
            random,
        )?
        else {
            return Err("Delphi splash named context absent".into());
        };
        self.pending.push(id);
        Ok(())
    }
    fn sound(&mut self, owner: ActorId, sound: u32) -> Result<(), String> {
        self.sounds.push(crate::mission_audio::Event::ActorSound {
            owner,
            sound,
            kind: giants_game::actor_sound::Kind::Owner,
        });
        Ok(())
    }
}
