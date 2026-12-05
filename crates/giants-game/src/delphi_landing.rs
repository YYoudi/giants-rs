//! Acquired dry landing branch inside Delphi's living sword secondary.
//! Prototype PS2 `reaper_walkrun_go` is unknown navigation, not a PC identity.
//! Actual damage, owner sounds and effect-context preparation are required.
use crate::{audio_parameters::Random, delphi_locomotion::State, mecc_impact};

#[derive(Clone, Copy, Debug)]
pub struct Clips {
    /// External rows30,32,33,34, respectively.
    pub slots: [u8; 4],
    /// External row77, absent until the retained slide consumer is supplied.
    pub slide: Option<u8>,
}
impl Clips {
    pub(crate) fn slot(self, mode: i32) -> Option<u8> {
        [30, 32, 33, 34]
            .into_iter()
            .position(|m| m == mode)
            .map(|i| self.slots[i])
    }
}
pub fn parameters(
    g: &giants_formats::global_data::GlobalData,
) -> Result<mecc_impact::Parameters, String> {
    let get = |at| g.scalar(at).map_err(|e| e.to_string());
    Ok(mecc_impact::Parameters {
        threshold: get(0xbc8)?,
        heavy_threshold: get(0x864)?,
        damage_scale: get(0x1180)?,
        damage_base: get(0xc08)?,
    })
}
pub trait World {
    fn authority(&mut self) -> Result<bool, String>;
    /// Publish actual accumulated damage, with real death services
    /// when required. An arithmetic sum is not a damage implementation.
    fn damage(&mut self, amount: f32, accumulated: &mut f32) -> Result<(), String>;
    fn sound(&mut self, cue: u32) -> Result<(), String>;
    /// Prepare and retain the actual named context at the bound owner position.
    /// Later actor/world/audio/render completion remains a separate consumer.
    fn effect(&mut self, random: &mut Random) -> Result<(), String>;
    fn clip_changed(&mut self, slide: bool, random: &mut Random) -> Result<(), String>;
}
pub struct Context<'a> {
    pub parameters: mecc_impact::Parameters,
    pub clips: Clips,
    /// Actual observed payload float, without an inferred equipment meaning.
    pub variant: f32,
    pub world: &'a mut dyn World,
}
/// Prefix mutation is intentional: controls/damage and service effects survive
/// a late refusal. Its caller must publish that prefix and prevent replay.
pub(crate) fn resolve(
    s: &mut State,
    c: &mut Context<'_>,
    random: &mut Random,
    slide: [f32; 2],
) -> Result<Option<i32>, String> {
    s.controls &= !0x800;
    let impact = mecc_impact::classify(s.velocity, s.previous_velocity, c.parameters)?;
    if impact.severity != 0 && matches!(s.mode, 28 | 29) && c.world.authority()? {
        c.world.damage(
            impact.amount.ok_or("Delphi landing damage amount absent")?,
            &mut s.damage,
        )?;
        if !s.damage.is_finite() {
            return Err("Delphi landing damage provider returned nonfinite state".into());
        }
        c.world.sound(0x6a0)?;
    }
    // The acquired slide branch follows possible impact damage but precedes
    // the positional context. Do not silently substitute an ordinary landing.
    if (s.active & 0x80000 != 0 || s.physics & 2 != 0)
        && (s.velocity[2] < -slide[0] || (s.mode == 29 && s.velocity[2] < -slide[1]))
    {
        return c
            .clips
            .slide
            .map(|_| Some(77))
            .ok_or_else(|| "Delphi slide requires its acquired effect producer".into());
    }
    if impact.severity == 0 {
        return Ok((matches!(s.mode, 30 | 32..=34) && !s.wrapped).then_some(s.mode));
    }
    c.world.effect(random)?;
    let mode = match (impact.severity, c.variant == 0.) {
        (1, true) => 32,
        (1, false) => 30,
        (2, true) => 33,
        (2, false) => 34,
        _ => return Err("Delphi landing severity outside acquired profile".into()),
    };
    if matches!(s.mode, 28 | 29) {
        let upper = (random.next_15() * 100) >> 15 >= 50;
        c.world.sound(match (impact.severity, upper) {
            (1, false) => 0x338,
            (1, true) => 0x339,
            (2, false) => 0x36e,
            (2, true) => 0x36f,
            _ => unreachable!(),
        })?;
    }
    Ok(Some(mode))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delphi_locomotion as locomotion;
    struct Failing {
        effects: usize,
    }
    impl World for Failing {
        fn clip_changed(&mut self, slide: bool, _: &mut Random) -> Result<(), String> {
            if slide {
                Err("slide owner absent in this fixture".into())
            } else {
                Ok(())
            }
        }
        fn authority(&mut self) -> Result<bool, String> {
            Err("unexpected damage authority".into())
        }
        fn damage(&mut self, _: f32, _: &mut f32) -> Result<(), String> {
            Err("unexpected damage".into())
        }
        fn sound(&mut self, _: u32) -> Result<(), String> {
            Err("unexpected owner sound".into())
        }
        fn effect(&mut self, random: &mut Random) -> Result<(), String> {
            self.effects += 1;
            random.next_15();
            Err("late context failure".into())
        }
    }
    fn state() -> State {
        State {
            mode: 21,
            internal: 0,
            active: 0,
            controls: 0x4000800,
            physics: 2,
            clip: 1,
            wrapped: false,
            model: [0.; 4],
            velocity: [0.; 3],
            previous_velocity: [0., 0., -15.],
            position_z: 0.,
            floor: 0.,
            offset: 0.,
            scale: 1.,
            damage: 0.,
            maximum_damage: 100.,
        }
    }
    fn clips() -> locomotion::Clips {
        locomotion::Clips {
            idle: [1, 2, 3],
            side: [4, 5],
            forward: [6, 7],
            turn: 8,
            jump: [9, 10],
            fall: [11, 12],
        }
    }
    fn parameters() -> locomotion::Parameters {
        locomotion::Parameters {
            impact: 10.,
            fall_speed: 20.,
            fall_height: 10.,
            slide_speed: 100.,
            slide_fall_speed: 100.,
        }
    }
    fn context(world: &mut dyn World) -> Context<'_> {
        Context {
            parameters: mecc_impact::Parameters {
                threshold: 10.,
                heavy_threshold: 20.,
                damage_scale: 1.,
                damage_base: 0.,
            },
            clips: Clips {
                slots: [30, 32, 33, 34],
                slide: None,
            },
            variant: 0.,
            world,
        }
    }
    #[test]
    fn late_context_refusal_keeps_controls_and_consumed_random_prefix() {
        let mut s = state();
        let mut random = Random(1);
        let mut world = Failing { effects: 0 };
        let error = locomotion::select_with_landing(
            &mut s,
            parameters(),
            clips(),
            &mut random,
            Default::default(),
            context(&mut world),
        )
        .unwrap_err();
        assert_eq!(error, "late context failure");
        assert_eq!(s.controls, 0);
        assert_eq!(s.mode, 21);
        assert_eq!(world.effects, 1);
        assert_ne!(random.0, 1);
    }
    #[test]
    fn grounded_unwrapped_landing_preempts_impact_and_keeps_latch() {
        let mut s = State {
            mode: 32,
            active: 0x80000,
            ..state()
        };
        let mut random = Random(1);
        let mut world = Failing { effects: 0 };
        let selected = locomotion::select_with_landing(
            &mut s,
            parameters(),
            clips(),
            &mut random,
            Default::default(),
            context(&mut world),
        )
        .unwrap();
        assert_eq!(selected.mode, 32);
        assert_eq!(selected.controls, 0x800);
        assert_eq!(selected.request.unwrap().flags, 0x20);
        assert_eq!(world.effects, 0);
        assert_eq!(random.0, 1);
    }
}
