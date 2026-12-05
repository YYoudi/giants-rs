//! Acquired PC attack-range sample after temporal reference evaluation.
//! Prototype PS2 `kabuto_attack_or_eat` is an unknown navigation route.
//! The caller must supply the actual retained ANM translation/epoch and current
//! source/target fields; this kernel neither prepares a pose nor selects a hit.
use crate::procedural_aim::Matrix;

#[derive(Clone, Copy, Debug)]
pub enum TargetMotion {
    Physical {
        velocity: [f32; 3],
    },
    Model {
        velocity: [f32; 3],
        affine: Matrix,
        /// Vertical, forward, side; distinct from world velocity.
        rates: [f32; 3],
    },
}
pub struct Input {
    pub source_affine: Matrix,
    pub source_velocity: [f32; 3],
    pub target: TargetMotion,
    pub lower: [f32; 3],
    pub upper: [f32; 3],
    pub first_tick: i32,
    pub lower_tick: f32,
}
#[derive(Debug)]
pub struct Sample {
    /// A null reference leaves the native caller's output vector untouched.
    pub point: Option<[f32; 3]>,
    pub squared_distance: f64,
}

pub fn sample(translation: Option<[f32; 3]>, input: &Input) -> Result<Sample, String> {
    let Some(translation) = translation else {
        return Ok(Sample {
            point: None,
            squared_distance: 0.,
        });
    };
    if !translation
        .into_iter()
        .chain(input.source_affine.values)
        .chain(input.source_velocity)
        .chain(input.lower)
        .chain(input.upper)
        .chain([input.lower_tick])
        .all(f32::is_finite)
        || input.source_affine.flags & 0x20 != 0
    {
        return Err("Kabuto attack sample requires finite affine inputs".into());
    }
    let mut point =
        input
            .source_affine
            .transform([translation[0], translation[1], translation[2], 1.]);
    let mut predicted = match input.target {
        TargetMotion::Physical { velocity } | TargetMotion::Model { velocity, .. } => velocity,
    };
    if !predicted.into_iter().all(f32::is_finite) {
        return Err("Kabuto attack sample target velocity outside finite profile".into());
    }
    if let TargetMotion::Model { affine, rates, .. } = input.target {
        if !affine.values.into_iter().chain(rates).all(f32::is_finite) || affine.flags & 0x20 != 0 {
            return Err("Kabuto attack sample model motion outside affine profile".into());
        }
        let m = affine.values.map(f64::from);
        let [vertical, forward, side] = rates.map(f64::from);
        let retained = m[6] * vertical;
        predicted[0] =
            (((m[0] * side - m[1] * forward) + m[2] * vertical) + f64::from(predicted[0])) as f32;
        predicted[1] =
            (((m[4] * side - m[5] * forward) + retained) + f64::from(predicted[1])) as f32;
        // The acquired x87 sequence retains this coefficient from Y for Z.
        // A conventional basis-vector product would change the PC result.
        predicted[2] =
            (((m[8] * side - m[9] * forward) + retained) + f64::from(predicted[2])) as f32;
    }
    let time =
        (f64::from(input.lower_tick) - f64::from(input.first_tick)) * f64::from(1f32 / 4800.);
    for (i, value) in point.iter_mut().enumerate() {
        *value = ((f64::from(input.source_velocity[i]) - f64::from(predicted[i])) * time
            + f64::from(*value)) as f32;
    }
    if !point.into_iter().all(f32::is_finite) {
        return Err("Kabuto attack sample point overflow".into());
    }
    let delta: [f64; 3] = std::array::from_fn(|i| {
        (f64::from(input.upper[i]) + f64::from(input.lower[i])) * 0.5 - f64::from(point[i])
    });
    let [x, y, z] = delta;
    Ok(Sample {
        point: Some(point),
        squared_distance: (z * z + y * y) + x * x,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn null_reference_keeps_output_absent_without_sampling_unconsumed_fields() {
        let input = Input {
            source_affine: Matrix {
                flags: 0x20,
                values: [f32::NAN; 16],
            },
            source_velocity: [f32::NAN; 3],
            target: TargetMotion::Physical {
                velocity: [f32::NAN; 3],
            },
            lower: [f32::NAN; 3],
            upper: [f32::NAN; 3],
            first_tick: 0,
            lower_tick: f32::NAN,
        };
        let actual = sample(None, &input).unwrap();
        assert!(actual.point.is_none());
        assert_eq!(actual.squared_distance.to_bits(), 0f64.to_bits());
    }
    #[test]
    #[ignore = "Requires private GIANTS_KABUTO_ATTACK_SAMPLE_CONTROL; full original PC sample on supplied retained node/fields, not cache preparation or live attack proof"]
    fn installed_attack_sample_matches_original_cached_node_profile() {
        let text = std::fs::read_to_string(
            std::env::var_os("GIANTS_KABUTO_ATTACK_SAMPLE_CONTROL").unwrap(),
        )
        .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let w = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(w.len(), 44);
            let vector = |at| std::array::from_fn(|i| f32::from_bits(w[at + i]));
            let affine = Matrix {
                flags: 0x13,
                values: std::array::from_fn(|i| f32::from_bits(w[i])),
            };
            let actual = sample(
                Some(vector(16)),
                &Input {
                    source_affine: affine,
                    source_velocity: vector(19),
                    target: if w[34] != 0 {
                        TargetMotion::Physical {
                            velocity: vector(22),
                        }
                    } else {
                        TargetMotion::Model {
                            velocity: vector(22),
                            affine,
                            rates: vector(25),
                        }
                    },
                    lower: vector(28),
                    upper: vector(31),
                    lower_tick: f32::from_bits(w[36]),
                    first_tick: w[37] as i32,
                },
            )
            .unwrap();
            assert_eq!(
                actual.point.unwrap().map(f32::to_bits).as_slice(),
                &w[38..41],
                "case {count} point"
            );
            assert_eq!(
                (actual.squared_distance as f32).to_bits(),
                w[41],
                "case {count} narrowed distance"
            );
            assert_eq!(
                actual.squared_distance.to_bits(),
                u64::from(w[42]) | (u64::from(w[43]) << 32),
                "case {count} retained distance"
            );
            count += 1;
        }
        assert!(count > 0);
    }
}
