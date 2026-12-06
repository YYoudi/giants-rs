//! Delphi's pre-heading authored-view override. The surrounding primary,
//! target production, ordinary camera update and renderer remain separate.
/// The authored Delphi callback writes the common override owner, not a second
/// character-specific copy of the force/selection/matrix state.
pub type State = crate::camera_override::State<crate::resident_states::Id>;

pub struct Environment {
    pub local_owner: bool,
    /// Legacy name for the dialog-stack level: only -1 permits this callback.
    /// This is neither camera mode/view nor camera-reference selection.
    pub mode: i32,
    pub buttons: u32,
    pub aspect: f32,
    /// An acquired actor identity boundary, not a target-selection producer.
    pub target: Option<crate::resident_states::Id>,
}

/// Borrowed world camera state for the controlled owner's entered phase.
/// Local ownership and buttons come from that same movement invocation.
pub struct Context<'a> {
    pub state: &'a mut State,
    /// Legacy dialog-level snapshot; see Environment::mode.
    pub mode: i32,
    pub aspect: f32,
    pub target: Option<crate::resident_states::Id>,
}

pub struct DialogEnvironment<'a, K> {
    pub current_player: Option<crate::resident_states::Id>,
    pub dialogs: &'a crate::dialog_stack::State<K>,
    pub buttons: u32,
    pub aspect: f32,
    pub target: Option<crate::resident_states::Id>,
}

/// Required live dialog owner. An absent, failed or unobserved UI producer must
/// return an error rather than manufacture the base level.
pub trait DialogLevel {
    fn level(&self) -> Result<i32, String>;
}
impl<K: Copy + Eq> DialogLevel for crate::dialog_stack::State<K> {
    fn level(&self) -> Result<i32, String> {
        crate::dialog_stack::State::level(self)
    }
}
/// Live world inputs reborrowed at the actual pre-heading callback. The selected
/// player is independent of the preceding viewport/camera owner.
pub struct LiveContext<'a> {
    pub state: &'a mut State,
    pub current_player: Option<crate::resident_states::Id>,
    pub dialogs: &'a dyn DialogLevel,
    pub aspect: f32,
    pub target: Option<crate::resident_states::Id>,
}
/// Additive water/landing composition. Older supplied-snapshot controlled APIs
/// retain their explicit boundaries; neither variant acknowledges a full primary.
pub struct WaterContext<'a> {
    pub camera: LiveContext<'a>,
    pub water: crate::resident_states::DelphiLandingWater<'a>,
}

/// Base class-3 third-person profile from user-supplied initialized PC data.
/// No native code is executed. Dynamic profile selection and lens effects are
/// separate; the acquired layout is not authentication or cross-build parity.
pub fn ordinary_profile(
    path: &std::path::Path,
) -> Result<crate::mecc_camera_update::Profile, String> {
    decode_ordinary_profile(&crate::executable_metadata::read(path)?)
}
pub fn decode_ordinary_profile(bytes: &[u8]) -> Result<crate::mecc_camera_update::Profile, String> {
    decode_profile(bytes, 0)
}

/// Acquired class-3 records for the ordinary mode-zero dispatcher. The second
/// record is selected by scaled input; that does not change the global mode
/// used by the Delphi distance policy. Other selectors remain unacquired.
#[derive(Clone, Copy, Debug)]
pub struct OrdinaryProfiles {
    base: crate::mecc_camera_update::Profile,
    scaled: crate::mecc_camera_update::Profile,
}
impl OrdinaryProfiles {
    pub fn read(path: &std::path::Path) -> Result<Self, String> {
        Self::decode(&crate::executable_metadata::read(path)?)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        Ok(Self {
            base: decode_profile(bytes, 0)?,
            scaled: decode_profile(bytes, 1)?,
        })
    }
    pub fn select(&self, scaled_input: bool) -> crate::mecc_camera_update::Profile {
        if scaled_input { self.scaled } else { self.base }
    }
}

fn decode_profile(bytes: &[u8], index: u32) -> Result<crate::mecc_camera_update::Profile, String> {
    use crate::executable_metadata::{Image, Layout, word};
    let image = Image::decode(bytes)?;
    if image.layout != Layout::DebugReference {
        return Err("Delphi camera profile metadata layout not acquired".into());
    }
    let data = image.data.data(0x15a2e0 + index * 24, 20)?;
    let values = (0..5)
        .map(|i| word(data, i * 4).map(f32::from_bits))
        .collect::<Result<Vec<_>, _>>()?;
    if !values.iter().all(|v| v.is_finite())
        || values[0] < 0.
        || !(0. ..180.).contains(&values[2])
        || values[2] == 0.
    {
        return Err("Delphi camera profile is not finite and usable".into());
    }
    Ok(crate::mecc_camera_update::Profile {
        distance: values[0],
        height: values[1],
        vertical_fov: values[2],
        side: values[3],
        along: values[4],
    })
}

#[cfg(test)]
mod profile_tests {
    use super::*;
    #[test]
    fn external_profile_reads_relocated_data_and_refuses_unacquired_or_invalid_inputs() {
        use crate::executable_metadata::{Layout, synthetic_image};
        let mut bytes = synthetic_image(Layout::DebugReference);
        let at = 4096 + 0x15a2e0 - 1_413_120;
        for (i, v) in [27_f32, 9., 73., -2., 3.].into_iter().enumerate() {
            bytes[at + i * 4..at + i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        let profile = decode_ordinary_profile(&bytes).unwrap();
        assert_eq!(
            [
                profile.distance,
                profile.height,
                profile.vertical_fov,
                profile.side,
                profile.along
            ],
            [27., 9., 73., -2., 3.]
        );
        for invalid in [f32::NAN, 0., 180.] {
            bytes[at + 8..at + 12].copy_from_slice(&invalid.to_le_bytes());
            assert!(decode_ordinary_profile(&bytes).is_err());
        }
        for layout in [Layout::Original, Layout::Retail] {
            assert!(decode_ordinary_profile(&synthetic_image(layout)).is_err());
        }
        assert!(decode_ordinary_profile(&bytes[..at]).is_err());
    }

    #[test]
    fn scaled_profile_is_a_separate_validated_external_record() {
        use crate::executable_metadata::{Layout, synthetic_image};
        let mut bytes = synthetic_image(Layout::DebugReference);
        let at = 4096 + 0x15a2e0 - 1_413_120;
        for (row, values) in [[27_f32, 9., 73., -2., 3.], [8., 4., 55., 1., -1.]]
            .into_iter()
            .enumerate()
        {
            for (i, value) in values.into_iter().enumerate() {
                let offset = at + row * 24 + i * 4;
                bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
        let profiles = OrdinaryProfiles::decode(&bytes).unwrap();
        assert_eq!(profiles.select(false).distance, 27.);
        assert_eq!(profiles.select(true).distance, 8.);
        assert_eq!(profiles.select(true).vertical_fov, 55.);
        bytes[at + 32..at + 36].copy_from_slice(&0_f32.to_le_bytes());
        assert!(OrdinaryProfiles::decode(&bytes).is_err());
        assert!(decode_ordinary_profile(&bytes).is_ok());
    }
}
