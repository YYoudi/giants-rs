//! Actual earned Kabuto damage over the shared Ripper blood and sound owners.
//! The real actor callback reuses common death consumers. Wrapper accounting
//! and continuous ordinary combat remain required.
use super::*;
use giants_game::{audio_parameters::Random, state23_damage};
mod corpses;

struct Services<'a> {
    blood: &'a mut giants_game::blood_particles::Pool,
    lethal: death::Services<'a>,
}
impl giants_game::resident_states::RipperDeathServices for Services<'_> {
    fn check(
        &self,
        session: &Session,
        actor: &giants_game::resident_states::RipperDamageState,
    ) -> Result<(), String> {
        self.lethal.check_callback(session, actor, false)
    }
}
impl giants_game::resident_states::State23Services for Services<'_> {
    fn execute(
        &mut self,
        session: &mut Session,
        actor: &giants_game::resident_states::RipperDamageState,
        service: giants_game::resident_states::RipperDamageService,
        random: &mut Random,
    ) -> Result<(), String> {
        use crate::mission_audio::Event;
        match service {
            state23_damage::Service::StopAttached { actor, sound } => {
                self.lethal.sounds.push(Event::StopActorSound {
                    owner: actor,
                    sound,
                })
            }
            state23_damage::Service::PlayAttached { actor, sound } => {
                self.lethal.sounds.push(Event::ActorSound {
                    owner: actor,
                    sound,
                    kind: giants_game::actor_sound::Kind::Owner,
                })
            }
            state23_damage::Service::Blood { actor: id } => {
                let fields = session
                    .get(id)
                    .and_then(|a| a.construction_fields.as_ref())
                    .ok_or("Ripper blood shape owner absent")?;
                self.blood.emit(
                    giants_game::blood_particles::Actor {
                        position: actor.position,
                        scale: fields.scale,
                        center: f32::from_bits(fields.configuration[22]),
                        height: f32::from_bits(fields.configuration[23]),
                    },
                    random,
                )?;
            }
            request => return self.lethal.execute(session, actor, request, random),
        }
        Ok(())
    }
}
impl State {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::mission_runtime) fn hit_from_kabuto(
        &mut self,
        session: &mut Session,
        view: giants_game::kabuto_attack_pending::View,
        action: giants_game::kabuto_hit::Action<Id, [f32; 3]>,
        routing: giants_game::hit_routing::Context,
        camera: [f32; 3],
        progress: &mut giants_game::mission_notice::Loaded,
        shared_blood: Option<&mut giants_game::blood_particles::Pool>,
        random: &mut Random,
    ) -> Result<(), String> {
        self.view(session, view.owner.ticket())?;
        if self.preparation.as_ref().is_none_or(|v| v.is_err())
            || self.driver.failed()
            || self.actor_quarantined(view.target)
            || !self
                .bound
                .as_ref()
                .unwrap()
                .1
                .iter()
                .any(|o| o.id == view.target)
        {
            return Err("Kabuto damage requires the actual prepared Ripper owner".into());
        }
        if session.ripper_primary(view.target).is_err() {
            session.prepare_cold_ripper_primary(view.target)?;
        }
        let context = state23_damage::Context {
            player_is_state1: true,
            drop_percent: *self
                .globals
                .words
                .get(0x1080 / 4)
                .ok_or("Ripper drop parameter absent")? as i32,
            death_timer: self.globals.scalar(0x10f4).map_err(|e| e.to_string())?,
        };
        let outcome = session.damage_ripper_from_kabuto_pending(
            view,
            action,
            routing,
            context,
            progress,
            random,
            &mut Services {
                blood: shared_blood.unwrap_or(&mut self.blood),
                lethal: death::Services {
                    contexts: self
                        .contexts
                        .as_mut()
                        .ok_or("Ripper context owner absent")?,
                    factory: self.health_factory.as_ref(),
                    image: &self.image,
                    effects: &mut self.death_effects,
                    sounds: &mut self.sounds,
                    quality: self.globals.scalar(0x13e0).map_err(|e| e.to_string())?,
                    lite_distance: self.globals.scalar(0x1570).map_err(|e| e.to_string())?,
                    camera,
                    random: *random,
                },
            },
        )?;
        println!(
            "mission_kabuto_ripper_hit ticket={} source={:?} target={:?} frame={} amount={} outcome={outcome:?} real_contact=true wrapper_completed=true playback_acknowledged=false",
            view.owner.ticket(),
            view.owner,
            view.target,
            view.number,
            action.amount
        );
        Ok(())
    }
}
