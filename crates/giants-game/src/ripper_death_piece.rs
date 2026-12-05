//! Acquired immediate death-piece construction, including its fixed emitter.
//! This stages real source resources and fields. Session admission, callbacks,
//! emission, reference placement, drawing and retirement remain required owners.
//! Prototype PS2 naming lookups remain unknown PC attributions.
use crate::{
    attached_effect_context::{Context, Id, Immediate},
    audio_parameters::Random,
    effect_actor::{Configured, Template},
    mecc_smoke_effect::Emission,
    scene_resources::SceneResources,
};
use giants_formats::effect_program::Record;

#[derive(Debug)]
pub(crate) struct Fixed {
    pub registration: Emission,
    pub clock: crate::effect_emission::Periodic,
}
impl Fixed {
    pub fn new(registration: Emission, position: [f32; 3]) -> Self {
        Self {
            clock: crate::effect_emission::Periodic {
                interval: registration.configuration.interval,
                remaining: 0.,
                phase: 0.,
                previous_position: position,
            },
            registration,
        }
    }
}

pub struct Staged<K> {
    pub template: Template,
    pub configured: Configured<K>,
    pub binding: Immediate<K>,
    pub emission: Emission,
}

fn values<const N: usize>(record: &Record) -> Result<[f32; N], String> {
    if record.bytes.len() != 1 + N * 4 {
        return Err("death-piece operand framing differs".into());
    }
    let result = std::array::from_fn(|i| {
        f32::from_le_bytes(record.bytes[1 + i * 4..5 + i * 4].try_into().unwrap())
    });
    if result.iter().any(|v| !v.is_finite()) {
        return Err("death-piece operand nonfinite".into());
    }
    Ok(result)
}
impl<K: Copy> Staged<K> {
    pub fn immediate(
        resources: &SceneResources,
        origin: Id,
        context: &Context<K>,
        random: &mut Random,
    ) -> Result<Self, String> {
        let image = context.source_image();
        if !resources
            .classes
            .models
            .effects
            .last()
            .is_some_and(|active| active.image.same_image(&image))
        {
            return Err("death-piece image differs from active resources".into());
        }
        let program = context.program.as_ref().map_err(Clone::clone)?;
        let actual = image
            .program(context.entry_offset)
            .map_err(|e| e.to_string())?;
        if actual.records.len() != program.records.len()
            || actual
                .records
                .iter()
                .zip(&program.records)
                .any(|(a, b)| a.offset != b.offset || a.opcode != b.opcode || a.bytes != b.bytes)
        {
            return Err("death-piece program differs from active image".into());
        }
        let ops = program.records.iter().map(|r| r.opcode).collect::<Vec<_>>();
        let medium = ops == [3, 6, 0x33, 4, 0x12, 0x0e, 0x1b, 0x1d, 0x19, 0x67, 7, 2];
        if !medium && ops != [3, 6, 0x33, 4, 0x12, 0x0e, 0x1d, 0x19, 0x67, 0x1b, 7, 2] {
            return Err("death-piece outside acquired complete frame".into());
        }
        let records = &program.records;
        let class = i32::from_le_bytes(records[0].bytes[1..5].try_into().unwrap());
        let template = Template::load(resources, class)?;
        let initial = template.immediate_positioned(origin, context)?;
        let ranges = values::<6>(&records[2])?;
        let life = values::<3>(&records[3])?;
        let speed = values::<2>(&records[4])?;
        let mass = values::<1>(&records[5])?[0];
        let emission_index = if medium { 7 } else { 6 };
        let size = values::<1>(&records[if medium { 6 } else { 9 }])?[0];
        let bounce = values::<1>(&records[if medium { 8 } else { 7 }])?[0];
        let extra = values::<1>(&records[if medium { 9 } else { 8 }])?[0];
        let emission = Emission::fixed(image.clone(), records[emission_index].clone())?;
        if emission.configuration.selectors != [[u32::MAX; 2]; 2]
            || emission.configuration.source_flag8
            || emission.configuration.source_flag9
        {
            return Err("death-piece requires its acquired position-only fixed channel".into());
        }
        let mut staged = *random;
        let spin: [f32; 3] = std::array::from_fn(|i| {
            crate::timed_effect::sample(&mut staged.0, [ranges[i * 2], ranges[i * 2 + 1]])
        });
        let speed = crate::timed_effect::sample(&mut staged.0, speed);
        let mut actor = initial.actor;
        actor.size([size; 2], false)?;
        actor.fields.control_flags |= 0x40000 | 0x80 | 0x100 | 0x2000;
        actor.fields.object_flags &= !0x10;
        let data = actor.seed.storage.data_mut().unwrap();
        for (at, value) in [
            (0x30, spin[1]),
            (0x34, spin[0]),
            (0x38, spin[2]),
            (0x1c, speed),
            (0xa4, mass),
            (0xac, bounce),
            (0xb0, extra),
        ] {
            data[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        let mut configured = actor.timed(
            crate::effect_visual::Configuration {
                lifetime: life[0],
                fade_in: life[1],
                fade_out_start: life[2],
                start_size: size,
                end_size: size,
            },
            image,
        )?;
        configured.immediate = Some(initial.binding);
        configured.forward_only = true;
        configured.particle_contact = true;
        configured.mixed_draw = true;
        *random = staged;
        Ok(Self {
            template,
            configured,
            binding: initial.binding,
            emission,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attached_effect_context::{Creation, ImmediateInput, Pool};
    #[test]
    #[ignore = "Requires GIANTS_NPC_ROOT and private GIANTS_RIPPER_PIECE_CONTROLS; original active constructor and fixed registration, supplied parent boundary, no callbacks/Session admission/graphics"]
    fn installed_death_pieces_match_original_header_payload_emission_and_rng() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        let controls =
            std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_PIECE_CONTROLS").unwrap())
                .unwrap();
        let mut cases = 0;
        for line in controls.lines() {
            let words = line.split_whitespace().collect::<Vec<_>>();
            assert_eq!(words.len(), 42);
            let expected = words[1..]
                .iter()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            let mut pool = Pool::from_active_resources(133, &resources);
            let image = resources
                .classes
                .models
                .effects
                .last()
                .unwrap()
                .image
                .clone();
            let offset = image.find(words[0]).unwrap().1.offset;
            let mut random = Random(expected[0]);
            // This supplied parent represents the observed constructor boundary,
            // not a fabricated live actor or completed graph/reference lock.
            let (Creation::Prepared(id), _) = pool
                .prepare_immediate_offset_invariant(
                    offset,
                    ImmediateInput {
                        binding: Immediate {
                            parent: 17u32,
                            reference: 0,
                            own_reference: 0,
                        },
                        position: [1.25, -2.5, 3.75],
                        object_flags: 0x40010030,
                        render_flags: 0x10000,
                    },
                    &mut random,
                )
                .unwrap()
            else {
                panic!("source piece context absent")
            };
            assert_eq!(random.0, expected[1]);
            let staged =
                Staged::immediate(&resources, id, pool.get(id).unwrap(), &mut random).unwrap();
            let f = &staged.configured.initial.fields;
            let data = staged.configured.initial.seed.storage.data().unwrap();
            let mut actual = vec![
                f.class as u32,
                f.object_flags,
                f.response_flags,
                f.control_flags,
                staged.configured.initial.render_flags,
                f.scale.to_bits(),
            ];
            actual.extend(f.position.into_iter().chain(f.angles).map(f32::to_bits));
            actual.extend(
                [4, 8, 0x10, 0x14, 0x1c, 0x30, 0x34, 0x38, 0xa4, 0xac, 0xb0]
                    .map(|at| u32::from_le_bytes(data[at..at + 4].try_into().unwrap())),
            );
            assert_eq!(actual, expected[3..26], "{} case {cases}", words[0]);
            assert_eq!(random.0, expected[2]);
            let emission = staged.emission.initial_words(f.position);
            let actual = [
                0, 0x28, 0x50, 0x78, 0xa0, 0xc8, 0xf0, 0x118, 0x140, 0x168, 0x190, 0x43c, 0x440,
                0x444, 0x4b4,
            ]
            .map(|at| emission[at / 4]);
            assert_eq!(actual, expected[26..], "{} fixed channel", words[0]);
            assert_eq!(staged.binding.parent, 17);
            assert!(pool.get(id).is_some());
            // A modified source cannot consume even its first angular draw.
            let mut altered = pool.get(id).unwrap().clone();
            let mut program = altered.program.as_ref().unwrap().as_ref().clone();
            program.records.last_mut().unwrap().opcode = 0x15;
            altered.program = Ok(std::sync::Arc::new(program));
            let before = random.0;
            assert!(Staged::immediate(&resources, id, &altered, &mut random).is_err());
            assert_eq!(random.0, before);
            cases += 1;
        }
        assert_eq!(cases, 28);
    }
}
