//! Persistent PC spell-quantity bypass consumed by Delphi item eligibility.
//! The acquired command branch belongs to PC debug entry 0x004a6020; it uses
//! original string equality and the session-mode guard before toggling the word.
//! Prototype PS2 correspondence remains unknown; spell-related names are only
//! search vocabulary, not a confirmed name for this console command dispatcher.
//! This is separate from camera force and camera-owner override state.
//! Literal prototype search route `reaper_can_cast_spell_specific__FP6OBJECTP13ObjSpecReaperi`
//! concerns the eligibility consumer; it does not name this command producer.

#[derive(Debug)]
pub struct Process {
    value: u32,
    uncertainty: Option<&'static str>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Delegate to other handlers; this does not implement other commands.
    Unmatched,
    Denied,
    Toggled,
}
impl Process {
    /// Verified zero-initialized debug-PC process storage. Call once at actual
    /// application startup. Never create a replacement on a missing reader,
    /// mission entry/exit, configuration change or uncertain writer.
    /// The ordinary CLI currently exposes neither native writer for this word.
    pub fn start_process() -> Self {
        Self {
            value: 0,
            uncertainty: None,
        }
    }
    pub fn word(&self) -> Result<u32, String> {
        if let Some(reason) = self.uncertainty {
            return Err(format!(
                "spell access requires its actual producer: {reason}"
            ));
        }
        Ok(self.value)
    }
    /// Acquired ASCII spell-command branch only, not a complete console parser
    /// or input route. Other commands are delegated without reading this word.
    /// The original mode-four rejection also precedes the word read/write.
    pub fn try_command(&mut self, command: &str, session_mode: u32) -> Result<Command, String> {
        if !command.is_ascii() || command.as_bytes().contains(&0) {
            return Err("spell command requires the acquired NUL-free ASCII profile".into());
        }
        if !command.eq_ignore_ascii_case("ineedspells") {
            return Ok(Command::Unmatched);
        }
        if session_mode == 4 {
            return Ok(Command::Denied);
        }
        let value = self.word()?;
        self.value = u32::from(value == 0);
        Ok(Command::Toggled)
    }
    /// Preserve the original lazy bypass read after physical/kind/selection
    /// gates; absence or uncertainty is never an invented disabled value.
    pub fn eligible(&self, payload: &[u8], physics: u32, selected: i32) -> Result<bool, String> {
        crate::delphi_item_query::eligible(payload, physics, selected, || self.word())
    }
    /// Call when an actual unported writer is reached. Mission retirement must
    /// retain this uncertainty along with the process field, not reset either.
    pub fn require_unbound_writer(&mut self, reason: &'static str) {
        self.uncertainty = Some(reason);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn inventory() -> Vec<u8> {
        let mut payload = vec![0; 4096];
        payload[0xd3c..0xd40].copy_from_slice(&0x17u32.to_le_bytes());
        payload[0xd40..0xd44].copy_from_slice(&1f32.to_le_bytes());
        payload
    }
    #[test]
    fn independent_process_word_changes_quantity_eligibility_without_changing_inventory() {
        let mut p = Process::start_process();
        let payload = inventory();
        assert!(!p.eligible(&payload, 0, 0).unwrap());
        assert_eq!(p.try_command("INEEDSPELLS", 0).unwrap(), Command::Toggled);
        assert!(p.eligible(&payload, 0, 0).unwrap());
        assert_eq!(p.try_command("ineedspells", 4).unwrap(), Command::Denied);
        assert_eq!(p.word().unwrap(), 1);
        assert_eq!(
            p.try_command("ineedspells ", 0).unwrap(),
            Command::Unmatched
        );
        assert_eq!(p.try_command("ineedspells", 0).unwrap(), Command::Toggled);
        assert!(!p.eligible(&payload, 0, 0).unwrap());
        assert_eq!(payload, inventory());
        assert!(p.try_command("ineedspells\0extra", 0).is_err());
        assert!(p.try_command("inéedspells", 0).is_err());
        assert_eq!(p.word().unwrap(), 0);
    }
    #[test]
    fn unbound_writer_stays_unknown_and_early_item_gates_do_not_read_it() {
        let mut p = Process::start_process();
        p.require_unbound_writer("unported console action");
        assert!(p.word().is_err());
        assert!(!p.eligible(&[], 0x40, i32::MIN).unwrap());
        let mut payload = inventory();
        assert!(p.eligible(&payload, 0, 0).is_err());
        payload[0xd3c..0xd40].copy_from_slice(&(-1i32).to_le_bytes());
        assert!(!p.eligible(&payload, 0, 0).unwrap());
        assert_eq!(p.try_command("ineedspells", 4).unwrap(), Command::Denied);
        assert!(p.try_command("ineedspells", 0).is_err());
        assert!(p.word().is_err());
    }
    #[test]
    #[ignore = "Requires private GIANTS_SPELL_ACCESS_CONTROL original command/eligibility observations; no console UI or mission-startup proof"]
    fn source_spell_access_matches_original_command_and_item_branch() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_SPELL_ACCESS_CONTROL").unwrap())
                .unwrap();
        let payload = inventory();
        let mut count = 0;
        for line in text.lines() {
            let parts = line.split_whitespace().collect::<Vec<_>>();
            assert_eq!(parts.len(), 8);
            let command = if parts[0] == "-" {
                String::new()
            } else {
                String::from_utf8(
                    (0..parts[0].len())
                        .step_by(2)
                        .map(|i| u8::from_str_radix(&parts[0][i..i + 2], 16).unwrap())
                        .collect(),
                )
                .unwrap()
            };
            let w = parts[1..]
                .iter()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            let mut p = Process {
                value: w[1],
                uncertainty: None,
            };
            let result = p.try_command(&command, w[0]).unwrap();
            assert_eq!(u32::from(result == Command::Toggled), w[4]);
            assert_eq!(p.word().unwrap(), w[5]);
            assert_eq!(u32::from(p.eligible(&payload, 0, 0).unwrap()), w[6]);
            count += 1;
        }
        assert!(count > 0);
    }
}
