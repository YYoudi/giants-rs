use super::*;

#[test]
#[ignore = "Requires GIANTS_NPC_ROOT; complete source death graph/real terrain/owned emission/CPU geometry/lifetimes, supplied clock/RNG/progress, no original whole-world or GPU receipt"]
fn installed_death_population_uses_actual_emission_geometry_and_retirement() {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let menu = crate::mission_selection::MissionMenu::parse(
        &std::fs::read(root.join("Bin/w_Story2.bin")).unwrap(),
        u32::MAX,
        true,
    )
    .unwrap();
    let packet =
        crate::mission_loading::prepare(&root, menu.request("Story2", 1).unwrap()).unwrap();
    let plan = packet.instance_plan(&root, "English").unwrap();
    let terrain = packet.world_asset(&root).unwrap();
    let world = crate::cinematic_timed::world::Prepared::load(&plan, &terrain.terrain).unwrap();
    let resources = plan.resources();
    let position = packet.player_start_candidate(&root).unwrap().position;
    let view = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    for (ordinal, name) in ["fx_ripper_death_medium", "fx_ripper_death_large"]
        .into_iter()
        .enumerate()
    {
        let mut session = Session::new(134 + ordinal as u64);
        let mut pool = Pool::from_active_resources(session.ticket(), resources);
        let mut random = Random(17);
        let (Creation::Prepared(context), _) = pool
            .prepare_positional_invariant(name, position, &mut random)
            .unwrap()
        else {
            panic!("source death context absent")
        };
        let mut population = Population::new(session.ticket());
        population.adopt_prepared(&session, &pool, context).unwrap();
        let mut stamp = Stamp::default();
        let mut geometry = BTreeMap::<Actor, crate::smoke_particle_draw::Geometry>::new();
        let mut born = 0;
        let mut drawn = 0;
        let mut retired = 0;
        for frame in 0..400 {
            let mut services = crate::cinematic_timed::world::World::new(
                &terrain.terrain,
                &world.objects,
                &[],
                &world.unresolved,
                0.01,
                &[],
            )
            .unwrap();
            let prepared = population
                .advance(
                    &mut session,
                    Frame {
                        number: frame,
                        global_seconds: 0.01,
                        areas: &[],
                        progress: PhysicalProgress::PrototypePs2Zero,
                        pc_argument: None,
                    },
                    Update {
                        pool: &mut pool,
                        resources,
                        random: &mut random,
                        stamp: &mut stamp,
                        world: &mut services,
                    },
                )
                .unwrap_or_else(|error| panic!("{name} frame {frame}: {error}"));
            born += prepared.born.len();
            if frame == 1 {
                let piece = population
                    .actors()
                    .find(|id| session.get(*id).unwrap().class == 1104)
                    .unwrap();
                assert!(
                    session
                        .emit_timed_fixed(piece, 0.01, |_, _, _| panic!(
                            "completed channel replayed"
                        ))
                        .is_err()
                );
            }
            for id in population.actors() {
                if session.mixed_particle_draw_state(id).unwrap().is_none() {
                    continue;
                }
                let model = geometry.entry(id).or_insert_with(|| {
                    crate::smoke_particle_draw::Geometry::load(resources, &session, id, 0).unwrap()
                });
                if model.frame(&mut session, id, view).unwrap().is_some() {
                    drawn += 1;
                }
            }
            retired += population.cleanup(&mut session, &pool).unwrap().len();
        }
        eprintln!(
            "death population {name} births={born} retired={retired} CPU_draw_frames={drawn} remaining={} gpu=false",
            session.counts().residents
        );
        assert!(born > 6, "real fixed channels must produce descendants");
        assert!(drawn > 0);
        assert_eq!(
            session.counts().residents,
            1,
            "source untimed hidden carrier remains"
        );
        assert_eq!(born, retired + 1);
        assert!(population.pending.is_empty());
        assert!(pool.active().is_empty());
        assert_eq!(session.clear().residents, 1);
    }
}
