//! Current canonical inputs for the acquired mission predicates. A missing
//! body/pose is a dependency, never an initial-placement or zero-health fallback.
use super::*;
use crate::{mission_notice, mission_objectives};

#[cfg(test)]
mod tests;

impl Session {
    /// Keep the older barracks-specific entry intact while dispatching only
    /// independently owned health profiles. Retirement disappearance is not credit.
    pub fn check_declared_mission_death(
        &mut self,
        id: Id,
        progress: &mut mission_notice::State,
        context: mission_notice::Context<'_>,
    ) -> Result<Option<mission_notice::Lookup>, String> {
        let actor = self
            .get(id)
            .ok_or("objective death actor absent or foreign")?;
        match (actor.class, actor.seed.storage.state()) {
            (1226, 98) => self.check_barracks_mission_death(id, progress, context),
            (73 | 230, 23) => {
                let state = self.state23_snapshot(id)?;
                let fields = self.get(id).unwrap().construction_fields.as_ref().unwrap();
                let mut target = mission_objectives::Death {
                    damage: state.damage,
                    limit: f32::from_bits(fields.configuration[12]),
                    object_flags: fields.object_flags,
                    response_flags: fields.response_flags,
                };
                let request = mission_objectives::death(&mut target, progress, context)?;
                self.residents
                    .get_mut(&id.serial)
                    .unwrap()
                    .construction_fields
                    .as_mut()
                    .unwrap()
                    .response_flags = target.response_flags;
                Ok(request)
            }
            _ => Err("objective death requires an acquired current health owner".into()),
        }
    }

    /// Read the actual callbackless owner's current fields and existing affine.
    /// This performs no animation/physics/callback or cache-readiness acknowledgement.
    pub fn check_passive_mission_proximity(
        &mut self,
        id: Id,
        definition: &mut mission_objectives::PassiveTarget,
        player: mission_objectives::Player,
        progress: &mut mission_notice::State,
        context: mission_notice::Context<'_>,
    ) -> Result<Option<mission_notice::Lookup>, String> {
        let actor = self
            .get(id)
            .ok_or("objective proximity actor absent or foreign")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("objective current fields absent")?;
        let specification = self
            .specification(id)
            .ok_or("objective specification absent")?
            .clone();
        let passive = actor
            .herd_frame
            .as_ref()
            .ok_or("objective passive owner absent")?;
        if !actor.acquired_construction
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 0
            || actor.attachment.is_some()
            || actor.presentation_parent.is_some()
            || actor.world_tick_running
            || passive.history.is_some()
            || passive.stopped
            || passive.view.failure.is_some()
            || passive.view.finalization.fields.physical
            || !matches!(fields.response_flags & 15, 0 | 1)
            || !definition.matches(&specification)
            || definition
                .bound
                .as_ref()
                .is_some_and(|(owner, spec)| *owner != id || !Arc::ptr_eq(spec, &specification))
        {
            return Err(
                "objective proximity requires its current canonical callbackless owner".into(),
            );
        }
        self.passive_world_frame(id)?;
        let cache = self.actor_current_affine(id)?;
        let bounds = crate::collision_bounds::cached(
            Some(definition.models(fields.channels[0][0])?),
            cache.matrix[..12].try_into().unwrap(),
            crate::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        let mut target = mission_objectives::Target {
            position: fields.position,
            bounds: crate::volume_queries::Bounds {
                min: bounds[..3].try_into().unwrap(),
                max: bounds[3..].try_into().unwrap(),
            },
            response_flags: fields.response_flags,
        };
        // The admitted live mark1 does not consume a resource quota. A changed
        // mark4 is rejected above rather than given an absent slot's value.
        let request =
            mission_objectives::proximity(&mut target, Some(player), 0, progress, context)?;
        definition.bound = Some((id, specification));
        self.residents
            .get_mut(&id.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .response_flags = target.response_flags;
        Ok(request)
    }
}
