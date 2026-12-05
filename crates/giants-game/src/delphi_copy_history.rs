//! Physical-tail sampling for the owned Delphi copies. This does not activate
//! target movement or schedule copy/held rendering and animation callbacks.
//! Prototype PS2 `reaper_walkrun_go` remains an unknown navigation route, not
//! an attribution of this PC contract or a source of prototype memory layouts.
use crate::animation_channels::{self, Blending, Channels, Request};

pub struct History {
    pub entries: [[u32; 10]; 80],
    pub current: usize,
}
impl History {
    /// Read only the acquired PC owner's history, after its physical pass.
    pub fn from_payload(payload: &[u8]) -> Result<Self, String> {
        if payload.len() != 4096 {
            return Err("Delphi copy history requires the acquired owner payload".into());
        }
        let word = crate::delphi_physical::word;
        let current = word(payload, 0x68) as usize;
        if current >= 80 {
            return Err("Delphi copy history index outside its owned ring".into());
        }
        Ok(Self {
            entries: std::array::from_fn(|i| {
                std::array::from_fn(|j| word(payload, 0x6c + i * 40 + j * 4))
            }),
            current,
        })
    }
}
pub struct State {
    pub position: [f32; 3],
    pub heading: f32,
    pub channels: Channels,
    pub flags: u32,
    /// Actual resolved held object's flags; absence is distinct from a fake child.
    pub held_flags: Option<u32>,
}
pub struct Input {
    pub index: u32,
    pub delay: f32,
    /// Actual active-movement/equipment gate, combined with the independently
    /// evaluated owner/display predicate. No view mode or global producer is inferred.
    pub visible: bool,
    pub blending: Blending,
}
fn hide(state: &mut State) {
    state.flags |= 0x40000000;
    if let Some(flags) = &mut state.held_flags {
        *flags |= 0x40000000;
    }
}
/// Apply source-ordered pose/channel writes. A successful visible sample does
/// not reveal its held actor; that actor has its own update. Refusals retain
/// completed prefixes and must quarantine the enclosing pass against replay.
pub fn advance(state: &mut State, h: &History, input: Input) -> Result<(), String> {
    if !input.visible {
        hide(state);
        return Ok(());
    }
    if h.current >= 80 || input.index >= 64 || !input.delay.is_finite() || input.delay < 0. {
        return Err("Delphi copy sampling outside its acquired finite profile".into());
    }
    let scalar = |i: usize, j: usize| f64::from(f32::from_bits(h.entries[i][j]));
    // The delay product is stored before subtraction; the target time remains
    // wide throughout the ring search and fraction calculation.
    let delay = ((f64::from(input.index) + 1.) * f64::from(input.delay)) as f32;
    let time = scalar(h.current, 9) - f64::from(delay);
    if !time.is_finite() {
        return Err("Delphi copy history has a nonfinite target time".into());
    }
    let mut upper = h.current;
    let lower = loop {
        let previous = if upper == 0 { 79 } else { upper - 1 };
        if previous == h.current {
            hide(state);
            return Ok(());
        }
        let previous_time = scalar(previous, 9);
        if !previous_time.is_finite() {
            return Err("Delphi copy history has a nonfinite sample time".into());
        }
        if time >= previous_time {
            break previous;
        }
        upper = previous;
    };
    let interval = scalar(upper, 9) - scalar(lower, 9);
    if !interval.is_finite() || interval <= 0. {
        return Err("Delphi copy interpolation requires a positive sample interval".into());
    }
    let fraction = ((time - scalar(lower, 9)) / interval) as f32;
    let complement = (1. - f64::from(fraction)) as f32;
    let mix = |a: f64, b: f64| f64::from(complement) * a + f64::from(fraction) * b;
    if !(0..4).all(|j| scalar(lower, j).is_finite() && scalar(upper, j).is_finite()) {
        return Err("Delphi copy history has a nonfinite pose".into());
    }
    state.position = std::array::from_fn(|j| mix(scalar(lower, j), scalar(upper, j)) as f32);
    let (a, b) = (scalar(lower, 3), scalar(upper, 3));
    let heading = if (a - b).abs() <= 180. {
        mix(a, b)
    } else {
        let value = mix(
            if a < 180. { a + 360. } else { a },
            if b < 180. { b + 360. } else { b },
        );
        if value >= 360. { value - 360. } else { value }
    };
    state.heading = heading as f32;
    let slot = h.entries[upper][4];
    if slot != 254 {
        let slot = u8::try_from(slot).map_err(|_| "Delphi copy animation slot outside table")?;
        animation_channels::select_primary(
            &mut state.channels,
            Request {
                slot,
                flags: 4,
                speed_source: 0,
                reference_speed: 0.,
                blend_seconds: 0.,
            },
            input.blending,
        )?;
        if !(5..7).all(|j| scalar(lower, j).is_finite() && scalar(upper, j).is_finite()) {
            return Err("Delphi copy history has a nonfinite animation clock".into());
        }
        let same = h.entries[lower][4] == h.entries[upper][4];
        state.channels[0][1] = (if same {
            mix(scalar(lower, 5), scalar(upper, 5))
        } else {
            f64::from(fraction) * scalar(upper, 5)
        } as f32)
            .to_bits();
        let weight = if same {
            mix(scalar(lower, 6), scalar(upper, 6))
        } else {
            scalar(upper, 6)
        };
        if same {
            state.channels[0][7] = (weight as f32).to_bits();
        } else if weight <= 0. {
            state.channels[0][7] = 0;
        }
        if weight > 0. {
            state.channels[2] = state.channels[0];
            state.channels[2][0] = h.entries[upper][7];
            state.channels[2][1] = h.entries[upper][8];
            if !same {
                state.channels[0][7] =
                    ((f64::from(fraction) * weight + f64::from(complement)) as f32).to_bits();
            }
        }
    }
    state.flags &= !0x40000000;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (State, History, Input) {
        let mut entries = [[0; 10]; 80];
        for (i, entry) in entries.iter_mut().enumerate() {
            *entry = [0, 0, 0, 0, 254, 0, 0, 254, 0, (i as f32).to_bits()];
        }
        (
            State {
                position: [9.; 3],
                heading: 13.,
                channels: [[0; 9]; 4],
                flags: 0x40000001,
                held_flags: Some(0x40000002),
            },
            History {
                entries,
                current: 79,
            },
            Input {
                index: 0,
                delay: 0.5,
                visible: true,
                blending: Blending::Enabled,
            },
        )
    }
    #[test]
    fn heading_wrap_and_changed_clip_retain_the_held_visibility_owner() {
        let (mut state, mut h, input) = fixture();
        h.entries[78][3] = 350f32.to_bits();
        h.entries[79][3] = 10f32.to_bits();
        h.entries[78][4] = 1;
        h.entries[79][4] = 2;
        h.entries[79][5] = 0.8f32.to_bits();
        h.entries[79][6] = 0.25f32.to_bits();
        h.entries[79][7] = 7;
        h.entries[79][8] = 0.3f32.to_bits();
        advance(&mut state, &h, input).unwrap();
        assert_eq!(state.heading, 0.);
        assert_eq!(state.flags, 1);
        assert_eq!(state.held_flags, Some(0x40000002));
        assert_eq!(state.channels[0][0], 2);
        assert_eq!(f32::from_bits(state.channels[0][1]), 0.4);
        assert_eq!(f32::from_bits(state.channels[0][7]), 0.625);
        assert_eq!(
            (state.channels[2][0], state.channels[2][1]),
            (7, 0.3f32.to_bits())
        );
        assert_eq!(state.channels[2][7], 0);
    }
    #[test]
    fn unavailable_history_hides_both_but_late_selection_refusal_keeps_pose_prefix() {
        let (mut state, mut h, mut input) = fixture();
        input.delay = 80.;
        advance(&mut state, &h, input).unwrap();
        assert_eq!(state.position, [9.; 3]);
        assert_eq!(state.held_flags, Some(0x40000002));
        input = Input {
            index: 0,
            delay: 0.5,
            visible: true,
            blending: Blending::Disabled,
        };
        h.entries[78][0] = 2f32.to_bits();
        h.entries[79][0] = 4f32.to_bits();
        h.entries[79][4] = 255;
        assert!(advance(&mut state, &h, input).is_err());
        assert_eq!(state.position, [3., 0., 0.]);
        assert_eq!(state.flags, 0x40000001);
        assert_eq!(state.held_flags, Some(0x40000002));
    }
}
