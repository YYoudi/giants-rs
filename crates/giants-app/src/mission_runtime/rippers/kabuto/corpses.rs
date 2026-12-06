//! Actual corpse-only world callbacks with the current Kabuto player. Living
//! perception, held Mecc contacts and projectile providers are not substituted.
use super::super::*;
use giants_game::{audio_parameters::Random, resident_states::ActorWorldServices};

struct Sounds<'a> {
    owner: Id,
    contexts: &'a mut giants_game::attached_effect_context::Pool<Id>,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
}
impl giants_game::ripper_primary_turn::Services<Id, giants_game::attached_effect_context::Id>
    for Sounds<'_>
{
    fn remove_effect(
        &mut self,
        _: &giants_game::ripper_primary_turn::State<Id, giants_game::attached_effect_context::Id>,
        effect: giants_game::attached_effect_context::Id,
        _: &mut Random,
    ) -> Result<(), String> {
        self.contexts.release_prepared(effect).map(|_| ())
    }
    fn owner_sound(
        &mut self,
        _: &giants_game::ripper_primary_turn::State<Id, giants_game::attached_effect_context::Id>,
        sound: u32,
        _: &mut Random,
    ) -> Result<giants_game::enemy_projectile::SoundOutcome, String> {
        self.sounds.push(crate::mission_audio::Event::ActorSound {
            owner: self.owner,
            sound,
            kind: giants_game::actor_sound::Kind::Owner,
        });
        Ok(giants_game::enemy_projectile::SoundOutcome::Submitted)
    }
}
struct NoCorpseFire;
impl giants_game::resident_states::State23AnimationServices for NoCorpseFire {
    fn fire(
        &mut self,
        _: &mut Session,
        _: Id,
        _: &giants_game::state23_animation::State,
        _: [f32; 3],
        _: f32,
        _: &mut Random,
    ) -> Result<giants_game::state23_animation::FireOutcome, String> {
        Err("corpse animation unexpectedly requested a live projectile provider".into())
    }
}
struct Callbacks<'a> {
    player: Id,
    identity: u32,
    seconds: f32,
    areas: &'a [giants_game::object_time::SlowArea],
    world: &'a giants_game::WorldAsset,
    objects: &'a [giants_game::actor_environment::Collider],
    platforms: &'a giants_game::declared_platform_scene::Prepared,
    globals: &'a giants_formats::global_data::GlobalData,
    contexts: &'a mut giants_game::attached_effect_context::Pool<Id>,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
    random: &'a mut Random,
    stamp: &'a mut giants_game::animation_epoch::Stamp,
    epoch: Option<u32>,
}
impl ActorWorldServices for Callbacks<'_> {
    fn controlled_actor(&self) -> Option<Id> {
        Some(self.player)
    }
    fn primary(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        let commands = session.actor_motion(id)?.commands();
        if !session.begin_actor_motion_history(id, commands)? {
            return Err("corpse primary lacks its real motion lease".into());
        }
        let player = session
            .get(self.player)
            .ok_or("corpse controlled player absent")?;
        let fields = player
            .construction_fields
            .as_ref()
            .ok_or("corpse controlled player fields absent")?;
        if player.class != 1 || player.seed.storage.state() != 1 {
            return Err("Kabuto corpse callback requires its actual state1 player".into());
        }
        let subset = session.perception_subset(&[self.player])?;
        let perception = subset.frame()?;
        let outcome = session.update_ripper_corpse_without_mana(
            id,
            giants_game::ripper_primary_turn::FrameInput {
                frame: &perception,
                range: self
                    .globals
                    .scalar(if session.get(id).unwrap().class == 73 {
                        0xe0
                    } else {
                        0xfc
                    })
                    .map_err(|e| e.to_string())?,
                context: giants_game::state23_entry::Context {
                    paused: false,
                    native_mode: 0,
                    parent_state: None,
                    player: Some(giants_game::state23_entry::Player {
                        state: 1,
                        control: fields.control_flags,
                        position: fields.position,
                        motion: None,
                    }),
                    delta: f64::from(self.seconds),
                },
            },
            self.seconds,
            giants_game::ripper_corpse::Parameters::from_globals(self.globals)?,
            self.random,
            &mut Sounds {
                owner: id,
                contexts: self.contexts,
                sounds: self.sounds,
            },
        )?;
        if outcome != giants_game::ripper_primary_turn::Outcome::CompletedCorpse {
            return Err(format!("corpse primary did not complete: {outcome:?}"));
        }
        if session.actor_world_flags(id)? & 0x8000 == 0 {
            session.advance_ripper_common_motion(
                id,
                giants_game::resident_motion::Time {
                    seconds: self.seconds,
                    areas: self.areas,
                    control_factor: 0.5,
                    running_factor: 1.,
                    skip_heading: false,
                    controlled_actor: false,
                },
            )?;
        }
        Ok(())
    }
    fn secondary(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        if session.state23_combat(id).is_none_or(|s| s.mode != 94) {
            return Err("corpse secondary requires the canonical death mode".into());
        }
        session.update_state23_animation(
            id,
            giants_game::state23_animation::Context {
                parent_state: None,
                target_position: None,
                // Mode94 is checked above and never reads the leap branch.
                leap_reference_speed: 0.,
                leap_model_speed: 0.,
                vertical_spread_percent: self.globals.scalar(0xf0).map_err(|e| e.to_string())?,
                cooldown: [
                    self.globals.scalar(0xd0c).map_err(|e| e.to_string())?,
                    self.globals.scalar(0xd10).map_err(|e| e.to_string())?,
                ],
                repeat_timer: self.globals.scalar(0xd14).map_err(|e| e.to_string())?,
                blending: giants_game::animation_channels::Blending::Disabled,
            },
            self.random,
            &mut NoCorpseFire,
        )
    }
    fn object_time(&mut self, session: &Session, id: Id) -> Result<f32, String> {
        let f = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        Ok(giants_game::object_time::seconds(
            self.seconds,
            Some(giants_game::object_time::Sample {
                owner: f.dispatch_context,
                position: f.position,
            }),
            None,
            self.areas,
        ) as f32)
    }
    fn animation(&mut self, session: &mut Session, id: Id, seconds: f32) -> Result<(), String> {
        self.epoch = session.advance_ripper_animation(
            id,
            seconds,
            self.stamp,
            self.contexts,
            self.random,
        )?;
        Ok(())
    }
    fn finalization(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        let f = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        let context = f.dispatch_context;
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            &self.world.terrain,
            1. / self.world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let mut services = giants_game::actor_environment::FinalizationServices {
            actor: self.identity,
            state: 23,
            slope_parameter: f32::from_bits(f.configuration[11]),
            physics: None,
            skip_object_responses: false,
            objects: self.objects,
            ground: |point| {
                giants_game::physical_ground::Ground::from_sample(
                    query.sample(point)?,
                    self.world.terrain.width,
                )
            },
            platform: |point| self.platforms.sample(point),
            seconds: |position| {
                giants_game::object_time::seconds(
                    self.seconds,
                    Some(giants_game::object_time::Sample {
                        owner: context,
                        position,
                    }),
                    None,
                    self.areas,
                )
            },
            release: |footprint: Option<u32>| {
                if footprint.is_none() {
                    Ok(())
                } else {
                    Err("corpse footprint requires its actual release owner".into())
                }
            },
            statistics: None,
        };
        session.finalize_actor(
            id,
            giants_game::actor_finalization::Time {
                global_seconds: self.seconds,
                context,
                areas: self.areas,
            },
            &mut services,
        )
    }
}
impl State {
    pub(in crate::mission_runtime) fn advance_kabuto_corpses(
        &mut self,
        session: &mut Session,
        player: Id,
        world: &giants_game::WorldAsset,
        seconds: f32,
        areas: &[giants_game::object_time::SlowArea],
        random: &mut Random,
    ) -> Result<(), String> {
        self.view(session, player.ticket())?;
        let owners = session
            .list(0)
            .into_iter()
            .filter_map(|id| {
                self.bound
                    .as_ref()
                    .unwrap()
                    .1
                    .iter()
                    .find(|o| o.id == id)
                    .copied()
            })
            .filter(|o| {
                session.state23_combat(o.id).is_some_and(|s| s.mode == 94)
                    && !self.driver.actor_failures.contains_key(&o.id)
            })
            .collect::<Vec<_>>();
        let effects = self
            .effects
            .as_ref()
            .ok_or("corpse actual world geometry absent")?;
        let (objects, platforms) = effects.world_inputs();
        for owner in owners {
            if session.actor_world_flags(owner.id)? & 0x8000 != 0 {
                self.driver.remove_completed(owner.id);
                continue;
            }
            session.begin_actor_frame_history(owner.id)?;
            let identity = u32::try_from(owner.declaration.key.index)
                .map_err(|_| "corpse identity overflow")?
                .checked_add(2)
                .ok_or("corpse identity overflow")?
                | if owner.declaration.key.scope == Scope::World {
                    0x40000000
                } else {
                    0
                };
            let (result, epoch) = {
                let mut callbacks = Callbacks {
                    player,
                    identity,
                    seconds,
                    areas,
                    world,
                    objects,
                    platforms,
                    globals: &self.globals,
                    contexts: self
                        .contexts
                        .as_mut()
                        .ok_or("corpse context owner absent")?,
                    sounds: &mut self.sounds,
                    random,
                    stamp: &mut self.driver.stamp,
                    epoch: None,
                };
                let result = session.update_actor_world(owner.id, &mut callbacks);
                (result, callbacks.epoch)
            };
            match result {
                Ok(giants_game::actor_world_tick::Outcome::Updated) => {
                    session.refresh_actor_environment_geometry(owner.id)?;
                    if let Some(epoch) = epoch {
                        self.driver.record_completed(owner.id, epoch);
                    }
                }
                Ok(giants_game::actor_world_tick::Outcome::Inactive)
                    if session.actor_world_flags(owner.id)? & 0x8000 != 0 =>
                {
                    self.driver.remove_completed(owner.id);
                }
                result => {
                    let error =
                        format!("actual Kabuto corpse world callback incomplete: {result:?}");
                    let number = self.driver.completed(owner.id).map_or(1, |v| v.0 + 1);
                    self.driver
                        .quarantine_actor(owner.id, number, error.clone());
                    return Err(error);
                }
            }
        }
        Ok(())
    }
}
