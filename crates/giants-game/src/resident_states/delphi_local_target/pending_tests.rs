use super::*;

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT and executable; actual common-list/health/eligibility owners with supplied viewport, scalar and cached bounds; no App/world-producer admission"]
fn source_delphi_pending_uses_common_order_and_retains_required_service_failures() {
    for (case, failure) in ["none", "bounds", "scalar", "health", "selection"]
        .into_iter()
        .enumerate()
    {
        let ticket = 1470 + case as u64;
        let (mut session, owner, source, globals, _) = setup(ticket);
        let targets: Vec<_> = (0..3)
            .map(|_| place_candidate(&mut session, &source, [0., -5., 10.]))
            .collect();
        for &target in &targets {
            let fields = session
                .residents
                .get_mut(&target.serial)
                .unwrap()
                .construction_fields
                .as_mut()
                .unwrap();
            fields.dispatch_context = 1;
            fields.configuration[12] = 100_f32.to_bits();
            fields.configuration[14] |= 0x420000;
            fields.configuration[25] &= !0xff00;
        }
        let order = session.list(0);
        let tied: Vec<_> = order
            .iter()
            .copied()
            .filter(|id| targets[..2].contains(id))
            .collect();
        assert_eq!(tied.len(), 2);
        for &id in &order {
            if session.get(id).unwrap().class == 669 {
                assert_eq!(
                    session.radial_actor(id).unwrap().health.unwrap()[0].to_bits(),
                    0
                );
            }
        }
        if failure == "health" {
            // Deliberately break an actual owned health relationship. It must
            // not fall back to the constructor-owned passive header.
            let body = session
                .residents
                .get_mut(&tied[0].serial)
                .unwrap()
                .seed
                .storage
                .data_mut()
                .unwrap();
            body[12..16].copy_from_slice(&0x1234_u32.to_le_bytes());
        }
        // Explicit caller-state fixture: kind47 with its live pending window.
        // Blocking free movement prevents an unacquired linked/proxy consumer.
        session
            .residents
            .get_mut(&owner.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .control_flags |= 0x10000;
        let body = session
            .residents
            .get_mut(&owner.serial)
            .unwrap()
            .seed
            .storage
            .data_mut()
            .unwrap();
        for (offset, value) in [(0xdb4, 0_u32), (0xd70, 0x2f), (0xf98, 1_f32.to_bits())] {
            body[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let input = DelphiPendingInput {
            number: 1,
            viewport_origin: [0., 0., 10.],
            viewport_forward: [1., 0., 0.],
            parameters: crate::delphi_pending_target::Parameters {
                near: 0.,
                far: 10.,
                width_squared: 1.,
            },
            half: 0.5,
            threshold: 1.,
        };
        let mut plan = Plan {
            owned_readiness: true,
            selected_player: (failure != "selection").then_some(owner),
            pending_input: Some(input),
            item_override: Some(0),
            ..Default::default()
        };
        // These are supplied cached-bound/scalar inputs, not inferred live
        // producers. A threshold rejection must never ask for its missing box.
        for (index, &target) in targets.iter().enumerate() {
            if !(failure == "scalar" && target == tied[0]) {
                plan.pending_scalars
                    .insert(target, if index == 2 { 1. } else { 0. });
            }
            if index < 2 && !(failure == "bounds" && target == tied[0]) {
                let center = [if index == 0 { 8. } else { 5. }, 0.5, 10.];
                plan.pending_bounds.insert(
                    target,
                    crate::volume_queries::Bounds {
                        min: center,
                        max: center,
                    },
                );
            }
        }
        assert!(
            session
                .query_delphi_prephysical_pending_target(owner, input, &mut plan)
                .is_err()
        );
        assert!(plan.pending_events.is_empty());
        let result =
            session.advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan);
        if failure != "none" {
            let expected = match failure {
                "bounds" => "required pending cached bounds missing",
                "scalar" => "required pending scalar missing",
                "health" => "health owner unacquired",
                "selection" => "selected player absent",
                _ => unreachable!(),
            };
            assert!(result.unwrap_err().contains(expected));
            let retained = session.delphi_local_target(owner).unwrap();
            assert_eq!(retained.phase, Phase::Failed);
            assert_eq!(retained.state.terrain_point, [0., 0., 11.]);
            assert_eq!(retained.state.pending, None);
            assert_eq!(session.delphi_physical(owner).unwrap().number, 0);
            let binds = plan.binds;
            assert!(
                session
                    .advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan)
                    .is_err()
            );
            assert_eq!(plan.binds, binds);
            if failure == "health" {
                assert!(!plan.pending_events.contains(&("scalar", Some(tied[0]))));
            }
        } else {
            let prepared = result.unwrap();
            assert_eq!(prepared.phase, Phase::Prepared);
            assert_eq!(prepared.state.pending, Some(tied[0]));
            assert!(prepared.references(tied[0]));
            assert_eq!(plan.pending_results.len(), 1);
            assert_eq!(*plan.pending_results[0].as_ref().unwrap(), Some(tied[0]));
            assert!(!plan.pending_events.contains(&("bounds", Some(targets[2]))));
            assert!(prepared.check_physical(1).is_err());
            if let Some(path) = std::env::var_os("GIANTS_DELPHI_PENDING_EXPORT") {
                let mut words = plan.pending_snapshots[0].clone();
                words.extend([
                    u32::try_from(tied[0].serial).unwrap(),
                    plan.pending_events
                        .iter()
                        .filter(|(kind, _)| *kind == "selected")
                        .count() as u32,
                ]);
                for kind in ["scalar", "bounds"] {
                    let ids: Vec<_> = plan
                        .pending_events
                        .iter()
                        .filter(|(label, _)| *label == kind)
                        .map(|(_, id)| u32::try_from(id.unwrap().serial).unwrap())
                        .collect();
                    words.push(ids.len() as u32);
                    words.extend(ids);
                }
                std::fs::write(
                    path,
                    words
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(" ")
                        + "\n",
                )
                .unwrap();
            }
        }
        let events = plan.pending_events.len();
        assert!(
            session
                .query_delphi_prephysical_pending_target(owner, input, &mut plan)
                .is_err()
        );
        assert_eq!(plan.pending_events.len(), events);
        eprintln!(
            "owned pending: failure={failure} order={order:?} events={:?} results={:?}",
            plan.pending_events, plan.pending_results
        );
        session.clear();
        assert_eq!(session.counts(), Default::default());
        assert!(
            session
                .query_delphi_prephysical_pending_target(owner, input, &mut plan)
                .is_err()
        );
        assert_eq!(plan.pending_events.len(), events);
    }
}

/// Private control export only. Unknown/unread native-input fields are poisoned;
/// these values never feed source eligibility, scalar or bounds providers.
pub(super) fn snapshot(
    session: &Session,
    owner: Id,
    input: DelphiPendingInput,
    plan: &Plan,
) -> Vec<u32> {
    let order = session.list(0);
    let mut words = vec![
        order.len() as u32,
        u32::try_from(owner.serial).unwrap(),
        plan.selected_player
            .map_or(0, |id| u32::try_from(id.serial).unwrap()),
    ];
    words.extend(
        session
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position
            .map(f32::to_bits),
    );
    words.extend(
        session
            .delphi_prephysical_target_basis(owner, input.number)
            .unwrap()
            .1
            .map(f32::to_bits),
    );
    words.extend(input.viewport_origin.map(f32::to_bits));
    words.extend(input.viewport_forward.map(f32::to_bits));
    words.extend(
        [
            input.parameters.near,
            input.parameters.far,
            input.parameters.width_squared,
            input.half,
            input.threshold,
        ]
        .map(f32::to_bits),
    );
    for id in order {
        let actor = session.get(id).unwrap();
        let fields = actor.construction_fields.as_ref().unwrap();
        let health = session
            .radial_actor(id)
            .unwrap()
            .health
            .map(|h| h[0])
            .or_else(|| session.delphi_physical(id).map(|f| f.accumulated_damage));
        words.extend([
            u32::try_from(id.serial).unwrap(),
            u32::from(actor.seed.storage.state()),
            actor.class as u32,
            fields.object_flags,
            fields.configuration[14],
            fields.configuration[12],
            health.unwrap_or(f32::NAN).to_bits(),
            (fields.configuration[25] >> 8) & 0xff,
            fields.dispatch_context,
        ]);
        words.extend(fields.position.map(f32::to_bits));
        words.push(
            plan.pending_scalars
                .get(&id)
                .copied()
                .unwrap_or(f32::NAN)
                .to_bits(),
        );
        let bounds =
            plan.pending_bounds
                .get(&id)
                .copied()
                .unwrap_or(crate::volume_queries::Bounds {
                    min: [f32::NAN; 3],
                    max: [f32::NAN; 3],
                });
        words.extend(bounds.min.map(f32::to_bits));
        words.extend(bounds.max.map(f32::to_bits));
    }
    words
}
