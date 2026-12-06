//! Required same-owner landing services; context registration is distinct from
//! later effect actor birth, cue transport, world advancement and rendering.
use super::*;
use crate::{attached_effect_context::Pool, audio_parameters::Random};

pub struct Damage {
    pub owner: Id,
    pub kind: u32,
    pub amount: f32,
    pub position: [f32; 3],
}
pub trait Services {
    fn clip_changed(&mut self, change: ClipChange<'_>) -> Result<(), String>;
    fn authority(&mut self, session: &Session, owner: Id) -> Result<bool, String>;
    fn damage(
        &mut self,
        session: &mut Session,
        damage: Damage,
        accumulated: &mut f32,
    ) -> Result<(), String>;
    fn sound(
        &mut self,
        session: &Session,
        owner: Id,
        cue: u32,
        position: [f32; 3],
    ) -> Result<(), String>;
    fn effect(
        &mut self,
        contexts: &mut Pool<Id>,
        random: &mut Random,
        position: [f32; 3],
    ) -> Result<(), String>;
}
pub struct ClipChange<'a> {
    pub session: &'a mut Session,
    pub owner: Id,
    pub object_flags: u32,
    pub contexts: &'a mut Pool<Id>,
    pub random: &'a mut Random,
    pub slide: bool,
}
pub struct Water<'a> {
    pub water: crate::delphi_water::Context<'a>,
    pub landing: &'a mut dyn Services,
    pub display: Option<crate::delphi_display::Current<'a>>,
}
pub(super) struct World<'a> {
    pub session: &'a mut Session,
    pub owner: Id,
    pub position: [f32; 3],
    pub object_flags: u32,
    pub contexts: &'a mut Pool<Id>,
    pub services: &'a mut dyn Services,
}
impl crate::delphi_landing::World for World<'_> {
    fn clip_changed(&mut self, slide: bool, random: &mut Random) -> Result<(), String> {
        self.services.clip_changed(ClipChange {
            session: self.session,
            owner: self.owner,
            object_flags: self.object_flags,
            contexts: self.contexts,
            random,
            slide,
        })
    }
    fn authority(&mut self) -> Result<bool, String> {
        self.services.authority(self.session, self.owner)
    }
    fn damage(&mut self, amount: f32, accumulated: &mut f32) -> Result<(), String> {
        self.services.damage(
            self.session,
            Damage {
                owner: self.owner,
                kind: 0x10,
                amount,
                position: self.position,
            },
            accumulated,
        )
    }
    fn sound(&mut self, cue: u32) -> Result<(), String> {
        self.services
            .sound(self.session, self.owner, cue, self.position)
    }
    fn effect(&mut self, random: &mut Random) -> Result<(), String> {
        self.services.effect(self.contexts, random, self.position)
    }
}
