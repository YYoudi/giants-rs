use super::*;

#[derive(Default)]
struct Audio {
    plays: Vec<u32>,
    stops: Vec<(u32, u64)>,
    retired: Vec<u32>,
    fail_stop: bool,
}
impl crate::audio_sequence::Backend for Audio {
    type Handle = u32;
    fn play(&mut self, sound: u32, _: u64, _: crate::audio_sequence::Route) -> Result<u32, String> {
        self.plays.push(sound);
        Ok(self.plays.len() as u32)
    }
    fn stop_sound(&mut self, sound: u32, key: u64) -> Result<(), String> {
        self.stops.push((sound, key));
        if self.fail_stop {
            Err("required movement positional-stop failure".into())
        } else {
            Ok(())
        }
    }
    fn duration(&mut self, _: u32) -> Result<f32, String> {
        Ok(0.25)
    }
    fn volume(&mut self, _: u32, _: f32) -> Result<(), String> {
        Ok(())
    }
    fn stop(&mut self, voice: u32) -> Result<(), String> {
        self.retired.push(voice);
        Ok(())
    }
}
struct Runtime {
    contexts: crate::attached_effect_context::Pool<Id>,
    random: crate::audio_parameters::Random,
    stamp: crate::animation_epoch::Stamp,
    post: crate::delphi_post_physical::World,
    pool: crate::mecc_jet_owned::Pool,
    audio: Audio,
    constants: crate::delphi_target_movement::Constants,
    notifications: Vec<Option<Id>>,
    displayed: Vec<Id>,
    display: crate::delphi_display::State,
}
impl Runtime {
    fn new(ticket: u64, source: &crate::scene_resources::SceneResources) -> Self {
        let exe = std::env::var_os("GIANTS_DELPHI_EXECUTABLE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap())
                    .join("Giants.exe")
            });
        Self {
            contexts: crate::attached_effect_context::Pool::from_active_resources(ticket, source),
            random: crate::audio_parameters::Random(1),
            stamp: Default::default(),
            post: Default::default(),
            pool: crate::mecc_jet_owned::Pool::new(ticket),
            audio: Default::default(),
            constants: crate::delphi_target_movement::Constants::read(&exe).unwrap(),
            notifications: vec![],
            displayed: vec![],
            // Supplied display-lifecycle channels, not a native startup claim.
            display: crate::delphi_display::State::new([[0; 9]; 4]),
        }
    }
    fn step(
        &mut self,
        session: &mut Session,
        owner: Id,
        number: u64,
        buttons: u32,
        globals: &giants_formats::global_data::GlobalData,
    ) -> Result<crate::delphi_physical::View, String> {
        let mut commands = [0; 8];
        commands[4..8].copy_from_slice(&buttons.to_le_bytes());
        let terrain = giants_formats::gti::Terrain {
            source_flags: 0,
            width: 5,
            height: 5,
            origin: [-2000.; 2],
            spacing: 1000.,
            height_bounds: [0.; 2],
            fallback_texture: String::new(),
            heights: vec![0.; 25],
            colors: vec![0; 25],
            tags: vec![5; 25],
            consumed_bytes: 0,
            opaque_tail: vec![],
        };
        let query = crate::terrain_queries::StaticTerrainQuery::new(
            &terrain,
            1. / terrain.spacing,
            crate::arithmetic::Precision::Double53,
        )
        .unwrap();
        // A recoverable physical preflight refusal can reuse this already
        // completed pre-world phase; never replay preparation for that frame.
        if self.display.gate(number, Some(owner), owner).is_err() {
            let modes = crate::camera_mode::State::new(0, 1, 0.)?;
            self.display.prepare(
                number,
                session,
                crate::mecc_subjective::PreWorldCamera {
                    modes: &modes,
                    forced: 0,
                    profile: 0,
                    controlled: Some(owner),
                    owner,
                },
            )?;
        }
        session.advance_delphi_targeted_controlled(
            owner,
            crate::delphi_physical::Environment {
                number,
                actor_key: 1,
                globals,
                global_seconds: 1. / 60.,
                areas: &[],
                commands,
                launch_blocked: false,
                objects: &[],
            },
            crate::delphi_physical::ManualRotation {
                sensitivity: 1.,
                local_owner: true,
                paused: false,
            },
            DelphiTargetedContext {
                landing: None,
                items: crate::delphi_items::Context {
                    reserve: crate::delphi_reserve::Context {
                        post: crate::delphi_post_physical::Context {
                            world: &mut self.post,
                            view_mode: 0,
                            stop_sound: &mut |_| Ok(()),
                        },
                        recharge_inhibited: false,
                        services: &mut crate::delphi_reserve::EmptyContext,
                    },
                    session_mode: 0,
                    peer_ids: &[],
                    local_peer: 0,
                    owner_word: None,
                },
                movement: DelphiMovementContext {
                    services: DelphiMovementServices {
                        sequences: &mut self.pool,
                        backend: &mut self.audio,
                        audio_key: owner.serial,
                        constants: self.constants,
                        notification_context: &crate::world_authority::Context::offline(),
                        notify: &mut |target, _, _| {
                            self.notifications.push(target);
                            Ok(())
                        },
                    },
                    display: &mut |session, id| {
                        assert!(session.get(id).is_some());
                        self.displayed.push(id);
                        self.display.gate(number, Some(owner), id)
                    },
                },
            },
            |xy| crate::physical_ground::Ground::from_sample(query.sample(xy)?, terrain.width),
            &mut crate::actor_animation_phase::Services {
                contexts: &mut self.contexts,
                random: &mut self.random,
                stamp: &mut self.stamp,
                blending: crate::animation_channels::Blending::Disabled,
            },
        )
    }
}

#[test]
#[ignore = "requires compatible installation and external metadata; supplied geometry/audio boundaries"]
fn source_delphi_owned_movement_connects_item_next_physical_target_reserve_and_pool() {
    let (mut session, owner, source, g, factory) = setup_profile(1410, true);
    let target = make(&mut session, &factory);
    let mut plan = Plan {
        pending: Some(target),
        reject_pending: true,
        ..Default::default()
    };
    // Supplied inventory/pending-query boundary, not a forced readiness result.
    let body = session
        .residents
        .get_mut(&owner.serial)
        .unwrap()
        .seed
        .storage
        .data_mut()
        .unwrap();
    let selected = crate::delphi_physical::word(body, 0xdb4) as usize;
    body[0xd70 + selected * 8..0xd74 + selected * 8].copy_from_slice(&0x2fu32.to_le_bytes());
    body[0xf98..0xf9c].copy_from_slice(&1f32.to_le_bytes());
    let mut runtime = Runtime::new(1410, &source);
    let target_before = session
        .get(target)
        .unwrap()
        .construction_fields
        .as_ref()
        .unwrap()
        .clone();
    for number in 1..=3 {
        session
            .advance_delphi_local_target(owner, context(owner, number, &g), &mut plan)
            .unwrap();
        assert_eq!(word(&session, owner, 0xf40), 1); // Actual fallback cost producer.
        let frame = runtime
            .step(
                &mut session,
                owner,
                number,
                if number == 2 { 0x10 } else { 0 },
                &g,
            )
            .unwrap();
        assert_eq!(frame.number, number);
        if number >= 2 {
            let owned = session.delphi_movement(owner).unwrap();
            assert_eq!(owned.active_target, Some(target));
            assert!(owned.sequence.is_some());
            assert!(owned.failure.is_none());
            assert_eq!(runtime.pool.views().len(), 1);
            assert_eq!(runtime.pool.views()[0].actor, owner);
            assert_ne!(
                session
                    .get(owner)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .control_flags
                    & 0x100,
                0
            );
            assert_eq!(word(&session, owner, 0x5c), 6);
            assert_eq!(word(&session, owner, 8), 0);
            assert_eq!(word(&session, owner, 0xfec), 0);
            assert!(
                session
                    .incoming_actor_references(target)
                    .unwrap()
                    .contains(&owner)
            );
        }
        runtime
            .pool
            .update(
                number,
                1. / 60.,
                false,
                crate::arithmetic::Precision::Double53,
                &mut runtime.audio,
            )
            .unwrap();
    }
    assert!(runtime.notifications.is_empty());
    assert_eq!(
        runtime.audio.stops,
        [(0x34c, owner.serial), (0x33c, owner.serial)]
    );
    assert_eq!(runtime.audio.plays, [0x33e, 0x33d]);
    assert_eq!(runtime.displayed.len(), 10); // First active copy tail is frame3, before reserve.
    assert_eq!(
        session
            .get(target)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position,
        target_before.position
    );
    session
        .advance_delphi_local_target(owner, context(owner, 4, &g), &mut plan)
        .unwrap();
    let original_pool =
        std::mem::replace(&mut runtime.pool, crate::mecc_jet_owned::Pool::new(9991));
    let error = runtime.step(&mut session, owner, 4, 0, &g).unwrap_err();
    assert!(
        error.contains("sequence absent, foreign or stale"),
        "{error}"
    );
    assert_eq!(session.delphi_physical(owner).unwrap().number, 3);
    runtime.pool = original_pool;
    runtime.step(&mut session, owner, 4, 0, &g).unwrap();
    // Supplied exhausted-reserve boundary exercises the actual retirement body;
    // this is not a natural-expiry or complete dash trajectory claim.
    session
        .residents
        .get_mut(&owner.serial)
        .unwrap()
        .seed
        .storage
        .data_mut()
        .unwrap()[0x28..0x2c]
        .copy_from_slice(&0f32.to_le_bytes());
    session
        .advance_delphi_local_target(owner, context(owner, 5, &g), &mut plan)
        .unwrap();
    runtime.step(&mut session, owner, 5, 0, &g).unwrap();
    assert!(session.delphi_movement(owner).unwrap().sequence.is_none());
    assert_eq!(
        session
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .control_flags
            & 0x100,
        0
    );
    assert_eq!(word(&session, owner, 0x5c), 0);
    assert_eq!(runtime.pool.views().len(), 1); // The shared release still owns its voice.
    runtime.pool.clear(&mut runtime.audio).unwrap();
    assert!(runtime.pool.views().is_empty());
    assert_eq!(runtime.audio.retired, [2]);
    session.clear();
    assert!(session.get(owner).is_none());
}

#[test]
#[ignore = "requires compatible installation and external metadata; supplied geometry/audio boundaries"]
fn source_delphi_owned_movement_late_stop_retains_sequence_motion_and_quarantines() {
    let (mut session, owner, source, g, _) = setup_profile(1411, true);
    let mut runtime = Runtime::new(1411, &source);
    let mut plan = Plan::default();
    session
        .advance_delphi_local_target(owner, context(owner, 1, &g), &mut plan)
        .unwrap();
    runtime.step(&mut session, owner, 1, 0, &g).unwrap();
    let held = session.delphi_special(owner).unwrap().held;
    session
        .residents
        .get_mut(&held.serial)
        .unwrap()
        .construction_fields
        .as_mut()
        .unwrap()
        .object_flags |= 0x40000000;
    session
        .advance_delphi_local_target(owner, context(owner, 2, &g), &mut plan)
        .unwrap();
    runtime.audio.fail_stop = true;
    let error = runtime.step(&mut session, owner, 2, 0x10, &g).unwrap_err();
    assert!(error.contains("positional-stop failure"), "{error}");
    let owned = session.delphi_movement(owner).unwrap();
    assert!(owned.sequence.is_some());
    assert!(owned.failure.is_some());
    assert_eq!(
        session
            .get(held)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .object_flags
            & 0x40000000,
        0
    );
    assert_eq!(runtime.pool.views().len(), 1);
    assert_eq!(
        runtime.pool.views()[0].phase,
        crate::audio_sequence::Phase::Pending
    );
    assert_ne!(word(&session, owner, 0x4c), 0);
    assert_eq!(
        session
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .control_flags
            & 0x100,
        0
    );
    assert_eq!(session.delphi_physical(owner).unwrap().number, 2);
    assert!(session.delphi_physical(owner).unwrap().failure.is_some());
    assert!(runtime.step(&mut session, owner, 3, 0x10, &g).is_err());
    assert_eq!(runtime.pool.views().len(), 1);
    runtime.pool.clear(&mut runtime.audio).unwrap();
    session.clear();
}

#[test]
#[ignore = "requires compatible installation and private original-PC component control"]
fn source_delphi_owned_movement_matches_native_owner_prefix() {
    let path = std::env::var("GIANTS_DELPHI_ACTIVE_CONTROL").unwrap();
    let expected: Vec<Vec<u32>> = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| u32::from_str_radix(word, 16).unwrap())
                .collect()
        })
        .collect();
    assert_eq!(expected.len(), 3);
    let (mut session, owner, source, g, _) = setup_profile(1412, true);
    let mut runtime = Runtime::new(1412, &source);
    let mut plan = Plan::default();
    for (index, expected) in expected.iter().enumerate() {
        let number = index as u64 + 1;
        session
            .advance_delphi_local_target(owner, context(owner, number, &g), &mut plan)
            .unwrap();
        runtime
            .step(
                &mut session,
                owner,
                number,
                if number == 2 { 0x10 } else { 0 },
                &g,
            )
            .unwrap();
        let actor = session.get(owner).unwrap();
        let fields = actor.construction_fields.as_ref().unwrap();
        let view = session.delphi_physical(owner).unwrap();
        let body = actor.seed.storage.data().unwrap();
        let mut actual = vec![];
        for values in [
            fields.position,
            fields.current,
            fields.previous,
            fields.angles,
        ] {
            actual.extend(values.map(f32::to_bits));
        }
        actual.extend([
            fields.scale.to_bits(),
            fields.object_flags,
            fields.response_flags,
            fields.control_flags,
            view.look.to_bits(),
        ]);
        actual.extend(view.model.map(f32::to_bits));
        actual.extend(view.previous_model.map(f32::to_bits));
        actual.extend(view.velocity.map(f32::to_bits));
        actual.extend(view.previous_velocity.map(f32::to_bits));
        actual.push(view.floor.to_bits());
        actual.extend(view.plane.map(f32::to_bits));
        actual.extend([
            view.radius.to_bits(),
            view.hit,
            view.support,
            view.support_part,
            view.support_triangle,
        ]);
        actual.extend(fields.channels.into_iter().flatten());
        for at in [
            0, 4, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x48, 0x4c, 0x5c, 0x60, 0xf1c,
            0xf24,
        ] {
            actual.push(crate::delphi_physical::word(body, at));
        }
        for at in (0xd00..0xd3c).step_by(4).chain((0x68..0xcec).step_by(4)) {
            actual.push(crate::delphi_physical::word(body, at));
        }
        let affine = view.affine.unwrap();
        actual.push(affine.flags);
        actual.extend(affine.matrix.map(f32::to_bits));
        actual.push(runtime.random.0);
        assert_eq!(actual.len(), expected.len());
        for (at, (actual, expected)) in actual.iter().zip(expected).enumerate() {
            assert_eq!(actual, expected, "frame={number} semantic_word={at}");
        }
    }
    runtime.pool.clear(&mut runtime.audio).unwrap();
    session.clear();
}
