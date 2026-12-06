use super::*;
use crate::attached_effect_context::{Creation, Paired, PairedInput};

#[test]
#[ignore = "Requires GIANTS_NPC_ROOT; actual Session birth/callback/context owners with supplied parent support, no ordinary world, geometry or GPU"]
fn canonical_health_bank_requires_real_context_consumption_and_quarantines_failures() {
    use crate::{
        animation_epoch::Stamp,
        attached_effect_context::Pool,
        audio_parameters::Random,
        procedural_aim::Matrix,
        resident_states::{Id as Actor, Session, TimedEffectServices},
        ripper_health_drop,
        timed_effect_object::Timed,
    };
    struct Consumer {
        pool: Pool<Actor>,
        random: Random,
        pending: Vec<Id>,
        calls: usize,
        fail_after: Option<usize>,
        pretend: bool,
    }
    impl TimedEffectServices for Consumer {
        fn physical(&mut self, _: &mut Session, _: Actor, _: f32) -> Result<(), String> {
            Err("health guide unexpectedly requested physical integration".into())
        }
        fn gravity(&mut self, _: &mut Session, _: Actor) -> Result<(), String> {
            Err("health guide unexpectedly requested gravity".into())
        }
        fn retire(
            &mut self,
            _: &mut Session,
            _: Actor,
            _: &giants_formats::effect_image::Image,
            _: Option<&crate::effect_scene::RetirementBinding>,
        ) -> Result<(), String> {
            Err("untimed guide has no source expiry request".into())
        }
        fn reference_emission(
            &mut self,
            session: &mut Session,
            actor: Actor,
            seconds: f32,
        ) -> Result<(), String> {
            if self.pretend {
                return Ok(());
            }
            let pool = &mut self.pool;
            let pending = &mut self.pending;
            let calls = &mut self.calls;
            let fail = self.fail_after;
            session.emit_timed_references(
                actor,
                seconds,
                &mut self.random,
                |session, image, configuration, selected, random| {
                    *calls += 1;
                    if fail == Some(*calls) {
                        return Err("supplied context failure".into());
                    }
                    if !pool.uses_image(image) {
                        return Err("actual effect image differs".into());
                    }
                    let pair = selected.attachment()?;
                    let fields = session
                        .get(actor)
                        .unwrap()
                        .construction_fields
                        .as_ref()
                        .unwrap();
                    let offset = image
                        .find(&configuration.effect)
                        .ok_or("actual child entry absent")?
                        .1
                        .offset;
                    let (Creation::Prepared(context), _) = pool.prepare_paired_offset_invariant(
                        offset,
                        PairedInput {
                            binding: Paired {
                                parent: actor,
                                child_reference: pair.child_reference,
                                parent_reference: pair.parent_reference,
                            },
                            position: fields.position,
                            object_flags: fields.object_flags,
                            render_flags: 0,
                        },
                        random,
                    )?
                    else {
                        return Err("required paired context absent".into());
                    };
                    pending.push(context);
                    Ok(())
                },
            )
        }
    }
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let factory = ripper_health_drop::Factory::load(&resources, &globals).unwrap();
    for (pretend, fail_after) in [(false, None), (false, Some(2)), (true, None)] {
        let (mut session, item, attached) =
            ripper_health_drop::tests::birth_fixture(&resources, &factory, [0.; 3]);
        let origin = session.ripper_health_drop(item).unwrap().context.unwrap();
        let mut service = Consumer {
            pool: attached.into_pool(),
            random: Random(17),
            pending: vec![],
            calls: 0,
            fail_after,
            pretend,
        };
        let body =
            Timed::health_guide(&resources, origin, service.pool.get(origin).unwrap()).unwrap();
        let guide = session.adopt_timed_attached(body).unwrap();
        let mut stamp = Stamp(0);
        // Explicit support boundary. This does not claim that the actual item
        // primary supplied a current affine or that any health effect is drawn.
        let first = session
            .prepare_timed_attached(
                guide,
                Matrix::identity(),
                1.,
                0.125,
                &mut stamp,
                &mut service,
            )
            .unwrap();
        assert_eq!(first, crate::timed_effect_object::Step::FirstFrame);
        assert_eq!(
            service.calls, 0,
            "source initialization returns before emission"
        );
        assert_eq!(service.random.0, 17);
        let result = session.prepare_timed_attached(
            guide,
            Matrix::identity(),
            1.,
            0.125,
            &mut stamp,
            &mut service,
        );
        if pretend || fail_after.is_some() {
            assert!(result.is_err());
            assert_eq!(service.pending.len(), usize::from(!pretend));
            let calls = service.calls;
            let seed = service.random.0;
            assert!(
                session
                    .prepare_timed_attached(
                        guide,
                        Matrix::identity(),
                        1.,
                        0.125,
                        &mut stamp,
                        &mut service
                    )
                    .is_err()
            );
            assert_eq!(service.calls, calls);
            assert_eq!(service.random.0, seed);
        } else {
            result.unwrap();
            assert_eq!(service.pending.len(), 3);
            assert_eq!(service.calls, 3);
            // Actual paired contexts construct separate canonical children.
            for context in &service.pending {
                let child =
                    Timed::health_glow(&resources, *context, service.pool.get(*context).unwrap())
                        .unwrap();
                let child = session.adopt_timed_attached(child).unwrap();
                let lists = (0..15)
                    .filter(|&list| session.list(list).contains(&child))
                    .collect::<Vec<_>>();
                assert_eq!(
                    lists,
                    [0],
                    "six original paired births retain common-list-only membership"
                );
            }
            assert!(
                !session.list(4).contains(&guide),
                "source24 birth keeps its zero mask"
            );
            let calls = service.calls;
            let seed = service.random.0;
            session
                .prepare_timed_attached(
                    guide,
                    Matrix::identity(),
                    1.,
                    0.125,
                    &mut stamp,
                    &mut service,
                )
                .unwrap();
            assert_eq!(
                service.calls, calls,
                "unreached interval grants no new factory call"
            );
            assert_eq!(service.random.0, seed);
        }
        // The source24 guide owns no draw, before or after its callback.
        assert!(session.mixed_particle_draw_state(guide).unwrap().is_none());
        session.clear();
        assert_eq!(session.counts(), Default::default());
    }
}

#[test]
fn health_channels_consume_each_real_factory_before_selecting_the_next() {
    let mut bank = Bank::new(std::array::from_fn(|i| EmissionConfiguration {
        effect: format!("fixture{i}"),
        interval: 1.,
        selectors: [[0, 0], [i as u32, i as u32]],
        source_flag8: true,
        source_flag9: false,
    }))
    .unwrap();
    let mut random = crate::audio_parameters::Random(17);
    let mut before_consumers = vec![];
    bank.emit(0.125, &mut random, |_, _, _, random| {
        before_consumers.push(random.0);
        random.next_15(); // Explicit supplied factory RNG boundary.
        Ok(())
    })
    .unwrap();
    assert_eq!(before_consumers, [1743419155, 1334513748, 3149533817]);
    assert_eq!(random.0, 1900776280);
}

#[test]
#[ignore = "Requires GIANTS_NPC_ROOT/GIANTS_RIPPER_HEALTH_REFERENCE_CONTROLS; original three-channel kernel requests/RNG/clock prefixes only, intercepted factory, no world or GPU"]
fn installed_health_reference_bank_matches_original_request_and_failure_prefixes() {
    use crate::{attached_effect_context::Pool, audio_parameters::Random};
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
    let controls = std::fs::read_to_string(
        std::env::var_os("GIANTS_RIPPER_HEALTH_REFERENCE_CONTROLS").unwrap(),
    )
    .unwrap();
    let mut cases = 0;
    for line in controls.lines() {
        let w = line
            .split_whitespace()
            .map(|w| u32::from_str_radix(w, 16).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(w.len(), 11 + w[10] as usize);
        let mut pool = Pool::from_active_resources(137, &resources);
        let Creation::Prepared(origin) = pool
            .prepare("fx_ripper_medium_health", 17u32, 0, u32::MAX)
            .unwrap()
        else {
            panic!("source guide absent")
        };
        let staged = Root::attached(&resources, origin, pool.get(origin).unwrap()).unwrap();
        let (_, mut bank) = staged.into_parts().unwrap();
        for (entry, &remaining) in bank.entries.iter_mut().zip(&w[2..5]) {
            entry.channel.remaining = f32::from_bits(remaining);
        }
        let mut random = Random(w[0]);
        let mut requests = vec![];
        let result = bank.emit(
            f32::from_bits(w[1]),
            &mut random,
            |index, _, selected, _| {
                let pair = selected.attachment().unwrap();
                assert_eq!(pair.child_reference, 0);
                assert_eq!(pair.parent_reference, index as u32 + 1);
                requests.push(index as u32);
                if w[5] != 0 && requests.len() == w[5] as usize {
                    Err("supplied factory stop".into())
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(result.is_err(), w[5] != 0 && w[10] == w[5]);
        assert_eq!(bank.remaining().map(f32::to_bits), w[6..9]);
        assert_eq!(random.0, w[9]);
        assert_eq!(requests, w[11..]);
        if result.is_err() {
            let clocks = bank.remaining().map(f32::to_bits);
            let seed = random.0;
            assert!(
                bank.emit(0.25, &mut random, |_, _, _, _| panic!(
                    "failed bank replayed factory"
                ))
                .is_err()
            );
            assert_eq!(bank.remaining().map(f32::to_bits), clocks);
            assert_eq!(random.0, seed);
        }
        cases += 1;
    }
    assert_eq!(cases, 16);
}

fn words(initial: &Initial<u32>) -> Vec<u32> {
    let mut result = initial.fields.words();
    let data = initial.seed.storage.data().unwrap();
    let mut payload = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect::<Vec<_>>();
    // Rust retains source/bank ownership as typed identities, not native pointers.
    payload[0] = 0;
    payload[0x104 / 4] = 0;
    result.extend(payload);
    result.push(initial.matrix.flags);
    result.extend(initial.matrix.values.map(f32::to_bits));
    result
}

#[test]
#[ignore = "Requires GIANTS_NPC_ROOT/GIANTS_RIPPER_HEALTH_FX_CONTROLS; original active constructor fields only, supplied parent/reference boundary, not emission callbacks/GPU"]
fn installed_health_guide_and_paired_glow_constructors_match_exact_pc() {
    use crate::{attached_effect_context::Pool, audio_parameters::Random, effect_actor::Placement};
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
    let controls =
        std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_HEALTH_FX_CONTROLS").unwrap())
            .unwrap();
    let mut count = 0;
    for line in controls.lines() {
        let columns = line.split_whitespace().collect::<Vec<_>>();
        assert_eq!(columns.len(), 181);
        let expected = columns[3..]
            .iter()
            .map(|w| u32::from_str_radix(w, 16).unwrap())
            .collect::<Vec<_>>();
        let mut pool = Pool::from_active_resources(137, &resources);
        let mut random = Random(71);
        let (origin, initial) = if columns[0] == "root" {
            let Creation::Prepared(origin) = pool.prepare(columns[1], 17u32, 0, u32::MAX).unwrap()
            else {
                panic!("source guide absent")
            };
            let staged = Root::attached(&resources, origin, pool.get(origin).unwrap()).unwrap();
            assert_eq!(staged.emissions.len(), 3);
            assert!(matches!(
                staged.initial.placement,
                Placement::Attached {
                    recipient: 17,
                    tag: u32::MAX,
                    opaque: Some(_),
                    ..
                }
            ));
            (origin, staged.initial)
        } else {
            let image = resources
                .classes
                .models
                .effects
                .last()
                .unwrap()
                .image
                .clone();
            let offset = image.find(columns[1]).unwrap().1.offset;
            let parent_reference = columns[2].parse().unwrap();
            let (Creation::Prepared(origin), _) = pool
                .prepare_paired_offset_invariant(
                    offset,
                    PairedInput {
                        binding: Paired {
                            parent: 17u32,
                            child_reference: 0,
                            parent_reference,
                        },
                        position: [1., 2., 3.],
                        object_flags: 0,
                        render_flags: 0,
                    },
                    &mut random,
                )
                .unwrap()
            else {
                panic!("source paired context absent")
            };
            assert!(pool.get(origin).unwrap().immediate().is_none());
            assert_eq!(pool.get(origin).unwrap().recipient(), Some(17));
            let staged = Glow::paired(&resources, origin, pool.get(origin).unwrap()).unwrap();
            assert!(
                matches!(staged.initial.placement, Placement::Attached { recipient: 17, reference: 0, tag, opaque: None } if tag == parent_reference)
            );
            (origin, staged.initial)
        };
        assert_eq!(
            words(&initial),
            expected,
            "{} ref{}",
            columns[1],
            columns[2]
        );
        assert_eq!(
            random.0, 71,
            "fixed preparation/construction consumes no RNG"
        );
        let mut altered = pool.get(origin).unwrap().clone();
        let mut program = altered.program.as_ref().unwrap().as_ref().clone();
        program.records.last_mut().unwrap().opcode = 0x15;
        altered.program = Ok(std::sync::Arc::new(program));
        assert!(if columns[0] == "root" {
            Root::attached(&resources, origin, &altered).is_err()
        } else {
            Glow::paired(&resources, origin, &altered).is_err()
        });
        assert_eq!(pool.release_recipient_prepared(99).unwrap(), 0);
        assert_eq!(pool.release_recipient_prepared(17).unwrap(), 1);
        assert!(pool.get(origin).is_none());
        count += 1;
    }
    assert_eq!(count, 8);
}

#[test]
#[ignore = "Requires GIANTS_NPC_ROOT; actual guide/children/callback/attachment owners with a supplied item pose, no GPU or world admission"]
fn canonical_health_cohort_binds_draws_and_releases_its_attached_children() {
    use crate::{
        animation_epoch::Stamp, attached_effect_context::Pool, audio_parameters::Random,
        resident_states::Id as Actor, ripper_health_drop,
    };
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let factory = ripper_health_drop::Factory::load(&resources, &globals).unwrap();
    let (mut session, item, attached) =
        ripper_health_drop::tests::birth_fixture(&resources, &factory, [10., 20., 5.]);
    let origin = session.ripper_health_drop(item).unwrap().context.unwrap();
    let mut pool: Pool<Actor> = attached.into_pool();
    let before = session.counts();
    let mut cohort =
        super::cohort::Cohort::adopt(&mut session, &mut pool, &resources, item, origin).unwrap();
    let guide = cohort.guide();
    let listed = (0..15)
        .filter(|&list| session.list(list).contains(&guide))
        .collect::<Vec<_>>();
    println!("guide={guide:?} lists={listed:?}");
    assert!(!listed.contains(&4), "source24 birth keeps its zero mask");
    assert!(
        session.mixed_particle_draw_state(guide).unwrap().is_none(),
        "the guide owns no draw"
    );
    session.prepare_actor_affine(item).unwrap();
    let mut random = Random(17);
    let mut stamp = Stamp(0);
    let mut children = Vec::new();
    for number in 1..=8 {
        let areas = [];
        let prepared = cohort
            .advance(
                &mut session,
                super::cohort::Frame {
                    number,
                    global_seconds: 0.125,
                    areas: &areas,
                },
                super::cohort::Update {
                    pool: &mut pool,
                    resources: &resources,
                    random: &mut random,
                    stamp: &mut stamp,
                },
            )
            .unwrap();
        children.extend(prepared.born.iter().copied());
        for actor in cohort.children() {
            let state = session.mixed_particle_draw_state(actor).unwrap();
            println!(
                "frame={number} draw_child={actor:?} some={}",
                state.is_some()
            );
        }
        cohort.consume();
        for (actor, step) in &prepared.callbacks {
            let fields = session
                .get(*actor)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap();
            println!(
                "frame={number} actor={actor:?} step={step:?} class={} object_flags={:#x} render_flags={:#x} draw={:?} position={:?}",
                session.get(*actor).unwrap().class,
                fields.object_flags,
                session.timed_effect_render_flags(*actor).unwrap_or(0),
                session
                    .mixed_particle_draw_state(*actor)
                    .map(|s| s.map(|s| s.world.values)),
                fields.position,
            );
        }
    }
    assert_eq!(children.len(), 3, "three source56 channels emit once each");
    let again = cohort
        .advance(
            &mut session,
            super::cohort::Frame {
                number: 9,
                global_seconds: 0.125,
                areas: &[],
            },
            super::cohort::Update {
                pool: &mut pool,
                resources: &resources,
                random: &mut random,
                stamp: &mut stamp,
            },
        )
        .unwrap();
    assert!(
        again.born.is_empty(),
        "an unreached interval grants no new birth"
    );
    cohort.consume();
    cohort.cleanup(&mut session, &pool).unwrap();
    assert_eq!(
        session.counts(),
        before,
        "guide and children release every owner"
    );
    session.clear();
    assert_eq!(session.counts(), Default::default());
}
