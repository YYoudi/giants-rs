//! Distinct action2 primary phases. Mode85 returns before the ordinary tail;
//! initial mode0 and mode86 retain their actual common perception/class tail.
use super::*;

impl<K: Copy + Ord, E: Copy> Machine<K, E> {
    pub fn advance_guard(
        &mut self,
        input: FrameInput<'_, K>,
        parameters: crate::ripper_guard::Parameters,
        random: &mut Random,
        services: &mut impl Services<K, E>,
    ) -> Result<Outcome, String> {
        if self.failed.is_some() || self.completed {
            return Err("guard primary already consumed or failed".into());
        }
        let original = &self.state;
        if original.entry.class != 73 || original.entry.action != 2 {
            return Err("guard caller requires its source class73/action2".into());
        }
        if matches!(original.entry.mode, 0 | 86) {
            return self.advance_inner(
                input.context,
                input.frame,
                input.range,
                Branch::GuardTail,
                random,
                services,
            );
        }
        if original.entry.mode != 85
            || original.entry.flags != original.steering.flags
            || original.entry.position.map(f32::to_bits)
                != original.steering.position.map(f32::to_bits)
            || original.entry.packed
                != u32::from_le_bytes(original.steering.commands[..4].try_into().unwrap())
        {
            return Err("guard current primary views disagree".into());
        }
        let next = crate::ripper_guard::advance(
            crate::ripper_guard::State {
                entry: original.entry,
                heading: original.steering.heading,
                timer: original.timer,
                target: original.retaliation,
            },
            input.context,
            parameters,
            input.frame,
            random,
        )?;
        if let Some(next) = next {
            self.state.entry = next.entry;
            self.state.steering.heading = next.heading;
            self.state.steering.flags = next.entry.flags;
            self.state.steering.commands[..4].copy_from_slice(&next.entry.packed.to_le_bytes());
            self.state.timer = next.timer;
            self.state.retaliation = next.target;
            self.completed = true;
            Ok(Outcome::CompletedGuard)
        } else {
            self.completed = true;
            Ok(Outcome::Skipped)
        }
    }
}
