//! Debug reference frame reset, first frame and initialized updates.
//! Mode producers and the live OS clock are deliberately supplied by the caller.
use crate::arithmetic::Precision;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub warmup: i32,
    pub last_ms: u32,
    pub deadline_ms: u32,
    pub virtual_ms: u32,
    pub seconds: f32,
    pub smoothed_seconds: f32,
    pub elapsed_seconds: f32,
    pub blend: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Modes {
    pub synthetic: bool,
    pub slow: bool,
    pub fixed: bool,
    pub scale: f32,
}

/// Reset the measured smoothing state. The enclosing owner retains the last,
/// virtual and deadline counters. OS-origin selection remains with the caller.
pub fn initialize(mut s: State, slow: bool, elapsed_ms: u32, precision: Precision) -> State {
    s.warmup = 0;
    s.blend = 0.;
    s.smoothed_seconds = 0.025;
    s.seconds = if slow { 0.25 } else { 0.025 };
    s.elapsed_seconds = precision.round(f64::from(elapsed_ms) * f64::from(0.001_f32)) as f32;
    s
}

/// First frame consumes two distinct clock observations. Synthetic selection
/// changes the first observation only; initialization still reads the real clock.
/// A zero selected timestamp stays zero and enters this branch again next frame.
pub fn first_frame(
    s: State,
    m: Modes,
    elapsed_ms: u32,
    initialization_elapsed_ms: u32,
    precision: Precision,
) -> Result<State, &'static str> {
    if s.last_ms != 0 {
        return Err("first frame requires an uninitialized timestamp");
    }
    let selected = if m.synthetic {
        s.virtual_ms.wrapping_add(50)
    } else {
        elapsed_ms
    };
    let mut result = initialize(s, m.slow, initialization_elapsed_ms, precision);
    result.last_ms = selected;
    result.deadline_ms = selected.wrapping_add(25);
    Ok(result)
}

/// Debug input block selects the global scale before frame timing.
/// These are native input words, not portable key codes or user bindings.
pub fn debug_input_scale(enabled: bool, held: u32, modifiers: u32) -> f32 {
    if !enabled || modifiers & ((1 << 22) | (1 << 10)) != 0 {
        1.
    } else if held & (1 << 12) != 0 {
        6.
    } else if held & (1 << 13) != 0 {
        16.
    } else {
        1.
    }
}

/// `elapsed_ms` is the wrapping OS counter minus its native origin.
/// The native last==0 initialization branch is outside this function's scope.
pub fn advance(
    mut s: State,
    m: Modes,
    elapsed_ms: u32,
    precision: Precision,
) -> Result<State, &'static str> {
    if s.last_ms == 0 {
        return Err("frame clock requires initialized nonzero timestamp");
    }
    if ![s.smoothed_seconds, s.blend, m.scale]
        .into_iter()
        .all(f32::is_finite)
        || !(0. ..=0.75).contains(&s.blend)
        || m.scale < 0.
    {
        return Err("frame clock outside finite measured profile");
    }
    let r = |v| precision.round(v);
    let ms = if m.synthetic {
        s.virtual_ms.wrapping_add(50)
    } else {
        elapsed_ms
    };
    let milliseconds = f64::from(0.001_f32);
    s.elapsed_seconds = r(f64::from(ms) * milliseconds) as f32;
    let previous = s.last_ms.min(ms);
    let mut delta = r(f64::from(ms - previous) * milliseconds);
    if s.warmup <= 5 {
        s.warmup = s.warmup.wrapping_add(1);
    } else {
        delta = r(r(r(1. - f64::from(s.blend)) * delta)
            + r(f64::from(s.smoothed_seconds) * f64::from(s.blend)));
        if s.blend < 0.75 {
            s.blend = r(f64::from(s.blend) + f64::from(0.15_f32)).min(0.75) as f32;
        }
    }
    // Native FST stores smooth but keeps the wide result for the final scale.
    s.smoothed_seconds = delta as f32;
    if m.fixed {
        delta = f64::from(0.025_f32);
    }
    if m.slow {
        delta = r(delta * f64::from(0.1_f32));
    }
    s.seconds = r(f64::from(m.scale) * delta) as f32;
    if !m.slow && !m.fixed && s.seconds > 0.25 {
        s.seconds = 0.25;
    }
    s.last_ms = ms;
    s.virtual_ms = ms;
    s.deadline_ms = ms.wrapping_add(25);
    Ok(s)
}

/// Required actual counter boundary. Each call is a distinct observation;
/// implementations must not manufacture a successful missing clock.
pub trait Counter {
    fn milliseconds(&mut self) -> Result<u32, String>;
}
/// Process-owned origin and the acquired shared clock words. Prototype PS2
/// clock/time searches retain unknown attribution; no prototype ABI is used.
pub struct Process {
    state: State,
    origin_ms: u32,
    precision: Precision,
    failure: Option<String>,
}
impl Process {
    /// Independently checked loader state, before game initialization. This is
    /// not a complete native startup or a mode-provider acknowledgement.
    pub fn start_process(precision: Precision) -> Self {
        Self::from_snapshot(
            State {
                warmup: 0,
                last_ms: 0,
                deadline_ms: 0,
                virtual_ms: 0,
                seconds: 0.,
                smoothed_seconds: 0.,
                elapsed_seconds: 0.,
                blend: 0.,
            },
            u32::MAX,
            precision,
        )
    }
    pub fn from_snapshot(state: State, origin_ms: u32, precision: Precision) -> Self {
        Self {
            state,
            origin_ms,
            precision,
            failure: None,
        }
    }
    pub fn prefix(&self) -> (State, u32) {
        (self.state, self.origin_ms)
    }
    pub fn current(&self) -> Result<State, String> {
        self.check()?;
        Ok(self.state)
    }
    fn check(&self) -> Result<(), String> {
        if let Some(error) = &self.failure {
            return Err(format!("process clock quarantined: {error}"));
        }
        Ok(())
    }
    fn elapsed(&mut self, clock: &mut impl Counter) -> Result<u32, String> {
        if self.origin_ms == u32::MAX {
            self.origin_ms = clock.milliseconds()?;
        }
        Ok(clock.milliseconds()?.wrapping_sub(self.origin_ms))
    }
    fn reset_inner(&mut self, slow: bool, clock: &mut impl Counter) -> Result<(), String> {
        self.state.blend = 0.;
        self.state.smoothed_seconds = 0.025;
        self.state.seconds = if slow { 0.25 } else { 0.025 };
        let elapsed = self.elapsed(clock)?;
        self.state.warmup = 0;
        self.state.elapsed_seconds =
            self.precision
                .round(f64::from(elapsed) * f64::from(0.001_f32)) as f32;
        Ok(())
    }
    fn run(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<State, String> {
        self.check()?;
        let result = operation(self);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result.map(|()| self.state)
    }
    /// Reset the same state consumed by frame updates. Last/virtual/deadline
    /// counters survive. Failed counter observations retain completed writes.
    pub fn reset(&mut self, slow: bool, clock: &mut impl Counter) -> Result<State, String> {
        self.run(|s| s.reset_inner(slow, clock))
    }
    pub fn sample(&mut self, modes: Modes, clock: &mut impl Counter) -> Result<State, String> {
        self.run(|s| {
            let selected = if modes.synthetic {
                s.state.virtual_ms.wrapping_add(50)
            } else {
                s.elapsed(clock)?
            };
            s.state.elapsed_seconds =
                s.precision
                    .round(f64::from(selected) * f64::from(0.001_f32)) as f32;
            if s.state.last_ms == 0 {
                s.reset_inner(modes.slow, clock)?;
                s.state.last_ms = selected;
                s.state.deadline_ms = selected.wrapping_add(25);
            } else {
                s.state = advance(s.state, modes, selected, s.precision).map_err(str::to_owned)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires GIANTS_PROCESS_CLOCK_CONTROL; original clock bodies with supplied OS observations"]
    fn original_process_reset_and_frame_samples_match_distinct_counter_reads() {
        struct Reads {
            values: std::collections::VecDeque<u32>,
        }
        impl Counter for Reads {
            fn milliseconds(&mut self) -> Result<u32, String> {
                self.values
                    .pop_front()
                    .ok_or("clock observation absent".into())
            }
        }
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_PROCESS_CLOCK_CONTROL").unwrap())
                .unwrap();
        let mut programs = 0;
        for line in text.lines() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|x| u32::from_str_radix(x, 16).unwrap())
                .collect();
            let state = State {
                warmup: w[0] as i32,
                last_ms: w[1],
                deadline_ms: w[2],
                virtual_ms: w[3],
                seconds: f32::from_bits(w[4]),
                smoothed_seconds: f32::from_bits(w[5]),
                elapsed_seconds: f32::from_bits(w[6]),
                blend: f32::from_bits(w[7]),
            };
            let mut process = Process::from_snapshot(
                state,
                w[8],
                if w[9] == 24 {
                    Precision::Single24
                } else {
                    Precision::Double53
                },
            );
            let mut at = 10;
            for _ in 0..8 {
                let mut reads = Reads {
                    values: w[at + 5..at + 13].iter().copied().collect(),
                };
                if w[at] != 0 {
                    process.reset(w[at + 2] != 0, &mut reads).unwrap();
                } else {
                    process
                        .sample(
                            Modes {
                                synthetic: w[at + 1] != 0,
                                slow: w[at + 2] != 0,
                                fixed: w[at + 3] != 0,
                                scale: f32::from_bits(w[at + 4]),
                            },
                            &mut reads,
                        )
                        .unwrap();
                }
                let (s, origin) = process.prefix();
                let actual = [
                    s.warmup as u32,
                    s.last_ms,
                    s.deadline_ms,
                    s.virtual_ms,
                    s.seconds.to_bits(),
                    s.smoothed_seconds.to_bits(),
                    s.elapsed_seconds.to_bits(),
                    s.blend.to_bits(),
                    origin,
                ];
                assert_eq!(actual, w[at + 13..at + 22], "program {programs} input {at}");
                assert_eq!(8 - reads.values.len(), w[at + 22] as usize);
                at += 23;
            }
            assert_eq!(at, w.len());
            programs += 1;
        }
        assert_eq!(programs, 64);
    }
    #[test]
    fn failed_clock_reset_retains_origin_and_early_writes_without_replay() {
        struct Reads {
            calls: usize,
        }
        impl Counter for Reads {
            fn milliseconds(&mut self) -> Result<u32, String> {
                self.calls += 1;
                if self.calls == 1 {
                    Ok(42)
                } else {
                    Err("required counter unavailable".into())
                }
            }
        }
        let initial = State {
            warmup: 7,
            last_ms: 91,
            deadline_ms: 93,
            virtual_ms: 95,
            seconds: 9.,
            smoothed_seconds: 8.,
            elapsed_seconds: 7.,
            blend: 0.6,
        };
        let mut process = Process::from_snapshot(initial, u32::MAX, Precision::Double53);
        let mut reads = Reads { calls: 0 };
        assert!(process.reset(true, &mut reads).is_err());
        let (prefix, origin) = process.prefix();
        assert_eq!(
            (
                origin,
                prefix.warmup,
                prefix.last_ms,
                prefix.deadline_ms,
                prefix.virtual_ms
            ),
            (42, 7, 91, 93, 95)
        );
        assert_eq!(
            (
                prefix.seconds,
                prefix.smoothed_seconds,
                prefix.blend,
                prefix.elapsed_seconds
            ),
            (0.25, 0.025, 0., 7.)
        );
        assert!(process.current().is_err());
        assert!(process.reset(false, &mut reads).is_err());
        assert_eq!(reads.calls, 2);
    }
    #[test]
    fn first_frame_keeps_separate_real_and_synthetic_observations() {
        let s = State {
            warmup: 99,
            last_ms: 0,
            deadline_ms: 9,
            virtual_ms: u32::MAX - 20,
            seconds: 10.,
            smoothed_seconds: 20.,
            elapsed_seconds: 30.,
            blend: 0.75,
        };
        let m = Modes {
            synthetic: true,
            slow: true,
            fixed: true,
            scale: 16.,
        };
        let out = first_frame(s, m, 400, 900, Precision::Double53).unwrap();
        assert_eq!(out.last_ms, 29);
        assert_eq!(out.deadline_ms, 54);
        assert_eq!(out.virtual_ms, s.virtual_ms);
        assert_eq!(
            (out.seconds, out.smoothed_seconds, out.blend, out.warmup),
            (0.25, 0.025, 0., 0)
        );
        assert_eq!(out.elapsed_seconds, (900. * f64::from(0.001_f32)) as f32);
        assert!(first_frame(out, m, 401, 901, Precision::Double53).is_err());
        let zero = first_frame(
            s,
            Modes {
                synthetic: false,
                ..m
            },
            0,
            1,
            Precision::Double53,
        )
        .unwrap();
        assert_eq!(zero.last_ms, 0);
        assert!(first_frame(zero, m, 0, 2, Precision::Double53).is_ok());
    }
}
