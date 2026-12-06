//! Retained attack-target sampling inside an animation window. Prototype PS2
//! `kabuto_attack_or_eat` is an unknown navigation route, not an attribution.
//! Current ticks, node ownership, shared ANM caches and actor fields remain
//! real caller services. A trigger does not itself injure or capture a target.
use crate::kabuto_attack_sample::Sample;

/// Acquired PC caller selection after a real pending contact. These are source
/// strength fields, not names or identities recovered from the prototype PS2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strength {
    Base,
    Alternate,
}
/// Select the ordinary hit strength after a completed pending sample. Paired
/// definitions require their separate consumer; this does not execute a hit.
pub fn strength(flags: u32) -> Result<Strength, &'static str> {
    if flags & 0x10f0 == 0 {
        return Err("Kabuto definition has no acquired pending-contact dispatch");
    }
    if flags & 0x1000 != 0 {
        return Err("Kabuto paired contact requires its actual capture consumer");
    }
    Ok(if flags & 0xc0 != 0 {
        Strength::Alternate
    } else {
        Strength::Base
    })
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub distance: f32,
    pub point: [f32; 3],
    pub previous_point: [f32; 3],
}
pub struct Input {
    pub target_present: bool,
    pub previous_tick: i32,
    pub current_tick: i32,
    pub lower: i32,
    pub upper: i32,
    pub maximum_squared: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub owner: crate::resident_states::Id,
    pub target: crate::resident_states::Id,
    pub number: u64,
    /// Definition retained by this frame's resource-phase caller, not an earlier
    /// range-selection observation that may already have expired.
    pub definition_index: usize,
    pub previous_tick: i32,
    pub current_tick: i32,
    pub state: State,
    pub trigger: bool,
}
pub trait World {
    fn rate(&mut self) -> Result<[i32; 2], String>;
    /// Raw ANM tick, same retained epoch throughout. The sample's anticipation
    /// lower-tick argument is zero here, independently of the definition bound.
    fn sample(&mut self, tick: f32) -> Result<Sample, String>;
}
/// Writes from completed samples survive later provider refusal. This neither
/// advances the caller clock nor acknowledges its following action/hit work.
pub fn advance(state: &mut State, input: Input, world: &mut impl World) -> Result<bool, String> {
    if !input.target_present {
        return Ok(false);
    }
    let classify = |tick: i32| (u32::from(tick < input.lower) << 1) | u32::from(tick > input.upper);
    let previous = classify(input.previous_tick);
    let current = classify(input.current_tick);
    if previous & current != 0 {
        return Ok(false);
    }
    let span = input.current_tick.wrapping_sub(input.previous_tick);
    let start = if previous & 2 != 0 {
        f64::from(input.lower.wrapping_sub(input.previous_tick)) / f64::from(span)
    } else {
        0.
    };
    let end = if current & 1 != 0 {
        (f64::from(input.upper.wrapping_sub(input.previous_tick)) / f64::from(span)) as f32
    } else {
        1.
    };
    let [a, b] = world.rate()?;
    let step = (f64::from(a.wrapping_mul(b)) / (f64::from(span) * 240.)) as f32;
    if step.is_nan() || step <= 0. || !start.is_finite() || !end.is_finite() {
        return Err("Kabuto pending sample requires a progressing animation interval".into());
    }
    if !state.distance.is_finite() || !input.maximum_squared.is_finite() {
        return Err("Kabuto pending distance/limit outside finite profile".into());
    }
    let previous_tick = input.previous_tick as f32;
    let current_tick = input.current_tick as f32;
    let mut alpha = start as f32;
    let mut compare = start;
    while compare <= f64::from(end) {
        let tick = ((1. - f64::from(alpha)) * f64::from(previous_tick)
            + f64::from(current_tick) * f64::from(alpha)) as f32;
        let sampled = world.sample(tick)?;
        let point = sampled
            .point
            .ok_or("Kabuto pending node sample did not initialize its point")?;
        let distance = sampled.squared_distance;
        if !distance.is_finite() {
            return Err("Kabuto pending sample distance is nonfinite".into());
        }
        if state.distance < 0. {
            state.distance = distance as f32;
            state.point = point;
        }
        if distance > f64::from(state.distance) + f64::from(0.2f32) {
            if state.distance < input.maximum_squared {
                return Ok(true);
            }
        } else {
            state.distance = distance as f32;
            state.previous_point = state.point;
            state.point = point;
        }
        compare = f64::from(alpha) + f64::from(step);
        let next = compare as f32;
        if next == alpha {
            return Err("Kabuto pending stored animation clock does not progress".into());
        }
        alpha = next;
    }
    Ok(input.current_tick >= input.upper && state.distance < input.maximum_squared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kabuto_attack_sample as sample, procedural_aim::Matrix};
    #[test]
    fn paired_contact_precedes_normal_strength_selection() {
        assert_eq!(strength(0x10), Ok(Strength::Base));
        assert_eq!(strength(0x20), Ok(Strength::Base));
        assert_eq!(strength(0xc0), Ok(Strength::Alternate));
        assert!(strength(0x1080).is_err());
        assert!(strength(0).is_err());
    }
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_CALLER_CONTROL; original caller strength requests with supplied sampler/hit boundaries, not complete native combat"]
    fn installed_pending_strength_matches_original_caller_requests() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_CALLER_CONTROL").unwrap())
                .unwrap();
        let mut counts = [0usize; 3];
        for line in text.lines() {
            let w: Vec<_> = line
                .split_whitespace()
                .map(|v| u32::from_str_radix(v, 16).unwrap())
                .collect();
            assert_eq!(w.len(), 5);
            let result = strength(w[0]);
            match w[3] {
                0 => {
                    let which = result.unwrap();
                    let actual = match which {
                        Strength::Base => w[1],
                        Strength::Alternate => w[2],
                    };
                    assert_eq!(actual, w[4]);
                    counts[usize::from(which == Strength::Alternate)] += 1;
                }
                1 => {
                    assert!(result.is_err());
                    counts[2] += 1;
                }
                _ => panic!("unknown original caller control outcome"),
            }
        }
        assert!(counts.into_iter().all(|count| count > 0));
    }
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_PENDING_CONTROL; complete original pending sampler with supplied retained node and current fields"]
    fn installed_pending_sampler_matches_original() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_PENDING_CONTROL").unwrap())
                .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let w: Vec<_> = line
                .split_whitespace()
                .map(|v| u32::from_str_radix(v, 16).unwrap())
                .collect();
            let f = |i: usize| f32::from_bits(w[i]);
            struct Control {
                rate: [i32; 2],
                local: [f32; 3],
                input: sample::Input,
                visits: Vec<u32>,
            }
            impl World for Control {
                fn rate(&mut self) -> Result<[i32; 2], String> {
                    Ok(self.rate)
                }
                fn sample(&mut self, tick: f32) -> Result<Sample, String> {
                    self.visits.extend([tick.to_bits(), 0]);
                    sample::sample(Some(self.local), &self.input)
                }
            }
            let mut world = Control {
                rate: [w[4] as i32, w[5] as i32],
                local: [f(63), f(64), f(65)],
                visits: Vec::new(),
                input: sample::Input {
                    source_affine: Matrix {
                        flags: 0x13,
                        values: std::array::from_fn(|i| f(15 + i)),
                    },
                    source_velocity: [f(31), f(32), f(33)],
                    target: if w[56] != 0 {
                        sample::TargetMotion::Physical {
                            velocity: [f(50), f(51), f(52)],
                        }
                    } else {
                        sample::TargetMotion::Model {
                            velocity: [f(50), f(51), f(52)],
                            affine: Matrix {
                                flags: 0x13,
                                values: std::array::from_fn(|i| f(34 + i)),
                            },
                            rates: [f(53), f(54), f(55)],
                        }
                    },
                    lower: [f(57), f(58), f(59)],
                    upper: [f(60), f(61), f(62)],
                    first_tick: w[66] as i32,
                    lower_tick: 0.,
                },
            };
            let mut state = State {
                distance: f(8),
                point: [f(9), f(10), f(11)],
                previous_point: [f(12), f(13), f(14)],
            };
            let result = advance(
                &mut state,
                Input {
                    target_present: w[6] != 0,
                    previous_tick: w[0] as i32,
                    current_tick: w[1] as i32,
                    lower: w[2] as i32,
                    upper: w[3] as i32,
                    maximum_squared: f(7),
                },
                &mut world,
            )
            .unwrap();
            let actual = [
                u32::from(result),
                state.distance.to_bits(),
                state.point[0].to_bits(),
                state.point[1].to_bits(),
                state.point[2].to_bits(),
                state.previous_point[0].to_bits(),
                state.previous_point[1].to_bits(),
                state.previous_point[2].to_bits(),
            ];
            assert_eq!(actual, w[67..75], "case {count} state/trigger");
            assert_eq!(
                world.visits.len() / 2,
                w[75] as usize,
                "case {count} samples"
            );
            assert_eq!(world.visits, &w[76..], "case {count} sample clocks");
            count += 1;
        }
        assert!(count > 0);
    }
}
