use super::*;

pub(super) struct World<'a> {
    pub selected: Option<Id>,
    pub reads: &'a mut usize,
}
impl DelphiLinkedWorld for World<'_> {
    fn selected_player(&mut self, _: &Session) -> Result<Option<Id>, String> {
        *self.reads += 1;
        Ok(self.selected)
    }
}
#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT and executable; real linked/proxy/header/radius owners with supplied target choice, reserve, flat terrain and selector; no App/world/render admission"]
fn source_delphi_linked_owns_proxy_and_preserves_lazy_prefix_failures() {
    for (case, mode) in [
        "valid",
        "existing",
        "unaffordable",
        "shape",
        "health",
        "selection",
    ]
    .into_iter()
    .enumerate()
    {
        let (mut session, owner, source, globals, _) = setup(1500 + case as u64);
        let target = place_candidate(&mut session, &source, [0., -5., 10.]);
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
        session.prepare_actor_affine(target).unwrap();
        if mode != "shape" {
            let flat = giants_formats::gti::Terrain {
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
            let terrain = crate::terrain_queries::StaticTerrainQuery::new(
                &flat,
                0.001,
                crate::arithmetic::Precision::Double53,
            )
            .unwrap();
            session
                .prepare_actor_environment(target, &source, &terrain)
                .unwrap();
        }
        let body = session
            .residents
            .get_mut(&owner.serial)
            .unwrap()
            .seed
            .storage
            .data_mut()
            .unwrap();
        body[0x28..0x2c].copy_from_slice(
            &if mode == "unaffordable" {
                0_f32
            } else {
                1e30_f32
            }
            .to_bits()
            .to_le_bytes(),
        );
        let template = crate::delphi_target_proxy::Template::load(&source).unwrap();
        let existing = if mode == "existing" {
            let id = template.construct(&mut session).unwrap();
            assert!(session.delphi_target_proxy_matrix(id).is_err());
            session.prepare_actor_affine(id).unwrap();
            session.hide_delphi_target_proxy(id).unwrap();
            Some(id)
        } else {
            None
        };
        let initial_proxy_flags =
            existing.map_or(0, |id| session.delphi_target_proxy_flags(id).unwrap());
        let mut plan = Plan {
            target: Some(target),
            proxy: Some(template),
            linked_existing_proxy: existing,
            linked_globals: Some(Arc::new(
                giants_formats::global_data::parse(
                    &std::fs::read(
                        std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap())
                            .join("Bin/GData.gbn"),
                    )
                    .unwrap(),
                )
                .unwrap(),
            )),
            selected_player: Some(owner),
            linked_failure: match mode {
                "unaffordable" => Some("facing"),
                "health" => Some("health"),
                "selection" => Some("selection"),
                _ => None,
            },
            owned_readiness: true,
            item_override: Some(0),
            ..Default::default()
        };
        let result =
            session.advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan);
        assert_eq!(plan.linked_states.len(), 1, "{mode}: {result:?}");
        let linked = plan.linked_states[0];
        assert_eq!(linked.target, target);
        assert_eq!(linked.prefix.fallback, [0., -5., 10.]);
        assert_eq!(linked.prefix.readiness, u32::from(mode != "unaffordable"));
        assert_eq!(
            plan.linked_selected_reads,
            usize::from(!matches!(mode, "unaffordable" | "health"))
        );
        if matches!(mode, "valid" | "existing" | "unaffordable") {
            let prepared = result.unwrap();
            assert_eq!(prepared.phase, Phase::Prepared);
            assert_eq!(prepared.state.movement_ready, linked.prefix.readiness);
            assert!(prepared.check_physical(1).is_err());
        } else {
            let error = result.unwrap_err();
            assert!(
                error.contains(match mode {
                    "health" => "health owner unacquired",
                    "selection" => "selected player absent",
                    _ => "environment not prepared",
                }),
                "{mode}: {error}"
            );
            assert_eq!(
                session.delphi_local_target(owner).unwrap().phase,
                Phase::Failed
            );
            let reads = plan.linked_selected_reads;
            assert!(
                session
                    .advance_delphi_local_target(owner, context(owner, 1, &globals), &mut plan)
                    .is_err()
            );
            assert_eq!(plan.linked_selected_reads, reads);
        }
        let mut proxy_observation = None;
        if matches!(mode, "valid" | "existing" | "shape") {
            let proxy = linked.proxy.unwrap();
            assert_ne!(proxy, target);
            assert_ne!(proxy, owner);
            if let Some(existing) = existing {
                assert_eq!(proxy, existing);
            }
            let flags = session.delphi_target_proxy_flags(proxy).unwrap();
            assert_eq!(flags & 0x40000000, 0);
            assert_ne!(flags & 0x10000, 0);
            let matrix = session.delphi_target_proxy_matrix(proxy).unwrap();
            proxy_observation = Some((flags, matrix));
            if mode == "shape" {
                assert_eq!(matrix.flags, 0);
                assert_eq!(
                    matrix.values,
                    crate::procedural_aim::Matrix::identity().values
                );
            } else {
                let expected = crate::delphi_target_proxy::matrix(
                    World {
                        selected: Some(owner),
                        reads: &mut 0,
                    }
                    .shape(&session, target)
                    .unwrap(),
                    2.,
                    0.5,
                )
                .unwrap();
                assert_eq!(matrix.flags, expected.flags);
                assert_eq!(
                    matrix.values.map(f32::to_bits),
                    expected.values.map(f32::to_bits)
                );
            }
            session.hide_delphi_target_proxy(proxy).unwrap();
            assert_ne!(
                session.delphi_target_proxy_flags(proxy).unwrap() & 0x40000000,
                0
            );
            assert_eq!(
                session
                    .delphi_target_proxy_matrix(proxy)
                    .unwrap()
                    .values
                    .map(f32::to_bits),
                matrix.values.map(f32::to_bits)
            );
        } else {
            assert!(linked.proxy.is_none());
        }
        if matches!(mode, "valid" | "existing" | "unaffordable")
            && let Some(directory) = std::env::var_os("GIANTS_DELPHI_LINKED_EXPORT")
        {
            // Observation copies only. Unread comparison fields are poisoned;
            // no export or original output feeds a source provider.
            let owner_fields = session
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap();
            let target_fields = session
                .get(target)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap();
            let header = session.delphi_readiness_header(target).unwrap();
            let shape = World {
                selected: Some(owner),
                reads: &mut 0,
            }
            .shape(&session, target)
            .unwrap();
            let mut row = owner_fields.position.map(f32::to_bits).to_vec();
            row.extend(plan.linked_columns[0].map(f32::to_bits));
            row.extend([
                owner_fields.dispatch_context,
                word(&session, owner, 0x28),
                globals.scalar(0xfe0).unwrap().to_bits(),
            ]);
            row.extend(header.position.map(f32::to_bits));
            row.extend([
                header.class,
                header.state,
                header.flags,
                header.personality,
                target_fields.dispatch_context,
                target_fields.configuration[12],
                session.radial_actor(target).unwrap().health.unwrap()[0].to_bits(),
                u32::from(header.exclusion),
                shape.height.to_bits(),
                shape.scale.to_bits(),
                shape.radius.to_bits(),
                shape.physical_flags.unwrap_or(u32::MAX),
                linked.prefix.readiness,
            ]);
            row.extend(linked.prefix.fallback.map(f32::to_bits));
            row.extend([
                u32::from(proxy_observation.is_some()),
                proxy_observation.map_or(0, |(f, _)| f),
            ]);
            if let Some((_, matrix)) = proxy_observation {
                row.push(matrix.flags);
                row.extend(matrix.values.map(f32::to_bits));
            } else {
                row.extend([0x7fc12345; 17]);
            }
            row.push(plan.linked_selected_reads as u32);
            row.extend([u32::from(existing.is_some()), initial_proxy_flags]);
            assert_eq!(row.len(), 50);
            std::fs::write(
                std::path::PathBuf::from(directory).join(format!("{mode}.txt")),
                row.iter().map(u32::to_string).collect::<Vec<_>>().join(" ") + "\n",
            )
            .unwrap();
        }
        assert!(session.delphi_target_proxy_flags(target).is_err());
        assert!(session.delphi_target_proxy_matrix(owner).is_err());
        assert_eq!(session.delphi_physical(owner).unwrap().number, 0);
        session.clear();
        assert_eq!(session.counts(), Default::default());
    }
}

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT; actual cold Kabuto/final-effect group and separate Delphi proxy constructor roles; no targeting/render admission"]
fn source_delphi_linked_state1_uses_final_effect_without_admitting_its_proxy_role() {
    let root = std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap());
    let source = crate::world_source::resolve(&root, "Kstory1").unwrap();
    let menu = crate::mission_selection::MissionMenu::parse(
        &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
        u32::MAX,
        true,
    )
    .unwrap();
    let packet =
        crate::mission_loading::prepare(&root, menu.request("Kstory1", 0).unwrap()).unwrap();
    let plan = packet.instance_plan(&root, "English").unwrap();
    let globals = Arc::new(
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap(),
    );
    let factory = crate::kabuto_initial::Factory::load(
        &plan,
        packet.world.as_ref().unwrap(),
        packet.mission.as_ref().unwrap(),
        globals,
    )
    .unwrap();
    let mut session = Session::new(1510);
    let owner = factory
        .construct(
            &mut session,
            crate::kabuto_player::ColdFrame {
                position: [1., 2., 3.],
                current: [1., 2., 3.],
                previous: [1., 2., 3.],
                angles: [0.; 3],
            },
            crate::animation_channels::Blending::Enabled,
            1,
        )
        .unwrap();
    let effect = session.kabuto_group(owner).unwrap().final_effect;
    let mut world = World {
        selected: Some(owner),
        reads: &mut 0,
    };
    assert_eq!(world.replacement(&session, owner).unwrap(), effect);
    session
        .residents
        .get_mut(&effect.serial)
        .unwrap()
        .construction_fields
        .as_mut()
        .unwrap()
        .object_flags |= 0x8000;
    assert_eq!(world.replacement(&session, owner).unwrap(), effect);
    assert!(session.delphi_target_proxy_flags(effect).is_err());
    assert!(world.replacement(&session, effect).is_err());
    let proxy = crate::delphi_target_proxy::Template::load(plan.resources())
        .unwrap()
        .construct(&mut session)
        .unwrap();
    assert_ne!(proxy, effect);
    assert!(session.delphi_target_proxy_flags(proxy).is_ok());
    assert!(session.delphi_target_proxy_matrix(proxy).is_err());
    session.clear();
    assert_eq!(session.counts(), Default::default());
    assert!(world.replacement(&session, owner).is_err());
}
