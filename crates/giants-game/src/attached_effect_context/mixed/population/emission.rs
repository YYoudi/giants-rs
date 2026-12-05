//! Position-only fixed requests over the canonical Session and actual FX pool.
//! Context preparation is deferred to the following context phase; it is not
//! descendant construction, callback availability or a rendered-effect receipt.
use super::*;
use crate::{actor_environment, resident_states::TimedEffectServices};

pub(super) struct World<'a, W> {
    pub inner: &'a mut W,
    pub pool: &'a mut Pool<Actor>,
    pub random: &'a mut Random,
    pub pending: &'a mut Vec<Id>,
}
impl<W: TimedEffectPreparationServices> TimedEffectServices for World<'_, W> {
    fn physical(
        &mut self,
        session: &mut Session,
        actor: Actor,
        seconds: f32,
    ) -> Result<(), String> {
        self.inner.physical(session, actor, seconds)
    }
    fn gravity(&mut self, session: &mut Session, actor: Actor) -> Result<(), String> {
        self.inner.gravity(session, actor)
    }
    fn particle_contact(&mut self, session: &mut Session, actor: Actor) -> Result<(), String> {
        self.inner.particle_contact(session, actor)
    }
    fn ground_contact(
        &mut self,
        session: &mut Session,
        actor: Actor,
        image: &giants_formats::effect_image::Image,
        source: &crate::effect_ground_emission::Source,
    ) -> Result<(), String> {
        self.inner.ground_contact(session, actor, image, source)
    }
    fn retire(
        &mut self,
        session: &mut Session,
        actor: Actor,
        image: &giants_formats::effect_image::Image,
        binding: Option<&crate::effect_scene::RetirementBinding>,
    ) -> Result<(), String> {
        self.inner.retire(session, actor, image, binding)
    }
    fn fixed_emission(
        &mut self,
        session: &mut Session,
        actor: Actor,
        seconds: f32,
    ) -> Result<(), String> {
        let fields = session
            .get(actor)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("fixed emission actual header absent")?;
        if fields.object_flags & 0x400 != 0 || fields.response_flags & (0x400 | 0x1000) != 0 {
            return Err(
                "fixed emission inherited request flags require their actual consumer".into(),
            );
        }
        session.emit_timed_fixed(actor, seconds, |_, registration, point| {
            if !self.pool.uses_image(registration.source()) {
                return Err("fixed emission source differs from live pool".into());
            }
            let (creation, _) = self.pool.prepare_positional_offset(
                Some(registration.entry_offset),
                point,
                self.random,
            )?;
            let Creation::Prepared(context) = creation else {
                return Err("fixed emission declared descendant did not prepare".into());
            };
            self.pending.push(context);
            Ok(())
        })
    }
}
impl<W: TimedEffectPreparationServices> TimedEffectPreparationServices for World<'_, W> {
    fn release_footprint(
        &mut self,
        session: &Session,
        actor: Actor,
        footprint: Option<u32>,
    ) -> Result<(), String> {
        self.inner.release_footprint(session, actor, footprint)
    }
    fn environment(
        &mut self,
        session: &Session,
        actor: Actor,
        input: actor_environment::Input,
    ) -> Result<actor_environment::Output, actor_environment::Failure> {
        self.inner.environment(session, actor, input)
    }
}
