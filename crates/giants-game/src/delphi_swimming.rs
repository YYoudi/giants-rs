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
#[derive(Clone, Copy, Debug)]
pub struct BoostClips {
    pub start: u8,
    pub forward: u8,
    pub side: [u8; 2],
    pub backward: u8,
}
impl BoostClips {
    pub(crate) fn slots(self) -> impl Iterator<Item = u8> {
        [
            self.start,
            self.forward,
            self.side[0],
            self.side[1],
            self.backward,
        ]
        .into_iter()
    }
    fn slot(self, mode: i32) -> u8 {
        match mode {
            39 => self.start,
            40 => self.forward,
            44 => self.side[0],
            45 => self.side[1],
            46 => self.backward,
            _ => unreachable!("selected swimming boost mode"),
        }
    }
}
pub struct Output {
    pub selection: Selection,
    pub conceal_held: bool,
    pub reset_boost: bool,
}
/// Held presence must come from the actual ordered parent/reference lookup,
/// and is consumed only on first water admission. The caller owns the flag
/// mutation on that exact held actor, not a replacement equipment entity.
pub fn select(s: State, clips: Clips, held_present: bool) -> Result<Output, &'static str> {
    select_profile(s, clips, None, held_present)
}
pub fn select_boosted(
    s: State,
    clips: Clips,
    boost: BoostClips,
    held_present: bool,
) -> Result<Output, &'static str> {
    select_profile(s, clips, Some(boost), held_present)
}
fn select_profile(
    s: State,
    clips: Clips,
    boost: Option<BoostClips>,
    held_present: bool,
) -> Result<Output, &'static str> {
    let boosted = boost.is_some();
    if s.physics & 0x40 == 0
        || s.active & (0x100 | 0x800) != 0
        || s.internal & !(if boosted { 10 } else { 2 }) != 0
        || s.controls & !(0x4 | 0x800 | 0x4000000 | 0x2000000 | if boosted { 0xc000 } else { 0 })
            != 0
        || !(matches!(s.mode, 0..=5 | 8 | 21 | 25 | 28 | 29 | 35 | 37 | 38 | 41..=43)
            || boosted && matches!(s.mode, 39 | 40 | 44..=46))
        || !s
            .model
            .into_iter()
            .chain([s.damage, s.maximum_damage])
            .all(f32::is_finite)
        || s.damage < 0.
        || s.damage >= s.maximum_damage
        || clips.slots().any(|slot| slot >= 254)
        || boost.is_some_and(|b| b.slots().any(|slot| slot >= 254))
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
    let ordinary_mode = if s.model[1] > 0. {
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
    let mut looping = true;
    let mut reset_boost = false;
    let mode = if boosted && controls & 0x4000 != 0 && s.model[1] > 0. {
        controls &= !0x4000;
        looping = false;
        39
    } else if boosted && controls & 0x8000 != 0 {
        if s.mode == 39 && !s.wrapped {
            looping = false;
            39
        } else if s.model[1] > 0. {
            40
        } else if s.model[1] < 0. {
            46
        } else if s.model[2] > 0. {
            44
        } else if s.model[2] < 0. {
            45
        } else {
            controls &= !0xc000;
            reset_boost = true;
            38
        }
    } else {
        ordinary_mode
    };
    internal &= !0x110;
    let slot = if matches!(mode, 39 | 40 | 44..=46) {
        boost
            .expect("boost selection requires prepared definitions")
            .slot(mode)
    } else {
        clips.slot(mode)
    };
    let request = (u32::from(slot) != s.clip).then_some(Request {
        slot,
        flags: if looping { 0x21 } else { 0x20 },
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
        reset_boost,
    })
}
