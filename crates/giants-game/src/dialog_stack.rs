//! Acquired PC dialog-level push/pop/reset and base-level predicate.
//! Prototype PS2 search routes `dialog_level_push`, `dialog_level_pop` and
//! `dialog_level_is_base` remain unknown correspondences. This is not camera
//! mode or camera force. Native clock/context consumers remain required.

/// Logical storage covering the observed operator index profile, not a claim
/// about the original C array declaration or a transferable memory layout.
pub const SLOT_SPAN: usize = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<K> {
    pub callback: K,
    pub parameter: u32,
    /// Opaque retained words; push writes all three to zero. Pop publishes the
    /// last word of the newly exposed record without inventing its meaning.
    pub retained: [u32; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    Overflow,
    Underflow,
    CallbackMismatch,
}
pub trait World {
    fn warning(&mut self, warning: Warning) -> Result<(), String>;
    fn reset_clock(&mut self) -> Result<(), String>;
    fn publish_context(&mut self, context: u32) -> Result<(), String>;
}
#[derive(Clone, Debug)]
pub struct Snapshot<K> {
    pub level: i32,
    pub slots: [Option<Entry<K>>; SLOT_SPAN],
}
pub struct State<K> {
    prefix: Snapshot<K>,
    failure: Option<String>,
}
impl<K: Copy + Eq> State<K> {
    /// Verified initial PC process level. Call once at process start, not as a
    /// missing-owner or mission-entry fallback. No record is manufactured before
    /// its actual push; this is not a native menu/mission initialization receipt.
    pub fn start_process() -> Self {
        Self {
            prefix: Snapshot {
                level: -1,
                slots: [None; SLOT_SPAN],
            },
            failure: None,
        }
    }
    /// Caller-owned source snapshot; missing records remain missing providers.
    pub fn from_snapshot(prefix: Snapshot<K>) -> Result<Self, String> {
        if !(-1..SLOT_SPAN as i32).contains(&prefix.level) {
            return Err("dialog level outside acquired index profile".into());
        }
        Ok(Self {
            prefix,
            failure: None,
        })
    }
    pub fn prefix(&self) -> Snapshot<K> {
        self.prefix.clone()
    }
    fn check(&self) -> Result<(), String> {
        if let Some(error) = &self.failure {
            return Err(format!("dialog producer is quarantined: {error}"));
        }
        Ok(())
    }
    pub fn level(&self) -> Result<i32, String> {
        self.check()?;
        Ok(self.prefix.level)
    }
    pub fn is_base(&self) -> Result<bool, String> {
        Ok(self.level()? == -1)
    }
    fn run(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        self.check()?;
        let result = operation(self);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    pub fn push(
        &mut self,
        callback: K,
        parameter: u32,
        world: &mut impl World,
    ) -> Result<(), String> {
        self.run(|s| {
            if s.prefix.level > 9 {
                world.warning(Warning::Overflow)?;
                s.prefix.level -= 1;
            }
            s.prefix.level += 1;
            s.prefix.slots[s.prefix.level as usize] = Some(Entry {
                callback,
                parameter,
                retained: [0; 3],
            });
            Ok(())
        })
    }
    pub fn pop(&mut self, callback: K, world: &mut impl World) -> Result<(), String> {
        self.run(|s| {
            if s.prefix.level < 0 {
                world.warning(Warning::Underflow)?;
                s.prefix.level = 0;
            } else if s.prefix.slots[s.prefix.level as usize]
                .ok_or("dialog current record has no source producer")?
                .callback
                != callback
            {
                world.warning(Warning::CallbackMismatch)?;
                return Ok(());
            }
            s.prefix.level -= 1;
            let context = if s.prefix.level >= 0 {
                s.prefix.slots[s.prefix.level as usize]
                    .ok_or("dialog exposed record has no source producer")?
                    .retained[2]
            } else {
                world.reset_clock()?;
                0
            };
            world.publish_context(context)
        })
    }
    /// Native reset changes the level only. Retained records survive; this
    /// does not recover an earlier failed clock/context producer.
    pub fn reset(&mut self) -> Result<(), String> {
        self.run(|s| {
            s.prefix.level = -1;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Sink {
        events: Vec<(u32, u32)>,
        fail_clock: bool,
    }
    impl World for Sink {
        fn warning(&mut self, warning: Warning) -> Result<(), String> {
            self.events.push((
                match warning {
                    Warning::Overflow => 0,
                    Warning::Underflow => 1,
                    Warning::CallbackMismatch => 2,
                },
                0,
            ));
            Ok(())
        }
        fn reset_clock(&mut self) -> Result<(), String> {
            self.events.push((3, 0));
            if self.fail_clock {
                Err("clock owner unavailable".into())
            } else {
                Ok(())
            }
        }
        fn publish_context(&mut self, context: u32) -> Result<(), String> {
            self.events.push((4, context));
            Ok(())
        }
    }
    #[test]
    fn last_pop_keeps_prefix_failure_and_refuses_replay_or_fake_empty_readiness() {
        let mut state = State::start_process();
        let mut sink = Sink::default();
        state.push(7, 9, &mut sink).unwrap();
        assert!(!state.is_base().unwrap());
        sink.fail_clock = true;
        assert!(state.pop(7, &mut sink).is_err());
        assert_eq!(state.prefix().level, -1);
        assert!(state.prefix().slots[0].is_some());
        assert!(state.is_base().is_err());
        assert!(state.pop(7, &mut sink).is_err());
        assert!(state.reset().is_err());
        assert_eq!(sink.events, [(3, 0)]);
    }
    #[test]
    fn unknown_current_or_exposed_records_cannot_be_default_contexts() {
        let mut state = State::from_snapshot(Snapshot {
            level: 0,
            slots: [None; SLOT_SPAN],
        })
        .unwrap();
        let mut sink = Sink::default();
        assert!(state.pop(1, &mut sink).is_err());
        assert_eq!(state.prefix().level, 0);
        assert!(sink.events.is_empty());
        let mut slots = [None; SLOT_SPAN];
        slots[1] = Some(Entry {
            callback: 2,
            parameter: 0,
            retained: [0; 3],
        });
        let mut state = State::from_snapshot(Snapshot { level: 1, slots }).unwrap();
        assert!(state.pop(2, &mut sink).is_err());
        assert_eq!(state.prefix().level, 0);
        assert!(state.is_base().is_err());
        assert!(sink.events.is_empty());
        let mut state = State::start_process();
        state.push(1, 0, &mut sink).unwrap();
        state.push(2, 0, &mut sink).unwrap();
        state.pop(1, &mut sink).unwrap();
        assert_eq!(state.level().unwrap(), 1);
        assert_eq!(sink.events, [(2, 0)]);
        state.reset().unwrap();
        assert!(state.is_base().unwrap());
        assert_eq!(state.prefix().slots[1].unwrap().callback, 2);
    }
    #[test]
    #[ignore = "Requires private GIANTS_DIALOG_STACK_CONTROL original operators with recording warning/clock/context boundaries; no GUI or world admission"]
    fn source_dialog_stack_matches_original_operator_effects() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_DIALOG_STACK_CONTROL").unwrap())
                .unwrap();
        let mut cases = 0;
        for line in text.lines() {
            let w = line
                .split_whitespace()
                .map(|v| u32::from_str_radix(v, 16).unwrap())
                .collect::<Vec<_>>();
            assert!(w.len() >= 117);
            let slots = std::array::from_fn(|i| {
                Some(Entry {
                    callback: w[2 + i * 5],
                    parameter: w[3 + i * 5],
                    retained: [w[4 + i * 5], w[5 + i * 5], w[6 + i * 5]],
                })
            });
            let mut s = State::from_snapshot(Snapshot {
                level: w[1] as i32,
                slots,
            })
            .unwrap();
            let mut sink = Sink::default();
            match w[0] {
                0 => s.push(w[57], w[58], &mut sink),
                1 => s.pop(w[57], &mut sink),
                2 => s.reset(),
                _ => panic!("unknown original operation"),
            }
            .unwrap();
            assert_eq!(s.level().unwrap() as u32, w[59]);
            assert_eq!(u32::from(s.is_base().unwrap()), w[60]);
            let stored = s
                .prefix()
                .slots
                .into_iter()
                .flat_map(|slot| {
                    let e = slot.unwrap();
                    [
                        e.callback,
                        e.parameter,
                        e.retained[0],
                        e.retained[1],
                        e.retained[2],
                    ]
                })
                .collect::<Vec<_>>();
            assert_eq!(stored, w[61..116]);
            assert_eq!(w.len(), 117 + w[116] as usize * 2);
            assert_eq!(
                sink.events
                    .iter()
                    .flat_map(|&(a, b)| [a, b])
                    .collect::<Vec<_>>(),
                w[117..]
            );
            cases += 1;
        }
        assert!(cases > 0);
    }
}
