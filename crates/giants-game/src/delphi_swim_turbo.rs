//! Acquired ordinary wet post-physical control. The prototype PS2
//! `reaper_swim_turbo` name is an unknown navigation route, not a confirmed
//! identity for the containing PC callback or an imported ABI/layout.
//! This service follows its common timing prefix; animation, forces and
//! terrestrial reserve-consuming activation remain separate consumers.

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub controls: u32,
    pub internal: u32,
    pub remaining: f32,
    /// Opaque wet-branch marker. This value does not identify a resource.
    pub marker: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    /// Negative installed values retain the active cycle while requested.
    pub duration: f32,
    pub reset: f32,
}
impl Parameters {
    pub fn from_globals(g: &giants_formats::global_data::GlobalData) -> Result<Self, String> {
        Ok(Self {
            duration: g.scalar(0x824).map_err(|e| e.to_string())?,
            reset: g.scalar(0x828).map_err(|e| e.to_string())?,
        })
    }
}
pub struct Input {
    pub physics_flags: u32,
    pub buttons: u32,
    /// Completed physical model rates: forward and lateral.
    pub movement: [f32; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Play(u32),
    Stop(u32),
}
/// Consume the actual preceding common timing-prefix result. A sound failure
/// retains the earlier flag/timer writes; the owner must quarantine replay.
/// The caller binds every request to the same actual controlled actor.
pub fn advance(
    state: &mut State,
    input: Input,
    p: Parameters,
    mut sound: impl FnMut(Sound) -> Result<(), String>,
) -> Result<(), String> {
    if input.physics_flags & 0x40 == 0
        || !input
            .movement
            .into_iter()
            .chain([state.remaining, p.duration, p.reset])
            .all(f32::is_finite)
    {
        return Err("Delphi swim turbo requires finite wet post-physical state".into());
    }
    if input.buttons & 0x2000000 == 0 {
        if state.controls & 0x8000 != 0 {
            sound(Sound::Stop(0x34c))?;
            state.remaining = p.reset;
            state.controls &= !0xc000;
            state.marker = 0;
        }
        state.internal &= !8;
        return Ok(());
    }
    state.internal |= 8;
    let moving = input.movement != [0., 0.];
    if state.controls & 0xc000 == 0 {
        if moving && state.remaining <= 0. {
            sound(Sound::Play(0x34c))?;
            state.remaining = p.duration;
            state.controls |= 0xc000;
            state.marker = 1;
        }
    } else {
        if !moving {
            state.remaining = 0.;
        }
        if state.remaining <= 0. && p.duration > 0. {
            sound(Sound::Stop(0x34c))?;
            state.remaining = p.reset;
            state.controls &= !0xc000;
            state.marker = 0;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refused_sound_retains_only_the_actual_request_prefix() {
        let mut state = State {
            controls: 0x2000000,
            internal: 2,
            remaining: -1.,
            marker: 0,
        };
        let input = |buttons, movement| Input {
            physics_flags: 0xc2,
            buttons,
            movement,
        };
        let p = Parameters {
            duration: -5.,
            reset: 0.,
        };
        assert!(
            advance(&mut state, input(0x2000000, [1., 0.]), p, |event| {
                assert_eq!(event, Sound::Play(0x34c));
                Err("declared play refusal".into())
            })
            .is_err()
        );
        assert_eq!(
            (
                state.internal,
                state.controls,
                state.remaining,
                state.marker
            ),
            (10, 0x2000000, -1., 0)
        );
        state.controls |= 0xc000;
        state.marker = 1;
        assert!(
            advance(&mut state, input(0, [0.; 2]), p, |event| {
                assert_eq!(event, Sound::Stop(0x34c));
                Err("declared stop refusal".into())
            })
            .is_err()
        );
        assert_eq!(
            (
                state.internal,
                state.controls,
                state.remaining,
                state.marker
            ),
            (10, 0x200c000, -1., 1)
        );
    }
}
