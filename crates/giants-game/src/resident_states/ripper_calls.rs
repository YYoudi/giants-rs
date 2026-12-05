//! Persistent ordinary class73 callers. Prototype PS2 search key `ripper_move`
//! remains an unknown attribution; PC debug-1.1 0x004d61f0 is the acquired
//! callback reference. The machine's motion/failure latch stays with the actor.
use super::*;
use crate::{
    audio_parameters::Random,
    ripper_primary_turn::{FrameInput, Outcome, Services},
};
type Effect = crate::attached_effect_context::Id;

#[cfg(test)]
mod guard_tests {
    use super::*;

    struct Unreached;
    impl crate::primary_enemy_fire::Dependencies<Effect> for Unreached {
        fn prepare_effect(
            &mut self,
            _: &mut Session,
            _: crate::enemy_projectile::EffectRequest<'_>,
            _: &mut Random,
        ) -> Result<crate::enemy_projectile::EffectOutcome, String> {
            panic!("a cold/foreign source must not reach effect creation")
        }
        fn positional_sound(
            &mut self,
            _: &mut Session,
            _: u32,
            _: [f32; 3],
        ) -> Result<crate::enemy_projectile::SoundOutcome, String> {
            panic!("a cold/foreign source must not reach audio")
        }
    }

    #[test]
    #[ignore = "requires GIANTS_BUILDING_ROOT; actual declared Story1 guard, rejection before owned secondary, no live firing/GPU acceptance"]
    fn installed_guard_secondary_refuses_cold_and_foreign_sources_before_creation() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_BUILDING_ROOT").unwrap());
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story1.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story1", 0).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let mut session = Session::new(10201);
        let _report = crate::declared_residents::construct_acquired(&plan, &mut session);
        let owner = session
            .list(1)
            .into_iter()
            .find(|&id| {
                session.get(id).is_some_and(|a| {
                    a.class == 73
                        && a.construction_fields
                            .as_ref()
                            .is_some_and(|f| f.action == 2)
                })
            })
            .unwrap();
        let channels = session.get(owner).unwrap().channels.unwrap();
        let state = crate::state23_animation::State {
            class: 73,
            mode: 86,
            timer: 0.,
            counter: 0,
            forward_speed: 0.,
            channels,
        };
        let before = session.counts();
        let mut factory = crate::primary_enemy_fire::Factory::new(plan.resources());
        let mut random = Random(102);
        let mut services = Unreached;
        for id in [
            owner,
            Id {
                ticket: 10202,
                serial: owner.serial,
            },
        ] {
            assert!(
                session
                    .current_guard_secondary_reference_point(id, 0)
                    .is_err()
            );
            let mut bridge = crate::primary_enemy_fire::Bridge::new(
                &mut session,
                &mut factory,
                id,
                crate::primary_enemy_fire::Scope::OwnedGuardSecondary,
                &mut services,
            );
            assert!(
                bridge
                    .fire_guard_secondary(&state, [0.; 3], 0., &mut random)
                    .is_err()
            );
            assert!(bridge.attempt().is_none());
        }
        assert_eq!(session.counts(), before);
        assert_eq!(factory.cached_classes(), 0);
        assert_eq!(random.0, 102);
        assert!(session.state23_combat(owner).is_none());
    }
}

impl Session {
    pub(crate) fn validate_guard_secondary_shot(
        &self,
        id: Id,
        state: &crate::state23_animation::State,
        target: [f32; 3],
    ) -> Result<(), String> {
        let actor = self.ordinary_frame_actor(id)?;
        let fields = actor.construction_fields.as_ref().unwrap();
        let combat = actor
            .state23_combat
            .as_ref()
            .ok_or("guard secondary combat absent")?;
        if actor.class != 73
            || fields.action != 2
            || state.class != 73
            || state.mode != 86
            || combat.mode != state.mode
            || !actor.world_tick_running
            || !actor.ripper_animation_consumed
            || actor.ripper_animation_failed
            || actor.state23_animation_failed
            || actor.channels.as_ref() != Some(&state.channels)
            || self.actor_finalization(id)?.phase()
                != crate::resident_finalization::Phase::MotionFinished
        {
            return Err("guard shot requires its actual current secondary owner/channels".into());
        }
        let peer = self
            .get(combat.retaliation.ok_or("guard shot target absent")?)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("guard shot target fields absent or foreign")?;
        if !target.into_iter().all(f32::is_finite)
            || target.map(f32::to_bits) != peer.position.map(f32::to_bits)
        {
            return Err(
                "guard secondary target differs from its current raw source position".into(),
            );
        }
        Ok(())
    }
    pub fn update_ripper_guard(
        &mut self,
        id: Id,
        input: FrameInput<'_, Id>,
        parameters: crate::ripper_guard::Parameters,
        random: &mut Random,
        services: &mut impl Services<Id, Effect>,
    ) -> Result<Outcome, String> {
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            services,
            |_, machine, input, random, services| {
                machine.advance_guard(input, parameters, random, services)
            },
        )
    }
    pub fn update_ripper_classic_close(
        &mut self,
        id: Id,
        input: FrameInput<'_, Id>,
        attack_range: f32,
        random: &mut Random,
        services: &mut impl Services<Id, Effect>,
    ) -> Result<Outcome, String> {
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            services,
            |_, machine, input, random, services| {
                machine.advance_classic_close(input, attack_range, random, services)
            },
        )
    }
    /// Source ANM channels/references/events after the completed common motion,
    /// before finalization. Prototype PS2 search key `ripper_animselect` remains
    /// an unknown attribution (PC debug-1.1 secondary 0x004db670).
    pub fn advance_ripper_animation(
        &mut self,
        id: Id,
        seconds: f32,
        stamp: &mut crate::animation_epoch::Stamp,
        contexts: &mut crate::attached_effect_context::Pool<Id>,
        random: &mut Random,
    ) -> Result<Option<u32>, String> {
        let actor = self.ordinary_frame_actor(id)?;
        if self.actor_finalization(id)?.phase()
            != crate::resident_finalization::Phase::MotionFinished
            || actor.ripper_animation_consumed
            || actor.ripper_animation_failed
        {
            return Err("Ripper ANM requires unconsumed completed common motion".into());
        }
        let rates = self.actor_motion(id)?.rates()[..3].try_into().unwrap();
        self.advance_bound_ripper_animation(id, seconds, rates, stamp, contexts, random)
    }
    // Shared by the acquired stationary state48 child. Its frame owner supplies
    // constructor-owned rates; no caller-provided pose or ready result enters.
    pub(super) fn advance_bound_ripper_animation(
        &mut self,
        id: Id,
        seconds: f32,
        rates: [f32; 3],
        stamp: &mut crate::animation_epoch::Stamp,
        contexts: &mut crate::attached_effect_context::Pool<Id>,
        random: &mut Random,
    ) -> Result<Option<u32>, String> {
        let actor = self.get(id).ok_or("Ripper/marker animation owner absent")?;
        if actor.ripper_animation_consumed || actor.ripper_animation_failed {
            return Err("Ripper/marker animation consumed or failed".into());
        }
        let class = actor.class;
        let mut fields = actor
            .construction_fields
            .as_ref()
            .ok_or("Ripper ANM fields absent")?
            .clone();
        let mut channels = actor.channels.ok_or("Ripper ANM channels absent")?;
        let specification = self
            .specification(id)
            .ok_or("Ripper ANM resources absent")?
            .clone();
        let mut references = self.specifications.get(&id.serial).unwrap().0.clone();
        let mut bank = self
            .ripper_events
            .get(&class)
            .cloned()
            .unwrap_or_else(|| crate::mecc_animation_events::Bank::new(specification.clone()));
        if !bank.belongs_to(&specification) {
            return Err("Ripper ANM event resources replaced".into());
        }
        let mut durations = vec![None; 256];
        for (&slot, descriptor) in &specification.animations {
            durations[usize::from(slot)] = Some(descriptor.template.duration);
        }
        let tick = crate::animation_channels::advance(
            &mut channels,
            &durations,
            rates,
            seconds,
            crate::arithmetic::Precision::Double53,
        )
        .map_err(|error| {
            format!("{error}; Ripper ANM owner={id:?} class={class} delta={seconds:?} rates={rates:?} channels={channels:?}")
        })?;
        if tick.missing != 0 {
            return Err("Ripper ANM source descriptor absent".into());
        }
        let mut epoch = actor.ripper_animation_epoch;
        let result: Result<(), String> = (|| {
            if tick.processed != 0 {
                epoch = Some(stamp.advance());
                references.update_current(&channels, epoch.unwrap())?;
                let prior = if actor.seed.storage.state() == 48 {
                    &actor
                        .surface_frame
                        .as_ref()
                        .ok_or("marker frame absent")?
                        .state
                } else {
                    self.actor_finalization(id)?.state()
                };
                bank.dispatch(
                    crate::mecc_animation_events::Input {
                        owner: id,
                        fields: &fields,
                        channels: &channels,
                        references: references.matrices(),
                        affine: prior.affine.map(|a| a.matrix),
                        // An absent acquired support needs no material lookup.
                        // A present support remains unknown until its provider runs.
                        material: if prior.fields.support == 0 {
                            crate::mecc_animation_events::Material::Acquired(None)
                        } else {
                            crate::mecc_animation_events::Material::Unknown
                        },
                    },
                    contexts,
                    random,
                )?;
            }
            Ok(())
        })();
        // Preserve clocks/references and any external event attempt on failure.
        // History rearms this phase only after successful finalization.
        fields.channels = channels;
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor.channels = Some(channels);
        actor.construction_fields = Some(fields);
        actor.ripper_animation_consumed = true;
        actor.ripper_animation_failed = result.is_err();
        actor.ripper_animation_epoch = epoch;
        self.specifications.get_mut(&id.serial).unwrap().0 = references;
        self.ripper_events.insert(class, bank);
        result.map(|()| epoch)
    }

    pub(super) fn ripper_target_shapes(
        &self,
        frame: &crate::ripper_perception::Frame<'_, Id>,
    ) -> Result<BTreeMap<Id, crate::ripper_primary_turn::TargetShape>, String> {
        self.validate_perception_frame(frame)?;
        frame
            .candidates()
            .map(|candidate| {
                let fields = self
                    .get(candidate.id)
                    .and_then(|a| a.construction_fields.as_ref())
                    .ok_or("Ripper attack target fields absent or foreign")?;
                Ok((
                    candidate.id,
                    crate::ripper_primary_turn::TargetShape {
                        scale: fields.scale,
                        center_offset: f32::from_bits(fields.configuration[22]),
                    },
                ))
            })
            .collect()
    }

    pub fn update_ripper_turn(
        &mut self,
        id: Id,
        input: FrameInput<'_, Id>,
        parameters: crate::ripper_turn_completion::Parameters,
        random: &mut Random,
        services: &mut impl Services<Id, Effect>,
    ) -> Result<Outcome, String> {
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            services,
            |_, machine, input, random, services| {
                machine.advance(
                    input.context,
                    input.frame,
                    input.range,
                    parameters,
                    random,
                    services,
                )
            },
        )
    }

    pub fn update_ripper_pursuit(
        &mut self,
        id: Id,
        input: FrameInput<'_, Id>,
        attack_percent: f32,
        random: &mut Random,
        services: &mut impl Services<Id, Effect>,
    ) -> Result<Outcome, String> {
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            services,
            |_, machine, input, random, services| {
                machine.advance_pursuit(
                    input.context,
                    input.frame,
                    input.range,
                    attack_percent,
                    random,
                    services,
                )
            },
        )
    }

    pub fn update_ripper_attack(
        &mut self,
        id: Id,
        input: FrameInput<'_, Id>,
        parameters: crate::ripper_attack::Parameters,
        factory: &mut crate::primary_enemy_fire::Factory<'_>,
        random: &mut Random,
        dependencies: &mut impl crate::primary_enemy_fire::Dependencies<Effect>,
    ) -> Result<Outcome, String> {
        let shapes = self.ripper_target_shapes(input.frame)?;
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            &mut (factory, dependencies),
            |session, machine, input, random, (factory, dependencies)| {
                let mut bridge = crate::primary_enemy_fire::Bridge::new(
                    session,
                    factory,
                    id,
                    crate::primary_enemy_fire::Scope::OwnedPrimary,
                    *dependencies,
                );
                machine.advance_attack(
                    input.context,
                    input.frame,
                    input.range,
                    crate::ripper_primary_turn::AttackContext {
                        parameters,
                        target_shapes: &shapes,
                    },
                    random,
                    &mut bridge,
                )
            },
        )
    }
}
