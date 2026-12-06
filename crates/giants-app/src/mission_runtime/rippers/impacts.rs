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
    pub(super) world: giants_game::cinematic_timed::world::Prepared,
    pub(super) platforms: giants_game::declared_platform_scene::Prepared,
    awaiting_geometry: bool,
    pub(super) last_retired: Option<Id>,
    pub(super) last_expired: Option<Id>,
    last_impact: Option<([f32; 3], u64)>,
    pub(super) births: usize,
}
/// Keep cached platform geometry exact while binding non-platform contacts to
/// their actual current ordinary owner. No empty scene or guessed footprint is
/// substituted, and source list order is retained among platform candidates.
pub(super) fn same_static_platform_projection(
    initial: &[giants_game::actor_environment::Collider],
    current: &[giants_game::actor_environment::Collider],
    owned_pubs: &[u32],
) -> bool {
    let static_candidate = |a: &&giants_game::actor_environment::Collider| {
        giants_game::platform_queries::may_use_raster_platform(a.mesh.fields.collision_flags)
            && !(a.class == 53 && a.state == 7 && owned_pubs.contains(&a.mesh.fields.id))
    };
    let mut initial = initial.iter().filter(static_candidate);
    let mut current = current.iter().filter(static_candidate);
    loop {
        match (initial.next(), current.next()) {
            (None, None) => return true,
            (Some(a), Some(b)) => {
                let (x, y) = (a.mesh.fields, b.mesh.fields);
                if a.class != b.class
                    || a.state != b.state
                    || x.id != y.id
                    || x.parent != y.parent
                    || x.object_flags != y.object_flags
                    || x.collision_flags != y.collision_flags
                    || x.has_model != y.has_model
                    || x.bounds.min != y.bounds.min
                    || x.bounds.max != y.bounds.max
                    || a.mesh.triangles != b.mesh.triangles
                {
                    eprintln!(
                        "mission_ripper_platform_changed initial_id={} current_id={} initial_class={} current_class={} initial_state={} current_state={} initial_flags={:#x} current_flags={:#x} initial_collision={:#x} current_collision={:#x} bounds_changed={} geometry_changed={} initial_triangles={} current_triangles={} provider_acknowledged=false",
                        x.id,
                        y.id,
                        a.class,
                        b.class,
                        a.state,
                        b.state,
                        x.object_flags,
                        y.object_flags,
                        x.collision_flags,
                        y.collision_flags,
                        x.bounds.min != y.bounds.min || x.bounds.max != y.bounds.max,
                        a.mesh.triangles != b.mesh.triangles,
                        a.mesh.triangles.len(),
                        b.mesh.triangles.len()
                    );
                    return false;
                }
            }
            (a, b) => {
                eprintln!(
                    "mission_ripper_platform_population_changed initial_next={:?} current_next={:?} provider_acknowledged=false",
                    a.map(|p| (
                        p.mesh.fields.id,
                        p.class,
                        p.state,
                        p.mesh.fields.collision_flags
                    )),
                    b.map(|p| (
                        p.mesh.fields.id,
                        p.class,
                        p.state,
                        p.mesh.fields.collision_flags
                    ))
                );
                return false;
            }
        }
    }
}

impl Effects {
    pub(super) fn world_inputs(
        &self,
    ) -> (
        &[giants_game::actor_environment::Collider],
        &giants_game::declared_platform_scene::Prepared,
    ) {
        (&self.world.objects, &self.platforms)
    }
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
struct Impact<'a, D> {
    device: &'a mut D,
    packet: &'a giants_game::controlled_mecc_contacts::Snapshot,
    step: u64,
    elapsed_seconds: f32,
    population: &'a mut Population,
    contexts: &'a mut Pool<Id>,
    globals: &'a giants_formats::global_data::GlobalData,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
}
impl<D: super::combat::Services> GroundImpactServices for Impact<'_, D> {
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
        random: &mut Random,
    ) -> Result<(), String> {
        let range = self.globals.scalar(0x9c0).map_err(|e| e.to_string())?;
        if session
            .enemy_projectile_radial_no_effect_obstacle(&request, Some(range))?
            .is_none()
        {
            return Ok(());
        }
        let cross_context = self.device.radial_cross_context(session)?;
        let mut machine = giants_game::radial_damage::Machine::default();
        session.dispatch_enemy_projectile_radial(
            request,
            giants_game::resident_states::RadialEnvironment {
                cross_context,
                vimp_alert_range: range,
                elapsed_seconds: self.elapsed_seconds,
            },
            &mut machine,
            &mut RadialHit {
                device: self.device,
                packet: self.packet,
                step: self.step,
                random,
            },
        )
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
struct RadialHit<'a, D> {
    device: &'a mut D,
    packet: &'a giants_game::controlled_mecc_contacts::Snapshot,
    step: u64,
    random: &'a mut Random,
}
impl<D: super::combat::Services> giants_game::resident_states::RadialHits for RadialHit<'_, D> {
    fn damage(
        &mut self,
        session: &mut Session,
        hit: giants_game::radial_damage::Hit<Id>,
    ) -> Result<(), String> {
        if session.enemy_radial_passive_no_effect_singleplayer(hit)? {
            return Ok(());
        }
        if self.device.world_suppressed(session)? {
            return Ok(());
        }
        if hit.target != self.packet.owner {
            return Err(format!(
                "radial active recipient {:?} requires its actual non-Mecc hurt consumer",
                hit.target
            ));
        }
        session.damage_mecc_from_enemy_radial(
            hit,
            self.packet,
            self.step,
            self.random,
            self.device,
        )?;
        println!(
            "mission_ripper_radial_mecc_hit source={:?} target={:?} step={} amount={} actual_ordered_callback=true",
            hit.source, hit.target, self.step, hit.amount
        );
        Ok(())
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
        self.death_geometry_pending()
            || self
                .effects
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
        device: &mut impl super::combat::Services,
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
                device,
                packet: self
                    .controlled_contact
                    .as_ref()
                    .ok_or("radial current Mecc packet absent")?,
                step: frame.step,
                elapsed_seconds: frame.elapsed_seconds,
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
                    device,
                    packet: self
                        .controlled_contact
                        .as_ref()
                        .ok_or("radial current Mecc packet absent")?,
                    step: frame.step,
                    elapsed_seconds: frame.elapsed_seconds,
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
            "mission_ripper_ground_impact ticket={} step={} owner={id:?} actual_radial_list_completed=true effect_context_prepared=true positional_sound_submitted=true source_retired=true bodies_pending=true",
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
        device: &mut impl super::combat::Services,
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
                device,
                packet: self
                    .controlled_contact
                    .as_ref()
                    .ok_or("radial current Mecc packet absent")?,
                step: frame.step,
                elapsed_seconds: frame.elapsed_seconds,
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
        let owned_pubs = effects
            .platforms
            .refresh_current_pubs(session, frame.objects)?;
        if !same_static_platform_projection(&effects.world.objects, frame.objects, &owned_pubs) {
            return Err(
                "Ripper effect declared platform changed; current footprint owner required".into(),
            );
        }
        let mut world = giants_game::cinematic_timed::world::World::new(
            &frame.world.terrain,
            frame.objects,
            &[],
            effects.platforms.inputs(),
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
        self.finish_death_geometry(session);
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
    fn collider(id: u32, collision_flags: u32) -> giants_game::actor_environment::Collider {
        giants_game::actor_environment::Collider {
            class: 1060,
            state: 98,
            volume: None,
            mesh: giants_game::mecc_mesh_dispatch::MeshObject {
                fields: giants_game::mecc_collision_candidates::Object {
                    id,
                    parent: 0,
                    has_model: true,
                    object_flags: 16,
                    collision_flags,
                    bounds: giants_game::volume_queries::Bounds {
                        min: [0.; 3],
                        max: [1.; 3],
                    },
                },
                triangles: vec![[[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]]],
            },
        }
    }
    #[test]
    fn current_solid_changes_do_not_stale_platform_footprints_but_platform_changes_do() {
        let initial = [collider(1, 0x21000), collider(2, 8)];
        let mut current = [collider(1, 0x21000), collider(2, 8)];
        current[0].mesh.fields.object_flags = 1072;
        current[0].mesh.triangles[0][1][2] = 0.25;
        assert!(same_static_platform_projection(&initial, &current, &[]));
        assert!(same_static_platform_projection(
            &initial,
            &current[1..],
            &[]
        ));
        current[1].mesh.triangles[0][1][2] = 0.25;
        assert!(!same_static_platform_projection(&initial, &current, &[]));
        current[1] = collider(2, 8);
        current[1].mesh.fields.object_flags |= 0x8000;
        assert!(!same_static_platform_projection(&initial, &current, &[]));
        assert!(!same_static_platform_projection(
            &initial,
            &current[..1],
            &[]
        ));
        current[1] = collider(2, 8);
        current[0].mesh.fields.collision_flags |= 8;
        assert!(!same_static_platform_projection(&initial, &current, &[]));
    }
    #[test]
    #[ignore = "requires GIANTS_NPC_ROOT; actual house damage and cached platform dependency, not GPU or native scheduling"]
    fn installed_damaged_house_preserves_non_raster_platform_dependency() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let menu = giants_game::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story2.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            giants_game::mission_loading::prepare(&root, menu.request("Story2", 0).unwrap())
                .unwrap();
        let world = packet.world_asset(&root).unwrap();
        let mut viewer =
            crate::mecc_dev_scene::State::load_prepared(&root, &world, &packet).unwrap();
        // Snapshot only the guard's actual class/state/mesh inputs. Volumes
        // remain separate live solid services and are not read by this guard.
        fn snapshot(
            object: &giants_game::actor_environment::Collider,
        ) -> giants_game::actor_environment::Collider {
            giants_game::actor_environment::Collider {
                class: object.class,
                state: object.state,
                volume: None,
                mesh: giants_game::mecc_mesh_dispatch::MeshObject {
                    fields: object.mesh.fields,
                    triangles: object.mesh.triangles.clone(),
                },
            }
        }
        let original = viewer
            .mission_environment_colliders()
            .iter()
            .find(|o| o.class == 1002)
            .unwrap();
        let id = original.mesh.fields.id;
        let point = original.mesh.fields.bounds.min;
        let initial = [snapshot(original)];
        assert_ne!(initial[0].mesh.fields.collision_flags & 8, 0);
        assert!(!giants_game::platform_queries::may_use_raster_platform(
            initial[0].mesh.fields.collision_flags
        ));
        let hit = viewer
            .buildings
            .hit(
                91,
                giants_game::mecc_pistol::WorldHit {
                    source: None,
                    object: id,
                    serial: 1,
                    point,
                    damage: 100.,
                    older: point,
                    motion: giants_game::damage_impulse::Motion {
                        current: point,
                        previous: point,
                    },
                },
                point,
                1,
                &mut giants_game::audio_parameters::Random(17),
            )
            .unwrap()
            .unwrap();
        viewer.apply_building_hit(&hit).unwrap();
        let actual = viewer
            .mission_environment_colliders()
            .iter()
            .find(|o| o.mesh.fields.id == id)
            .unwrap();
        let mut current = [snapshot(actual)];
        assert_ne!(initial[0].mesh.triangles, current[0].mesh.triangles);
        assert_eq!(current[0].mesh.triangles, hit.triangles);
        assert!(same_static_platform_projection(&initial, &current, &[]));
        // Changing to a raster-capable profile remains a changed cohort.
        current[0].mesh.fields.collision_flags &= !(0x80000 | 0x100000);
        assert!(!same_static_platform_projection(&initial, &current, &[]));
    }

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
            clock: Some(crate::process_clock::Clock::for_control()),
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
        let pubs = platforms
            .refresh_current_pubs(&runtime.active.as_ref().unwrap().resident_states, current)
            .unwrap();
        assert!(!pubs.is_empty());
        assert!(same_static_platform_projection(
            &cold.objects,
            current,
            &pubs
        ));
    }
}
