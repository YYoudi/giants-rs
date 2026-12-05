use super::*;
use crate::attached_effect_context::{Creation, Paired, PairedInput};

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
