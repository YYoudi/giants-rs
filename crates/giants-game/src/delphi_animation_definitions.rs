//! Immutable character animation identifiers from user-supplied initialized PE data.
//! The file is read as data; native code is never invoked or distributed.
//! Layout recognition is not authentication or gameplay/platform parity.
use crate::{
    delphi_locomotion::Clips,
    executable_metadata::{Image, Layout, word},
};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Definitions {
    entries: [[u8; 2]; 94],
}
impl Definitions {
    pub fn read(executable: &Path) -> Result<Self, String> {
        Self::decode(&crate::executable_metadata::read(executable)?)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let image = Image::decode(bytes)?;
        let table = match image.layout {
            Layout::DebugReference => 0x167bd8,
            Layout::Retail => 0x160c50,
            Layout::Original => return Err("Delphi animation metadata layout not acquired".into()),
        };
        let data = image.data.data(table, 94 * 8)?;
        let mut entries = [[0; 2]; 94];
        for (i, row) in entries.iter_mut().enumerate() {
            for (column, slot) in row.iter_mut().enumerate() {
                let value = word(data, i * 8 + column * 4)?;
                if value > 254 {
                    return Err("Delphi animation identifier outside its source table".into());
                }
                *slot = value as u8;
            }
        }
        Ok(Self { entries })
    }
    /// Both equipment columns are retained; 254 is the external inactive slot.
    /// Reading a row does not admit its corresponding state-machine action.
    pub fn entries(&self) -> &[[u8; 2]; 94] {
        &self.entries
    }
    pub fn sword_locomotion(&self) -> Result<Clips, String> {
        let slot = |mode: usize| -> Result<u8, String> {
            let value = self.entries[mode][0];
            if value == 254 {
                Err("required Delphi locomotion definition is inactive".into())
            } else {
                Ok(value)
            }
        };
        Ok(Clips {
            idle: [slot(0)?, slot(1)?, slot(2)?],
            side: [slot(3)?, slot(4)?],
            forward: [slot(5)?, slot(35)?],
            turn: slot(8)?,
            jump: [slot(21)?, slot(25)?],
            fall: [slot(28)?, slot(29)?],
        })
    }
    pub fn sword_swim_boost(&self) -> Result<crate::delphi_swimming::BoostClips, String> {
        let slot = |mode: usize| -> Result<u8, String> {
            let value = self.entries[mode][0];
            if value == 254 {
                Err("required Delphi swim boost definition is inactive".into())
            } else {
                Ok(value)
            }
        };
        Ok(crate::delphi_swimming::BoostClips {
            start: slot(39)?,
            forward: slot(40)?,
            side: [slot(44)?, slot(45)?],
            backward: slot(46)?,
        })
    }
    /// Read both target-movement rows without admitting attack/strike consumers.
    pub fn sword_target_movement(&self) -> Result<crate::delphi_target_selection::Clips, String> {
        let clips = crate::delphi_target_selection::Clips {
            movement: self.entries[6][0],
            strike: self.entries[7][0],
        };
        if clips.slots().any(|slot| slot >= 254) {
            return Err("required Delphi target-movement definition is inactive".into());
        }
        Ok(clips)
    }
    pub fn sword_target_recovery(&self) -> Result<u8, String> {
        let slot = self.entries[78][0];
        if slot >= 254 {
            return Err("required Delphi target recovery definition is inactive".into());
        }
        Ok(slot)
    }
    pub fn sword_landing(&self) -> Result<crate::delphi_landing::Clips, String> {
        let slots = [30, 32, 33, 34].map(|mode| self.entries[mode][0]);
        if slots.into_iter().any(|slot| slot >= 254) {
            return Err("required Delphi landing definition is inactive".into());
        }
        let slide = self.entries[77][0];
        if slide >= 254 {
            return Err("required Delphi slide definition is inactive".into());
        }
        Ok(crate::delphi_landing::Clips {
            slots,
            slide: Some(slide),
        })
    }
    pub fn sword_swimming(&self) -> Result<crate::delphi_swimming::Clips, String> {
        let slot = |mode: usize| -> Result<u8, String> {
            let value = self.entries[mode][0];
            if value == 254 {
                Err("required Delphi swimming definition is inactive".into())
            } else {
                Ok(value)
            }
        };
        Ok(crate::delphi_swimming::Clips {
            forward: slot(37)?,
            idle: slot(38)?,
            side: [slot(41)?, slot(42)?],
            backward: slot(43)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(layout: Layout) -> Vec<u8> {
        let mut bytes = crate::executable_metadata::synthetic_image(layout);
        let (table, rva) = match layout {
            Layout::DebugReference => (0x167bd8, 1_413_120),
            Layout::Retail => (0x160c50, 1_392_640),
            Layout::Original => unreachable!(),
        };
        let at = 4096 + table - rva;
        for i in 0..188 {
            bytes[at + i * 4..at + i * 4 + 4]
                .copy_from_slice(&((i % 200 + 7) as u32).to_le_bytes());
        }
        bytes
    }
    #[test]
    fn relocated_external_data_keeps_both_columns_and_selected_definitions() {
        for layout in [Layout::DebugReference, Layout::Retail] {
            let bytes = fixture(layout);
            let definitions = Definitions::decode(&bytes).unwrap();
            assert_eq!(definitions.entries()[0], [7, 8]);
            assert_eq!(definitions.entries()[35], [77, 78]);
            let clips = definitions.sword_locomotion().unwrap();
            assert_eq!(clips.forward, [17, 77]);
            assert_eq!(clips.jump, [49, 57]);
        }
    }
    #[test]
    fn target_rows_require_the_sword_column_without_a_fallback_clip() {
        for layout in [Layout::DebugReference, Layout::Retail] {
            let mut bytes = fixture(layout);
            let at = 4096
                + match layout {
                    Layout::DebugReference => 0x167bd8 - 1_413_120,
                    Layout::Retail => 0x160c50 - 1_392_640,
                    Layout::Original => unreachable!(),
                };
            // An inactive bow entry does not remove a valid sword entry.
            bytes[at + 6 * 8 + 4..at + 6 * 8 + 8].copy_from_slice(&254u32.to_le_bytes());
            assert!(
                Definitions::decode(&bytes)
                    .unwrap()
                    .sword_target_movement()
                    .is_ok()
            );
            bytes[at + 7 * 8..at + 7 * 8 + 4].copy_from_slice(&254u32.to_le_bytes());
            assert!(
                Definitions::decode(&bytes)
                    .unwrap()
                    .sword_target_movement()
                    .is_err()
            );
            let recovery = Definitions::decode(&bytes)
                .unwrap()
                .sword_target_recovery()
                .unwrap();
            assert_eq!(u32::from(recovery), word(&bytes, at + 78 * 8).unwrap());
            bytes[at + 78 * 8..at + 78 * 8 + 4].copy_from_slice(&254u32.to_le_bytes());
            assert!(
                Definitions::decode(&bytes)
                    .unwrap()
                    .sword_target_recovery()
                    .is_err()
            );
        }
    }
    #[test]
    fn inactive_required_rows_and_out_of_range_identifiers_do_not_get_fallbacks() {
        let mut bytes = fixture(Layout::DebugReference);
        let at = 4096 + 0x167bd8 - 1_413_120;
        bytes[at..at + 4].copy_from_slice(&254u32.to_le_bytes());
        assert!(
            Definitions::decode(&bytes)
                .unwrap()
                .sword_locomotion()
                .is_err()
        );
        bytes[at..at + 4].copy_from_slice(&255u32.to_le_bytes());
        assert!(Definitions::decode(&bytes).is_err());
        assert!(
            Definitions::decode(&crate::executable_metadata::synthetic_image(
                Layout::Original
            ))
            .is_err()
        );
    }
}
