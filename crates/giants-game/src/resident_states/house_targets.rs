//! Read-only NPC target receipts from the existing ordinary house owner.
//! These identities are not Resident constructors, world ticks, collision
//! providers or independently mutable health. The publishing owner keeps the
//! damage authority. Prototype PS2 house/ripper attribution remains unknown.
use super::*;
use crate::{
    actor_fields::Fields,
    building_damage::House,
    declared_residents::{Key, Scope},
};

#[derive(Clone, Debug)]
pub struct Publication {
    pub key: Key,
    pub fields: Fields,
    pub health: House,
    pub additional_list_one: bool,
}
#[derive(Debug)]
pub(super) struct View {
    pub id: Id,
    pub step: u64,
    pub publication: Publication,
}
impl Session {
    /// Replace the read population from actual ordinary house owners. A failed
    /// publication invalidates preceding receipts; it cannot reuse stale health.
    /// No native actor registration, update or damage callback is acknowledged.
    pub fn publish_house_targets(
        &mut self,
        step: u64,
        plan: &crate::instances::Plan,
        mut frames: Vec<Publication>,
    ) -> Result<(), String> {
        self.house_target_step = None;
        let prior = self.house_target_last_step;
        if prior.is_some_and(|prior| step <= prior) {
            return Err("house target publication requires a fresh ordinary step".into());
        }
        self.house_target_last_step = Some(step);
        if self.residents.values().any(|a| {
            a.world_tick_running || a.ripper_primary_running || a.state23_animation_running
        }) {
            return Err(
                "house target publication cannot replace an active actor callback view".into(),
            );
        }
        frames.sort_by_key(|frame| frame.key);
        let mut keys = std::collections::BTreeSet::new();
        for frame in &frames {
            let source = match frame.key.scope {
                Scope::World => plan
                    .world_entries
                    .get(frame.key.index)
                    .ok_or("house target world key absent")?
                    .class_input()?,
                Scope::Mission => plan
                    .entries
                    .get(frame.key.index)
                    .ok_or("house target mission key absent")?
                    .source
                    .as_ref()
                    .map_err(Clone::clone)?,
            };
            if !keys.insert(frame.key)
                || self.declaration(frame.key).is_some()
                || !matches!(frame.fields.class, 590 | 592 | 593 | 1002 | 1003)
                || frame.fields.class != source.class
                || frame.fields.configuration[20] != 61
                || !frame
                    .fields
                    .position
                    .into_iter()
                    .chain([frame.health.damage, frame.health.limit])
                    .all(f32::is_finite)
                || frame.health.damage < 0.
                || frame.health.limit < 0.
                || frame.health.damage > frame.health.limit
                || frame.health.limit.to_bits() != frame.fields.configuration[12]
                || frame.additional_list_one
                    != (crate::object_lists::membership(source.class, 61, source.direct_flags) & 1
                        != 0)
            {
                return Err(
                    "house target receipt differs from its single declared source owner".into(),
                );
            }
            if let Some(old) = self.house_targets.get(&frame.key)
                && (old.publication.fields.class != frame.fields.class
                    || old.publication.additional_list_one != frame.additional_list_one)
            {
                return Err("house target identity/profile changed within a mission".into());
            }
        }
        // Keep stable identities even when a producer temporarily omits a
        // receipt. Old entries then fail their step check, rather than becoming
        // a fabricated empty population or a dangling reused actor identity.
        for frame in frames {
            let id = if let Some(old) = self.house_targets.get(&frame.key) {
                old.id
            } else {
                let serial = self
                    .next
                    .checked_add(1)
                    .ok_or("house target identity exhausted")?;
                self.next = serial;
                Id {
                    ticket: self.ticket,
                    serial,
                }
            };
            self.house_targets.insert(
                frame.key,
                View {
                    id,
                    step,
                    publication: frame,
                },
            );
        }
        self.house_target_step = Some(step);
        Ok(())
    }

    pub(crate) fn ripper_target_fields(&self, id: Id) -> Option<&Fields> {
        self.get(id)
            .and_then(|a| a.construction_fields.as_ref())
            .or_else(|| {
                self.house_targets
                    .values()
                    .find(|v| v.id == id && Some(v.step) == self.house_target_step)
                    .map(|v| &v.publication.fields)
            })
    }
    pub(super) fn house_target(&self, key: Key) -> Result<&View, String> {
        self.house_targets
            .get(&key)
            .filter(|v| Some(v.step) == self.house_target_step)
            .ok_or_else(|| {
                "path ranged lookup requires the current actual house owner receipt".into()
            })
    }
    /// Inspect a current read-only receipt, not a Resident/collision/world-frame
    /// admission. Health is republished only by the actual ordinary house owner.
    pub fn house_target_receipt(&self, key: Key) -> Result<(Id, &Publication), String> {
        let view = self.house_target(key)?;
        Ok((view.id, &view.publication))
    }
}
