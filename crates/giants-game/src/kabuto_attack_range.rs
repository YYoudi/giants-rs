//! Acquired ordered attack-definition sampling. Prototype PS2
//! `kabuto_attack_or_eat` is an unknown navigation route, not an attribution.
//! The Session binding supplies real retained ANM/current actor fields for its
//! acquired target profile. The following parent action remains required.
use crate::kabuto_animation_cache::Entry;

/// Acquired attack-side mask prefix. The draw belongs to the existing PC
/// gameplay stream, separately from any audio-backend stream. A positive signal
/// skips both the draw and side filtering; this does not select an action.
pub fn flag8_mask(
    signal: f32,
    flags: u32,
    related: bool,
    mut random: impl FnMut() -> Result<u32, String>,
) -> Result<u32, String> {
    if !signal.is_finite() {
        return Err("Kabuto attack signal outside finite profile".into());
    }
    if signal > 0. {
        return Ok(0x1000);
    }
    let draw = random()?;
    if draw >= 100 {
        return Err("Kabuto attack random draw outside its source bound".into());
    }
    let mask = if draw > 75 { 0xc0 } else { 0x30 };
    Ok(mask
        & if flags & 0x40 != 0 && !related {
            !0x20
        } else {
            !0x10
        })
}

pub trait World {
    /// Actual retained node's ANM rate words. The native parent dereferences
    /// this metadata before sampling; a missing node is not a zero-distance row.
    fn rate(&mut self, index: usize) -> Result<[i32; 2], String>;
    /// Preserve the source ANM epoch/cache across calls, including changed ticks
    /// in one epoch. An independently recomputed pose is not this producer.
    fn sample(&mut self, index: usize, tick: f32, lower_tick: f32) -> Result<f64, String>;
}
#[derive(Clone, Copy, Debug)]
pub struct Selection {
    pub index: usize,
    pub squared_distance: f32,
}
/// No matching row has no initialized distance result. Completed sample/cache
/// effects remain owned by the provider on refusal; no native exception parity.
pub fn select(
    entries: &[Entry],
    mask: u32,
    world: &mut impl World,
) -> Result<Option<Selection>, String> {
    let mut best: Option<Selection> = None;
    for (index, entry) in entries.iter().enumerate() {
        let definition = &entry.definition;
        if definition.animation == 254 {
            break;
        }
        if definition.flags & mask == 0 {
            continue;
        }
        let [a, b] = world.rate(index)?;
        let span = definition.upper.wrapping_sub(definition.lower);
        let step = (f64::from(a.wrapping_mul(b)) / (f64::from(span) * 240.)) as f32;
        if step.is_nan() || step <= 0. {
            return Err(
                "Kabuto attack range requires a progressing positive sample interval".into(),
            );
        }
        let lower = definition.lower as f32;
        let mut alpha = 1f32;
        loop {
            let tick = ((1. - f64::from(alpha)) * f64::from(definition.upper)
                + f64::from(lower) * f64::from(alpha)) as f32;
            let distance = world.sample(index, tick, lower)?;
            if !distance.is_finite() {
                return Err("Kabuto attack range sample distance outside finite profile".into());
            }
            // The previous minimum is a float32 store, the new return is still
            // wide. Sorting wide distances or treating ties as stable differs.
            if best.is_none_or(|old| distance < f64::from(old.squared_distance)) {
                best = Some(Selection {
                    index,
                    squared_distance: distance as f32,
                });
            }
            let next = f64::from(alpha) - f64::from(step);
            if next < 0. {
                break;
            }
            let stored = next as f32;
            if stored == alpha {
                return Err(
                    "Kabuto attack range interval does not advance its stored clock".into(),
                );
            }
            alpha = stored;
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        kabuto_animation_cache::Definition, kabuto_attack_sample as sample, procedural_aim::Matrix,
    };
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_FLAG8_MASK_CONTROL; original PC mask/RNG prefix with supplied existing TLS state"]
    fn installed_flag8_mask_matches_original_prefix() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_FLAG8_MASK_CONTROL").unwrap())
                .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let w: Vec<_> = line
                .split_whitespace()
                .map(|v| u32::from_str_radix(v, 16).unwrap())
                .collect();
            assert_eq!(w.len(), 7);
            let mut random = crate::audio_parameters::Random(w[3]);
            let mut draws = 0;
            let mask = flag8_mask(f32::from_bits(w[0]), w[1], w[2] != 0, || {
                draws += 1;
                Ok((random.next_15() * 100) >> 15)
            })
            .unwrap();
            assert_eq!([mask, random.0, draws], w[4..7]);
            count += 1;
        }
        assert!(count > 0);
    }
    fn row() -> Entry {
        Entry {
            definition: Definition {
                animation: 1,
                lower: 0,
                upper: 0,
                reference: 0,
                flags: 1,
                parameters: None,
            },
            node: Some(0),
        }
    }
    struct Constant;
    impl World for Constant {
        fn rate(&mut self, _: usize) -> Result<[i32; 2], String> {
            Ok([1, 1])
        }
        fn sample(&mut self, _: usize, _: f32, _: f32) -> Result<f64, String> {
            Ok(1.00000007)
        }
    }
    #[test]
    fn wide_return_compares_against_the_previous_narrowed_minimum() {
        let actual = select(&[row(), row()], 1, &mut Constant).unwrap().unwrap();
        assert_eq!(
            actual.index, 1,
            "equal wide returns can replace an upward-rounded stored minimum"
        );
    }
    struct Missing;
    impl World for Missing {
        fn rate(&mut self, _: usize) -> Result<[i32; 2], String> {
            Err("missing retained node".into())
        }
        fn sample(&mut self, _: usize, _: f32, _: f32) -> Result<f64, String> {
            panic!("a missing required rate must not become an empty sample")
        }
    }
    #[test]
    fn unmatched_rows_do_not_request_metadata_but_matching_missing_nodes_refuse() {
        assert!(select(&[row()], 0, &mut Missing).unwrap().is_none());
        assert!(select(&[row()], 1, &mut Missing).is_err());
    }
    struct Control<'a> {
        words: &'a [u32],
        visits: Vec<u32>,
    }
    impl World for Control<'_> {
        fn rate(&mut self, index: usize) -> Result<[i32; 2], String> {
            Ok([
                self.words[49 + index * 10 + 7] as i32,
                self.words[49 + index * 10 + 8] as i32,
            ])
        }
        fn sample(&mut self, index: usize, tick: f32, lower_tick: f32) -> Result<f64, String> {
            self.visits
                .extend([index as u32, tick.to_bits(), lower_tick.to_bits()]);
            let w = self.words;
            let vector = |at| std::array::from_fn(|i| f32::from_bits(w[at + i]));
            let matrix = |at| Matrix {
                flags: 0x13,
                values: std::array::from_fn(|i| f32::from_bits(w[at + i])),
            };
            Ok(sample::sample(
                Some(vector(49 + index * 10 + 3)),
                &sample::Input {
                    source_affine: matrix(1),
                    source_velocity: vector(17),
                    target: if w[42] != 0 {
                        sample::TargetMotion::Physical {
                            velocity: vector(36),
                        }
                    } else {
                        sample::TargetMotion::Model {
                            velocity: vector(36),
                            affine: matrix(20),
                            rates: vector(39),
                        }
                    },
                    lower: vector(43),
                    upper: vector(46),
                    first_tick: w[49 + index * 10 + 6] as i32,
                    lower_tick,
                },
            )?
            .squared_distance)
        }
    }
    #[test]
    #[ignore = "Requires private GIANTS_KABUTO_ATTACK_RANGE_CONTROL; complete original selector/cache-hit sample composition on supplied fields, not live targeting or ANM preparation"]
    fn installed_attack_range_matches_original_ordered_samples() {
        let text = std::fs::read_to_string(
            std::env::var_os("GIANTS_KABUTO_ATTACK_RANGE_CONTROL").unwrap(),
        )
        .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let w = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(w.len(), 92 + w[91] as usize * 3);
            let entries = (0..4)
                .map(|i| {
                    let at = 49 + i * 10;
                    Entry {
                        definition: Definition {
                            animation: w[at + 9] as u8,
                            lower: w[at + 1] as i32,
                            upper: w[at + 2] as i32,
                            reference: 0,
                            flags: w[at],
                            parameters: None,
                        },
                        node: Some(i),
                    }
                })
                .collect::<Vec<_>>();
            let mut world = Control {
                words: &w,
                visits: Vec::new(),
            };
            let actual = select(&entries, w[0], &mut world).unwrap();
            assert_eq!(
                actual.map_or(u32::MAX, |s| s.index as u32),
                w[89],
                "case {count} index"
            );
            if let Some(actual) = actual {
                assert_eq!(
                    actual.squared_distance.to_bits(),
                    w[90],
                    "case {count} distance"
                );
            }
            assert_eq!(
                world.visits.as_slice(),
                &w[92..],
                "case {count} sampling order"
            );
            count += 1;
        }
        assert!(count > 0);
    }
}
