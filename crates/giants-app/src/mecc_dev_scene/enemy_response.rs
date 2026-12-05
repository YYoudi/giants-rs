//! Copy an active canonical enemy-hit response into the actual partial player.
//! Prototype PS2 `mecc_shot` remains an unknown hurt-callback search route.
use super::*;
use giants_game::{
    controlled_mecc::{HitPose, HitResponse, HitState},
    resident_states::{Id, Session},
};

pub(crate) struct EnemyReceiver<'a> {
    pose: HitPose,
    health: &'a mut giants_game::mecc_damage::State,
    velocity: &'a mut [f32; 3],
    position: &'a mut [f32; 3],
    held: &'a mut Option<giants_game::resident_states::HeldPlayer>,
    classic_melee_observation: &'a mut Option<(Id, u64)>,
    held_melee_observation: &'a mut Option<(Id, Id, u64)>,
}
pub(crate) struct EnemyFrame<'a> {
    pub house_targets: Vec<giants_game::resident_states::HouseTargetPublication>,
    pub houses: &'a mut crate::mission_buildings::World,
    pub camera: [f32; 3],
    pub objects: &'a [giants_game::actor_environment::Collider],
    pub receiver: EnemyReceiver<'a>,
}
impl State {
    /// Initial ordinary binding only; the caller supplies the constructed
    /// Session owner's fields before the first controlled motion publication.
    pub(crate) fn initialize_normal_health(
        &mut self,
        health: giants_game::mecc_damage::State,
        owner: Id,
    ) -> Result<(), String> {
        if self.owned_pose.is_some() || self.body.source.is_none() {
            return Err("initial health requires the ordinary source Mecc body".into());
        }
        self.mission_pistol
            .as_mut()
            .ok_or("ordinary source pistol absent")?
            .bind_source(owner)?;
        self.health = health;
        Ok(())
    }

    /// Borrow the actual controller's health/velocity independently of its
    /// immutable environment. No copied controller or copied collision world.
    pub(crate) fn enemy_hit_frame(&mut self) -> Result<EnemyFrame<'_>, String> {
        if self.owned_pose.is_some() || self.body.source.is_none() {
            return Err("enemy response requires the real ordinary partial Mecc body".into());
        }
        let camera = self.camera().1;
        Ok(EnemyFrame {
            house_targets: self.buildings.ripper_house_targets(),
            houses: &mut self.buildings,
            camera,
            objects: &self.environment_objects,
            receiver: EnemyReceiver {
                pose: HitPose {
                    position: self.motion.position,
                    angles: [self.yaw.to_degrees(), 0., 0.],
                    scale: self.scale,
                },
                health: &mut self.health,
                velocity: &mut self.motion.velocity,
                position: &mut self.motion.position,
                held: &mut self.ripper_held,
                classic_melee_observation: &mut self.classic_melee_observation,
                held_melee_observation: &mut self.held_melee_observation,
            },
        })
    }
}
impl EnemyReceiver<'_> {
    pub(crate) fn release_held_player(
        &mut self,
        session: &Session,
        owner: Id,
        release: giants_game::resident_states::HoldRelease,
    ) -> Result<(), String> {
        let token = self
            .held
            .ok_or("actual held release controller token absent")?;
        let after = release.validate_controller(
            session,
            owner,
            token,
            self.pose,
            HitState {
                health: *self.health,
                velocity: *self.velocity,
            },
        )?;
        *self.velocity = after.velocity;
        *self.held = None;
        Ok(())
    }
    pub(crate) fn preflight_held_player(
        &self,
        session: &Session,
        owner: Id,
        step: u64,
    ) -> Result<(), String> {
        let frame = &session.controlled_mecc_motion(owner, step)?.frame;
        if self.held.is_some()
            || !self.health.alive()
            || self.pose.position.map(f32::to_bits) != frame.position.map(f32::to_bits)
            || self.pose.angles.map(f32::to_bits) != frame.angles.map(f32::to_bits)
            || self.pose.scale.to_bits() != frame.scale.to_bits()
            || !(HitState {
                health: *self.health,
                velocity: *self.velocity,
            })
            .same_bits(HitState {
                health: session.mecc_health(owner)?,
                velocity: frame.velocity,
            })
        {
            return Err("held-player consumer differs from the actual controller frame".into());
        }
        Ok(())
    }
    pub(crate) fn start_held_player(
        &mut self,
        session: &Session,
        owner: Id,
        start: giants_game::resident_states::HoldStart,
    ) -> Result<(), String> {
        if self.held.is_some() {
            return Err("held start already consumed".into());
        }
        let token = start.validate_controller(
            session,
            owner,
            self.pose,
            HitState {
                health: *self.health,
                velocity: *self.velocity,
            },
        )?;
        *self.held = Some(token);
        Ok(())
    }
    pub(crate) fn apply_held_pose(
        &mut self,
        session: &Session,
        owner: Id,
        pose: giants_game::resident_states::HoldPose,
    ) -> Result<(), String> {
        let token = self.held.ok_or("actual controller hold token absent")?;
        let next = pose.validate_controller(
            session,
            owner,
            token,
            self.pose,
            HitState {
                health: *self.health,
                velocity: *self.velocity,
            },
        )?;
        *self.position = pose.position();
        self.pose.position = pose.position();
        *self.held = Some(next);
        Ok(())
    }
    /// Health has already been changed by the canonical receiver. Applying
    /// damage again here would double it. Position/history, controls and forces
    /// stay with the real physics/input producer; this copies health/velocity.
    pub(crate) fn accept_enemy_hit_response(
        &mut self,
        session: &Session,
        expected_owner: Id,
        response: HitResponse,
    ) -> Result<(), String> {
        let current = HitState {
            health: *self.health,
            velocity: *self.velocity,
        };
        let after = response
            .validate_controller(session, expected_owner, self.pose, current)
            .map_err(|error| {
                format!(
                    "{error}; controller={current:?}; callback_before={:?}; callback_after={:?}",
                    response.before(),
                    response.after()
                )
            })?;
        *self.health = after.health;
        *self.velocity = after.velocity;
        if after.health.damage > current.health.damage
            && session
                .get(response.source())
                .is_some_and(|a| a.class == 73)
        {
            *self.classic_melee_observation = Some((response.source(), response.step()));
        }
        if after.health.damage > current.health.damage
            && matches!(
                session.get(response.source()).map(|a| a.class),
                Some(73 | 230)
            )
            && let Some(parent) = session.ripper_held_player(expected_owner)
        {
            *self.held_melee_observation = Some((response.source(), parent, response.step()));
        }
        Ok(())
    }
}
