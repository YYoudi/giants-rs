use super::*;

struct Audio {
    fail: bool,
}
impl crate::ripper_primary_turn::Services<Id, crate::attached_effect_context::Id> for Audio {
    fn owner_sound(
        &mut self,
        _: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        _: u32,
        _: &mut crate::audio_parameters::Random,
    ) -> Result<crate::enemy_projectile::SoundOutcome, String> {
        if self.fail {
            Err("required scalar producer sound failure".into())
        } else {
            Ok(crate::enemy_projectile::SoundOutcome::Suppressed)
        }
    }
    fn stop_owner_sound(
        &mut self,
        _: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        _: u32,
        _: &mut crate::audio_parameters::Random,
    ) -> Result<crate::enemy_projectile::SoundOutcome, String> {
        Err("unexpected scalar-control sound stop".into())
    }
    fn remove_effect(
        &mut self,
        _: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        _: crate::attached_effect_context::Id,
        _: &mut crate::audio_parameters::Random,
    ) -> Result<(), String> {
        Err("unexpected scalar-control effect removal".into())
    }
}

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT and executable; actual Ripper scalar/bounds owners, supplied camera/perception/clock/empty contacts and Delphi caller window; no App/world-schedule admission"]
fn source_delphi_pending_reads_primary_scalar_and_cached_bounds_without_fallback() {
    for (case, mode) in ["near", "far", "unfinished", "missing", "failed"]
        .into_iter()
        .enumerate()
    {
        let (mut session, owner, source, globals, _) = setup(1490 + case as u64);
        let root = std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap());
        let world = std::fs::read(root.join("Bin/w_Rstory1.bin")).unwrap();
        let prefix = giants_formats::world::terrain_prefix(&world).unwrap();
        let terrain = giants_formats::gti::parse(
            &source
                .archives
                .read_bin(&prefix.terrain, "English")
                .unwrap(),
        )
        .unwrap();
        let query = crate::terrain_queries::StaticTerrainQuery::new(
            &terrain,
            1. / terrain.spacing,
            crate::arithmetic::Precision::Double53,
        )
        .unwrap();
        let xy = std::array::from_fn::<_, 2, _>(|i| {
            terrain.origin[i]
                + (if i == 0 {
                    terrain.width - 1
                } else {
                    terrain.height - 1
                }) as f32
                    * terrain.spacing
                    * 0.5
        });
        let position = [xy[0], xy[1], query.sample(xy).unwrap().height + 50.];
        let target = place_candidate(&mut session, &source, position);
        let fields = session
            .residents
            .get_mut(&target.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap();
        // Explicit eligibility fixture; the scalar is never assigned here.
        fields.dispatch_context = 1;
        fields.configuration[12] = 100_f32.to_bits();
        fields.configuration[14] |= 0x420000;
        fields.configuration[25] &= !0xff00;
        session.prepare_actor_affine(target).unwrap();
        session
            .prepare_actor_environment(target, &source, &query)
            .unwrap();
        let initial_box = session
            .actor_environment(target)
            .unwrap()
            .geometry_fields()
            .bounds;
        if mode != "missing" {
            session.prepare_actor_finalization(target).unwrap();
            session.prepare_actor_motion(target).unwrap();
            session.begin_actor_frame_history(target).unwrap();
            assert!(session.begin_actor_motion_history(target, [0; 8]).unwrap());
            session.prepare_ripper_primary(target).unwrap();
            let subset = session.perception_subset(&[target]).unwrap();
            let frame = subset.frame().unwrap();
            let parameters = crate::ripper_awakening::Parameters::from_globals(&globals).unwrap();
            let camera = if mode == "far" {
                [
                    position[0] + parameters.camera_range.abs() + 1.,
                    position[1],
                    position[2],
                ]
            } else {
                position
            };
            let before = session.ripper_primary(target).unwrap().state().clone();
            let mut random = crate::audio_parameters::Random(17);
            let result = session.update_ripper_awakening(
                target,
                crate::ripper_primary_turn::AwakeningFrame {
                    context: crate::state23_entry::Context {
                        paused: false,
                        native_mode: 0,
                        parent_state: None,
                        player: None,
                        delta: 1. / 60.,
                    },
                    frame: &frame,
                    range: 10000.,
                    parameters: crate::ripper_primary_turn::AwakeningContext {
                        camera,
                        parameters,
                        buried_speed_percent: globals.scalar(0x288).unwrap(),
                    },
                },
                &mut random,
                &mut Audio {
                    fail: mode == "failed",
                },
            );
            assert_eq!(result.is_err(), mode == "failed", "{mode}: {result:?}");
            if matches!(mode, "near" | "far")
                && let Some(directory) = std::env::var_os("GIANTS_DELPHI_SCALAR_EXPORT")
            {
                // Semantic control inputs only, never native memory or
                // expected outputs imported into a source producer.
                let mut row = before.entry.position.map(f32::to_bits).to_vec();
                row.extend(camera.map(f32::to_bits));
                row.extend([
                    parameters.camera_range.to_bits(),
                    before.entry.flags,
                    before.entry.control,
                    before.entry.context,
                    before.steering.personality,
                    before.entry.parameter.to_bits(),
                    before.entry.active_limit.to_bits(),
                    before.entry.saved_parameter.to_bits(),
                    before.entry.retained_timer.to_bits(),
                    before.orbit.angle.to_bits(),
                    before.orbit.radius.to_bits(),
                    before.timer.to_bits(),
                    before.steering.heading.to_bits(),
                    before.primary[0],
                    before.primary[1],
                    before.primary[2],
                    before.primary[8],
                    10000_f32.to_bits(),
                    parameters.slope_decision.to_bits(),
                    parameters.seconds.to_bits(),
                    globals.scalar(0x288).unwrap().to_bits(),
                ]);
                let after = session.ripper_primary(target).unwrap().state();
                row.extend([
                    after.parameter_184.to_bits(),
                    after.entry.context,
                    after.entry.mode,
                    random.0,
                ]);
                assert_eq!(row.len(), 31);
                std::fs::write(
                    std::path::PathBuf::from(directory).join(format!("producer-{mode}.txt")),
                    row.iter().map(u32::to_string).collect::<Vec<_>>().join(" ") + "\n",
                )
                .unwrap();
            }
            if mode != "failed" {
                assert_eq!(
                    session
                        .ripper_primary(target)
                        .unwrap()
                        .state()
                        .parameter_184,
                    if mode == "far" { 1. } else { 0. }
                );
            }
        }
        if mode == "near" {
            // Actual motion/environment/bounds producers. Secondary and ANM
            // advancement are deliberately not acknowledged by this control.
            session
                .advance_ripper_common_motion(
                    target,
                    crate::resident_motion::Time {
                        seconds: 1. / 60.,
                        areas: &[],
                        control_factor: 0.1,
                        running_factor: 1.,
                        skip_heading: false,
                        controlled_actor: false,
                    },
                )
                .unwrap();
            let fields = session
                .get(target)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap();
            let context = fields.dispatch_context;
            let mut environment = crate::actor_environment::FinalizationServices {
                actor: u32::try_from(target.serial).unwrap(),
                state: 23,
                slope_parameter: f32::from_bits(fields.configuration[11]),
                physics: None,
                skip_object_responses: false,
                objects: &[],
                ground: |point| {
                    crate::physical_ground::Ground::from_sample(query.sample(point)?, terrain.width)
                },
                platform: |point| {
                    crate::platform_queries::sample_prepared(
                        point,
                        &[],
                        crate::arithmetic::Precision::Double53,
                    )
                },
                seconds: |_| 1. / 60.,
                release: |footprint: Option<u32>| {
                    if footprint.is_none() {
                        Ok(())
                    } else {
                        Err("unacquired scalar-control footprint".into())
                    }
                },
                statistics: None,
            };
            session
                .finalize_actor(
                    target,
                    crate::actor_finalization::Time {
                        global_seconds: 1. / 60.,
                        context,
                        areas: &[],
                    },
                    &mut environment,
                )
                .unwrap();
            session.refresh_actor_environment_geometry(target).unwrap();
        }
        let bounds = if mode == "near" {
            session
                .actor_environment(target)
                .unwrap()
                .geometry_fields()
                .bounds
        } else {
            initial_box
        };
        if matches!(mode, "far" | "unfinished") {
            assert!(session.actor_environment(target).is_err());
        }
        let actor = session.residents.get_mut(&owner.serial).unwrap();
        actor.construction_fields.as_mut().unwrap().control_flags |= 0x10000;
        let body = actor.seed.storage.data_mut().unwrap();
        for (offset, value) in [(0xdb4, 0_u32), (0xd70, 47), (0xf98, 1_f32.to_bits())] {
            body[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let center = std::array::from_fn::<_, 3, _>(|i| (bounds[i] + bounds[i + 3]) * 0.5);
        let mut plan = Plan {
            owned_pending_scalar: true,
            owned_pending_bounds: true,
            owned_readiness: true,
            selected_player: Some(owner),
            item_override: Some(0),
            pending_input: Some(DelphiPendingInput {
                number: 1,
                viewport_origin: [center[0] - 10., center[1], center[2]],
                viewport_forward: [1., 0., 0.],
                parameters: crate::delphi_pending_target::Parameters {
                    near: 0.,
                    far: 30.,
                    width_squared: 1.,
                },
                half: 0.5,
                threshold: 1.,
            }),
            ..Default::default()
        };
        // Export mirrors only: neither default provider reads these maps.
        if matches!(mode, "near" | "far") {
            plan.pending_scalars.insert(
                target,
                session
                    .ripper_primary(target)
                    .unwrap()
                    .state()
                    .parameter_184,
            );
            plan.pending_bounds.insert(
                target,
                crate::volume_queries::Bounds {
                    min: bounds[..3].try_into().unwrap(),
                    max: bounds[3..].try_into().unwrap(),
                },
            );
        }
        let result =
            session.advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan);
        if matches!(mode, "near" | "far") {
            let expected = (mode == "near").then_some(target);
            assert_eq!(result.unwrap().state.pending, expected, "{mode}");
            assert_eq!(
                plan.pending_events
                    .contains(&("owned-bounds", Some(target))),
                mode == "near"
            );
            if let Some(directory) = std::env::var_os("GIANTS_DELPHI_SCALAR_EXPORT") {
                let mut words = plan.pending_snapshots[0].clone();
                words.extend([
                    expected.map_or(0, |id| u32::try_from(id.serial).unwrap()),
                    plan.pending_events
                        .iter()
                        .filter(|(k, _)| *k == "selected")
                        .count() as u32,
                ]);
                for kind in ["scalar", "owned-bounds"] {
                    let ids: Vec<_> = plan
                        .pending_events
                        .iter()
                        .filter(|(k, _)| *k == kind)
                        .map(|(_, id)| u32::try_from(id.unwrap().serial).unwrap())
                        .collect();
                    words.push(ids.len() as u32);
                    words.extend(ids);
                }
                std::fs::write(
                    std::path::PathBuf::from(directory).join(format!("{mode}.txt")),
                    words
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(" ")
                        + "\n",
                )
                .unwrap();
            }
        } else {
            if mode == "failed" {
                assert!(
                    OwnedPendingWorld(&mut plan)
                        .threshold_value(&session, target)
                        .unwrap_err()
                        .contains("scalar owner failed")
                );
            }
            let error = result.unwrap_err();
            let expected = match mode {
                "missing" => "primary absent",
                "failed" => "target header context is uncommitted",
                _ => "before successful finalization",
            };
            assert!(error.contains(expected), "{mode}: {error}");
            assert_eq!(
                session.delphi_local_target(owner).unwrap().phase,
                Phase::Failed
            );
            let events = plan.pending_events.clone();
            assert!(
                session
                    .advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan)
                    .is_err()
            );
            assert_eq!(plan.pending_events, events);
        }
        assert_eq!(
            plan.pending_events.contains(&("scalar", Some(target))),
            mode != "failed",
            "{mode}: {:?}",
            plan.pending_events
        );
        assert!(
            !plan
                .pending_events
                .iter()
                .any(|(kind, _)| *kind == "bounds")
        );
        assert_eq!(session.delphi_physical(owner).unwrap().number, 0);
        session.clear();
        assert_eq!(session.counts(), Default::default());
    }
}
