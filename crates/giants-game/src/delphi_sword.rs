//! Acquired sword strike constants of the ordinary Delphi attack (prototype
//! PS2 `reaper_fire_sword`; observed in the pinned PC build's matching routine,
//! same ordered cues 0x18e, 0x3c9, 0x3ca, 0x690, 0x691). Target search, damage
//! dispatch, effects and the caller's scheduling remain separate owners.
use crate::audio_parameters::Random;
use giants_formats::global_data::GlobalData;

/// Damage type word the acquired hit branch passes to the hurt service.
pub const HURT_TYPE: u32 = 0x15;
/// Target class word that selects `boss_damage`.
pub const BOSS_CLASS: i32 = 0x232;
/// Target class word that emits cue 0x18e before the hit cue.
pub const EXTRA_CUE_CLASS: i32 = 0x43b;
/// Spark context of a deflected strike, with its creation flags.
pub const DEFLECT_EFFECT: &str = "fx_hotbits2";
pub const DEFLECT_EFFECT_FLAGS: u32 = 9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameters {
    /// Horizontal reach bound (global +0xaf0).
    pub reach: f32,
    /// Vertical bound (global +0x1024).
    pub height: f32,
    /// Damage of an ordinary target (global +0x8e8).
    pub damage: f32,
    /// Damage of `BOSS_CLASS` (global +0x8ec).
    pub boss_damage: f32,
}
impl Parameters {
    pub fn from_globals(g: &GlobalData) -> Result<Self, String> {
        let scalar = |at| g.scalar(at).map_err(|e| e.to_string());
        Ok(Self {
            reach: scalar(0xaf0)?,
            height: scalar(0x1024)?,
            damage: scalar(0x8e8)?,
            boss_damage: scalar(0x8ec)?,
        })
    }
    pub fn damage_for(self, class: i32) -> f32 {
        if class == BOSS_CLASS {
            self.boss_damage
        } else {
            self.damage
        }
    }
}

/// Animation seconds `[low, high]` during which an attack mode keeps the
/// strike control (0x2000); every other mode drops it. This is a time window
/// per mode, not a sequence of modes. Mode 0x0c is compared by the acquired
/// caller but reaches the drop on both sides of its compare.
pub fn strike_window(mode: i32) -> Option<[f32; 2]> {
    Some(match mode {
        0x0d => [f32::from_bits(0x3e888889), f32::from_bits(0x3ebbbbbc)],
        0x0e => [f32::from_bits(0x3dcccccd), f32::from_bits(0x3e6eeeef)],
        0x0f => [f32::from_bits(0x3dcccccd), f32::from_bits(0x3e4ccccd)],
        0x10 | 0x1f => [f32::from_bits(0x3dcccccd), f32::from_bits(0x3e4ccccd)],
        0x12 => [f32::from_bits(0x3e99999a), f32::from_bits(0x3ecccccd)],
        0x1a => [f32::from_bits(0x3e2aaaab), f32::from_bits(0x3e99999a)],
        0x16 => [f32::from_bits(0x3e4ccccd), f32::from_bits(0x3eaaaaab)],
        7 => [f32::from_bits(0x3e638e39), f32::from_bits(0x3f0e38e4)],
        _ => return None,
    })
}

/// Inclusive on both ends, as the acquired compares are.
pub fn in_strike_window(mode: i32, animation_seconds: f32) -> Result<bool, String> {
    if !animation_seconds.is_finite() {
        return Err("Delphi sword animation time outside finite profile".into());
    }
    Ok(strike_window(mode)
        .is_some_and(|[low, high]| animation_seconds >= low && animation_seconds <= high))
}

/// Header words the acquired target scan refuses before any distance, height
/// or facing test. `link_210` and `link_274` state that the candidate's two
/// header link words equal the attacker; their gameplay names are not acquired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exclusion {
    pub personality: u32,
    pub object_flags: u32,
}
pub fn excluded(candidate: Exclusion, is_attacker: bool, link_210: bool, link_274: bool) -> bool {
    candidate.personality & 0x20000 == 0
        || candidate.object_flags & 0x4000c000 != 0
        || is_attacker
        || link_210
        || link_274
}

/// Cues and spark of a landed strike. `deflecting` is the target's acquired
/// byte (+0x1f5) being nonzero. The caller owns the sound and effect sinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitAudio {
    pub extra_cue: Option<u32>,
    pub hit_cue: u32,
    pub spark: bool,
}
pub fn hit_audio(class: i32, deflecting: bool, random: &mut Random) -> HitAudio {
    let extra_cue = (class == EXTRA_CUE_CLASS).then_some(0x18e);
    if deflecting {
        return HitAudio {
            extra_cue,
            hit_cue: 0x3c9,
            spark: true,
        };
    }
    // The acquired range helper uses the shared thread's actual 15-bit draw.
    let draw = (random.next_15() * 100) >> 15;
    HitAudio {
        extra_cue,
        hit_cue: if draw < 33 {
            0x3ca
        } else if draw < 66 {
            0x690
        } else {
            0x691
        },
        spark: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(mode: i32) -> [f32; 2] {
        strike_window(mode).expect("listed mode has a window")
    }

    #[test]
    fn windows_are_inclusive_per_mode_and_absent_elsewhere() {
        for mode in [0x0d, 0x0e, 0x0f, 0x10, 0x12, 0x1a, 0x16, 0x1f, 7] {
            let [low, high] = window(mode);
            assert!(low < high, "mode {mode:#x}");
            for edge in [low, high, ((f64::from(low) + f64::from(high)) * 0.5) as f32] {
                assert!(in_strike_window(mode, edge).unwrap(), "mode {mode:#x}");
            }
            assert!(!in_strike_window(mode, f32::from_bits(low.to_bits() - 1)).unwrap());
            assert!(
                !in_strike_window(mode, f32::from_bits(high.to_bits() + 1)).unwrap(),
                "mode {mode:#x}"
            );
        }
        for mode in [0x0c, 0, 6, 0x11, 0x13, 0x19, 37] {
            assert_eq!(strike_window(mode), None, "mode {mode:#x}");
            assert!(!in_strike_window(mode, 0.25).unwrap());
        }
        assert!(in_strike_window(0x0d, f32::NAN).is_err());
    }

    #[test]
    fn hit_cues_follow_class_byte_and_shared_draw() {
        assert_eq!(
            hit_audio(0x43b, true, &mut Random(1)),
            HitAudio {
                extra_cue: Some(0x18e),
                hit_cue: 0x3c9,
                spark: true,
            }
        );
        let mut seen = std::collections::BTreeSet::new();
        // Consecutive small seeds all draw from the low end of the 15-bit range.
        for index in 0..400u32 {
            let hit = hit_audio(73, false, &mut Random(index.wrapping_mul(2_654_435_761)));
            assert_eq!(hit.extra_cue, None);
            assert!(!hit.spark);
            seen.insert(hit.hit_cue);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [0x3ca, 0x690, 0x691]);
    }

    #[test]
    fn damage_and_exclusion_follow_the_acquired_words() {
        let p = Parameters {
            reach: 15.,
            height: 10.,
            damage: 20.,
            boss_damage: 55.,
        };
        assert_eq!((p.damage_for(0x232), p.damage_for(73)), (55., 20.));
        let plain = Exclusion {
            personality: 0x20000,
            object_flags: 0,
        };
        assert!(!excluded(plain, false, false, false));
        assert!(excluded(plain, true, false, false));
        assert!(excluded(plain, false, true, false));
        assert!(excluded(plain, false, false, true));
        assert!(excluded(
            Exclusion {
                personality: 0,
                ..plain
            },
            false,
            false,
            false
        ));
        for flag in [0x4000, 0x8000, 0x40000000] {
            assert!(excluded(
                Exclusion {
                    object_flags: flag,
                    ..plain
                },
                false,
                false,
                false
            ));
        }
        assert!(!excluded(
            Exclusion {
                object_flags: !0x4000c000,
                ..plain
            },
            false,
            false,
            false
        ));
    }
}
