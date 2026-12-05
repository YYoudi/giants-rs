//! Final-effect publication immediately after the acquired target filter.
//! Prototype PS2 `kabuto_move` is an unknown parent navigation route, not an
//! attributed signature. Mode/transition and reaction admission follow this.
use crate::actor_affine::Cache;

/// Current source-owned inputs to the nonnull-target feedback transform.
/// `physical_flags` belongs to the optional physical block, not the affine cache.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub position: [f32; 3],
    pub height: f32,
    pub scale: f32,
    pub radius: f32,
    pub physical_flags: Option<u32>,
}

/// Acquired PC translation/scale composition, using the shared matrix product.
/// Prototype PS2 `kabuto_move` remains an unknown parent navigation route.
pub fn target_transform(target: Target, factor: f32) -> Result<Cache, String> {
    if !target
        .position
        .into_iter()
        .chain([target.height, target.scale, target.radius, factor])
        .all(f32::is_finite)
    {
        return Err("Kabuto feedback target fields outside finite profile".into());
    }
    let half = f64::from(target.height) * f64::from(target.scale) * 0.5;
    // The physical flag suppresses the stored translation offset only. The
    // source retains the wide half-height for its following scale calculation.
    let offset = if target
        .physical_flags
        .is_some_and(|flags| flags & 0x200 != 0)
    {
        0.
    } else {
        half as f32
    };
    let xy = (f64::from(target.radius) * f64::from(factor)) as f32;
    let z = (half * f64::from(factor)) as f32;
    let mut scale = crate::procedural_aim::Matrix::identity();
    scale.values[0] = xy;
    scale.values[5] = xy;
    scale.values[10] = z;
    scale.flags = 2 | if [xy, xy, z].into_iter().filter(|v| *v < 0.).count() % 2 != 0 {
        8
    } else {
        0
    };
    let mut translation = crate::procedural_aim::Matrix::identity();
    translation.values[3] = target.position[0];
    translation.values[7] = target.position[1];
    translation.values[11] = (f64::from(offset) + f64::from(target.position[2])) as f32;
    translation.flags = 16;
    let result = translation.mul(scale)?;
    if !result.values.into_iter().all(f32::is_finite) {
        return Err("Kabuto feedback target transform overflow".into());
    }
    Ok(Cache {
        flags: result.flags,
        matrix: result.values,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    /// Acquired effect header scalar; its renderer interpretation is separate.
    pub scalar: f32,
    pub flags: u32,
    pub position: [f32; 3],
    pub affine: Cache,
}

/// The transform producer is required only for a present raw query identity.
/// It must provide the common target transform at factor two; it is not a
/// guessed target position, identity matrix or an accepted-target fallback.
/// Completed writes remain on error; native exception parity is not claimed.
pub fn advance<K: Copy>(
    state: &mut State,
    raw_target: Option<K>,
    seconds: f32,
    mut transform: impl FnMut(K, f32) -> Result<Cache, String>,
) -> Result<(), String> {
    if !state.scalar.is_finite() || !seconds.is_finite() || seconds < 0. {
        return Err("Kabuto query feedback scalar/time outside finite profile".into());
    }
    if let Some(target) = raw_target {
        let affine = transform(target, 2.)?;
        if !affine.matrix.into_iter().all(f32::is_finite) {
            return Err("Kabuto query feedback transform outside finite profile".into());
        }
        state.affine = affine;
        state.position = [affine.matrix[3], affine.matrix[7], affine.matrix[11]];
        state.scalar = (f64::from(state.scalar) - f64::from(seconds) * 3.) as f32;
        // The source reloads the narrowed store before this comparison.
        if state.scalar < 0. {
            state.scalar = 0.;
        }
        state.flags &= !0x4000_0000;
    } else {
        state.scalar = (f64::from(state.scalar) + f64::from(seconds) * 3.) as f32;
        if state.scalar > 1. {
            state.scalar = 1.;
            state.flags |= 0x4000_0000;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub owner: crate::resident_states::Id,
    pub number: u64,
    pub effect: crate::resident_states::Id,
    pub state: State,
}

pub trait Services {
    fn target_transform(
        &mut self,
        session: &crate::resident_states::Session,
        target: crate::resident_states::Id,
        factor: f32,
    ) -> Result<Cache, String>;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical_flag_suppresses_translation_offset_but_keeps_vertical_scale() {
        let target = Target {
            position: [1., 2., 3.],
            height: 7.,
            scale: 2.,
            radius: 4.,
            physical_flags: None,
        };
        let ordinary = target_transform(target, 2.).unwrap();
        let physical = target_transform(
            Target {
                physical_flags: Some(0x200),
                ..target
            },
            2.,
        )
        .unwrap();
        assert_eq!(
            [
                ordinary.matrix[0],
                ordinary.matrix[5],
                ordinary.matrix[10],
                ordinary.matrix[11]
            ],
            [8., 8., 14., 10.]
        );
        assert_eq!(
            [
                physical.matrix[0],
                physical.matrix[5],
                physical.matrix[10],
                physical.matrix[11]
            ],
            [8., 8., 14., 3.]
        );
        assert_eq!(ordinary.flags, physical.flags);
    }
    #[test]
    #[ignore = "Requires private GIANTS_KABUTO_TARGET_TRANSFORM_CONTROL; complete original PC transforms, supplied source fields, no live target or GPU proof"]
    fn installed_target_transform_matches_original() {
        let text = std::fs::read_to_string(
            std::env::var_os("GIANTS_KABUTO_TARGET_TRANSFORM_CONTROL").unwrap(),
        )
        .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let words = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(words.len(), 26);
            let result = target_transform(
                Target {
                    position: std::array::from_fn(|i| f32::from_bits(words[i])),
                    height: f32::from_bits(words[3]),
                    scale: f32::from_bits(words[4]),
                    radius: f32::from_bits(words[5]),
                    physical_flags: (words[6] != 0).then_some(words[7]),
                },
                f32::from_bits(words[8]),
            )
            .unwrap();
            assert_eq!(result.flags, words[9], "case {count} flags");
            assert_eq!(
                result.matrix.map(f32::to_bits).as_slice(),
                &words[10..],
                "case {count} matrix"
            );
            count += 1;
        }
        assert!(count > 0);
    }
    #[test]
    fn empty_query_flag_uses_strict_comparison_of_the_narrowed_store() {
        for (value, seconds, scalar, flag) in [
            (1., -0., 1., 0),
            (0.95, 1. / 60., 1., 0),
            (1., 0.001, 1., 0x4000_0000),
        ] {
            let mut state = State {
                scalar: value,
                flags: 7,
                position: [f32::NAN; 3],
                affine: Cache {
                    flags: 123,
                    matrix: [f32::NAN; 16],
                },
            };
            advance::<u32>(&mut state, None, seconds, |_, _| {
                panic!("empty query must not require a transform")
            })
            .unwrap();
            assert_eq!(state.scalar, scalar);
            assert_eq!(state.flags, 7 | flag);
            assert!(state.position.into_iter().all(f32::is_nan));
            assert_eq!(state.affine.flags, 123);
        }
    }
}
