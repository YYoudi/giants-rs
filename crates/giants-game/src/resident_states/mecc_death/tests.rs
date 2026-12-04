use super::*;
use crate::{animation_channels::Blending, arithmetic::Precision, audio_parameters::Random};

fn actor(session: &mut Session, resources: &crate::scene_resources::SceneResources) -> Id {
    let body = Arc::new(crate::specification::Prepared::load_registered(resources, 2).unwrap());
    let states =
        Arc::new(crate::state_resources::Prepared::load(resources, 2, Profile::Debug).unwrap());
    let program = resources
        .classes
        .models
        .first_program(2)
        .unwrap()
        .program
        .as_ref()
        .unwrap();
    let seed = Seed::from_program_for(program, Profile::Debug, Precision::Double53).unwrap();
    let id = session
        .construct(Construction {
            class: 2,
            seed: &seed,
            bindings: &resources
                .class_state_bindings_for(2, Profile::Debug)
                .unwrap(),
            flags: DirectFlags::project(2, program),
            specification: body.clone(),
            state_resources: states,
            fields: crate::actor_fields::Fields::load(resources, 2, &body)
                .unwrap()
                .placed(crate::collider_init::DeclaredPose {
                    class: 2,
                    position: [0., 0., 10.],
                    yaw: 0.,
                    pitch_roll: None,
                })
                .unwrap(),
        })
        .unwrap();
    crate::mecc_special::Factory::new(resources)
        .initialize_player_fields(session, id, Blending::Disabled)
        .unwrap();
    let f = session
        .get(id)
        .unwrap()
        .construction_fields
        .as_ref()
        .unwrap();
    session
        .publish_controlled_mecc_motion(
            id,
            1,
            crate::controlled_mecc::Frame {
                before: f.position,
                position: f.position,
                contact_previous: f.current,
                angles: f.angles,
                scale: f.scale,
                velocity: [0.; 3],
                model_rates: [0.; 3],
            },
        )
        .unwrap();
    id
}

struct Services {
    process: crate::mission_guard_state::Process,
    events: Vec<(u32, u32)>,
    fail_at: Option<usize>,
}
impl Services {
    fn event(&mut self, kind: u32, cue: u32) -> Result<(), String> {
        self.events.push((kind, cue));
        if self.fail_at == Some(self.events.len()) {
            Err("supplied cue transport failure".into())
        } else {
            Ok(())
        }
    }
}
impl mecc_enemy_hit::Services for Services {
    fn gates(&mut self, _: &Session, _: Id) -> Result<mecc_enemy_hit::Gates, String> {
        Err("direct callback control supplies no enclosing hit gates".into())
    }
    fn recoil(
        &mut self,
        _: &Session,
        _: crate::controlled_mecc::HitResponse,
    ) -> Result<(), String> {
        Err("direct callback control supplies no controller".into())
    }
    fn voice(&mut self, s: &Session, id: Id, cue: u32) -> Result<(), String> {
        assert!(s.mecc_health(id)?.damage >= 100.);
        self.event(1, cue)
    }
    fn stop_voice(&mut self, _: &Session, _: Id, cue: u32) -> Result<(), String> {
        self.event(0, cue)
    }
    fn death_failure(&mut self, s: &Session, id: Id, step: u64) -> Result<(), String> {
        self.process.record_controlled_death(s, id, step)
    }
}

#[test]
#[ignore = "requires GIANTS_MECC_WORLD_ROOT and GIANTS_MECC_DEATH_CONTROLS; actual cold fields, supplied callback health/cue transport, original callback projections; no live audio, ordinary hit or GPU"]
fn source_mecc_death_callback_matches_original_and_retains_late_failure() {
    let root = std::path::PathBuf::from(std::env::var("GIANTS_MECC_WORLD_ROOT").unwrap());
    let resources =
        crate::scene_resources::SceneResources::load(&root, "w_Story1.bin", "English").unwrap();
    let input =
        std::fs::read_to_string(std::env::var("GIANTS_MECC_DEATH_CONTROLS").unwrap()).unwrap();
    for (number, line) in input.lines().enumerate() {
        let row: Vec<u32> = line
            .split_whitespace()
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        assert_eq!(row.len(), 15);
        for fail_at in [None, Some(3)] {
            let mut session = Session::new(number as u64 + 1);
            let target = actor(&mut session, &resources);
            let mut process = crate::mission_guard_state::Process::start_process();
            process.begin_configuration().unwrap();
            process
                .begin_scenario(crate::mission_guard_state::Scope {
                    ticket: target.ticket(),
                    scenario: 0,
                    slot: 0,
                })
                .unwrap();
            assert!(
                process
                    .record_controlled_death(&session, target, 1)
                    .is_err()
            );
            session
                .preflight_controlled_mecc_death(target, 1, 3, 250., None)
                .unwrap();
            assert_eq!(session.mecc_health(target).unwrap().limit.to_bits(), row[1]);
            assert_eq!(session.mecc_health(target).unwrap().flags, row[2]);
            assert_eq!(row[14], 1);
            session
                .residents
                .get_mut(&target.serial)
                .unwrap()
                .mecc_damage = Some(f32::from_bits(row[0]));
            let mut services = Services {
                process,
                events: vec![],
                fail_at,
            };
            let mut random = Random(row[3]);
            // Offline callback does not consume its source pointer. This direct
            // component boundary supplies target as source, not a Ripper receipt.
            let result = session.complete_controlled_mecc_death(
                target,
                target,
                1,
                f32::from_bits(row[8]),
                &mut random,
                &mut services,
            );
            assert!(services.process.world_suppressed(target.ticket()).unwrap());
            let a = session.get(target).unwrap();
            let data = a.seed.storage.data().unwrap();
            let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
            assert_eq!(random.0, row[4]);
            if fail_at.is_some() {
                assert!(result.is_err());
                assert_eq!(services.events.len(), 3);
                assert_eq!(word(0x108), 0);
                assert_eq!(word(0x10c), 0);
                assert_eq!(
                    session.controlled_mecc_death(target),
                    Some((target, 1, false))
                );
            } else {
                result.unwrap();
                let expected = [
                    row[5], row[6], row[7], row[8], row[9], row[10], row[11], row[12],
                ];
                assert_eq!(
                    [
                        word(0x104),
                        word(0x108),
                        word(0x10c),
                        word(0x114),
                        word(0x118),
                        word(0x120),
                        word(0x124),
                        word(0x1d8)
                    ],
                    expected
                );
                assert_eq!(
                    a.construction_fields.as_ref().unwrap().control_flags,
                    row[13]
                );
                assert_eq!(
                    services.events,
                    [
                        (0, 1445),
                        (1, 1506),
                        (1, 1691),
                        (0, 1683),
                        (0, 1684),
                        (0, 1685),
                        (0, 1686)
                    ]
                );
                assert_eq!(
                    session.controlled_mecc_death(target),
                    Some((target, 1, true))
                );
            }
            let events = services.events.clone();
            let seed = random.0;
            assert!(
                session
                    .preflight_controlled_mecc_death(target, 1, 3, 250., None)
                    .is_err()
            );
            assert!(
                session
                    .complete_controlled_mecc_death(
                        target,
                        target,
                        1,
                        1.,
                        &mut random,
                        &mut services
                    )
                    .is_err()
            );
            assert_eq!(services.events, events);
            assert_eq!(random.0, seed);
        }
    }
}
