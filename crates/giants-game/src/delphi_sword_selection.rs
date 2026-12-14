//! Acquired grounded living sword swing secondary (prototype PS2
//! `reaper_animselect` sword branch, read on the pinned PC build). Airborne
//! swings, target-movement strikes (mode 7) and the caller's frame scheduling
//! remain separate.
use crate::{
    animation_channels::Request,
    delphi_locomotion::{Selection, State},
};

/// Sword-column animation slots, named by their acquired mode word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clips {
    /// Swing entered from any mode outside 20..27.
    pub m31: u8,
    /// Swing while the forward rate word is nonzero, inside 20..27.
    pub m26: u8,
    /// Swing while the forward rate word is zero, inside 20..27.
    pub m22: u8,
    /// Mode entered when a swing with zero forward rate completes.
    pub m21: u8,
    /// Mode entered when a swing with nonzero forward rate completes.
    pub m25: u8,
}
impl Clips {
    pub(crate) fn slots(self) -> impl Iterator<Item = u8> {
        [self.m31, self.m26, self.m22, self.m21, self.m25].into_iter()
    }
    fn slot(self, mode: i32) -> Result<u8, String> {
        Ok(match mode {
            31 => self.m31,
            26 => self.m26,
            22 => self.m22,
            21 => self.m21,
            25 => self.m25,
            _ => return Err("Delphi grounded sword mode outside its acquired set".into()),
        })
    }
}

pub struct Outcome {
    pub selection: Selection,
    /// The completed swing's store to the attack counter (payload word +4).
    pub reset_attack_serial: bool,
}

/// Enter the active swing (`controls & 0x200 != 0`) of a grounded, living,
/// dry owner holding the sword (weapon index 0). `wrapped` is the primary
/// channel's completed-clip flag.
pub fn select(s: State, clips: Clips) -> Result<Outcome, String> {
    if s.controls & 0x200 == 0
        || s.controls & 0x100 != 0
        || s.controls & 0x10000020 != 0
        || s.physics & 0x40 != 0
        || s.active & 0x8000000 != 0
        || ![s.scale, s.damage, s.maximum_damage, s.model[1]]
            .into_iter()
            .all(f32::is_finite)
        || s.scale <= 0.
        || s.damage < 0.
        || s.damage >= s.maximum_damage
        || clips.slots().any(|slot| slot >= 254)
    {
        return Err("Delphi grounded sword swing outside the acquired living dry profile".into());
    }
    let moving = s.model[1] != 0.;
    let swing = if (20..=27).contains(&s.mode) {
        if moving { 26 } else { 22 }
    } else {
        31
    };
    let mut controls = s.controls & !0x400;
    let mut reset_attack_serial = false;
    let mode = if swing == s.mode {
        if !s.wrapped {
            // The swing clip is running: the acquired branch keeps everything.
            return Ok(Outcome {
                selection: Selection {
                    mode: s.mode,
                    internal: s.internal & !0x110,
                    controls,
                    request: None,
                },
                reset_attack_serial,
            });
        }
        reset_attack_serial = true;
        controls &= !0x200;
        if moving { 25 } else { 21 }
    } else {
        swing
    };
    let slot = clips.slot(mode)?;
    let request = (u32::from(slot) != s.clip).then_some(Request {
        slot,
        flags: 0x20,
        speed_source: 0,
        reference_speed: 0.,
        blend_seconds: f32::from_bits(0x3e2aaaab),
    });
    Ok(Outcome {
        selection: Selection {
            mode: if request.is_some() { mode } else { s.mode },
            internal: s.internal & !0x110,
            controls,
            request,
        },
        reset_attack_serial,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clips() -> Clips {
        Clips {
            m31: 68,
            m26: 48,
            m22: 45,
            m21: 44,
            m25: 47,
        }
    }
    fn state() -> State {
        State {
            mode: 0,
            internal: 0,
            active: 0x80000,
            controls: 0x600,
            physics: 2,
            clip: 11,
            wrapped: false,
            model: [0.; 4],
            velocity: [0.; 3],
            previous_velocity: [0.; 3],
            position_z: 0.,
            floor: 0.,
            offset: 0.,
            scale: 1.,
            damage: 0.,
            maximum_damage: 250.,
        }
    }

    #[test]
    fn idle_enters_the_standing_swing_and_drops_the_hit_bit() {
        let out = select(state(), clips()).unwrap();
        assert!(!out.reset_attack_serial);
        assert_eq!(out.selection.mode, 31);
        assert_eq!(out.selection.controls, 0x200);
        let request = out.selection.request.unwrap();
        assert_eq!((request.slot, request.flags), (68, 0x20));
    }

    #[test]
    fn a_running_swing_holds_then_releases_when_its_clip_wraps() {
        let clips = clips();
        let running = State {
            mode: 31,
            clip: 68,
            ..state()
        };
        let held = select(running, clips).unwrap();
        assert!(held.selection.request.is_none());
        assert!(!held.reset_attack_serial);
        assert_eq!(held.selection.controls, 0x200);

        let done = select(
            State {
                wrapped: true,
                ..running
            },
            clips,
        )
        .unwrap();
        assert!(done.reset_attack_serial);
        assert_eq!(done.selection.controls, 0);
        assert_eq!(done.selection.mode, 21);
        assert_eq!(done.selection.request.unwrap().slot, 44);

        let done_moving = select(
            State {
                wrapped: true,
                model: [0., 1., 0., 0.],
                ..running
            },
            clips,
        )
        .unwrap();
        assert_eq!(done_moving.selection.mode, 25);
        assert_eq!(done_moving.selection.request.unwrap().slot, 47);
    }

    #[test]
    fn inside_the_swing_modes_the_forward_rate_word_picks_the_variant() {
        let clips = clips();
        for (forward, mode, slot) in [(0., 22, 45), (1., 26, 48), (-1., 26, 48)] {
            let out = select(
                State {
                    mode: 23,
                    model: [0., forward, 0., 0.],
                    ..state()
                },
                clips,
            )
            .unwrap();
            assert_eq!(
                (out.selection.mode, out.selection.request.unwrap().slot),
                (mode, slot)
            );
        }
    }

    #[test]
    fn other_gates_refuse() {
        let clips = clips();
        for changed in [
            State {
                controls: 0,
                ..state()
            },
            State {
                controls: 0x300,
                ..state()
            },
            State {
                physics: 0x40,
                ..state()
            },
            State {
                active: 0x8000000,
                ..state()
            },
            State {
                damage: 250.,
                ..state()
            },
        ] {
            assert!(select(changed, clips).is_err());
        }
        assert!(select(state(), Clips { m31: 254, ..clips }).is_err());
    }
}
