//! Acquired PC movement toward a linked actor or fallback position. Target
//! identity production, activation and world/physical scheduling stay separate.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub cached_target: [f32; 3],
    pub force: [f32; 3],
    pub velocity: [f32; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub position: [f32; 3],
    pub fallback: [f32; 3],
    /// Resolve an actual owned actor before supplying its current position.
    pub linked_position: Option<[f32; 3]>,
    pub gravity_mass: f32,
    pub mass: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Constants {
    /// Immutable external source scalars, not a bundled metadata table.
    pub exponent: f64,
    pub acceleration_scale: f32,
    pub half: f32,
}
impl Constants {
    /// Read immutable movement scalars from the user's external executable as
    /// data. Only the acquired debug-reference metadata layout is supported;
    /// header recognition does not authenticate code or establish retail parity.
    /// Prototype PS2 naming remains unknown for this PC movement callback.
    pub fn read(executable: &std::path::Path) -> Result<Self, String> {
        Self::decode(&crate::executable_metadata::read(executable)?)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        use crate::executable_metadata::{Image, Layout, word};
        let image = Image::decode(bytes)?;
        if image.layout != Layout::DebugReference {
            return Err("Delphi movement constants layout not acquired".into());
        }
        let section = image
            .read_only
            .ok_or("Delphi movement read-only section absent")?;
        if section.rva != 0x156000 || section.bytes.len() != 12_288 {
            return Err("Delphi movement read-only layout not acquired".into());
        }
        let exponent = f64::from_le_bytes(section.data(0x156540, 8)?.try_into().unwrap());
        let acceleration_scale = f32::from_bits(word(section.data(0x156524, 4)?, 0)?);
        let half = f32::from_bits(word(section.data(0x1562cc, 4)?, 0)?);
        if !exponent.is_finite() || !acceleration_scale.is_finite() || !half.is_finite() {
            return Err("Delphi movement requires finite external constants".into());
        }
        Ok(Self {
            exponent,
            acceleration_scale,
            half,
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    pub fallback_rate: f32,
    pub linked_rate: f32,
    pub constants: Constants,
}
impl Parameters {
    pub fn from_globals(
        g: &giants_formats::global_data::GlobalData,
        constants: Constants,
    ) -> Result<Self, String> {
        Ok(Self {
            fallback_rate: g.scalar(0xfe0).map_err(|e| e.to_string())?,
            linked_rate: g.scalar(0x748).map_err(|e| e.to_string())?,
            constants,
        })
    }
}
/// Source-order prefix writes remain on refusal. The caller must quarantine
/// replay. Finite, positive-rate/mass, noncoincident inputs are acquired; error
/// behavior, coincident targets and the original FPU return ABI are not claimed.
pub fn advance(state: &mut State, i: Input, p: Parameters) -> Result<f32, String> {
    state.cached_target = i.linked_position.unwrap_or(i.fallback);
    state.force = [0.; 3];
    let rate = if i.linked_position.is_some() {
        p.linked_rate
    } else {
        p.fallback_rate
    };
    if !i.position.into_iter().all(f32::is_finite)
        || !state.cached_target.into_iter().all(f32::is_finite)
        || ![
            i.gravity_mass,
            i.mass,
            rate,
            p.constants.acceleration_scale,
            p.constants.half,
        ]
        .into_iter()
        .all(f32::is_finite)
        || i.mass <= 0.
        || rate <= 0.
        || !p.constants.exponent.is_finite()
    {
        return Err("Delphi target movement outside acquired finite profile".into());
    }
    let delta: [f64; 3] =
        std::array::from_fn(|at| f64::from(state.cached_target[at]) - f64::from(i.position[at]));
    let squared = ((delta[0] * delta[0] + delta[1] * delta[1]) + delta[2] * delta[2]) as f32;
    let duration = (f64::from(squared).powf(p.constants.exponent) * f64::from(rate)) as f32;
    if !squared.is_finite() || squared <= 0. || !duration.is_finite() || duration <= 0. {
        return Err("Delphi target movement duration outside acquired positive profile".into());
    }
    let acceleration = ((f64::from(i.gravity_mass) / f64::from(i.mass))
        * f64::from(p.constants.acceleration_scale)) as f32;
    let reciprocal = 1. / f64::from(duration);
    let stored_reciprocal = reciprocal as f32;
    let velocity = [
        (reciprocal * delta[0]) as f32,
        (f64::from(stored_reciprocal) * delta[1]) as f32,
        (f64::from(stored_reciprocal) * f64::from(delta[2] as f32)
            - (f64::from(duration) * f64::from(acceleration)) * f64::from(p.constants.half))
            as f32,
    ];
    if !velocity.into_iter().all(f32::is_finite) {
        return Err("Delphi target movement velocity outside acquired finite profile".into());
    }
    state.velocity = velocity;
    Ok(duration)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn metadata() -> Vec<u8> {
        let mut bytes = crate::executable_metadata::synthetic_image(
            crate::executable_metadata::Layout::DebugReference,
        );
        let put = |bytes: &mut [u8], at, value: u32| {
            bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        };
        let section = 376 + 40;
        bytes[section..section + 8].copy_from_slice(b".rdata\0\0");
        put(&mut bytes, section + 8, 12_288);
        put(&mut bytes, section + 12, 0x156000);
        put(&mut bytes, section + 16, 12_288);
        put(&mut bytes, section + 20, 209_920);
        put(&mut bytes, section + 36, 0x40000040);
        // Synthetic, deliberately different values. Resolve relocated raw data
        // through the PE section table rather than treating an RVA as an offset.
        bytes[211_264..211_272].copy_from_slice(&0.375f64.to_le_bytes());
        put(&mut bytes, 211_236, (-7.25f32).to_bits());
        put(&mut bytes, 210_636, 0.75f32.to_bits());
        bytes
    }
    #[test]
    fn external_constants_follow_initialized_read_only_section() {
        let c = Constants::decode(&metadata()).unwrap();
        assert_eq!(c.exponent, 0.375);
        assert_eq!(c.acceleration_scale, -7.25);
        assert_eq!(c.half, 0.75);
    }
    #[test]
    fn external_constants_refuse_missing_unacquired_or_invalid_data() {
        use crate::executable_metadata::{Layout, synthetic_image};
        for layout in [Layout::DebugReference, Layout::Retail, Layout::Original] {
            assert!(Constants::decode(&synthetic_image(layout)).is_err());
        }
        let original = metadata();
        for at in [211_236, 210_636] {
            let mut bytes = original.clone();
            bytes[at..at + 4].copy_from_slice(&f32::NAN.to_le_bytes());
            assert!(Constants::decode(&bytes).is_err());
        }
        let mut bytes = original.clone();
        bytes[211_264..211_272].copy_from_slice(&f64::INFINITY.to_le_bytes());
        assert!(Constants::decode(&bytes).is_err());
        for flags in [0xc0000040u32, 0x60000040] {
            let mut bytes = original.clone();
            bytes[452..456].copy_from_slice(&flags.to_le_bytes());
            assert!(Constants::decode(&bytes).is_err());
        }
        let mut bytes = original.clone();
        bytes[432..436].copy_from_slice(&512u32.to_le_bytes());
        assert!(Constants::decode(&bytes).is_err());
        assert!(Constants::decode(&original[..211_271]).is_err());
    }
    #[test]
    fn refusal_retains_target_and_force_prefix_but_does_not_invent_velocity() {
        let mut state = State {
            cached_target: [0.; 3],
            force: [5.; 3],
            velocity: [7.; 3],
        };
        assert!(
            advance(
                &mut state,
                Input {
                    position: [1.; 3],
                    fallback: [2.; 3],
                    linked_position: Some([3.; 3]),
                    gravity_mass: 1.,
                    mass: 0.,
                },
                Parameters {
                    fallback_rate: 1.,
                    linked_rate: 2.,
                    constants: Constants {
                        exponent: 0.25,
                        acceleration_scale: -1.,
                        half: 0.5
                    }
                }
            )
            .is_err()
        );
        assert_eq!(state.cached_target, [3.; 3]);
        assert_eq!(state.force, [0.; 3]);
        assert_eq!(state.velocity, [7.; 3]);
    }
}
