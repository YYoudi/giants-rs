//! Ordinary missed-ground-shot reactions and their canonical mixed bodies.
//! Prototype PS2 `fx_logic`, `fx_processOpCodes__FP6FxDataiP6OBJECT` and
//! `ripper_move` remain unknown navigation relationships;
//! this explicit partial schedule does not establish full native interleaving.
use super::*;
use giants_game::{
    attached_effect_context::{
        Creation, Pool,
        mixed::population::{self, Population},
    },
    audio_parameters::Random,
    enemy_projectile::{
        EffectOutcome, GroundImpactServices, ImpactEffect, RadialRequest, SoundOutcome,
    },
};
pub(super) struct Effects {
    population: Population,
    world: giants_game::cinematic_timed::world::Prepared,
    platforms: giants_game::declared_platform_scene::Prepared,
    awaiting_geometry: bool,
    pub(super) last_retired: Option<Id>,
    pub(super) last_expired: Option<Id>,
    last_impact: Option<([f32; 3], u64)>,
    pub(super) births: usize,
}
/// Keep cached platform geometry exact while binding non-platform contacts to
/// their actual current ordinary owner. No empty scene or guessed footprint is
/// substituted, and source list order is retained among platform candidates.
impl Effects {
    pub(super) fn load(
        ticket: u64,
        plan: &Plan,
        world: &giants_game::WorldAsset,
    ) -> Result<Self, String> {
        Ok(Self {
            population: Population::new(ticket),
            world: giants_game::cinematic_timed::world::Prepared::load(plan, &world.terrain)?,
            platforms: giants_game::declared_platform_scene::Prepared::load(plan, &world.terrain)?,
            awaiting_geometry: false,
            last_retired: None,
            last_expired: None,
            last_impact: None,
            births: 0,
        })
    }
}
struct Impact<'a> {
    population: &'a mut Population,
    contexts: &'a mut Pool<Id>,
    globals: &'a giants_formats::global_data::GlobalData,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
}
impl GroundImpactServices for Impact<'_> {
    fn effect(
        &mut self,
        session: &mut Session,
        request: ImpactEffect,
        random: &mut Random,
    ) -> Result<EffectOutcome, String> {
        Ok(
            match self
                .population
                .prepare_impact(session, self.contexts, &request, random)?
            {
                Creation::Prepared(_) => EffectOutcome::Prepared,
                Creation::Absent => EffectOutcome::Rejected,
            },
        )
    }
    fn radial(
        &mut self,
        session: &mut Session,
        request: RadialRequest,
        _: &mut Random,
    ) -> Result<(), String> {
        let range = self.globals.scalar(0x9c0).map_err(|e| e.to_string())?;
        if let Some(obstacle) =
            session.enemy_projectile_radial_no_effect_obstacle(&request, Some(range))?
        {
            return Err(format!(
                "ordinary Ripper blast requires an actual active-hit or Vimp-alert consumer; no-effect invariant does not hold; obstacle={obstacle:?}; eligibility=not_evaluated"
            ));
        }
        Ok(())
    }
    fn sound(
        &mut self,
        _: &mut Session,
        sound: u32,
        position: [f32; 3],
    ) -> Result<SoundOutcome, String> {
        self.sounds
            .push(crate::mission_audio::Event::NpcPosition { sound, position });
        Ok(SoundOutcome::Submitted)
    }
}
pub(super) struct Retirement<'a, D> {
    pub(super) contexts: &'a mut Pool<Id>,
    pub(super) device: &'a mut D,
}
impl<D: giants_game::actor_retirement::Services> giants_game::actor_retirement::Services
    for Retirement<'_, D>
{
    fn release(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        self.contexts.release_recipient_prepared(id)?;
        self.device.release(session, id)
    }
}
impl State {
    pub(in crate::mission_runtime) fn impact_geometry_pending(&self) -> bool {
        self.effects
            .as_ref()
            .is_some_and(|effects| effects.awaiting_geometry)
    }
    pub(in crate::mission_runtime) fn impact_snapshot(&self) -> Option<([f32; 3], u64)> {
        self.effects.as_ref()?.last_impact
    }
    pub(super) fn ground_impact(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        id: Id,
        random: &mut Random,
        sounds: &mut Vec<crate::mission_audio::Event>,
        device: &mut impl giants_game::actor_retirement::Services,
    ) -> Result<(), String> {
        let effects = self
            .effects
            .as_mut()
            .ok_or("ordinary Ripper effect owner absent")?;
        let contexts = self
            .contexts
            .as_mut()
            .ok_or("ordinary Ripper context pool absent")?;
        let outcome = session.complete_enemy_projectile_ground_flight(
            id,
            random,
            &mut Impact {
                population: &mut effects.population,
                contexts,
                globals: &self.globals,
                sounds,
            },
        )?;
        if matches!(
            outcome,
            giants_game::enemy_projectile::FlightOutcome::Expired
        ) {
            session.complete_enemy_projectile_expiry(
                id,
                random,
                &mut Impact {
                    population: &mut effects.population,
                    contexts,
                    globals: &self.globals,
                    sounds,
                },
            )?;
        }
        let position = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position;
        if matches!(
            outcome,
            giants_game::enemy_projectile::FlightOutcome::Expired
        ) {
            session.cleanup_enemy_projectile_expiry(id, &mut Retirement { contexts, device })?;
            effects.last_expired = Some(id);
        } else {
            session.cleanup_enemy_projectile(id, &mut Retirement { contexts, device })?;
        }
        effects.last_retired = Some(id);
        effects.last_impact = Some((position, frame.step));
        self.driver.projectiles.remove(&id);
        self.driver.flights.remove(&id);
        println!(
            "mission_ripper_ground_impact ticket={} step={} owner={id:?} actual_radial_list_no_effect=true effect_context_prepared=true positional_sound_submitted=true source_retired=true bodies_pending=true",
            frame.ticket, frame.step
        );
        Ok(())
    }
    pub(super) fn expire_projectile(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        id: Id,
        random: &mut Random,
        sounds: &mut Vec<crate::mission_audio::Event>,
        device: &mut impl giants_game::actor_retirement::Services,
    ) -> Result<(), String> {
        let effects = self
            .effects
            .as_mut()
            .ok_or("Ripper expiry effect owner absent")?;
        let contexts = self
            .contexts
            .as_mut()
            .ok_or("Ripper expiry contexts absent")?;
        session.complete_enemy_projectile_expiry(
            id,
            random,
            &mut Impact {
                population: &mut effects.population,
                contexts,
                globals: &self.globals,
                sounds,
            },
        )?;
        session.cleanup_enemy_projectile_expiry(id, &mut Retirement { contexts, device })?;
        effects.last_expired = Some(id);
        self.driver.projectiles.remove(&id);
        self.driver.flights.remove(&id);
        println!(
            "mission_ripper_projectile_expired ticket={} step={} owner={id:?} actual_expiry=true sound_before_fx=true required_radial_completed_or_skipped=true source_retired=true ground_contact_invented=false",
            frame.ticket, frame.step
        );
        Ok(())
    }
    pub(super) fn advance_impact_effects(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        random: &mut Random,
    ) -> Result<(), String> {
        let effects = self
            .effects
            .as_mut()
            .ok_or("ordinary Ripper effect owner absent")?;
        if effects.population.settled() {
            return Ok(());
        }
        // Only the cached platform footprint/geometry requires the static
        // projection. Ordinary solids below use the actual current controller
        // meshes, including canonical barracks initialization and damage.
        // Retain exact platform guards and all unresolved source candidates.
        let current_platforms = effects.platforms.bind_current(frame.objects)?;
        if !effects
            .world
            .matches_static_platforms(frame.objects, &current_platforms)
        {
            return Err(
                "Ripper effect declared platform changed; current footprint owner required".into(),
            );
        }
        let mut world = giants_game::cinematic_timed::world::World::new(
            &frame.world.terrain,
            frame.objects,
            &[],
            current_platforms.inputs(),
            frame.seconds,
            frame.areas,
        )?
        .with_declared_platforms(&effects.platforms)?;
        let prepared = effects.population.advance(
            session,
            population::Frame {
                // This is the common-world cohort frame, not the controlled
                // Mecc's fixed physics step. A world sample can advance while
                // that step is unchanged; seconds still use that world sample.
                number: frame.sample,
                global_seconds: frame.seconds,
                areas: frame.areas,
                progress: giants_game::actor_finalization::PhysicalProgress::PrototypePs2Zero,
                pc_argument: None,
            },
            population::Update {
                pool: self.contexts.as_mut().ok_or("Ripper contexts absent")?,
                resources: frame.resources,
                random,
                stamp: &mut self.driver.stamp,
                world: &mut world,
            },
        )?;
        effects.births += prepared.born.len();
        effects.awaiting_geometry = true;
        Ok(())
    }
    /// Called by the common particle geometry consumer after real current-frame
    /// buffers have been prepared. This is not a GPU/device availability ack.
    pub(in crate::mission_runtime) fn finish_impact_geometry(
        &mut self,
        session: &mut Session,
    ) -> Result<(), String> {
        let Some(effects) = self.effects.as_mut() else {
            return Ok(());
        };
        if !effects.awaiting_geometry {
            return Ok(());
        }
        effects.population.cleanup(
            session,
            self.contexts
                .as_ref()
                .ok_or("Ripper contexts absent at effect cleanup")?,
        )?;
        effects.awaiting_geometry = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires GIANTS_NPC_ROOT; actual High Village cold/current geometry comparison only, not GPU or effect frame acceptance"]
    fn installed_high_village_effect_platforms_match_current_scene() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let menu = giants_game::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story2.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet = std::sync::Arc::new(
            giants_game::mission_loading::prepare(&root, menu.request("Story2", 3).unwrap())
                .unwrap(),
        );
        let plan = packet.instance_plan(&root, "English").unwrap();
        let asset = std::sync::Arc::new(packet.world_asset(&root).unwrap());
        let player = std::sync::Arc::new(
            giants_game::player_initial::Prepared::load(
                &root,
                &plan,
                packet.world.as_ref().unwrap(),
                packet.mission.as_ref().unwrap(),
            )
            .unwrap(),
        );
        let mut viewer =
            crate::mecc_dev_scene::State::load_mission(&root, &asset, &packet, &player).unwrap();
        let cold =
            giants_game::cinematic_timed::world::Prepared::load(&plan, &asset.terrain).unwrap();
        let mut platforms =
            giants_game::declared_platform_scene::Prepared::load(&plan, &asset.terrain).unwrap();
        assert!(
            platforms
                .bind_current(viewer.mission_environment_colliders())
                .is_err(),
            "the pub's actual body publication is still required"
        );
        use crate::mission_runtime as runtime;
        let mut payload = runtime::tests::payload();
        payload.parameters = packet.slot_parameters(&root);
        payload.player = Ok(player);
        payload.world = Ok(asset.clone());
        payload.packet = packet;
        payload.models = std::sync::Arc::new(
            giants_game::static_geometry::Scene::prepare_normal_initial_with_terrain(
                &plan,
                &Default::default(),
                &asset.terrain,
            ),
        );
        payload.plan = plan;
        let mut ecs = bevy::prelude::World::new();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let (root_entity, actors, blocked, residents, bindings) = runtime::spawn(
            &mut bevy::prelude::Commands::new(&mut queue, &ecs),
            727,
            &mut payload,
        );
        queue.apply(&mut ecs);
        let mut runtime = runtime::Runtime {
            active: Some(runtime::Active {
                ticket: 727,
                root: root_entity,
                actors,
                resident_states: residents,
                blocked,
                payload,
                start: runtime::StartState {
                    intent: giants_game::mission_loading::LaunchIntent::SavedMission,
                    progress: giants_game::mission_selection::Progress::load(None, None).unwrap(),
                },
                reported: false,
                pickup: None,
                variant_random: Random(17),
                cinematic_epoch: giants_game::animation_epoch::Stamp::default(),
                audio_registry: None,
                bindings,
                controlled_mecc_owner: None,
                owned_mecc: None,
                kabuto_resources: None,
                landing: None,
                campaign: None,
            }),
            ..Default::default()
        };
        runtime.sample_world_clock(727, 1000).unwrap();
        runtime
            .initialize_normal_buildings(727, &mut viewer, &mut vec![], &mut vec![])
            .unwrap();
        runtime
            .advance_normal_building_bodies(727, &mut viewer)
            .unwrap();
        let current = viewer.mission_environment_colliders();
        let binding = platforms.bind_current(current).unwrap();
        assert!(!binding.pub_ids().is_empty());
        assert!(cold.matches_static_platforms(current, &binding));
    }
}
