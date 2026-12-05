//! Ordinary animation policy following the resource-driven action prefix.
//! Prototype PS2 `kabuto_move` is an unknown parent navigation route, not an
//! attributed name or signature for this PC interval. Special bodies refuse.
use crate::kabuto_action_select::{Next as Selection, PacketWord, Scratch, Sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    FlaggedPolicy,
    AnimationPolicy,
}
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub entry: Entry,
    pub entry_flags: u32,
    pub previous_clip: u32,
    pub previous_definition: i32,
    pub wrapped: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Required {
    Flag8,
    Flag8RangeDecision,
    Flag2,
    Clip157,
    RecoveryClip(u32),
    PairedAction,
    Definition37,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Locomotion,
    Selection(Selection),
    Required(Required),
}
#[derive(Clone, Copy)]
pub enum Scalar {
    VerticalVelocity,
    Height,
    Floor,
    VelocityThreshold,
    LowerVelocityThreshold,
    PreviousVerticalVelocity,
    ImpactFactor,
    LandingThresholdA,
    LandingThresholdB,
    SignalA,
    SignalB,
}
pub trait World {
    /// None means the acquired flagged path continues to the common animation policy.
    fn flagged_action(
        &mut self,
        bit: u32,
        _: Input,
        _: &mut Scratch,
    ) -> Result<Option<Next>, String> {
        Ok(Some(Next::Required(if bit == 8 {
            Required::Flag8
        } else {
            Required::Flag2
        })))
    }
    fn position(&self) -> Result<[f32; 3], String> {
        Err("Kabuto recovery position provider absent".into())
    }
    fn movement_controls(&self) -> Result<[i8; 2], String> {
        Err("Kabuto recovery movement provider absent".into())
    }
    fn recovery_impact(&mut self, _: [f32; 3], _: f32) -> Result<(), String> {
        Err("Kabuto recovery impact provider absent".into())
    }
    fn notify_recovery(&mut self, _: &mut u32) -> Result<(), String> {
        Err("Kabuto recovery notification provider absent".into())
    }
    fn flags(&self) -> Result<u32, String>;
    fn set_flags(&mut self, flags: u32) -> Result<(), String>;
    fn scalar(&self, field: Scalar) -> Result<f32, String>;
    fn physics_flags(&self) -> Result<u32, String>;
    fn buttons(&self) -> Result<u32, String>;
    fn checkpoint(&mut self, caller: Scratch) -> Result<(), String>;
    fn sound(&mut self, kind: Sound, id: u32) -> Result<(), String>;
    fn notifications(&mut self) -> Result<bool, String>;
    fn notify(&mut self, kind: Sound, alias: PacketWord, packet: &mut u32) -> Result<(), String>;
}
fn scalar(w: &impl World, field: Scalar) -> Result<f64, String> {
    let value = w.scalar(field)?;
    if value.is_finite() {
        Ok(f64::from(value))
    } else {
        Err("Kabuto animation policy scalar outside finite profile".into())
    }
}
fn sound(w: &mut impl World, caller: &mut Scratch, kind: Sound) -> Result<(), String> {
    w.checkpoint(*caller)?;
    w.sound(kind, 0x472)?;
    if w.notifications()? {
        let alias = match kind {
            Sound::Stop => {
                caller.retained_time = 0x472;
                PacketWord::RetainedTime
            }
            Sound::Start => {
                caller.packet_word = 0x472;
                PacketWord::Temporary
            }
        };
        w.checkpoint(*caller)?;
        let result = match alias {
            PacketWord::RetainedTime => w.notify(kind, alias, &mut caller.retained_time),
            PacketWord::Temporary => w.notify(kind, alias, &mut caller.packet_word),
        };
        w.checkpoint(*caller)?;
        result?;
    }
    Ok(())
}
/// Prefix stores and world effects survive refusal. The owner must quarantine
/// replay; a directed selection is not a completed selector, commit or primary.
pub fn advance(caller: &mut Scratch, input: Input, w: &mut impl World) -> Result<Next, String> {
    if input.entry == Entry::FlaggedPolicy {
        let flags = input.entry_flags;
        if flags & 8 != 0 {
            w.set_flags(flags & !0x200000)?;
            if flags & 0x100000 == 0
                && let Some(next) = w.flagged_action(8, input, caller)?
            {
                return Ok(next);
            }
        } else if flags & 2 != 0 {
            w.set_flags(flags & !0x100000)?;
            if flags & 0x200000 == 0
                && let Some(next) = w.flagged_action(2, input, caller)?
            {
                return Ok(next);
            }
        } else {
            w.set_flags(flags & !0x300000)?;
        }
    }
    if input.previous_clip == 157 {
        return Ok(Next::Required(Required::Clip157));
    }
    sound(w, caller, Sound::Stop)?;
    // These are live values after the sound/transport callbacks. Vertical
    // velocity and floor come from their existing motion/contact producers.
    let threshold = scalar(w, Scalar::VelocityThreshold)?;
    let velocity = scalar(w, Scalar::VerticalVelocity)?;
    if threshold < velocity && w.flags()? & 0x10000 != 0 {
        return Ok(Next::Selection(Selection::CheckSelection));
    }
    if threshold > velocity {
        if scalar(w, Scalar::Height)? - scalar(w, Scalar::Floor)? > 50. {
            if scalar(w, Scalar::LowerVelocityThreshold)? > velocity {
                caller.slot = 154;
                caller.flags = 0x21;
                caller.speed_source = 0;
                return Ok(Next::Selection(Selection::ChooseSelection));
            }
            return Ok(Next::Selection(Selection::CheckSelection));
        }
        if w.physics_flags()? & 2 != 0
            && (scalar(w, Scalar::LowerVelocityThreshold)? > velocity
                || matches!(input.previous_clip, 154 | 169))
        {
            sound(w, caller, Sound::Start)?;
            caller.slot = 157;
            caller.flags = 0x21;
            return Ok(Next::Selection(Selection::ChooseSelection));
        }
        return Ok(Next::Selection(Selection::CheckSelection));
    }
    if matches!(input.previous_clip, 154 | 168 | 169 | 171) {
        let delta =
            scalar(w, Scalar::VerticalVelocity)? - scalar(w, Scalar::PreviousVerticalVelocity)?;
        let severity = u32::from(delta >= scalar(w, Scalar::LandingThresholdA)?)
            + u32::from(delta >= scalar(w, Scalar::LandingThresholdB)?);
        let amount = (delta * scalar(w, Scalar::ImpactFactor)? * f64::from(0.01_f32)) as f32;
        let position = w.position()?;
        w.checkpoint(*caller)?;
        w.recovery_impact(position, amount)?;
        w.sound(Sound::Start, 0x444)?;
        if w.notifications()? {
            // A distinct native temporary, overwritten by movement reads;
            // transport writes alias neither retained clock nor packet_word.
            let mut packet = 0x444;
            w.notify_recovery(&mut packet)?;
        }
        caller.slot = match severity {
            2 => 155,
            1 => 162,
            _ => 188,
        };
        w.checkpoint(*caller)?;
        if w.movement_controls()? == [0, 0] {
            return Ok(Next::Selection(Selection::CheckSelection));
        }
    }
    if (scalar(w, Scalar::SignalA)? != 0. || scalar(w, Scalar::SignalB)? != 0.)
        && w.buttons()? & 0x20 != 0
    {
        return Ok(Next::Required(Required::PairedAction));
    }
    if input.previous_definition == 0x37 && !input.wrapped {
        return Ok(Next::Required(Required::Definition37));
    }
    Ok(Next::Locomotion)
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub owner: crate::resident_states::Id,
    pub number: u64,
    /// Absent only when the preceding charge directs selection without policy.
    pub input: Option<Input>,
    pub caller: Scratch,
    pub next: Next,
}
#[derive(Default)]
pub(crate) struct Phase {
    pub entered: Option<u64>,
    pub running: bool,
    pub completed: Option<u64>,
    pub caller: Option<Scratch>,
    pub view: Option<View>,
    pub range: Option<RangeView>,
    pub pending: Option<crate::kabuto_attack_pending::View>,
    pub hit_entered: Option<u64>,
}
/// Completed range dependency retained even when the following parent action
/// refuses. This is not a completed action or a successful source frame.
#[derive(Clone, Copy, Debug)]
pub struct RangeView {
    pub owner: crate::resident_states::Id,
    pub number: u64,
    pub target: crate::resident_states::Id,
    pub mask: u32,
    pub selection: Option<crate::kabuto_attack_range::Selection>,
    pub decision: Option<crate::kabuto_attack_range::Decision>,
}
pub trait Services {
    fn attack_local_bounds(
        &mut self,
        _: &crate::resident_states::Session,
        _: crate::resident_states::Id,
    ) -> Result<[f32; 6], String> {
        Err("Kabuto attack local resource bounds provider absent".into())
    }
    fn attack_random(
        &mut self,
        _: &crate::resident_states::Session,
        _: crate::resident_states::Id,
    ) -> Result<u32, String> {
        Err("Kabuto attack random owner absent".into())
    }
    fn attack_bounds(
        &mut self,
        _: &crate::resident_states::Session,
        _: crate::resident_states::Id,
    ) -> Result<crate::kabuto_reference_target::Bounds, String> {
        Err("Kabuto attack current target bounds provider absent".into())
    }
    fn recovery_impact(
        &mut self,
        _: &mut crate::resident_states::Session,
        _: crate::resident_states::Id,
        _: [f32; 3],
        _: f32,
    ) -> Result<(), String> {
        Err("Kabuto recovery impact provider absent".into())
    }
    fn notify_recovery(
        &mut self,
        _: &mut crate::resident_states::Session,
        _: crate::resident_states::Id,
        _: &mut u32,
    ) -> Result<(), String> {
        Err("Kabuto recovery notification provider absent".into())
    }
    fn sound(
        &mut self,
        session: &mut crate::resident_states::Session,
        owner: crate::resident_states::Id,
        kind: Sound,
        id: u32,
    ) -> Result<(), String>;
    fn network(
        &mut self,
        session: &crate::resident_states::Session,
        owner: crate::resident_states::Id,
    ) -> Result<crate::kabuto_resource_phase::Network, String>;
    fn notify(
        &mut self,
        session: &mut crate::resident_states::Session,
        owner: crate::resident_states::Id,
        kind: Sound,
        alias: PacketWord,
        packet: &mut u32,
    ) -> Result<(), String>;
}
