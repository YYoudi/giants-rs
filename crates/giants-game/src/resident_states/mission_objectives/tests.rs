//! Installed declarations with explicitly supplied predicate inputs; no claim
//! of actual hits, native callbacks, mission completion or rendered acceptance.
use super::*;

#[test]
#[ignore = "requires GIANTS_BUILDING_ROOT; source declarations/current owners, supplied player and terminal health only"]
fn installed_story1_objectives_use_current_owners_and_reject_stale_sessions() {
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
    let mut previous = None;
    for ticket in [9601, 9602] {
        let mut program = mission_objectives::Program::prepare(&packet, &plan).unwrap();
        assert_eq!(
            (
                program.required,
                program.death_targets.len(),
                program.passive_targets.len(),
                program.targets.len(),
                program.quota
            ),
            (4, 3, 1, 0, None)
        );
        let mut session = Session::new(ticket);
        let _report = crate::declared_residents::construct_acquired(&plan, &mut session);
        let context = mission_notice::Context {
            prefix: &program.prefix,
            gates: mission_notice::Gates {
                suppress: [0; 3],
                time: 0.,
            },
        };
        let mut progress = mission_notice::State::default();
        if let Some(old) = previous {
            assert!(
                session
                    .check_declared_mission_death(old, &mut progress, context)
                    .is_err()
            );
        }
        for key in &program.death_targets {
            let id = session.declaration(*key).unwrap();
            assert!(
                session
                    .check_declared_mission_death(id, &mut progress, context)
                    .unwrap()
                    .is_none()
            );
            let mut combat = session.state23_snapshot(id).unwrap();
            // Supplied CPU terminal input, not a damage producer or a live kill.
            combat.damage = combat.limit;
            session
                .residents
                .get_mut(&id.serial)
                .unwrap()
                .state23_combat = Some(combat);
            let blocked = mission_notice::Context {
                gates: mission_notice::Gates {
                    suppress: [0, 1, 0],
                    time: 0.,
                },
                ..context
            };
            assert!(
                session
                    .check_declared_mission_death(id, &mut progress, blocked)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(
                session
                    .get(id)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .response_flags
                    & 15,
                2
            );
            let high = session
                .get(id)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .response_flags
                & !15;
            assert!(
                session
                    .check_declared_mission_death(id, &mut progress, context)
                    .unwrap()
                    .is_some()
            );
            assert!(
                session
                    .check_declared_mission_death(id, &mut progress, context)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(
                session
                    .get(id)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .response_flags,
                high
            );
            previous = Some(id);
        }
        assert_eq!(progress.counter, 3);
        let (key, definition) = &mut program.passive_targets[0];
        let id = session.declaration(*key).unwrap();
        let position = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position;
        let high = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .response_flags
            & !15;
        let player = mission_objectives::Player {
            state: 2,
            position,
            resource: 0.,
        };
        // A changed pose cannot reuse the construction cache, even when the
        // supplied player would satisfy the short-distance branch.
        session
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .position[0] += 1.;
        assert!(
            session
                .check_passive_mission_proximity(id, definition, player, &mut progress, context)
                .is_err()
        );
        assert_eq!(progress.counter, 3);
        session
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .position[0] -= 1.;
        // A resource mark is outside this owner's admitted contract.
        session
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .response_flags = high | 4;
        assert!(
            session
                .check_passive_mission_proximity(id, definition, player, &mut progress, context)
                .is_err()
        );
        session
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .response_flags = high | 1;
        assert!(
            session
                .check_passive_mission_proximity(id, definition, player, &mut progress, context)
                .unwrap()
                .is_some()
        );
        assert_eq!(progress.counter, 4);
        assert_eq!(
            session
                .get(id)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .response_flags,
            high
        );
        assert!(
            session
                .check_passive_mission_proximity(id, definition, player, &mut progress, context)
                .unwrap()
                .is_none()
        );
        let mut other = Session::new(ticket + 100);
        let _report = crate::declared_residents::construct_acquired(&plan, &mut other);
        let foreign = other.declaration(*key).unwrap();
        assert!(
            other
                .check_passive_mission_proximity(
                    foreign,
                    definition,
                    player,
                    &mut progress,
                    context
                )
                .is_err()
        );
        session.clear();
        assert!(
            session
                .check_passive_mission_proximity(id, definition, player, &mut progress, context)
                .is_err()
        );
    }
}
