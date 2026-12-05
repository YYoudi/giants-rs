use super::*;
use crate::{
    kabuto_action_policy::Next, kabuto_action_select::Continuation, kabuto_frame::Completed,
};
impl Session {
    fn check_kabuto_frame_admission(
        &self,
        owner: Id,
        resources: &Resources,
        number: u64,
    ) -> Result<(), String> {
        let reaction = self.captured_kabuto_reaction_admission(owner, resources, number)?;
        let g = self.kabuto_group(owner).unwrap();
        if number == 0
            || g.completed_frame.is_some_and(|v| v.number() >= number)
            || [
                g.motion_prefix_completed,
                g.classification_completed,
                g.object_contacts_completed,
                g.model_motion_completed,
                g.animation_gravity_completed,
                g.control_force_completed,
                g.resource_phase_completed,
                g.reference_query.completed,
                g.reference_query.feedback_completed,
                g.query_geometry.completed,
                g.reaction.completed,
                g.action_gate_completed,
            ]
            .into_iter()
            .any(|v| v != Some(number))
            || g.motion_history != Some(number)
            || if g.action_select_completed == Some(number)
                && g.action_select_next == Some(crate::kabuto_action_select::Next::HeldReferences)
            {
                g.held_reference_entered != Some(number)
                    || g.held_reference_completed != Some(number)
                    || g.held_reference_next.is_none()
                    || g.idle_continuation_entered != Some(number)
                    || g.idle_continuation_completed != Some(number)
            } else {
                g.held_reference_entered == Some(number)
                    || g.idle_continuation_entered == Some(number)
            }
            || g.reference_query.running
            || g.query_geometry.running
            || g.reaction.running
            || g.charge.running
            || g.action_policy.running
            || g.action_select_running
            || g.animation_commit_running
            || g.held_reference_running
        {
            return Err(
                "Kabuto frame requires its actual completed ordinary component schedule".into(),
            );
        }
        let selected = match reaction.next {
            crate::kabuto_reaction_admission::Next::ResourceCharge => {
                let policy = self.captured_kabuto_action_policy(owner, resources, number)?;
                g.charge.completed == Some(number)
                    && g.action_policy.completed == Some(number)
                    && match policy.next {
                        Next::Locomotion => {
                            g.action_select_entered == Some(number)
                                && g.action_select_completed == Some(number)
                        }
                        Next::Selection(_) => {
                            g.action_select_entered != Some(number)
                                && g.action_select_completed != Some(number)
                        }
                        Next::Required(_) => false,
                    }
            }
            crate::kabuto_reaction_admission::Next::CheckSelection
            | crate::kabuto_reaction_admission::Next::ChooseSelection
            | crate::kabuto_reaction_admission::Next::CommitSelection => {
                // This actual directed branch skipped all three intermediate
                // phases. Retain their earlier-frame history, require that none
                // entered/completed this frame, and earn the common gate/commit.
                g.charge.entered != Some(number)
                    && g.charge.completed != Some(number)
                    && g.action_policy.entered != Some(number)
                    && g.action_policy.completed != Some(number)
                    && g.action_select_entered != Some(number)
                    && g.action_select_completed != Some(number)
            }
            _ => false,
        };
        let committed = match g.action_gate_next {
            Some(Continuation::Commit) => {
                g.animation_commit_entered == Some(number)
                    && g.animation_commit_completed == Some(number)
                    && g.animation_commit_current_frame.is_some()
            }
            Some(Continuation::SkipCommit) => {
                g.animation_commit_entered != Some(number)
                    && g.animation_commit_completed != Some(number)
            }
            _ => false,
        };
        if !selected || !committed {
            return Err(
                "Kabuto frame requires the actual selected or skipped animation route".into(),
            );
        }
        Ok(())
    }
    pub(crate) fn complete_kabuto_frame(
        &mut self,
        owner: Id,
        resources: &Resources,
        number: u64,
        stamp: &mut crate::animation_epoch::Stamp,
        world: &mut impl crate::kabuto_primary_tail::Services,
    ) -> Result<Completed, String> {
        self.check_kabuto_frame_admission(owner, resources, number)?;
        self.advance_kabuto_primary_tail(owner, resources, number, stamp, world)?;
        self.check_kabuto_frame_admission(owner, resources, number)?;
        let g = self.kabuto_group(owner).unwrap();
        let a = self.get(owner).unwrap();
        if g.primary_tail_running
            || g.primary_tail_completed != Some(number)
            || a.mecc_animation_stamp == 0
            || a.construction_fields
                .as_ref()
                .is_none_or(|f| f.object_flags & 0x40008000 != 0 || a.channels != Some(f.channels))
        {
            return Err("Kabuto frame tail or actual animation epoch absent".into());
        }
        self.current_reference_matrices(owner)?;
        self.actor_current_affine(owner)?;
        let completed = Completed::new(owner, number, a.mecc_animation_stamp);
        self.residents
            .get_mut(&owner.serial)
            .unwrap()
            .kabuto_group
            .as_mut()
            .unwrap()
            .completed_frame = Some(completed);
        Ok(completed)
    }
    pub(crate) fn captured_kabuto_completed_frame(
        &self,
        owner: Id,
        resources: &Resources,
        number: u64,
    ) -> Result<Completed, String> {
        self.check_kabuto_reference_owner(owner, resources, number)?;
        self.kabuto_group(owner)
            .unwrap()
            .completed_frame
            .filter(|v| v.number() == number && v.current(self))
            .ok_or_else(|| "Kabuto completed frame is absent, stale or foreign".into())
    }
}
