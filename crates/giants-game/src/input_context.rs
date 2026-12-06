//! Acquired PC input-context publication and character-ring writers.
//! Fresh prototype PS2 input/character/buffer lookups leave attribution unknown;
//! no literal prototype routine or ABI is assigned. Device translation, string
//! query helpers, held-key state and dialog/world scheduling remain separate.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub context: u32,
    pub characters: [u8; 32],
    pub next: u8,
    pub count: u32,
    /// Retained raw word: append sets one; reset does not clear it.
    pub pending_word: u32,
}
/// One process owner. This is not a native input-device startup receipt.
pub struct Process {
    prefix: Snapshot,
    unknown_characters: bool,
}
impl Process {
    /// Independently checked loader-image words for the acquired PC profile.
    /// Called once at actual process launch, never on a missing-owner fallback.
    pub fn start_process() -> Self {
        Self {
            prefix: Snapshot {
                context: 0,
                characters: [b' '; 32],
                next: 0,
                count: 0,
                pending_word: 0,
            },
            unknown_characters: false,
        }
    }
    /// Supplied source state, without translating native pointers into IDs.
    pub fn from_snapshot(prefix: Snapshot) -> Result<Self, String> {
        if prefix.next >= 32 {
            return Err("character cursor outside acquired ring".into());
        }
        Ok(Self {
            prefix,
            unknown_characters: false,
        })
    }
    pub fn context(&self) -> u32 {
        self.prefix.context
    }
    pub fn snapshot(&self) -> Result<Snapshot, String> {
        if self.unknown_characters {
            return Err("character history has an unbound device translation".into());
        }
        Ok(self.prefix.clone())
    }
    /// The caller supplies the original signed input value. Accepted values
    /// store their low byte; the counter wraps independently of the ring cursor.
    pub fn append(&mut self, value: i32) {
        if value > 31 || value == 8 {
            self.prefix.characters[usize::from(self.prefix.next)] = value as u8;
            self.prefix.next = (self.prefix.next + 1) % 32;
            self.prefix.pending_word = 1;
            self.prefix.count = self.prefix.count.wrapping_add(1);
        }
    }
    /// Portable text outside the adapter's acquired ASCII translation cannot
    /// become a complete native history. It is not a held-key failure. The
    /// pending word is known for these non-ASCII character messages; cursor,
    /// bytes and count remain unusable until the actual complete reset writer.
    pub fn require_unbound_text_translation(&mut self) {
        self.unknown_characters = true;
        self.prefix.pending_word = 1;
    }
    /// Actual complete overwrite of history/cursor/count. Preserve context and
    /// the pending word, including after an unknown character translation.
    pub fn reset_characters(&mut self) {
        self.prefix.characters = [b' '; 32];
        self.prefix.next = 0;
        self.prefix.count = 0;
        self.unknown_characters = false;
    }
    /// Publish the raw context first, then execute its real character reset.
    /// This does not clear keyboard buttons, mouse axes or profile edit fields.
    pub fn publish(&mut self, context: u32) {
        self.prefix.context = context;
        self.reset_characters();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires GIANTS_INPUT_CONTEXT_CONTROL; original leaf operators, no device/UI claim"]
    fn original_character_and_context_operators_match_owned_history() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_INPUT_CONTEXT_CONTROL").unwrap())
                .unwrap();
        let mut programs = 0;
        for line in text.lines() {
            let words: Vec<u32> = line
                .split_whitespace()
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let mut state = Process::from_snapshot(Snapshot {
                context: words[0],
                next: words[1] as u8,
                count: words[2],
                pending_word: words[3],
                characters: std::array::from_fn(|i| words[4 + i / 4].to_le_bytes()[i % 4]),
            })
            .unwrap();
            let mut at = 12;
            for _ in 0..16 {
                match words[at] {
                    0 => state.append(words[at + 1] as i32),
                    1 => state.reset_characters(),
                    2 => state.publish(words[at + 1]),
                    _ => panic!("unknown supplied operator"),
                }
                at += 2;
                let snapshot = state.snapshot().unwrap();
                let mut actual = vec![
                    snapshot.context,
                    u32::from(snapshot.next),
                    snapshot.count,
                    snapshot.pending_word,
                ];
                actual.extend(
                    snapshot
                        .characters
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|w| u32::from_le_bytes(*w)),
                );
                assert_eq!(actual, words[at..at + 12], "program {programs}");
                at += 12;
            }
            assert_eq!(at, words.len());
            programs += 1;
        }
        assert_eq!(programs, 96);
    }
    #[test]
    fn context_reset_overwrites_history_without_resetting_the_pending_word() {
        let mut process = Process::start_process();
        for c in b"ordinary input" {
            process.append(i32::from(*c));
        }
        assert_eq!(process.snapshot().unwrap().count, 14);
        process.publish(7);
        assert_eq!(
            process.snapshot().unwrap(),
            Snapshot {
                context: 7,
                characters: [b' '; 32],
                next: 0,
                count: 0,
                pending_word: 1,
            }
        );
        process.require_unbound_text_translation();
        process.append(65);
        assert!(process.snapshot().is_err());
        process.publish(0);
        assert_eq!(process.snapshot().unwrap().count, 0);
        assert_eq!(process.context(), 0);
    }
    #[test]
    fn signed_filter_low_byte_and_wrapping_counter_are_independent() {
        let mut process = Process::from_snapshot(Snapshot {
            context: 9,
            characters: [1; 32],
            next: 31,
            count: u32::MAX,
            pending_word: 7,
        })
        .unwrap();
        for c in [-1, 0, 7, 9, 31] {
            process.append(c);
        }
        assert_eq!(process.snapshot().unwrap().pending_word, 7);
        process.append(0x1234);
        process.append(8);
        let s = process.snapshot().unwrap();
        assert_eq!(
            (s.next, s.count, s.characters[31], s.characters[0]),
            (1, 1, 0x34, 8)
        );
        assert_eq!(s.context, 9);
    }
}
