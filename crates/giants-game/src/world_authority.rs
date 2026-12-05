//! Shared PC authority and notification guards. Prototype PS2 attribution remains
//! unknown. Offline authority is granted while notification is suppressed. The
//! network branch requires the actual peer table and actor owner word; this
//! supplies no transport or conversion from a Session serial to network identity.

/// Supplied immutable source context for the acquired notification guard.
/// This models eligibility only, not peers, messages or a network connection.
pub struct Context<'a> {
    pub session_mode: u32,
    pub peer_ids: &'a [u32],
    pub local_peer: u32,
    pub owner_word: u32,
}
impl Context<'_> {
    /// The common single-player application has no network world. Peer fields
    /// are deliberately unread in this profile, not fabricated network owners.
    pub const fn offline() -> Self {
        Self {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: 0,
        }
    }

    pub fn authority(&self) -> Result<bool, &'static str> {
        if self.session_mode != 4 {
            Ok(true)
        } else {
            self.eligible()
        }
    }

    pub fn eligible(&self) -> Result<bool, &'static str> {
        if self.session_mode != 4 {
            return Ok(false);
        }
        let count = i32::try_from(self.peer_ids.len())
            .map_err(|_| "notification peer count outside acquired signed profile")?;
        let slot = self
            .peer_ids
            .iter()
            .position(|&peer| peer == self.local_peer)
            .map(|i| i as i32)
            .unwrap_or(count - 1);
        // The source tests only the low byte of the XOR, including fallback -1.
        Ok(self.owner_word as u8 == slot as u8)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_authority_and_notification_differ_without_network_ownership() {
        let offline = Context::offline();
        assert!(offline.authority().unwrap());
        assert!(!offline.eligible().unwrap());
        // Unread peer fields cannot change either offline result.
        let poisoned = Context {
            session_mode: u32::MAX,
            peer_ids: &[88, 88],
            local_peer: 91,
            owner_word: u32::MAX,
        };
        assert!(poisoned.authority().unwrap());
        assert!(!poisoned.eligible().unwrap());
        let network = Context {
            session_mode: 4,
            ..poisoned
        };
        assert_eq!(network.authority(), network.eligible());
    }
}
