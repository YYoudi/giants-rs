//! Actual source-owner bindings for attack-range sampling. Prototype PS2
//! `kabuto_attack_or_eat` remains an unknown navigation route. This service
//! does not itself select an action, publish a hit or enable ordinary attacks.
use super::*;
use crate::{kabuto_attack_range as range, kabuto_attack_sample as sample};

impl Session {
    /// Canonical typed action relationship shared with the charge producer.
    /// Normalized payload storage is never treated as an empty relationship.
    pub fn kabuto_action_target(&self, owner: Id) -> Result<Option<Id>, String> {
        self.kabuto_reference_state(owner)?;
        let actor = self.get(owner).unwrap();
        if actor.seed.storage.data().unwrap()[0x5c..0x60] != [0; 4] {
            return Err("Kabuto action target contains an unowned pointer word".into());
        }
        let target = actor.kabuto_group.as_ref().unwrap().charge.target;
        if target.is_some_and(|id| self.get(id).is_none()) {
            return Err("Kabuto action target absent or foreign".into());
        }
        Ok(target)
    }
    /// Observation of the completed prefix, including after a following refusal.
    /// It never admits a quarantined frame for replay or further mutation.
    pub fn kabuto_attack_range_observation(
        &self,
        owner: Id,
    ) -> Option<crate::kabuto_action_policy::RangeView> {
        let group = self.kabuto_group(owner)?;
        (!group.cleaned_up())
            .then_some(group.action_policy.range)
            .flatten()
    }
    /// Consume the current raw query target, retained cold definitions and real
    /// animation epoch. Bounds must come from the owning world's current-pose
    /// producer. No target identity, pose, velocity or ANM cache is supplied.
    pub(crate) fn select_kabuto_attack_range(
        &mut self,
        owner: Id,
        resources: &Resources,
        number: u64,
        mask: u32,
        mut bounds: impl FnMut(&Session, Id) -> Result<crate::kabuto_reference_target::Bounds, String>,
    ) -> Result<Option<range::Selection>, String> {
        self.check_kabuto_reference_owner(owner, resources, number)?;
        let group = self.kabuto_group(owner).unwrap();
        if group.charge.completed != Some(number)
            || !group.action_policy.running
            || group.action_policy.entered != Some(number)
            || group.reference_query.completed != Some(number)
            || group.animation_commit_entered == Some(number)
        {
            return Err(
                "Kabuto range requires the ordered query/charge before animation commit".into(),
            );
        }
        let target = self
            .kabuto_query_target_state(owner)?
            .raw
            .ok_or("Kabuto range requires the actual raw query target")?;
        if !self.kabuto_target_status(owner, Some(target), 2)? {
            return Err("Kabuto range target is not eligible for the attack route".into());
        }
        let cache = group
            .cold_animation_cache
            .as_ref()
            .ok_or("Kabuto range cold definitions absent")?
            .clone();
        if !Arc::ptr_eq(cache.specification(), &resources.specification) {
            return Err("Kabuto range cold definitions belong to another resource owner".into());
        }
        let epoch = self.get(owner).unwrap().mecc_animation_stamp;
        if epoch == 0 {
            return Err("Kabuto range has no actual preceding animation epoch".into());
        }
        range::select(
            cache.entries(),
            mask,
            &mut Current {
                session: self,
                owner,
                target,
                cache: &cache,
                epoch,
                bounds: &mut bounds,
            },
        )
    }
}
struct Current<'a, B> {
    session: &'a mut Session,
    owner: Id,
    target: Id,
    cache: &'a crate::kabuto_animation_cache::ColdCache,
    epoch: u32,
    bounds: &'a mut B,
}
impl<B> Current<'_, B> {
    fn node(
        &self,
        index: usize,
    ) -> Result<(u8, usize, &Arc<crate::specification::Prepared>), String> {
        let entry = self
            .cache
            .entries()
            .get(index)
            .ok_or("Kabuto range row absent")?;
        let slot = entry.definition.animation;
        let node = entry.node.ok_or("Kabuto range row has no retained node")?;
        let specification = self
            .cache
            .node_specification(slot)
            .ok_or("Kabuto range node resource owner absent")?;
        let references = &self
            .session
            .specifications
            .get(&self.owner.serial)
            .ok_or("Kabuto range actor references absent")?
            .0;
        if !Arc::ptr_eq(specification, references.specification()) {
            return Err(
                "Kabuto range retained node belongs to a different resource context".into(),
            );
        }
        specification
            .animations
            .get(&slot)
            .ok_or("Kabuto range node animation absent")?
            .animation
            .node(node)
            .map_err(|e| e.to_string())?;
        Ok((slot, node, specification))
    }
}
impl<B: FnMut(&Session, Id) -> Result<crate::kabuto_reference_target::Bounds, String>> range::World
    for Current<'_, B>
{
    fn rate(&mut self, index: usize) -> Result<[i32; 2], String> {
        let (slot, _, specification) = self.node(index)?;
        let timeline = specification.animations[&slot].animation.timeline;
        Ok([timeline[2], timeline[3]])
    }
    fn sample(&mut self, index: usize, tick: f32, lower_tick: f32) -> Result<f64, String> {
        if !tick.is_finite() {
            return Err("Kabuto range node tick is nonfinite".into());
        }
        let (slot, node, specification) = self.node(index)?;
        let specification = specification.clone();
        let first_tick = specification.animations[&slot].animation.timeline[0];
        // The acquired conversion consumes raw ANM ticks, not seconds/rate.
        let tick = crate::arithmetic::integer_low_word(f64::from(tick)) as i32;
        let matrix = self
            .session
            .specifications
            .get_mut(&self.owner.serial)
            .unwrap()
            .0
            .retained_node_matrix(&specification, slot, node, tick, self.epoch)?;
        // Keep completed ANM-cache effects if a later real field provider refuses.
        let source = self.session.actor_current_affine(self.owner)?;
        let target = self.session.actor_finalization(self.target)?;
        if target.phase() != crate::resident_finalization::Phase::Idle {
            return Err("Kabuto range target finalization is not current".into());
        }
        let fields = &target.state().fields;
        let target = if fields.physical {
            sample::TargetMotion::Physical {
                velocity: fields.velocity,
            }
        } else {
            let affine = self.session.actor_current_affine(self.target)?;
            let rates = self.session.actor_motion(self.target)?.rates();
            sample::TargetMotion::Model {
                velocity: fields.velocity,
                affine: crate::procedural_aim::Matrix {
                    flags: affine.flags,
                    values: affine.matrix,
                },
                rates: rates[..3].try_into().unwrap(),
            }
        };
        let bounds = (self.bounds)(self.session, self.target)?;
        sample::sample(
            Some([matrix.values[3], matrix.values[7], matrix.values[11]]),
            &sample::Input {
                source_affine: crate::procedural_aim::Matrix {
                    flags: source.flags,
                    values: source.matrix,
                },
                source_velocity: self
                    .session
                    .kabuto_group(self.owner)
                    .unwrap()
                    .motion
                    .velocity,
                target,
                lower: bounds.lower,
                upper: bounds.upper,
                first_tick,
                lower_tick,
            },
        )
        .map(|sample| sample.squared_distance)
    }
}
