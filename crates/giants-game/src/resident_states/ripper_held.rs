//! Owned class230 -> controlled-Mecc parent/reference stores and normal lock
//! composition. Prototype PS2 `ripper_move` / `object_lock_logic` remain unknown
//! naming routes. Throw delegates to the existing owned kind3 hurt consumer.
use super::*;
use crate::{
    arithmetic::Precision,
    controlled_mecc::{HitPose, HitState},
    procedural_aim::Matrix,
};

pub trait Services:
    crate::ripper_primary_turn::Services<Id, crate::attached_effect_context::Id>
{
    fn preflight_held_player(
        &mut self,
        _session: &Session,
        _source: Id,
        _target: Id,
        _step: u64,
    ) -> Result<(), String> {
        Err("actual held-player pose/controller consumer unavailable".into())
    }
    fn start_held_player(&mut self, _session: &Session, _start: HoldStart) -> Result<(), String> {
        Err("actual held-player start consumer unavailable".into())
    }
    fn throw_held_player(
        &mut self,
        _session: &mut Session,
        _source: Id,
        _target: Id,
        _state: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        _random: &mut crate::audio_parameters::Random,
    ) -> Result<(), String> {
        Err("actual held-player detach/impulse/hurt consumer unavailable".into())
    }
    fn release_held_player(
        &mut self,
        _session: &Session,
        _release: HoldRelease,
    ) -> Result<(), String> {
        Err("actual held-player release consumer unavailable".into())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HeldPlayer {
    source: Id,
    epoch: u64,
    pub(crate) matrix: Option<[f32; 16]>,
}
impl HeldPlayer {
    pub fn source(self) -> Id {
        self.source
    }
    pub fn matrix(self) -> Option<[f32; 16]> {
        self.matrix
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Owned {
    pub(super) active: bool,
    pub(super) source: Id,
    epoch: u64,
    started_step: u64,
    pose_epoch: Option<u64>,
    pose_step: Option<u64>,
    affine: Option<crate::actor_affine::Cache>,
}
#[cfg(test)]
impl Owned {
    pub(super) fn fixture(source: Id, epoch: u64, step: u64) -> Self {
        Self {
            active: true,
            source,
            epoch,
            started_step: step,
            pose_epoch: None,
            pose_step: None,
            affine: None,
        }
    }
    pub(super) fn fixture_token(self) -> HeldPlayer {
        HeldPlayer {
            source: self.source,
            epoch: self.epoch,
            matrix: None,
        }
    }
    pub(super) fn fixture_lock(mut self, step: u64, affine: crate::actor_affine::Cache) -> Self {
        self.pose_step = Some(step);
        self.affine = Some(affine);
        self
    }
}
#[derive(Clone, Copy, Debug)]
pub struct HoldStart {
    owner: Id,
    source: Id,
    epoch: u64,
    step: u64,
    pose: HitPose,
    state: HitState,
}
#[derive(Clone, Copy, Debug)]
pub struct HoldPose {
    owner: Id,
    source: Id,
    epoch: u64,
    step: u64,
    before: HitPose,
    state: HitState,
    position: [f32; 3],
    affine: [f32; 16],
}
#[derive(Clone, Copy, Debug)]
pub struct ThrowParameters {
    pub horizontal: f32,
    pub vertical: f32,
    pub damage: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct HoldRelease {
    owner: Id,
    source: Id,
    epoch: u64,
    step: u64,
    pose: HitPose,
    before: HitState,
    after: HitState,
    marked_source: bool,
}
impl HoldRelease {
    pub fn owner(self) -> Id {
        self.owner
    }
    pub fn source(self) -> Id {
        self.source
    }
    pub fn step(self) -> u64 {
        self.step
    }
    pub fn validate_controller(
        self,
        session: &Session,
        owner: Id,
        token: HeldPlayer,
        current: HitPose,
        before: HitState,
    ) -> Result<HitState, String> {
        let a = session.get(owner).ok_or("held release actor absent")?;
        let held = a.ripper_held.ok_or("held release binding absent")?;
        let source = session
            .get(self.source)
            .ok_or("held release source absent")?;
        let motion = session.controlled_mecc_motion(owner, self.step)?;
        if owner != self.owner
            || token.source != self.source
            || token.epoch != held.epoch
            || held.source != self.source
            || held.active
            || a.presentation_parent.is_some()
            || source.ripper_primary_epoch != self.epoch
            || if self.marked_source {
                source.ripper_primary_running
                    || source.world_tick_running
                    || source
                        .construction_fields
                        .as_ref()
                        .is_none_or(|f| f.object_flags & 0x8000 == 0)
                    || !self.before.same_bits(self.after)
            } else {
                !source.ripper_primary_running
            }
            || !same_pose(current, self.pose)
            || !before.same_bits(self.before)
            || !self.after.same_bits(HitState {
                health: session.mecc_health(owner)?,
                velocity: motion.frame.velocity,
            })
        {
            return Err("held release is stale or differs from the actual controller".into());
        }
        Ok(self.after)
    }
}
fn same_pose(a: HitPose, b: HitPose) -> bool {
    a.position.map(f32::to_bits) == b.position.map(f32::to_bits)
        && a.angles.map(f32::to_bits) == b.angles.map(f32::to_bits)
        && a.scale.to_bits() == b.scale.to_bits()
}
fn pose(f: &crate::actor_fields::Fields) -> HitPose {
    HitPose {
        position: f.position,
        angles: f.angles,
        scale: f.scale,
    }
}
impl HoldStart {
    pub fn owner(self) -> Id {
        self.owner
    }
    pub fn source(self) -> Id {
        self.source
    }
    pub fn step(self) -> u64 {
        self.step
    }
    /// Only the actual controller can consume this start once, while its
    /// canonical parent write is current. No pose is supplied by the token.
    pub fn validate_controller(
        self,
        session: &Session,
        owner: Id,
        current: HitPose,
        state: HitState,
    ) -> Result<HeldPlayer, String> {
        let a = session.get(owner).ok_or("held start actor absent")?;
        let held = a.ripper_held.ok_or("held start binding absent")?;
        let source = session.get(self.source).ok_or("held start source absent")?;
        if owner != self.owner
            || held.source != self.source
            || held.epoch != self.epoch
            || !held.active
            || held.started_step != self.step
            || held.pose_step.is_some()
            || a.presentation_parent != Some(self.source)
            || a.attachment.is_some()
            || !source.ripper_primary_running
            || source.ripper_primary_epoch != self.epoch
            || !same_pose(current, self.pose)
            || !state.same_bits(self.state)
            || !same_pose(pose(a.construction_fields.as_ref().unwrap()), self.pose)
        {
            return Err("held start is stale, foreign or differs from the real controller".into());
        }
        Ok(HeldPlayer {
            source: self.source,
            epoch: self.epoch,
            matrix: None,
        })
    }
}
impl HoldPose {
    pub fn owner(self) -> Id {
        self.owner
    }
    pub fn source(self) -> Id {
        self.source
    }
    pub fn step(self) -> u64 {
        self.step
    }
    pub fn position(self) -> [f32; 3] {
        self.position
    }
    pub fn validate_controller(
        self,
        session: &Session,
        owner: Id,
        token: HeldPlayer,
        current: HitPose,
        state: HitState,
    ) -> Result<HeldPlayer, String> {
        let a = session.get(owner).ok_or("held pose actor absent")?;
        let held = a.ripper_held.ok_or("held pose binding absent")?;
        let canonical = a
            .controlled_motion
            .as_ref()
            .ok_or("held pose motion absent")?;
        if owner != self.owner
            || token.source != self.source
            || token.epoch != self.epoch
            || !held.active
            || held.source != self.source
            || held.epoch != self.epoch
            || held.pose_step != Some(self.step)
            || canonical.step != self.step
            || a.presentation_parent != Some(self.source)
            || !same_pose(current, self.before)
            || !state.same_bits(self.state)
            || canonical.frame.position.map(f32::to_bits) != self.position.map(f32::to_bits)
            || held
                .affine
                .is_none_or(|c| c.matrix.map(f32::to_bits) != self.affine.map(f32::to_bits))
        {
            return Err("held pose is stale, foreign or differs from the real controller".into());
        }
        Ok(HeldPlayer {
            matrix: Some(self.affine),
            ..token
        })
    }
}
impl Session {
    /// Bounded common reference prefix: a marked parent clears this cold Mecc's
    /// parent, retaining refs4/0 and velocity. Linked-kill children need their
    /// actual death consumer and are deliberately outside this operation.
    pub fn release_marked_ripper_parent(
        &mut self,
        target: Id,
        step: u64,
    ) -> Result<Option<HoldRelease>, String> {
        let child = self.get(target).ok_or("marked held target absent")?;
        let Some(held) = child.ripper_held.filter(|h| h.active) else {
            return Ok(None);
        };
        let source = self.get(held.source).ok_or("marked held source absent")?;
        let sf = source
            .construction_fields
            .as_ref()
            .ok_or("marked held source fields absent")?;
        if sf.object_flags & 0x8000 == 0 {
            return Ok(None);
        }
        let f = child
            .construction_fields
            .as_ref()
            .ok_or("marked held target fields absent")?;
        let motion = child
            .controlled_motion
            .as_ref()
            .ok_or("marked held actual motion absent")?;
        if source.class != 230
            || !source.acquired_construction
            || source.seed.storage.state() != 23
            || source.ripper_primary_running
            || source.world_tick_running
            || child.class != 2
            || child.attachment.is_some()
            || child.presentation_parent != Some(held.source)
            || f.object_flags & 0x400000 != 0
            || !motion.current(f, step)
        {
            return Err(
                "marked held reference requires its actual completed cold, non-linked-kill owners"
                    .into(),
            );
        }
        let state = HitState {
            health: self.mecc_health(target)?,
            velocity: motion.frame.velocity,
        };
        let release = HoldRelease {
            owner: target,
            source: held.source,
            epoch: source.ripper_primary_epoch,
            step,
            pose: pose(f),
            before: state,
            after: state,
            marked_source: true,
        };
        let child = self.residents.get_mut(&target.serial).unwrap();
        child.presentation_parent = None;
        child.ripper_held.as_mut().unwrap().active = false;
        Ok(Some(release))
    }
    /// Read-only current successful throw receipt, before the next primary
    /// replaces the source operation. An inactive binding alone proves none.
    pub fn ripper_player_throw(&self, target: Id) -> Option<(Id, u64)> {
        let held = self.get(target)?.ripper_held?;
        let attempt = self.get(held.source)?.ripper_melee.as_ref()?;
        (!held.active
            && attempt.throw
            && attempt.target == target
            && attempt.phase == ripper_melee::Phase::Complete
            && attempt.failure.is_none())
        .then_some((held.source, attempt.step))
    }
    /// Actual mode70 parent-clear / impulse / kind3 sequence. The legacy
    /// RipperMelee response name covers the shared kind3 callback; its private
    /// operation distinguishes this throw from the mode42/68 melee producers.
    #[allow(clippy::too_many_arguments)]
    pub fn throw_ripper_held_player(
        &mut self,
        source: Id,
        target: Id,
        state: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        parameters: ThrowParameters,
        step: u64,
        random: &mut crate::audio_parameters::Random,
        services: &mut (impl Services + RipperMeleeServices),
    ) -> Result<(), String> {
        let parent = self.ordinary_frame_actor(source)?;
        let pf = parent.construction_fields.as_ref().unwrap();
        let child = self.get(target).ok_or("throw target absent")?;
        let held = child.ripper_held.ok_or("throw binding absent")?;
        let cf = child.construction_fields.as_ref().unwrap();
        let motion = self.controlled_mecc_motion(target, step)?.frame;
        if parent.class != 230
            || !parent.ripper_primary_running
            || parent.ripper_primary_epoch == 0
            || parent.ripper_melee.is_some()
            || self.state23_snapshot(source)?.mode != 70
            || state.entry.mode != 70
            || state.entry.class != 230
            || state.primary[0] != 51
            || f32::from_bits(state.primary[1]) < 3.433_333_4
            || parent.channels.is_none_or(|c| c[0] != state.primary)
            || pf.angles[0].to_bits() != state.steering.heading.to_bits()
            || pf.scale <= 0.
            || !held.active
            || held.source != source
            || child.presentation_parent != Some(source)
            || child.attachment.is_some()
            || !self.mecc_health(target)?.alive()
            || [
                parameters.horizontal,
                parameters.vertical,
                parameters.damage,
            ]
            .into_iter()
            .any(|v| !v.is_finite())
            || parameters.damage <= 0.
        {
            return Err("throw differs from the actual current mode70 held target/frame".into());
        }
        let direction = crate::facing_direction::direction(pf.angles[0], 0., Precision::Double53)?;
        let scaled =
            |v: f32, axis: f32| ((f64::from(v) * f64::from(axis)) * f64::from(pf.scale)) as f32;
        let velocity = [
            scaled(parameters.horizontal, direction[0]),
            scaled(parameters.horizontal, direction[1]),
            (f64::from(parameters.vertical) * f64::from(pf.scale)) as f32,
        ];
        if !velocity.into_iter().all(f32::is_finite) {
            return Err("throw impulse overflow".into());
        }
        let before = HitState {
            health: self.mecc_health(target)?,
            velocity: motion.velocity,
        };
        let release = HoldRelease {
            owner: target,
            source,
            epoch: parent.ripper_primary_epoch,
            step,
            pose: pose(cf),
            before,
            after: HitState { velocity, ..before },
            marked_source: false,
        };
        let epoch = parent.ripper_primary_epoch;
        let child = self.residents.get_mut(&target.serial).unwrap();
        child.presentation_parent = None;
        child.ripper_held.as_mut().unwrap().active = false;
        child.controlled_motion.as_mut().unwrap().frame.velocity = velocity;
        self.residents.get_mut(&source.serial).unwrap().ripper_melee =
            Some(ripper_melee::Attempt {
                epoch,
                target,
                step,
                phase: ripper_melee::Phase::Wrapper,
                failure: None,
                throw: true,
            });
        let result = services.release_held_player(self, release).and_then(|()| {
            ripper_melee::run_kind3(
                self,
                source,
                target,
                step,
                parameters.damage,
                random,
                services,
            )
        });
        let attempt = self
            .residents
            .get_mut(&source.serial)
            .and_then(|a| a.ripper_melee.as_mut())
            .ok_or("throw callback removed its source operation")?;
        attempt.phase = if result.is_ok() {
            ripper_melee::Phase::Complete
        } else {
            ripper_melee::Phase::Failed
        };
        attempt.failure = result.as_ref().err().cloned();
        result
    }
    pub(super) fn ripper_held_target(&self, source: Id) -> Result<Option<Id>, String> {
        for id in self.list(1) {
            let a = self.get(id).ok_or("held lookup actor absent")?;
            let f = a
                .construction_fields
                .as_ref()
                .ok_or("held lookup fields absent")?;
            if a.presentation_parent != Some(source)
                && a.attachment.is_none_or(|b| b.parent != source)
            {
                continue;
            }
            if f.object_flags & 0x4000_c000 != 0 {
                continue;
            }
            if a.class != 2 || a.seed.storage.state() != 2 {
                return Err(
                    "held lookup target requires its actual health/controller consumer".into(),
                );
            }
            let health = self.mecc_health(id)?;
            if !health.alive() {
                continue;
            }
            if a.ripper_held
                .is_none_or(|h| !h.active || h.source != source)
                || !self.controlled_parent_is_owned(id)
            {
                return Err("held lookup lacks its actual owned grab binding".into());
            }
            return Ok(Some(id));
        }
        Ok(None)
    }
    pub fn ripper_held_player(&self, target: Id) -> Option<Id> {
        self.get(target)?
            .ripper_held
            .filter(|h| h.active)
            .map(|h| h.source)
    }
    pub(super) fn ripper_held_contact_affine(
        &self,
        target: Id,
    ) -> Result<crate::actor_affine::Cache, String> {
        let a = self.get(target).ok_or("held contact owner absent")?;
        let h = a.ripper_held.ok_or("held contact binding absent")?;
        let motion = a
            .controlled_motion
            .as_ref()
            .ok_or("held contact step absent")?;
        if h.pose_step == Some(motion.step) {
            return self.current_ripper_held_affine(target);
        }
        let f = a.construction_fields.as_ref().unwrap();
        let cache = h
            .affine
            .ok_or("held contact retained world-lock pose absent")?;
        if !self.controlled_parent_is_owned(target)
            || h.pose_step.and_then(|s| s.checked_add(1)) != Some(motion.step)
            || motion.frame.before.map(f32::to_bits) != f.position.map(f32::to_bits)
            || !motion.current(f, motion.step)
            || [cache.matrix[3], cache.matrix[7], cache.matrix[11]].map(f32::to_bits)
                != f.position.map(f32::to_bits)
        {
            return Err("held contact has no actual retained preceding lock pose".into());
        }
        Ok(cache)
    }
    pub(super) fn controlled_parent_is_owned(&self, target: Id) -> bool {
        let Some(victim) = self.get(target) else {
            return false;
        };
        if victim.attachment.is_some() {
            return false;
        }
        match victim.presentation_parent {
            None => victim.ripper_held.is_none_or(|h| !h.active),
            Some(parent) => victim.ripper_held.is_some_and(|h| {
                h.active
                    && h.source == parent
                    && self.get(parent).is_some_and(|p| {
                        p.class == 230
                            && p.seed.storage.state() == 23
                            && p.acquired_construction
                            && p.ripper_primary_epoch >= h.epoch
                            // A marked parent still owns this reference until
                            // the explicit common-prefix/controller release.
                            // This authorizes no further parent pose callback.
                            && p.construction_fields.is_some()
                    })
            }),
        }
    }
    pub(super) fn current_ripper_held_affine(
        &self,
        target: Id,
    ) -> Result<crate::actor_affine::Cache, String> {
        let a = self.get(target).ok_or("held affine owner absent")?;
        let h = a.ripper_held.ok_or("held affine binding absent")?;
        let motion = a
            .controlled_motion
            .as_ref()
            .ok_or("held affine controlled step absent")?;
        let f = a.construction_fields.as_ref().unwrap();
        let cache = h
            .affine
            .ok_or("held affine actual world-lock producer absent")?;
        if !self.controlled_parent_is_owned(target)
            || h.pose_step != Some(motion.step)
            || !motion.current(f, motion.step)
            || [cache.matrix[3], cache.matrix[7], cache.matrix[11]].map(f32::to_bits)
                != f.position.map(f32::to_bits)
        {
            return Err("held affine is stale or differs from its owned world-lock pose".into());
        }
        Ok(cache)
    }
    /// Direct source writes only. The caller must have selected this real
    /// target and preflighted the actual controller consumer before calling.
    pub(super) fn begin_ripper_held_player(
        &mut self,
        source: Id,
        target: Id,
        state: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        contact: &crate::controlled_mecc_contacts::Snapshot,
    ) -> Result<HoldStart, String> {
        contact.validate_current(self, target, contact.step)?;
        contact.grab_child_reference()?;
        let a = self.ordinary_frame_actor(source)?;
        let f = a.construction_fields.as_ref().unwrap();
        let victim = self.get(target).ok_or("held target absent")?;
        let vf = victim.construction_fields.as_ref().unwrap();
        let health = self.mecc_health(target)?;
        let before = self.controlled_mecc_motion(target, contact.step)?.frame;
        if a.class != 230
            || !a.ripper_primary_running
            || a.ripper_primary_epoch == 0
            || self.state23_snapshot(source)?.mode != 69
            || state.entry.mode != 70
            || state.entry.class != 230
            || state.primary[0] != 51
            || a.channels.is_none_or(|c| c[0] != state.primary)
            || f.position.map(f32::to_bits) != state.entry.position.map(f32::to_bits)
            || f.dispatch_context != state.entry.context
            || !health.alive()
            || victim.ripper_held.is_some_and(|h| h.active)
            || victim.presentation_parent.is_some()
            || victim.attachment.is_some()
            || victim.retained_attachment_words.is_some()
            || vf.response_flags & 0x0200_9000 != 0
        {
            return Err("held start differs from the acquired ordinary grab/Mecc profile".into());
        }
        let epoch = a.ripper_primary_epoch;
        let start = HoldStart {
            owner: target,
            source,
            epoch,
            step: contact.step,
            pose: pose(vf),
            state: HitState {
                health,
                velocity: before.velocity,
            },
        };
        let victim = self.residents.get_mut(&target.serial).unwrap();
        // These are child reference4 / parent reference0; no independent
        // behavior word is inferred or overwritten by this narrow producer.
        victim.presentation_parent = Some(source);
        victim.ripper_held = Some(Owned {
            active: true,
            source,
            epoch,
            started_step: contact.step,
            pose_epoch: None,
            pose_step: None,
            affine: None,
        });
        Ok(start)
    }

    pub fn advance_ripper_held_player_pose(
        &mut self,
        target: Id,
        contact: &crate::controlled_mecc_contacts::Snapshot,
    ) -> Result<HoldPose, String> {
        let victim = self.get(target).ok_or("held pose target absent")?;
        let held = victim.ripper_held.ok_or("held pose binding absent")?;
        contact.validate_current(self, target, contact.step)?;
        let vf = victim.construction_fields.as_ref().unwrap();
        let motion = victim
            .controlled_motion
            .as_ref()
            .ok_or("held pose actual motion absent")?;
        let owner = self.ordinary_frame_actor(held.source)?;
        if victim.presentation_parent != Some(held.source)
            || victim.attachment.is_some()
            || motion.step != contact.step
            || !motion.current(vf, contact.step)
            || held.pose_epoch == Some(owner.ripper_primary_epoch)
            || owner.ripper_primary_running
            || owner
                .world_tick
                .as_ref()
                .is_none_or(|t| t.phase() != crate::actor_world_tick::Phase::Finished)
            || vf.response_flags & 0x0200_9000 != 0
        {
            return Err(
                "held pose requires the current completed parent and controlled step".into(),
            );
        }
        let child_reference = contact.grab_child_reference()?;
        let parent = self.actor_current_affine(held.source)?;
        let reference = *self
            .current_reference_matrices(held.source)?
            .first()
            .ok_or("held source reference0 absent")?;
        let pf = owner.construction_fields.as_ref().unwrap();
        let mut matrix = crate::effect_attachment::initial_child_matrix(
            Matrix {
                flags: parent.flags,
                values: parent.matrix,
            },
            reference,
            child_reference,
            vf.scale,
            pf.scale,
        )?;
        matrix.values[11] =
            (f64::from(matrix.values[11]) + f64::from(f32::from_bits(vf.configuration[17]))) as f32;
        if !matrix.values.into_iter().all(f32::is_finite) {
            return Err("held world matrix outside finite source profile".into());
        }
        let position = [matrix.values[3], matrix.values[7], matrix.values[11]];
        let result = HoldPose {
            owner: target,
            source: held.source,
            epoch: held.epoch,
            step: contact.step,
            before: pose(vf),
            state: HitState {
                health: self.mecc_health(target)?,
                velocity: motion.frame.velocity,
            },
            position,
            affine: matrix.values,
        };
        let parent_epoch = owner.ripper_primary_epoch;
        let victim = self.residents.get_mut(&target.serial).unwrap();
        let f = victim.construction_fields.as_mut().unwrap();
        let previous_history = f.current;
        f.previous = previous_history;
        f.position = position;
        f.current = position;
        let motion = victim.controlled_motion.as_mut().unwrap();
        motion.frame.position = position;
        motion.frame.contact_previous = position;
        motion.previous_history = previous_history;
        let held = victim.ripper_held.as_mut().unwrap();
        held.pose_epoch = Some(parent_epoch);
        held.pose_step = Some(contact.step);
        held.affine = Some(crate::actor_affine::Cache {
            flags: matrix.flags,
            matrix: matrix.values,
        });
        Ok(result)
    }
}
