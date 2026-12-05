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
    frame: u64,
    failure: Option<String>,
}
impl Effects {
    pub fn has_work(&self) -> bool {
        !self.pending.is_empty() || !self.bodies.is_empty()
    }
    pub fn contains(&self, id: ActorId) -> bool {
        self.bodies.contains(&id)
    }
    pub fn requests(&mut self) -> Requests<'_> {
        Requests {
            pending: &mut self.pending,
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
}
impl giants_game::resident_states::DelphiLandingServices for Requests<'_> {
    fn authority(
        &mut self,
        _: &giants_game::resident_states::Session,
        _: ActorId,
    ) -> Result<bool, String> {
        Err("Delphi fall-damage authority producer unprepared".into())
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
