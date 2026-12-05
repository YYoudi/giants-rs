//! Required shared-world guards, actual controller publication and live audio.
//! Prototype PS2 `hurt_object`/`mecc_shot` remain unknown search relationships.
//! Wiring consumers does not establish availability of the missing world owner.
use giants_game::{
    audio_parameters::Random,
    enemy_projectile::{ObjectImpact, ObjectImpactServices},
    resident_states::{Id, MeccEnemyHitGates, MeccEnemyHitServices, Session},
};

pub(in crate::mission_runtime) trait Services:
    MeccEnemyHitServices + giants_game::actor_retirement::Services
{
    fn world_suppressed(&mut self, session: &Session) -> Result<bool, String>;
    fn declared_target(
        &self,
        _: giants_game::static_geometry::SourceKey,
    ) -> Result<giants_game::enemy_projectile::DeclaredTarget, String> {
        Err("actual declared house owner unavailable".into())
    }
    fn hurt_declared(
        &mut self,
        _: &Session,
        _: giants_game::enemy_projectile::DeclaredImpact,
        _: &mut Random,
    ) -> Result<(), String> {
        Err("actual declared house damage consumer unavailable".into())
    }
    fn terminal_declared(&self, _: giants_game::static_geometry::SourceKey) -> Result<(), String> {
        Err("actual declared house terminal consumer unavailable".into())
    }
    fn radial_cross_context(&self, _: &Session) -> Result<bool, String> {
        Err("radial context requires the actual process owner".into())
    }
    fn preflight_held_player(&mut self, _: &Session, _: Id, _: Id, _: u64) -> Result<(), String> {
        Err("actual held-player controller unavailable".into())
    }
    fn start_held_player(
        &mut self,
        _: &Session,
        _: giants_game::resident_states::HoldStart,
    ) -> Result<(), String> {
        Err("actual held-player controller unavailable".into())
    }
    fn apply_held_pose(
        &mut self,
        _: &Session,
        _: giants_game::resident_states::HoldPose,
    ) -> Result<(), String> {
        Err("actual held-player world-pose consumer unavailable".into())
    }
    fn release_held_player(
        &mut self,
        _: &Session,
        _: giants_game::resident_states::HoldRelease,
    ) -> Result<(), String> {
        Err("actual held-player release consumer unavailable".into())
    }
}

/// Legacy probes supply retirement only. Do not turn them into accepted
/// controller/audio/world services when they reach an actual actor hit.
#[cfg(test)]
pub(in crate::mission_runtime) struct RetirementOnly<'a, D>(pub &'a mut D);
#[cfg(test)]
impl<D> MeccEnemyHitServices for RetirementOnly<'_, D> {
    fn gates(&mut self, _: &Session, _: Id) -> Result<MeccEnemyHitGates, String> {
        Err("Ripper hit requires actual shared-world receiver guards".into())
    }
    fn recoil(
        &mut self,
        _: &Session,
        _: giants_game::controlled_mecc::HitResponse,
    ) -> Result<(), String> {
        Err("retirement-only Ripper probe has no controlled Mecc receiver".into())
    }
    fn voice(&mut self, _: &Session, _: Id, _: u32) -> Result<(), String> {
        Err("retirement-only Ripper probe has no local voice device".into())
    }
}
#[cfg(test)]
impl<D: giants_game::actor_retirement::Services> giants_game::actor_retirement::Services
    for RetirementOnly<'_, D>
{
    fn release(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        self.0.release(session, id)
    }
}
#[cfg(test)]
impl<D: giants_game::actor_retirement::Services> Services for RetirementOnly<'_, D> {
    fn world_suppressed(&mut self, _: &Session) -> Result<bool, String> {
        Err("Ripper hit requires actual shared-world failure/completion guards".into())
    }
}

pub(in crate::mission_runtime) struct Normal<'a, 'p, D> {
    pub owner: Id,
    pub receiver: crate::mecc_dev_scene::EnemyReceiver<'p>,
    pub houses: &'p mut crate::mission_buildings::World,
    pub building_hits: &'a mut Vec<crate::mission_buildings::HitResult>,
    pub camera: [f32; 3],
    pub device: &'a mut D,
    pub globals: Option<&'a mut giants_game::mission_guard_state::Process>,
    pub guard_binding: Result<(), String>,
    pub death_delay: Result<f32, String>,
    pub stops: &'a mut Vec<crate::mission_audio::Event>,
}
impl<D: giants_game::resident_states::MeccImpactVoice> MeccEnemyHitServices for Normal<'_, '_, D> {
    fn preflight_death(
        &mut self,
        session: &Session,
        target: Id,
        step: u64,
        lethal: giants_game::mecc_damage::State,
    ) -> Result<f32, String> {
        if giants_game::mecc_death::fragmented_damage(lethal.damage, lethal.limit)? {
            return Err("ordinary Mecc fragmented death requires its real effect and body-retirement consumer".into());
        }
        self.guard_binding.as_ref().map_err(Clone::clone)?;
        if target != self.owner || session.controlled_mecc_motion(target, step).is_err() {
            return Err("death owner differs from the current controlled Mecc frame".into());
        }
        self.globals
            .as_ref()
            .ok_or("death process owner absent")?
            .receiver_gates(target.ticket())?;
        self.death_delay.clone()
    }
    fn stop_voice(&mut self, session: &Session, target: Id, cue: u32) -> Result<(), String> {
        if target != self.owner {
            return Err("death cue owner is foreign".into());
        }
        self.device.stop(session, target, cue)?;
        self.stops
            .push(crate::mission_audio::Event::StopActorSound {
                owner: target,
                sound: cue,
            });
        Ok(())
    }
    fn death_failure(&mut self, session: &Session, target: Id, step: u64) -> Result<(), String> {
        if target != self.owner {
            return Err("death failure owner is foreign".into());
        }
        self.globals
            .as_deref_mut()
            .ok_or("death process owner absent")?
            .record_controlled_death(session, target, step)
    }
    fn gates(&mut self, session: &Session, target: Id) -> Result<MeccEnemyHitGates, String> {
        if target != self.owner || session.get(target).is_none() {
            return Err("Ripper receiver differs from the current normal Mecc owner".into());
        }
        self.guard_binding.as_ref().map_err(Clone::clone)?;
        let globals = self
            .globals
            .as_deref()
            .ok_or("Ripper receiver requires actual process guard owner")?;
        let (globally_disabled, health_suppressed) = globals.receiver_gates(target.ticket())?;
        Ok(MeccEnemyHitGates {
            globally_disabled,
            health_suppressed,
        })
    }
    fn recoil(
        &mut self,
        session: &Session,
        response: giants_game::controlled_mecc::HitResponse,
    ) -> Result<(), String> {
        self.receiver
            .accept_enemy_hit_response(session, self.owner, response)?;
        println!(
            "mission_mecc_enemy_hit_response source={:?} source_class={:?} target={:?} step={} before_damage={} after_damage={} remaining={} velocity_before={:?} velocity_after={:?} controller_copied=true held_parent={:?}",
            response.source(),
            session.get(response.source()).map(|a| a.class),
            self.owner,
            response.step(),
            response.before().health.damage,
            response.after().health.damage,
            response.after().health.remaining(),
            response.before().velocity,
            response.after().velocity,
            session.ripper_held_player(self.owner)
        );
        Ok(())
    }
    fn voice(&mut self, session: &Session, target: Id, cue: u32) -> Result<(), String> {
        if target != self.owner {
            return Err(
                "Ripper local voice target differs from the current controlled Mecc".into(),
            );
        }
        self.device.play(session, target, cue)
    }
}
impl<D: giants_game::actor_retirement::Services> giants_game::actor_retirement::Services
    for Normal<'_, '_, D>
{
    fn release(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        self.device.release(session, id)
    }
}
impl<D: giants_game::actor_retirement::Services + giants_game::resident_states::MeccImpactVoice>
    Services for Normal<'_, '_, D>
{
    fn preflight_held_player(
        &mut self,
        session: &Session,
        source: Id,
        target: Id,
        step: u64,
    ) -> Result<(), String> {
        if target != self.owner || session.get(source).is_none() {
            return Err("held-player preflight owner/source is foreign".into());
        }
        self.receiver.preflight_held_player(session, target, step)
    }
    fn start_held_player(
        &mut self,
        session: &Session,
        start: giants_game::resident_states::HoldStart,
    ) -> Result<(), String> {
        self.receiver
            .start_held_player(session, self.owner, start)?;
        println!(
            "mission_ripper_player_held source={:?} target={:?} step={} actual_controller_bound=true world_pose_pending=true",
            start.source(),
            start.owner(),
            start.step()
        );
        Ok(())
    }
    fn apply_held_pose(
        &mut self,
        session: &Session,
        pose: giants_game::resident_states::HoldPose,
    ) -> Result<(), String> {
        self.receiver.apply_held_pose(session, self.owner, pose)?;
        if pose.step().is_multiple_of(30) {
            println!(
                "mission_ripper_held_pose source={:?} target={:?} step={} position={:?} actual_controller_copied=true",
                pose.source(),
                pose.owner(),
                pose.step(),
                pose.position()
            );
        }
        Ok(())
    }
    fn radial_cross_context(&self, session: &Session) -> Result<bool, String> {
        if session.get(self.owner).is_none() {
            return Err("radial controlled owner absent".into());
        }
        self.guard_binding.as_ref().map_err(Clone::clone)?;
        self.globals
            .as_ref()
            .ok_or("radial process owner absent")?
            .radial_cross_context(self.owner.ticket())
    }
    fn world_suppressed(&mut self, session: &Session) -> Result<bool, String> {
        self.shared_world_suppressed(session)
    }
    fn declared_target(
        &self,
        key: giants_game::static_geometry::SourceKey,
    ) -> Result<giants_game::enemy_projectile::DeclaredTarget, String> {
        self.houses.enemy_declared_target(key)
    }
    fn hurt_declared(
        &mut self,
        session: &Session,
        request: giants_game::enemy_projectile::DeclaredImpact,
        random: &mut Random,
    ) -> Result<(), String> {
        if let Some(hit) = self.houses.hit_enemy_declaration(
            self.owner.ticket(),
            request,
            self.camera,
            session.counts().residents,
            random,
        )? {
            self.building_hits.push(hit);
        }
        Ok(())
    }
    fn terminal_declared(
        &self,
        key: giants_game::static_geometry::SourceKey,
    ) -> Result<(), String> {
        if self
            .houses
            .enemy_declared_target(key)?
            .terminal_no_effect()?
        {
            Ok(())
        } else {
            Err("declared house hit requires its actual mission terminal consumer".into())
        }
    }
    fn release_held_player(
        &mut self,
        session: &Session,
        release: giants_game::resident_states::HoldRelease,
    ) -> Result<(), String> {
        self.receiver
            .release_held_player(session, self.owner, release)?;
        println!(
            "mission_ripper_player_released source={:?} target={:?} step={} actual_controller_copied=true",
            release.source(),
            release.owner(),
            release.step()
        );
        Ok(())
    }
}
impl<D: giants_game::actor_retirement::Services + giants_game::resident_states::MeccImpactVoice>
    Normal<'_, '_, D>
{
    fn shared_world_suppressed(&mut self, session: &Session) -> Result<bool, String> {
        if session.get(self.owner).is_none() {
            return Err("Ripper shared-world request lost its controlled Mecc".into());
        }
        self.guard_binding.as_ref().map_err(Clone::clone)?;
        let globals = self
            .globals
            .as_deref_mut()
            .ok_or("Ripper hit requires actual process guard owner")?;
        if globals.world_suppressed(self.owner.ticket())? {
            return Ok(true);
        }
        let health = session.mecc_health(self.owner)?;
        if health.damage >= health.limit {
            globals.require_unbound_transition(
                self.owner.ticket(),
                "controlled-player lethal primary/failure producer",
            )?;
        }
        globals.world_suppressed(self.owner.ticket())
    }
}

pub(super) struct Object<'a, D> {
    pub device: &'a mut D,
    pub step: u64,
    pub source: Id,
}
pub(super) struct Declared<'a, D> {
    pub device: &'a mut D,
    pub source: Id,
}
impl<D: Services> giants_game::enemy_projectile::DeclaredImpactServices for Declared<'_, D> {
    fn world_suppressed(&mut self, session: &Session) -> Result<bool, String> {
        self.device.world_suppressed(session)
    }
    fn target(
        &mut self,
        key: giants_game::static_geometry::SourceKey,
    ) -> Result<giants_game::enemy_projectile::DeclaredTarget, String> {
        self.device.declared_target(key)
    }
    fn hurt(
        &mut self,
        session: &mut Session,
        request: giants_game::enemy_projectile::DeclaredImpact,
        random: &mut Random,
    ) -> Result<(), String> {
        if request.source != self.source {
            return Err("declared continuation changed shot owner".into());
        }
        self.device.hurt_declared(session, request, random)
    }
    fn terminal(
        &mut self,
        _: &Session,
        request: giants_game::enemy_projectile::DeclaredImpact,
    ) -> Result<(), String> {
        if request.source != self.source {
            return Err("declared terminal changed shot owner".into());
        }
        self.device.terminal_declared(request.target)
    }
}
impl<D: Services> ObjectImpactServices for Object<'_, D> {
    fn world_suppressed(&mut self, session: &Session) -> Result<bool, String> {
        self.device.world_suppressed(session)
    }
    fn hurt(
        &mut self,
        session: &mut Session,
        request: ObjectImpact,
        random: &mut Random,
    ) -> Result<(), String> {
        if request.source != self.source {
            return Err("Ripper object continuation changed its actual source".into());
        }
        session.damage_mecc_from_enemy_object(request, self.step, random, self.device)
    }
    fn terminal(&mut self, session: &mut Session, target: Id) -> Result<(), String> {
        if session.enemy_object_terminal_no_effect(self.source, target)? {
            Ok(())
        } else {
            Err("Ripper object hit requires its actual mission/credit terminal consumer".into())
        }
    }
}
