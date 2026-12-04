//! Completion of the acquired ordinary Session component schedule. This is not
//! native initializer, full-world or gameplay readiness. Prototype PS2
//! `kabuto_move` remains an unknown parent navigation route.
use crate::resident_states::{Id, Session};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completed {
    owner: Id,
    number: u64,
    epoch: u32,
}
impl Completed {
    pub(crate) fn new(owner: Id, number: u64, epoch: u32) -> Self {
        Self {
            owner,
            number,
            epoch,
        }
    }
    pub fn owner(self) -> Id {
        self.owner
    }
    pub fn number(self) -> u64 {
        self.number
    }
    pub fn epoch(self) -> u32 {
        self.epoch
    }
    /// Valid until the next real history entry, owner retirement, failure or
    /// another animation epoch. The completed frame remains visible in between.
    pub fn current(self, session: &Session) -> bool {
        let Some(a) = session.get(self.owner) else {
            return false;
        };
        let Some(g) = session.kabuto_group(self.owner) else {
            return false;
        };
        a.class == 1
            && a.seed.storage.state() == 1
            && g.owner == self.owner
            && !g.cleaned_up()
            && g.geometry_transition_failure.is_none()
            && g.completed_frame == Some(self)
            && g.motion_history == Some(self.number)
            && g.primary_tail_completed == Some(self.number)
            && !g.primary_tail_running
            && a.mecc_animation_stamp == self.epoch
            && self.epoch != 0
            && a.construction_fields
                .as_ref()
                .is_some_and(|f| f.object_flags & 0x40008000 == 0 && a.channels == Some(f.channels))
            && session
                .specification(self.owner)
                .is_some_and(|s| std::sync::Arc::ptr_eq(s, &g.declared_class))
    }
}
