//! Sword target-movement secondary selection. Readiness, physical/reserve,
//! strike/hit services and full controller scheduling remain separate.
//! Prototype PS2 `reaper_walkrun_go` is an unknown navigation route to the
//! surrounding controller, not an identification or ABI for this PC selector.
use crate::{
    animation_channels::Request,
    delphi_locomotion::{Selection, State},
};

#[derive(Clone, Copy, Debug)]
pub struct Clips {
    pub movement: u8,
    pub strike: u8,
}
impl Clips {
    pub(crate) fn slots(self) -> impl Iterator<Item = u8> {
        [self.movement, self.strike].into_iter()
    }
}
pub struct Outcome {
    pub selection: Selection,
    /// Actual completed-strike branch's serial store. This is not a hit,
    /// damage, attack notification or a successful strike-body acknowledgement.
    pub reset_attack_serial: bool,
}
/// Acquired living, unparented dry sword target branch. The caller must admit
/// actual equipment/context ownership before this kernel. No random draw or
/// world service is required by this branch. Existing mapped clips can retain
/// the old mode while the completed-strike control/serial effects still apply.
pub fn select(s: State, clips: Clips) -> Result<Outcome, String> {
    if s.controls & 0x100 == 0
        || s.controls & 0x10000020 != 0
        || s.internal & 0x20 != 0
        || s.physics & 0x40 != 0
        || ![s.scale, s.damage, s.maximum_damage]
            .into_iter()
            .all(f32::is_finite)
        || s.scale <= 0.
        || s.damage < 0.
        || s.damage >= s.maximum_damage
        || clips.slots().any(|slot| slot >= 254)
    {
        return Err("Delphi target selection outside the acquired living dry sword branch".into());
    }
    let reset_attack_serial = s.controls & 0x200 != 0 && s.mode == 7 && s.wrapped;
    let strike = s.controls & 0x200 != 0 && !reset_attack_serial;
    let (mode, slot) = if strike {
        (7, clips.strike)
    } else {
        (6, clips.movement)
    };
    let controls = (s.controls & !0x4000000)
        & if reset_attack_serial {
            !0x200
        } else {
            u32::MAX
        };
    let request = (u32::from(slot) != s.clip).then_some(Request {
        slot,
        flags: if strike { 0x20 } else { 0x21 },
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
    #[test]
    fn a_shared_clip_keeps_the_mode_but_still_retires_completed_strike_bookkeeping() {
        let s = State {
            mode: 7,
            internal: 0x110,
            active: 0,
            controls: 0x4000300,
            physics: 0,
            clip: 11,
            wrapped: true,
            model: [0.; 4],
            velocity: [0.; 3],
            previous_velocity: [0.; 3],
            position_z: 0.,
            floor: 0.,
            offset: 0.,
            scale: 1.,
            damage: 0.,
            maximum_damage: 100.,
        };
        let result = select(
            s,
            Clips {
                movement: 11,
                strike: 12,
            },
        )
        .unwrap();
        assert!(result.reset_attack_serial);
        assert!(result.selection.request.is_none());
        assert_eq!(result.selection.mode, 7);
        assert_eq!(result.selection.controls, 0x100);
        assert_eq!(result.selection.internal, 0);
        assert!(
            select(
                State { physics: 0x40, ..s },
                Clips {
                    movement: 11,
                    strike: 12
                }
            )
            .is_err()
        );
    }
}
