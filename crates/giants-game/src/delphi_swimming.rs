//! Ordinary living sword swimming secondary. The prototype PS2
//! `reaper_walkrun_go` name remains an unknown navigation route, not a PC
//! identity or an imported signature. Turbo, water jump, equipment switching,
//! active context retirement and the complete primary remain separate.
use crate::{
    animation_channels::Request,
    delphi_locomotion::{Selection, State},
};

#[derive(Clone, Copy, Debug)]
pub struct Clips {
    pub forward: u8,
    pub idle: u8,
    pub side: [u8; 2],
    pub backward: u8,
}
impl Clips {
    pub(crate) fn slots(self) -> impl Iterator<Item = u8> {
        [
            self.forward,
            self.idle,
            self.side[0],
            self.side[1],
            self.backward,
        ]
        .into_iter()
    }
    fn slot(self, mode: i32) -> u8 {
        match mode {
            37 => self.forward,
            38 => self.idle,
            41 => self.side[0],
            42 => self.side[1],
            43 => self.backward,
            _ => unreachable!("selected ordinary swimming mode"),
        }
    }
}
pub struct Output {
    pub selection: Selection,
    pub conceal_held: bool,
}
/// Held presence must come from the actual ordered parent/reference lookup,
/// and is consumed only on first water admission. The caller owns the flag
/// mutation on that exact held actor, not a replacement equipment entity.
pub fn select(s: State, clips: Clips, held_present: bool) -> Result<Output, &'static str> {
    if s.physics & 0x40 == 0
        || s.active & (0x100 | 0x800) != 0
        || s.internal & !2 != 0
        || s.controls & !(0x4 | 0x800 | 0x4000000 | 0x2000000) != 0
        || !matches!(s.mode, 0..=5 | 8 | 21 | 25 | 28 | 29 | 35 | 37 | 38 | 41..=43)
        || !s
            .model
            .into_iter()
            .chain([s.damage, s.maximum_damage])
            .all(f32::is_finite)
        || s.damage < 0.
        || s.damage >= s.maximum_damage
        || clips.slots().any(|slot| slot >= 254)
    {
        return Err("Delphi swimming outside acquired ordinary living sword profile");
    }
    let entering = s.controls & 0x2000000 == 0;
    let mut internal = s.internal;
    let mut controls = s.controls & !0x4000800;
    if entering {
        controls &= !0xc0;
        internal &= !1;
        if held_present {
            internal |= 2;
        }
        controls |= 0x2000000;
    }
    let mode = if s.model[1] > 0. {
        37
    } else if s.model[1] < 0. {
        43
    } else if s.model[2] > 0. {
        41
    } else if s.model[2] < 0. {
        42
    } else {
        38
    };
    internal &= !0x110;
    let slot = clips.slot(mode);
    let request = (u32::from(slot) != s.clip).then_some(Request {
        slot,
        flags: 0x21,
        speed_source: 0,
        reference_speed: 0.,
        blend_seconds: f32::from_bits(0x3e2aaaab),
    });
    Ok(Output {
        selection: Selection {
            mode: if request.is_some() { mode } else { s.mode },
            internal,
            controls,
            request,
        },
        conceal_held: entering && held_present,
    })
}
