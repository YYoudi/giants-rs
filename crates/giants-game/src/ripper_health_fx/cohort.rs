//! Ordinary owner of one health item's attached guide and persistent paired
//! glow children across real host frames. The guide owns no draw; its source56
//! channels construct the visible children. Prototype PS2 `fx_logic`,
//! `fx_processOpCodes` and `object_render` remain unknown search routes: this
//! partial cohort schedule, its draw view and teardown are compositions.
use crate::{
    animation_epoch::Stamp,
    attached_effect_context::{Creation, Id as ContextId, Paired, PairedInput, Pool},
    audio_parameters::Random,
    object_time::{self, SlowArea},
    procedural_aim::Matrix,
    resident_states::{Id as Actor, Session, TimedEffectServices},
    scene_resources::SceneResources,
    timed_effect_object::{Step, Timed},
};
use std::collections::BTreeSet;

pub struct Frame<'a> {
    pub number: u64,
    pub global_seconds: f32,
    pub areas: &'a [SlowArea],
}
pub struct Update<'a> {
    pub pool: &'a mut Pool<Actor>,
    pub resources: &'a SceneResources,
    pub random: &'a mut Random,
    pub stamp: &'a mut Stamp,
}
#[derive(Default)]
pub struct Prepared {
    pub born: Vec<Actor>,
    /// Actual common-list order, not birth order.
    pub callbacks: Vec<(Actor, Step)>,
}
/// The guide is bound to its item; each child to one guide reference.
/// Children keep their source lifetime and leave only through `cleanup`.
pub struct Cohort {
    ticket: u64,
    item: Actor,
    guide: Actor,
    children: BTreeSet<Actor>,
    pending: Vec<ContextId>,
    last_frame: Option<u64>,
    frame_open: bool,
    failure: Option<String>,
}
struct Emission<'a> {
    pool: &'a mut Pool<Actor>,
    random: &'a mut Random,
    pending: &'a mut Vec<ContextId>,
}
impl TimedEffectServices for Emission<'_> {
    fn physical(&mut self, _: &mut Session, _: Actor, _: f32) -> Result<(), String> {
        Err("health guide unexpectedly requested physical integration".into())
    }
    fn gravity(&mut self, _: &mut Session, _: Actor) -> Result<(), String> {
        Err("health guide unexpectedly requested gravity".into())
    }
    fn retire(
        &mut self,
        _: &mut Session,
        _: Actor,
        _: &giants_formats::effect_image::Image,
        _: Option<&crate::effect_scene::RetirementBinding>,
    ) -> Result<(), String> {
        Err("untimed guide has no source expiry request".into())
    }
    fn reference_emission(
        &mut self,
        session: &mut Session,
        actor: Actor,
        seconds: f32,
    ) -> Result<(), String> {
        let pool = &mut *self.pool;
        let random = &mut *self.random;
        let pending = &mut *self.pending;
        session.emit_timed_references(
            actor,
            seconds,
            random,
            |session, image, configuration, selected, random| {
                if !pool.uses_image(image) {
                    return Err("actual effect image differs".into());
                }
                let pair = selected.attachment()?;
                let fields = session
                    .get(actor)
                    .and_then(|a| a.construction_fields.as_ref())
                    .ok_or("health guide fields absent")?;
                let offset = image
                    .find(&configuration.effect)
                    .ok_or("actual child entry absent")?
                    .1
                    .offset;
                let Creation::Prepared(context) = pool
                    .prepare_paired_offset_invariant(
                        offset,
                        PairedInput {
                            binding: Paired {
                                parent: actor,
                                child_reference: pair.child_reference,
                                parent_reference: pair.parent_reference,
                            },
                            position: fields.position,
                            object_flags: fields.object_flags,
                            render_flags: 0,
                        },
                        random,
                    )?
                    .0
                else {
                    return Err("required paired context absent".into());
                };
                pending.push(context);
                Ok(())
            },
        )
    }
}
struct Persistent;
impl TimedEffectServices for Persistent {
    fn physical(&mut self, _: &mut Session, _: Actor, _: f32) -> Result<(), String> {
        Err("persistent health glow unexpectedly requested physical integration".into())
    }
    fn gravity(&mut self, _: &mut Session, _: Actor) -> Result<(), String> {
        Err("persistent health glow unexpectedly requested gravity".into())
    }
    fn retire(
        &mut self,
        _: &mut Session,
        _: Actor,
        _: &giants_formats::effect_image::Image,
        _: Option<&crate::effect_scene::RetirementBinding>,
    ) -> Result<(), String> {
        Err("persistent health glow has no source expiry request".into())
    }
}
/// Shared attachment support: the parent's current affine times its selected
/// reference, with the parent's own scale. No reference is invented.
fn support(session: &Session, parent: Actor, tag: u32) -> Result<(Matrix, f32), String> {
    // An ordinary actor supplies its current contact affine; a timed guide
    // supplies the cache its completed parented preparation just published.
    let (cached, scale) = if session.timed_attached_binding(parent).is_some() {
        session.timed_attached_cache(parent)?
    } else {
        let fields = session
            .get(parent)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("attached support fields absent")?;
        (session.actor_current_affine(parent)?, fields.scale)
    };
    let mut anchor = Matrix {
        flags: cached.flags,
        values: cached.matrix,
    };
    if (tag as u8 as i8) >= 0 {
        let index = usize::try_from(tag).map_err(|_| "attached reference index invalid")?;
        let reference = session
            .current_reference_matrices(parent)?
            .get(index)
            .copied()
            .ok_or("attached reference outside acquired array")?;
        anchor = anchor.mul(reference).map_err(str::to_owned)?;
    }
    Ok((anchor, scale))
}
fn seconds(session: &Session, actor: Actor, frame: &Frame<'_>) -> Result<f32, String> {
    let fields = session
        .get(actor)
        .and_then(|a| a.construction_fields.as_ref())
        .ok_or("timed body fields absent")?;
    Ok(object_time::seconds(
        frame.global_seconds,
        Some(object_time::Sample {
            owner: fields.dispatch_context,
            position: fields.position,
        }),
        None,
        frame.areas,
    ) as f32)
}
impl Cohort {
    /// Publish the source guide under its actual prepared mode4 context. The
    /// context is consumed; drawing, children and world admission stay separate.
    pub fn adopt(
        session: &mut Session,
        pool: &mut Pool<Actor>,
        resources: &SceneResources,
        item: Actor,
        origin: ContextId,
    ) -> Result<Self, String> {
        if session.ticket() != pool.ticket() {
            return Err("health cohort Session and pool tickets differ".into());
        }
        let context = pool
            .get(origin)
            .ok_or("health guide context absent, foreign or retired")?;
        if context.recipient() != Some(item) || context.flags() != 4 {
            return Err("health guide context is not its item's mode4 request".into());
        }
        let body = Timed::health_guide(resources, origin, context)?;
        let guide = session.adopt_timed_attached(body)?;
        pool.release_prepared(origin)?;
        Ok(Self {
            ticket: session.ticket(),
            item,
            guide,
            children: BTreeSet::new(),
            pending: Vec::new(),
            last_frame: None,
            frame_open: false,
            failure: None,
        })
    }
    pub fn guide(&self) -> Actor {
        self.guide
    }
    pub fn children(&self) -> impl Iterator<Item = Actor> + '_ {
        self.children.iter().copied()
    }
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
    fn check(&self, session: &Session, pool: &Pool<Actor>) -> Result<(), String> {
        if self.ticket != session.ticket() || self.ticket != pool.ticket() {
            return Err("health cohort belongs to another Session".into());
        }
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        Ok(())
    }
    fn ordered(&self, session: &Session) -> Result<Vec<Actor>, String> {
        let ordered = session
            .list(0)
            .into_iter()
            .filter(|actor| self.children.contains(actor))
            .collect::<Vec<_>>();
        if ordered.len() != self.children.len() {
            return Err("health glow common-list membership absent".into());
        }
        Ok(ordered)
    }
    /// Guide emission precedes its children's binding; children follow their
    /// current Session common-list order. Surrounding actor/context interleaving
    /// remains the composing application's explicit schedule.
    pub fn advance(
        &mut self,
        session: &mut Session,
        frame: Frame<'_>,
        update: Update<'_>,
    ) -> Result<Prepared, String> {
        self.check(session, update.pool)?;
        if self.frame_open || self.last_frame.is_some_and(|last| frame.number <= last) {
            return Err("health cohort frame already consumed or cleanup pending".into());
        }
        if !frame.global_seconds.is_finite()
            || frame.global_seconds < 0.
            || frame.areas.iter().any(|a| {
                !a.center
                    .into_iter()
                    .chain([a.radius_squared, a.factor])
                    .all(f32::is_finite)
            })
        {
            return Err("health cohort requires actual finite world clocks and areas".into());
        }
        self.last_frame = Some(frame.number);
        self.frame_open = true;
        let result = self.advance_inner(session, &frame, update);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    fn advance_inner(
        &mut self,
        session: &mut Session,
        frame: &Frame<'_>,
        update: Update<'_>,
    ) -> Result<Prepared, String> {
        let mut prepared = Prepared::default();
        for context in self.pending.drain(..) {
            let glow = update
                .pool
                .get(context)
                .ok_or("health glow context absent or retired")?;
            let body = Timed::health_glow(update.resources, context, glow)?;
            let child = session.adopt_timed_attached(body)?;
            update.pool.release_prepared(context)?;
            self.children.insert(child);
            prepared.born.push(child);
        }
        if !session.list(0).contains(&self.guide) {
            return Err("health guide common-list membership absent".into());
        }
        let (anchor, scale) = support(session, self.item, u32::MAX)?;
        let step = {
            let mut consumer = Emission {
                pool: update.pool,
                random: update.random,
                pending: &mut self.pending,
            };
            session.prepare_timed_attached(
                self.guide,
                anchor,
                scale,
                seconds(session, self.guide, frame)?,
                update.stamp,
                &mut consumer,
            )?
        };
        prepared.callbacks.push((self.guide, step));
        let (anchor, scale) = support(session, self.guide, u32::MAX)?;
        for child in self.ordered(session)? {
            let (_, tag, _) = session
                .timed_attached_binding(child)
                .filter(|(parent, _, _)| *parent == self.guide)
                .ok_or("health glow lost its guide binding")?;
            let mut reference = anchor;
            if (tag as u8 as i8) >= 0 {
                let index = usize::try_from(tag).map_err(|_| "attached reference index invalid")?;
                let local = session
                    .current_reference_matrices(self.guide)?
                    .get(index)
                    .copied()
                    .ok_or("attached reference outside acquired array")?;
                reference = anchor.mul(local).map_err(str::to_owned)?;
            }
            let step = session.prepare_timed_attached(
                child,
                reference,
                scale,
                seconds(session, child, frame)?,
                update.stamp,
                &mut Persistent,
            )?;
            prepared.callbacks.push((child, step));
        }
        Ok(prepared)
    }
    /// Close the frame after the composing owner consumed the draw inputs.
    pub fn consume(&mut self) {
        self.frame_open = false;
    }
    /// Release order follows attachment: every child, then the guide. The item
    /// actor itself keeps its ordinary owner; nothing is retried after a failure.
    pub fn cleanup(&mut self, session: &mut Session, pool: &Pool<Actor>) -> Result<(), String> {
        self.check(session, pool)?;
        if self.frame_open {
            return Err("health cohort frame is still being consumed".into());
        }
        let result: Result<(), String> = (|| {
            for child in self.ordered(session)? {
                session.destroy_attached_mixed_particle(child, pool)?;
                self.children.remove(&child);
            }
            session.destroy_attached_mixed_particle(self.guide, pool)?;
            Ok(())
        })();
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
}
