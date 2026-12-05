//! Bounded source state for the Kabuto tail's actual widget flag records.
//! Prototype PS2 widget/status candidates remain unknown attributions. These
//! flags do not establish native UI initialization or a displayed HUD.
use std::collections::BTreeMap;

pub const IDENTIFIERS: [u32; 21] = [
    0x2c, 0x2d, 0x2e, 0x2f8, 0x301, 0x302, 0x303, 0x304, 0x305, 0x306, 0x307, 0x308, 0x2bd, 0x2be,
    0x84, 0xc7, 0xc8, 0x81, 0x82, 0x13, 0x34,
];
pub struct State {
    flags: BTreeMap<u32, u32>,
}
pub fn apply(flags: u32, value: u32) -> u32 {
    (flags & !2) | if value == 0 { 0 } else { 2 }
}
impl State {
    pub fn read(path: &std::path::Path) -> Result<Self, String> {
        Self::decode(&crate::executable_metadata::read(path)?)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        use crate::executable_metadata::{Image, Layout};
        let image = Image::decode(bytes)?;
        if image.layout != Layout::DebugReference {
            return Err("Kabuto widget metadata layout unacquired".into());
        }
        let flags = IDENTIFIERS
            .into_iter()
            .map(|id| {
                // Actual loader-image record field; no pointers or full native
                // records are imported, and no default widget is manufactured.
                image
                    .initial_word(0x569598 + id * 88 + 24 - image.data.base)
                    .map(|flags| (id, flags))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { flags })
    }
    pub fn set(&mut self, id: u32, value: u32) -> Result<(), String> {
        let flags = self
            .flags
            .get_mut(&id)
            .ok_or("Kabuto widget outside prepared records")?;
        *flags = apply(*flags, value);
        Ok(())
    }
    pub fn flags(&self) -> &BTreeMap<u32, u32> {
        &self.flags
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "Requires explicit private original-PC widget cases."]
    fn reference_kabuto_widget_flags_match_native() {
        let path = std::env::var_os("GIANTS_KABUTO_WIDGET_CASES").unwrap();
        let raw = std::fs::read_to_string(path).unwrap();
        let mut count = 0;
        for line in raw.lines() {
            let words = line
                .split_whitespace()
                .map(|w| w.parse::<u32>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(words.len(), 3);
            assert_eq!(super::apply(words[0], words[1]), words[2]);
            count += 1;
        }
        assert_eq!(count, 1024);
    }
}
