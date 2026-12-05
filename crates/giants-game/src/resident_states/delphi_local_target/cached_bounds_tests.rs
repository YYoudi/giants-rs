use super::*;

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT and executable; real resident cached bounds, supplied viewport/scalar/caller state; no App admission"]
fn source_delphi_pending_reads_owned_cached_bounds_without_query_time_refresh() {
    let mut exports = Vec::new();
    for (case, mode) in ["initial", "moved", "primary", "stale", "missing"]
        .into_iter()
        .enumerate()
    {
        let (mut session, owner, source, globals, _) = setup(1480 + case as u64);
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
        let position = [
            terrain.origin[0] + (terrain.width - 1) as f32 * terrain.spacing * 0.5,
            terrain.origin[1] + (terrain.height - 1) as f32 * terrain.spacing * 0.5,
            50.,
        ];
        let target = place_candidate(&mut session, &source, position);
        let fields = session
            .residents
            .get_mut(&target.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap();
        // Supplied eligibility inputs, before environment ownership is acquired.
        fields.dispatch_context = 1;
        fields.configuration[12] = 100_f32.to_bits();
        fields.configuration[14] |= 0x420000;
        fields.configuration[25] &= !0xff00;
        session.prepare_actor_affine(target).unwrap();
        if mode != "missing" {
            session
                .prepare_actor_environment(target, &source, &query)
                .unwrap();
        }
        if matches!(mode, "moved" | "stale") {
            let fields = session
                .residents
                .get_mut(&target.serial)
                .unwrap()
                .construction_fields
                .as_mut()
                .unwrap();
            fields.position[0] += 3.;
            fields.angles[0] += 35.;
            fields.object_flags &= !0x20;
            session.prepare_actor_affine(target).unwrap();
            assert!(session.actor_environment(target).is_err());
            if mode == "moved" {
                session.refresh_actor_environment_geometry(target).unwrap();
            }
        }
        if mode == "primary" {
            let actor = session.residents.get_mut(&target.serial).unwrap();
            actor.channels.as_mut().unwrap()[0][0] = 254;
            actor.construction_fields.as_mut().unwrap().channels[0][0] = 254;
            assert!(session.actor_environment(target).is_err());
            session.refresh_actor_environment_geometry(target).unwrap();
        }
        let valid = !matches!(mode, "stale" | "missing");
        let expected = valid.then(|| {
            let env = session.actor_environment(target).unwrap();
            let fields = env.geometry_fields();
            let resources = env.resource_bounds().unwrap();
            let mut row = vec![
                fields.animation_slot,
                u32::from(resources.current_auxiliary.is_some()),
            ];
            row.extend(resources.primary.map(f32::to_bits));
            row.extend(
                resources
                    .current_auxiliary
                    .unwrap_or([f32::NAN; 6])
                    .map(f32::to_bits),
            );
            row.extend(
                session.actor_current_affine(target).unwrap().matrix[..12]
                    .iter()
                    .map(|v| v.to_bits()),
            );
            row.extend(fields.bounds.map(f32::to_bits));
            assert_eq!(row.len(), 32);
            exports.push(row);
            fields.bounds
        });
        // Supplied local-caller window; no unacquired linked/proxy consumer.
        let actor = session.residents.get_mut(&owner.serial).unwrap();
        actor.construction_fields.as_mut().unwrap().control_flags |= 0x10000;
        let body = actor.seed.storage.data_mut().unwrap();
        for (offset, value) in [(0xdb4, 0_u32), (0xd70, 47), (0xf98, 1_f32.to_bits())] {
            body[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let center = expected.map_or(position, |b| {
            std::array::from_fn(|i| (b[i] + b[i + 3]) * 0.5)
        });
        let mut plan = Plan {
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
        plan.pending_scalars.insert(target, 0.);
        let result =
            session.advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan);
        if let Some(bounds) = expected {
            assert_eq!(result.unwrap().state.pending, Some(target), "{mode}");
            assert_eq!(
                session
                    .actor_environment(target)
                    .unwrap()
                    .geometry_fields()
                    .bounds,
                bounds
            );
        } else {
            let error = result.unwrap_err();
            assert!(
                error.contains(if mode == "stale" {
                    "stale"
                } else {
                    "not prepared"
                }),
                "{mode}: {error}"
            );
            assert_eq!(
                session.delphi_local_target(owner).unwrap().phase,
                Phase::Failed
            );
        }
        assert_eq!(session.delphi_physical(owner).unwrap().number, 0);
        assert!(plan.pending_events.contains(&("scalar", Some(target))));
        assert!(
            !plan
                .pending_events
                .iter()
                .any(|(label, _)| *label == "bounds")
        );
        session.clear();
        assert_eq!(session.counts(), Default::default());
    }
    if let Some(path) = std::env::var_os("GIANTS_DELPHI_BOUNDS_EXPORT") {
        std::fs::write(
            path,
            exports
                .iter()
                .map(|row| row.iter().map(u32::to_string).collect::<Vec<_>>().join(" ") + "\n")
                .collect::<String>(),
        )
        .unwrap();
    }
}
