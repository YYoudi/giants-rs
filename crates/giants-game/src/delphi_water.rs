//! Water-contact decision after physical integration and model/gravity updates.
//! The prototype PS2 `reaper_walkrun_go` name is an unknown navigation route;
//! it establishes neither this PC routine's identity nor a prototype ABI.
//! This prepares required requests and force parameters, without executing
//! splash creation, sound, swimming animation or a complete player frame.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Force {
    pub speed: f32,
    pub gain: f32,
    pub slope_power: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    pub ordinary: Force,
    /// Selected by control bit 0x8000. Its live producer remains separate.
    pub alternate: Force,
    pub splash_speed: f32,
}
impl Parameters {
    pub fn from_globals(g: &giants_formats::global_data::GlobalData) -> Result<Self, String> {
        let scalar = |at| g.scalar(at).map_err(|error| error.to_string());
        Ok(Self {
            ordinary: Force {
                speed: scalar(0x818)?,
                gain: scalar(0x81c)?,
                slope_power: scalar(0x820)?,
            },
            alternate: Force {
                speed: scalar(0x80c)?,
                gain: scalar(0x810)?,
                slope_power: scalar(0x814)?,
            },
            splash_speed: scalar(0x8e4)?,
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub previous_physics: u32,
    pub current_physics: u32,
    pub controls: u32,
    /// Saved before physical integration, rather than the contact-clamped value.
    pub incoming_vertical_velocity: f32,
    pub position: [f32; 3],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    pub position: [f32; 3],
}
impl Splash {
    pub const EFFECT: &str = "FXB_Splash";
    pub const FLAGS: u32 = 8;
}
/// Required request consumers bound to the actual controlled owner. Effect
/// context registration precedes the independent sound-selection draw. A
/// registered context is not an activated world actor or rendered splash.
pub trait SplashWorld {
    /// Register the actual named context for its later world phase. Do not
    /// activate/tick an effect actor here: that would move its random draws
    /// ahead of the PC caller's following sound selection.
    fn register(
        &mut self,
        session: &mut crate::resident_states::Session,
        contexts: &mut crate::attached_effect_context::Pool<crate::resident_states::Id>,
        random: &mut crate::audio_parameters::Random,
        request: Splash,
    ) -> Result<(), String>;
    fn sound(&mut self, owner: crate::resident_states::Id, cue: u32) -> Result<(), String>;
}
pub struct Context<'a> {
    pub controls: Option<&'a mut crate::delphi_post_physical::World>,
    pub reset: crate::delphi_dry_reset::Context<'a>,
    pub splash: &'a mut dyn SplashWorld,
}
/// Acquired PC caller selection after the named effect's complete initial pass.
/// The real composing stream is required; creating a new seed here is invalid.
pub fn splash_sound(random: &mut crate::audio_parameters::Random) -> u32 {
    if (random.next_15() * 100) >> 15 < 50 {
        0x6df
    } else {
        0x6e0
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub splash: Option<Splash>,
    pub force: Force,
    /// The wet caller overrides the shared force helper's contact eligibility.
    pub override_contact: bool,
}
pub fn plan(i: Input, p: Parameters) -> Result<Option<Plan>, &'static str> {
    if i.current_physics & 0x40 == 0 {
        return Ok(None);
    }
    if !i
        .position
        .into_iter()
        .chain([
            i.incoming_vertical_velocity,
            p.splash_speed,
            p.ordinary.speed,
            p.ordinary.gain,
            p.ordinary.slope_power,
            p.alternate.speed,
            p.alternate.gain,
            p.alternate.slope_power,
        ])
        .all(f32::is_finite)
    {
        return Err("Delphi water decision outside finite profile");
    }
    Ok(Some(Plan {
        splash: (i.previous_physics & 0x40 == 0 && i.incoming_vertical_velocity < -p.splash_speed)
            .then_some(Splash {
                position: [i.position[0], i.position[1], 0.],
            }),
        force: if i.controls & 0x8000 != 0 {
            p.alternate
        } else {
            p.ordinary
        },
        override_contact: true,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_pc_sound_choices_follow_the_effect_draw_prefix() {
        for (prefix, cue, after) in [
            (3403800452, 0x6df, 1030492215),
            (4079776401, 0x6e0, 1287834384),
        ] {
            let mut random = crate::audio_parameters::Random(prefix);
            assert_eq!(splash_sound(&mut random), cue);
            assert_eq!(random.0, after);
        }
    }

    #[test]
    #[ignore = "Requires private GIANTS_DELPHI_WATER_CONTROL original-PC decision observations; no complete frame or callback proof"]
    fn original_pc_water_decisions() {
        let path = std::env::var_os("GIANTS_DELPHI_WATER_CONTROL").unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        let mut cases = 0;
        for line in text.lines() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(w.len(), 23);
            let input = Input {
                previous_physics: w[0],
                current_physics: w[1],
                controls: w[2],
                incoming_vertical_velocity: f32::from_bits(w[3]),
                position: std::array::from_fn(|i| f32::from_bits(w[17 + i])),
            };
            let mut globals = giants_formats::global_data::GlobalData {
                words: vec![0; 0x8e8 / 4],
                array_words: vec![],
            };
            for (at, value) in [0x80c, 0x810, 0x814, 0x818, 0x81c, 0x820]
                .into_iter()
                .zip(&w[5..11])
            {
                globals.words[at / 4] = *value;
            }
            globals.words[0x8e4 / 4] = w[4];
            let actual = plan(input, Parameters::from_globals(&globals).unwrap()).unwrap();
            assert_eq!(actual.is_some(), input.current_physics & 0x40 != 0);
            if let Some(actual) = actual {
                assert_eq!(actual.splash.is_some(), w[11] != 0);
                if let Some(splash) = actual.splash {
                    assert_eq!(splash.position.map(f32::to_bits), w[20..23]);
                }
                assert_eq!(
                    [
                        actual.force.speed.to_bits(),
                        actual.force.speed.to_bits(),
                        actual.force.gain.to_bits(),
                        actual.force.slope_power.to_bits(),
                        u32::from(actual.override_contact),
                    ],
                    w[12..17]
                );
            }
            cases += 1;
        }
        assert_eq!(cases, 256);
    }
}
