//! Numeric context comparison adapter; source inputs and output stay private.
use giants_game::attached_effect_context::{Creation, Id, Pool};
use std::{collections::BTreeMap, io::BufRead, sync::Arc};
fn snapshot(pool: &Pool<u32>) -> Vec<u32> {
    let active = pool.active();
    let mut output = vec![
        active.len() as u32,
        active.first().map_or(0, |id| id.slot() as u32 + 1),
        active.last().map_or(0, |id| id.slot() as u32 + 1),
    ];
    for (i, &id) in active.iter().enumerate() {
        let c = pool.get(id).unwrap();
        let mut w = [0; 52];
        w[0] = active.get(i + 1).map_or(0, |id| id.slot() as u32 + 1);
        w[1] = i
            .checked_sub(1)
            .map_or(0, |at| active[at].slot() as u32 + 1);
        w[2] = c.entry_offset + c.cursor() as u32;
        w[6] = c.flags();
        if let Some(position) = c.position() {
            w[7..10].copy_from_slice(&position.map(f32::to_bits));
        }
        for (i, b) in c.label.as_chunks::<4>().0.iter().enumerate() {
            w[10 + i] = u32::from_le_bytes(*b);
        }
        w[17] = c.recipient().unwrap_or(0);
        w[18] = c.tag().unwrap_or(0);
        w[25..31].fill(u32::MAX);
        assert_eq!(c.emitted_objects(), 0);
        assert!(c.require_first_update().is_err());
        assert!(matches!(
            c.source_program().unwrap().first(),
            Some(0x24 | 3 | 2 | 0x0b | 0x2b)
        ));
        output.extend(w);
    }
    output
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("effect image path")?;
    let image = Arc::new(giants_formats::effect_image::parse(&std::fs::read(path)?)?);
    let mut pool = Pool::new(153, Some(image));
    let mut handles = BTreeMap::<usize, Id>::new();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let p = line.split_whitespace().collect::<Vec<_>>();
        let mut extra = vec![];
        match p.as_slice() {
            ["o", offset, owner, flags, tag, seed] => {
                let mut random =
                    giants_game::audio_parameters::Random(u32::from_str_radix(seed, 16)?);
                let (creation, intervals) = pool.prepare_offset(
                    Some(u32::from_str_radix(offset, 16)?),
                    u32::from_str_radix(owner, 16)?,
                    u32::from_str_radix(flags, 16)?,
                    u32::from_str_radix(tag, 16)?,
                    &mut random,
                )?;
                let Creation::Prepared(id) = creation else {
                    return Err("expected direct context".into());
                };
                handles.insert(id.slot() + 1, id);
                extra.extend([random.0, intervals.len() as u32]);
                for i in intervals {
                    extra.extend([
                        i.offset as u32,
                        u32::from(i.opcode),
                        i.low.to_bits(),
                        i.high.to_bits(),
                        i.value.to_bits(),
                    ]);
                }
            }
            ["v", name, args @ ..] => {
                let w = args
                    .iter()
                    .map(|s| u32::from_str_radix(s, 16))
                    .collect::<Result<Vec<_>, _>>()?;
                if w.len() != 10 || name.len() % 2 != 0 {
                    return Err("positional context control inputs".into());
                }
                let raw = (0..name.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&name[i..i + 2], 16))
                    .collect::<Result<Vec<_>, _>>()?;
                let name = String::from_utf8(raw)?;
                let f = |i| f32::from_bits(w[i]);
                let mut random = giants_game::audio_parameters::Random(w[9]);
                let selection = giants_game::effect_initialization::Selection {
                    active_objects: w[0],
                    quality: f(1),
                    lite_distance: f(2),
                    camera: [f(3), f(4), f(5)],
                    recipient_position: [f(6), f(7), f(8)],
                };
                let (creation, intervals) =
                    pool.prepare_positional(&name, [f(6), f(7), f(8)], selection, &mut random)?;
                let Creation::Prepared(id) = creation else {
                    return Err("expected positional context".into());
                };
                handles.insert(id.slot() + 1, id);
                extra.extend([random.0, intervals.len() as u32]);
                for i in intervals {
                    extra.extend([
                        i.offset as u32,
                        u32::from(i.opcode),
                        i.low.to_bits(),
                        i.high.to_bits(),
                        i.value.to_bits(),
                    ]);
                }
            }
            ["x", name, owner, flags, tag, args @ ..] => {
                let w = args
                    .iter()
                    .map(|s| u32::from_str_radix(s, 16))
                    .collect::<Result<Vec<_>, _>>()?;
                if w.len() != 10 || name.len() % 2 != 0 {
                    return Err("extended context control inputs".into());
                }
                let raw = (0..name.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&name[i..i + 2], 16))
                    .collect::<Result<Vec<_>, _>>()?;
                let name = String::from_utf8(raw)?;
                let f = |i| f32::from_bits(w[i]);
                let mut random = giants_game::audio_parameters::Random(w[9]);
                let selection = giants_game::effect_initialization::Selection {
                    active_objects: w[0],
                    quality: f(1),
                    lite_distance: f(2),
                    camera: [f(3), f(4), f(5)],
                    recipient_position: [f(6), f(7), f(8)],
                };
                let (creation, intervals) = pool.prepare_extended(
                    &name,
                    u32::from_str_radix(owner, 16)?,
                    u32::from_str_radix(flags, 16)?,
                    u32::from_str_radix(tag, 16)?,
                    selection,
                    &mut random,
                )?;
                let Creation::Prepared(id) = creation else {
                    return Err("expected extended context".into());
                };
                handles.insert(id.slot() + 1, id);
                extra.extend([random.0, intervals.len() as u32]);
                for i in intervals {
                    extra.extend([
                        i.offset as u32,
                        u32::from(i.opcode),
                        i.low.to_bits(),
                        i.high.to_bits(),
                        i.value.to_bits(),
                    ]);
                }
            }
            ["p", name, owner, flags, tag] => {
                if name.len() % 2 != 0 {
                    return Err("odd hex name".into());
                }
                let raw = (0..name.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&name[i..i + 2], 16))
                    .collect::<Result<Vec<_>, _>>()?;
                let name = String::from_utf8(raw)?;
                match pool.prepare(
                    &name,
                    u32::from_str_radix(owner, 16)?,
                    u32::from_str_radix(flags, 16)?,
                    u32::from_str_radix(tag, 16)?,
                )? {
                    Creation::Prepared(id) => {
                        handles.insert(id.slot() + 1, id);
                    }
                    Creation::Absent => return Err("expected acquired named context".into()),
                }
            }
            ["d", slot] => {
                let slot = usize::from_str_radix(slot, 16)?;
                pool.release_prepared(handles.remove(&slot).ok_or("unknown context slot")?)?;
            }
            _ => return Err("context control request".into()),
        }
        println!(
            "{}",
            snapshot(&pool)
                .into_iter()
                .chain(extra)
                .map(|v| format!("{v:08x}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    Ok(())
}
