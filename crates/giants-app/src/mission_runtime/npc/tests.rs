use super::*;
use crate::mission_runtime::{self as runtime, Runtime};
use bevy::{ecs::world::CommandQueue, prelude::*};

fn advance(runtime: &mut Runtime, ids: &[Id], number: u64, terrain: &giants_formats::gti::Terrain) {
    let active = runtime.active.as_mut().unwrap();
    let controlled = active.player_owner().unwrap();
    let npcs = active.payload.npcs.as_mut().unwrap().as_mut().unwrap();
    let query = giants_game::terrain_queries::StaticTerrainQuery::new(
        terrain,
        1. / terrain.spacing,
        giants_game::arithmetic::Precision::Double53,
    )
    .unwrap();
    // Explicit CPU callback inputs. This is not common-world admission and
    // does not acknowledge updates of the other mission actor families.
    let mut stamp = giants_game::animation_epoch::Stamp(200 + number as u32 * 100);
    for &id in ids {
        if number != 0 {
            active
                .resident_states
                .prepare_vimp_world_history(id, number, &npcs.factory)
                .unwrap();
        }
        let frame = giants_game::vimp_frame::Frame {
            number,
            controlled_actor: Some(controlled),
            tick: giants_game::vimp_wander::Tick {
                global_delta: 1. / 60.,
                control_factor: 0.5,
                skip_heading: false,
                slow_areas: &[],
                now: 2.,
                noise_time: -10000.,
                noise_position: [50000., 50000., 0.],
            },
        };
        let mut ground = |point| {
            giants_game::physical_ground::Ground::from_sample(query.sample(point)?, terrain.width)
        };
        let mut services = giants_game::vimp_frame::Services {
            animation: giants_game::vimp_animation::Services {
                blending: giants_game::animation_channels::Blending::Disabled,
                contexts: &mut npcs.bound.as_mut().unwrap().contexts,
                random: &mut active.variant_random,
                stamp: &mut stamp,
            },
            ground: &mut ground,
            recovery_sounds: None,
        };
        if number == 0 {
            active
                .resident_states
                .advance_vimp_newborn_world(id, frame, &npcs.factory, &npcs.globals, &mut services)
                .unwrap();
        } else {
            active
                .resident_states
                .advance_vimp_world_after_history(
                    id,
                    frame,
                    &npcs.factory,
                    &npcs.globals,
                    &mut services,
                )
                .unwrap();
        }
    }
}
#[test]
#[ignore = "Requires GIANTS_NPC_ROOT; canonical Story2 construction with supplied offline birth/callback admission and quiet clocks; CPU Bevy assets only"]
fn source_npc_completed_poses_feed_common_render_assets_and_retire() {
    npc_render_control(false);
}
#[test]
#[ignore = "requires GIANTS_NPC_ROOT; supplied Story2 auxiliary births/callback clock, real source ghost/meat models/material assets and cleanup; no GPU or normal damage proof"]
fn source_vimp_ghost_and_meat_use_common_render_assets_and_cleanup() {
    npc_render_control(true);
}
fn npc_render_control(auxiliaries: bool) {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let source = giants_game::world_source::resolve(&root, "Story2").unwrap();
    let menu = giants_game::mission_selection::MissionMenu::parse(
        &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
        u32::MAX,
        true,
    )
    .unwrap();
    let packet = Arc::new(
        giants_game::mission_loading::prepare(&root, menu.request("Story2", 0).unwrap()).unwrap(),
    );
    let asset = Arc::new(giants_game::load_world(&root, "Story2").unwrap());
    for ticket in [3511, 3512] {
        let plan = packet.instance_plan(&root, "English").unwrap();
        let mut payload = runtime::tests::payload();
        payload.npcs = super::State::prepare(&root, &plan);
        payload.player = giants_game::player_initial::Prepared::load(
            &root,
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
        )
        .map(Arc::new)
        .map_err(|e| e.to_string());
        payload.plan = plan;
        payload.packet = packet.clone();
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let (scene_root, actors, blocked, residents, bindings) =
            runtime::spawn(&mut Commands::new(&mut queue, &world), ticket, &mut payload);
        queue.apply(&mut world);
        let mut runtime = Runtime {
            clock: Some(crate::process_clock::Clock::for_control()),
            active: Some(runtime::Active {
                ticket,
                root: scene_root,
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
                landing: None,
                campaign: None,
                variant_random: giants_game::audio_parameters::Random(1),
                cinematic_epoch: giants_game::animation_epoch::Stamp::default(),
                audio_registry: None,
                bindings,
                controlled_mecc_owner: None,
                owned_mecc: None,
                kabuto_resources: None,
            }),
            ..Default::default()
        };
        assert!(runtime.npc_draws(ticket).unwrap().is_empty());
        assert!(runtime.npc_draws(ticket + 1).is_err());
        let active = runtime.active.as_mut().unwrap();
        if ticket == 3511 {
            let mut unresolved = std::collections::BTreeMap::new();
            for id in active.resident_states.list(0) {
                if active.resident_states.herd_world_frame(id).is_err() {
                    let actor = active.resident_states.get(id).unwrap();
                    *unresolved
                        .entry((actor.class, actor.seed.storage.state()))
                        .or_insert(0_usize) += 1;
                }
            }
            println!(
                "npc_initial_common_profiles_without_herd_callback={unresolved:?} whole_world_acknowledged=false"
            );
        }
        let npcs = active.payload.npcs.as_mut().unwrap().as_mut().unwrap();
        let parent = npcs
            .bound
            .as_ref()
            .unwrap()
            .declarations
            .iter()
            .find(|(_, _, class)| *class == 49)
            .unwrap()
            .1;
        struct Ground<'a>(giants_game::terrain_queries::StaticTerrainQuery<'a>);
        impl giants_game::herd_generator::Ground for Ground<'_> {
            fn height(&mut self, p: [f32; 3]) -> Result<f32, String> {
                Ok(self.0.sample([p[0], p[1]])?.height)
            }
        }
        let mut ground = Ground(
            giants_game::terrain_queries::StaticTerrainQuery::new(
                &asset.terrain,
                1. / asset.terrain.spacing,
                giants_game::arithmetic::Precision::Double53,
            )
            .unwrap(),
        );
        let born = active
            .resident_states
            .advance_herd_offline(
                parent,
                giants_game::herd_generator::Tick {
                    step: 0,
                    global_delta: 0.25,
                    slow_areas: &[],
                },
                &npcs.factory,
                &npcs.globals,
                &mut active.variant_random,
                &mut ground,
            )
            .unwrap();
        assert!(born.len() > 1);
        // No bind pose is displayed for newly allocated cold actors.
        assert!(runtime.npc_draws(ticket).unwrap().is_empty());
        advance(&mut runtime, &born, 0, &asset.terrain);
        let before = runtime.active.as_ref().unwrap().variant_random.0;
        let packets = runtime.npc_draws(ticket).unwrap();
        assert_eq!(packets.len(), born.len());
        let first = packets[0].positions.clone();
        let second = packets[1].positions.clone();
        assert_ne!(first, second);
        assert_eq!(runtime.active.as_ref().unwrap().variant_random.0, before);
        let again = runtime.npc_draws(ticket).unwrap();
        assert_eq!(again[0].positions, first);
        assert!(Arc::ptr_eq(&packets[0].geometry, &again[0].geometry));
        let mut auxiliary_stamp = giants_game::animation_epoch::Stamp(10000);
        let auxiliary = if auxiliaries {
            let a = runtime.active.as_mut().unwrap();
            let source = Arc::clone(a.payload.plan.resources());
            let p = a
                .resident_states
                .get(born[0])
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .position;
            let npcs = a.payload.npcs.as_mut().unwrap().as_mut().unwrap();
            let mut chunks = giants_game::vimp_chunks::Factory::new(&source);
            let meat = chunks
                .birth(
                    &mut a.resident_states,
                    giants_game::vimp_chunks::Birth {
                        position: p,
                        flags: 0x3c,
                        amount: 1,
                        class: 0,
                        scale: 1.,
                    },
                    &npcs.globals,
                    &mut a.variant_random,
                )
                .unwrap();
            let giants_game::attached_effect_context::Creation::Prepared(origin) = npcs
                .bound
                .as_mut()
                .unwrap()
                .contexts
                .prepare_vimp_ghost_invariant("fx_vimp_ghost_small", p, &mut a.variant_random)
                .unwrap()
            else {
                panic!("ghost context absent")
            };
            let ghost = giants_game::vimp_ghost::Factory::new(&source)
                .activate(
                    &mut a.resident_states,
                    &mut npcs.bound.as_mut().unwrap().contexts,
                    origin,
                )
                .unwrap();
            advance_auxiliary(
                &mut runtime,
                meat,
                ghost,
                0,
                &asset.terrain,
                &mut auxiliary_stamp,
            );
            let draws = runtime.npc_draws(ticket).unwrap();
            assert!(draws.iter().any(|d| d.class == 1117));
            assert!(draws.iter().any(|d| d.class == 859));
            Some((meat, ghost))
        } else {
            None
        };
        runtime = crate::mission_npc_scene::check_render_assets(
            runtime,
            asset.clone(),
            |r| {
                advance(r, &born, 1, &asset.terrain);
                if let Some((meat, ghost)) = auxiliary {
                    advance_auxiliary(r, meat, ghost, 1, &asset.terrain, &mut auxiliary_stamp);
                }
            },
            ticket == 3512,
        );
        let active = runtime.active.as_mut().unwrap();
        let npcs = active.payload.npcs.as_mut().unwrap().as_mut().unwrap();
        active
            .resident_states
            .prepare_vimp_world_history(born[0], 2, &npcs.factory)
            .unwrap();
        assert!(runtime.npc_draws(ticket).is_err());
        let active = runtime.active.as_mut().unwrap();
        let npcs = active.payload.npcs.as_mut().unwrap().as_mut().unwrap();
        npcs.factory = Factory::load_registered(active.payload.plan.resources()).unwrap();
        assert!(
            runtime
                .npc_draws(ticket)
                .err()
                .unwrap()
                .contains("another constructor")
        );
        runtime.active.as_mut().unwrap().resident_states.clear();
        assert!(runtime.npc_draws(ticket).is_err());
        println!(
            "npc_render_source ticket={ticket} born={} model_slot=0 supplied_callback_admission=true cpu_assets=true gpu_verified=false",
            born.len()
        );
    }
}

#[test]
#[ignore = "requires GIANTS_NPC_ROOT; ordinary owned partial driver on actual Story2 terrain/resources with supplied clock/Mecc commands and queued audio; no GPU, OS input or whole native world proof"]
fn source_normal_vimp_component_uses_player_clock_noise_and_reentry() {
    normal_vimp_component_control(false, false, false, false);
}

#[test]
#[ignore = "requires GIANTS_NPC_ROOT; actual dedicated Vimp collision meshes and normal Mecc placement with supplied navigation/clock; no GPU or OS input proof"]
fn source_normal_mecc_contacts_completed_vimp_shapes_and_reenters() {
    normal_vimp_component_control(true, false, false, false);
}

#[test]
#[ignore = "requires GIANTS_NPC_ROOT; supplied nonlethal amount/trajectory, normal component clocks/poses, owned wound and audio queues; no ordinary pistol damage, GPU or audible proof"]
fn source_normal_vimp_hurt_consumes_owned_blood_and_audio_queues() {
    normal_vimp_component_control(false, true, false, false);
}

#[test]
#[ignore = "requires GIANTS_NPC_ROOT; actual ordinary partial-pistol hits, source death/remains and supplied navigation/time, explicit external retirement boundary; no GPU, OS or audible proof"]
fn source_normal_pistol_kills_vimps_and_runs_all_remains() {
    normal_vimp_component_control(true, false, true, false);
}

#[test]
#[ignore = "requires GIANTS_NPC_ROOT; 120Hz ordinary approach/hunt with actual partial-pistol hit routing, supplied clock/navigation/external retirement; no GPU or OS input proof"]
fn source_normal_120hz_vimp_hunt_recovers_and_retires() {
    normal_vimp_component_control(true, false, true, true);
}

fn normal_vimp_component_control(
    player_contacts: bool,
    supplied_hurt: bool,
    lethal: bool,
    ordinary_probe: bool,
) {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
    let source = giants_game::world_source::resolve(&root, "Story2").unwrap();
    let menu = giants_game::mission_selection::MissionMenu::parse(
        &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
        u32::MAX,
        true,
    )
    .unwrap();
    let packet = Arc::new(
        giants_game::mission_loading::prepare(&root, menu.request("Story2", 0).unwrap()).unwrap(),
    );
    let asset = Arc::new(giants_game::load_world(&root, "Story2").unwrap());
    for ticket in [3611, 3612] {
        let plan = packet.instance_plan(&root, "English").unwrap();
        let mut payload = runtime::tests::payload();
        payload.npcs = super::State::prepare(&root, &plan);
        payload.player = giants_game::player_initial::Prepared::load(
            &root,
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
        )
        .map(Arc::new)
        .map_err(|e| e.to_string());
        payload.world = Ok(asset.clone());
        let player = payload.player.as_ref().unwrap().clone();
        let mut viewer =
            crate::mecc_dev_scene::State::load_mission(&root, &asset, &packet, &player).unwrap();
        viewer.sample_pose().unwrap();
        payload.plan = plan;
        payload.packet = packet.clone();
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let (scene_root, actors, blocked, residents, bindings) =
            runtime::spawn(&mut Commands::new(&mut queue, &world), ticket, &mut payload);
        queue.apply(&mut world);
        let mut runtime = Runtime {
            clock: Some(crate::process_clock::Clock::for_control()),
            active: Some(runtime::Active {
                ticket,
                root: scene_root,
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
                landing: None,
                campaign: None,
                variant_random: giants_game::audio_parameters::Random(1),
                cinematic_epoch: giants_game::animation_epoch::Stamp::default(),
                audio_registry: None,
                bindings,
                controlled_mecc_owner: None,
                owned_mecc: None,
                kabuto_resources: None,
            }),
            ..Default::default()
        };

        assert!(
            runtime
                .advance_normal_npcs(ticket, viewer.mission_environment_colliders())
                .is_err()
        );
        let mut sounds = 0;
        let mut shots = 0;
        let mut npc_hits = 0;
        let mut kills = 0;
        let mut effect_frames = 0;
        struct Release(usize);
        impl giants_game::actor_retirement::Services for Release {
            fn release(&mut self, s: &mut Session, id: Id) -> Result<(), String> {
                s.get(id).ok_or("supplied release owner absent")?;
                self.0 += 1;
                Ok(())
            }
        }
        let mut released = Release(0);
        let mut blood_frames = 0;
        let mut recovery_stops = 0;
        let mut hurt_owner = None;
        let mut changed = false;
        let mut first_pose = None;
        let frames = if ordinary_probe { 12000 } else { 6000 };
        let seconds = if ordinary_probe { 1. / 120. } else { 1. / 60. };
        for number in 1..=frames {
            runtime
                .sample_world_clock(ticket, 1000 + number as u32 * 16)
                .unwrap();
            if player_contacts {
                let contacts = runtime.npc_contact_snapshots(ticket).unwrap();
                viewer.set_mission_contacts(ticket, contacts).unwrap();
            }
            let position = viewer.mission_snapshot().0;
            let mut axes = Vec2::ZERO;
            let mut thrust = false;
            let mut boost = false;
            let targets = runtime.npc_draws(ticket).unwrap();
            if let Some(target) = targets
                .iter()
                .filter(|draw| draw.class == 8)
                .min_by(|a, b| {
                    let distance = |p: [f32; 3]| (p[0] - position[0]).hypot(p[1] - position[1]);
                    distance(a.center).total_cmp(&distance(b.center))
                })
            {
                let dx = target.center[0] - position[0];
                let dy = target.center[1] - position[1];
                let distance = dx.hypot(dy);
                let current = viewer.subjective_inputs().0.angles[0].to_radians();
                let desired = dx.atan2(-dy);
                let pitch_delta = if player_contacts {
                    let camera = viewer.subjective_inputs().0;
                    let target = target.center;
                    let horizontal =
                        (target[0] - camera.position[0]).hypot(target[1] - camera.position[1]);
                    camera.angles[1].to_radians()
                        - (target[2] + if ordinary_probe { 8. } else { 3. } - camera.position[2])
                            .atan2(horizontal)
                } else {
                    0.
                };
                viewer.mission_look(
                    Vec2::new(
                        (current - desired + std::f32::consts::PI)
                            .rem_euclid(std::f32::consts::TAU)
                            - std::f32::consts::PI,
                        pitch_delta,
                    ),
                    false,
                );
                if distance
                    > if player_contacts && !ordinary_probe {
                        0.
                    } else {
                        60.
                    }
                {
                    axes = Vec2::Y;
                    thrust = position[2] < target.center[2] + 80.
                        && viewer.mission_snapshot().1 > 0.3
                        && (ordinary_probe || !player_contacts || distance > 120.);
                    boost = distance > 300. && number % 360 == 0;
                }
            }
            let motion = viewer
                .step(seconds, axes, &asset.terrain, thrust, boost)
                .unwrap();
            runtime
                .publish_controlled_mecc_motion(ticket, number, motion)
                .unwrap();
            let shot = viewer
                .mission_fire_step(
                    seconds,
                    !lethal || number < if ordinary_probe { 8000 } else { 4200 },
                    &asset.terrain,
                )
                .unwrap();
            npc_hits += shot
                .world_hits
                .iter()
                .filter(|hit| viewer.mission_npc_hit_owner(hit.object).is_some())
                .count();
            if shot.fired {
                runtime.publish_player_noise(ticket).unwrap();
                shots += 1;
            }
            if lethal {
                for hit in shot.world_hits {
                    if let Some(id) = viewer.mission_npc_hit_owner(hit.object) {
                        let (dead, events) = runtime
                            .hit_normal_vimp(
                                ticket,
                                id,
                                hit,
                                viewer.subjective_inputs().0.position,
                                &mut released,
                            )
                            .unwrap();
                        kills += usize::from(dead);
                        sounds += events.len();
                        if dead {
                            assert!(runtime.actor_audio_position(ticket, id).is_none());
                        } else {
                            let position = runtime
                                .active
                                .as_ref()
                                .unwrap()
                                .resident_states
                                .get(id)
                                .unwrap()
                                .construction_fields
                                .as_ref()
                                .unwrap()
                                .position;
                            assert_eq!(runtime.actor_audio_position(ticket, id), Some(position));
                        }
                        if dead {
                            let contacts = runtime.npc_contact_snapshots(ticket).unwrap();
                            viewer.set_mission_contacts(ticket, contacts).unwrap();
                        }
                    }
                }
            }
            let audio = if lethal {
                runtime
                    .advance_normal_npcs_with_retirement(
                        ticket,
                        viewer.mission_environment_colliders(),
                        &mut released,
                    )
                    .unwrap()
            } else {
                runtime
                    .advance_normal_npcs(ticket, viewer.mission_environment_colliders())
                    .unwrap()
            };
            effect_frames += usize::from(
                !runtime
                    .npc_effect_draws(ticket, viewer.camera().0.view)
                    .unwrap()
                    .is_empty(),
            );
            recovery_stops += audio
                .iter()
                .filter(|event| matches!(event, crate::mission_audio::Event::StopActorSound { .. }))
                .count();
            sounds += audio.len();
            if supplied_hurt && number == 120 {
                hurt_owner = Some(inject_nonlethal(&mut runtime, ticket));
            }
            let quads = runtime.npc_blood_quads(ticket);
            blood_frames += usize::from(!quads.is_empty());
            if let Some(owner) = hurt_owner {
                assert!(
                    runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .get(owner)
                        .is_some()
                );
            }
            let random = runtime.active.as_ref().unwrap().variant_random.0;
            assert!(
                runtime
                    .advance_normal_npcs(ticket, viewer.mission_environment_colliders())
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(runtime.active.as_ref().unwrap().variant_random.0, random);
            let draws = runtime.npc_draws(ticket).unwrap();
            assert!(lethal || draws.len() > 1);
            if let Some(draw) = draws.first() {
                if let Some(before) = &first_pose {
                    changed |= *before != draw.positions;
                } else {
                    first_pose = Some(draw.positions.clone());
                }
            }
            if !lethal {
                assert_eq!(
                    runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .payload
                        .npcs
                        .as_ref()
                        .unwrap()
                        .as_ref()
                        .unwrap()
                        .view(&runtime.active.as_ref().unwrap().resident_states, ticket)
                        .unwrap()
                        .effect_contexts,
                    0
                );
            }
        }
        let a = runtime.active.as_ref().unwrap();
        let stats = a
            .payload
            .npcs
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .live_stats();
        println!(
            "normal_vimp_driver_control ticket={ticket} frames={} entered={} returned={} sounds={sounds} shots={shots} changed={changed} player_position={:?} source_world=Story2 supplied_clock_commands=true os_input=false",
            stats.0,
            stats.1,
            stats.2,
            viewer.mission_snapshot().0
        );
        if player_contacts {
            println!(
                "normal_vimp_player_contacts ticket={ticket} responses={} projectile_hits={npc_hits} source_model_slot=7 supplied_navigation=true damage_callback={lethal}",
                viewer.mission_npc_contact_responses()
            );
            assert!(
                ordinary_probe || viewer.mission_npc_contact_responses() > 0,
                "supplied Mecc path never contacted an actual Vimp collision model"
            );
            assert!(
                npc_hits > 0,
                "supplied aim/fire never hit an actual Vimp collision model"
            );
        }
        if lethal {
            let npcs = a.payload.npcs.as_ref().unwrap().as_ref().unwrap();
            println!(
                "normal_vimp_combat ticket={ticket} kills={kills} releases={} effect_frames={effect_frames} fx_births={} fx_retired={} fx_active={} actual_pistol_amount=true supplied_commands_clock=true gpu=false",
                released.0,
                npcs.fx.births,
                npcs.fx.retired,
                npcs.fx.active()
            );
            assert!(kills > 0 && released.0 >= kills && effect_frames > 0);
            assert_eq!(npcs.fx.active(), 0);
            assert!(a.resident_states.list(0).iter().all(|&id| {
                a.resident_states.vimp_chunk(id).is_none()
                    && a.resident_states.vimp_death_proxy(id).is_none()
                    && a.resident_states.vimp_ghost_number(id).is_none()
            }));
        }
        if supplied_hurt {
            assert!(blood_frames > 0 && recovery_stops >= 2);
            let npcs = a.payload.npcs.as_ref().unwrap().as_ref().unwrap();
            assert_eq!(npcs.blood.wounds.active().count(), 0);
            assert_eq!(npcs.blood.particles.active().count(), 0);
            println!(
                "normal_hurt_bridge ticket={ticket} blood_frames={blood_frames} recovery_stops={recovery_stops} supplied_amount_trajectory=true gpu=false audible=false"
            );
        }
        assert_eq!(stats.0, frames);
        assert!(
            ordinary_probe || stats.1 > 0 && stats.2 > 0,
            "actual player noise never entered/returned from source startle"
        );
        assert!(changed && sounds > 0 && shots >= 5);
        assert!(
            runtime
                .advance_normal_npcs(ticket + 1, viewer.mission_environment_colliders())
                .is_err()
        );
        runtime::cancel_ticket(&mut runtime, &mut Commands::new(&mut queue, &world), ticket);
        queue.apply(&mut world);
        assert!(runtime.active.is_none());
        assert_eq!(
            world.query::<&runtime::MissionOwned>().iter(&world).count(),
            0
        );
        assert!(
            runtime
                .advance_normal_npcs(ticket, viewer.mission_environment_colliders())
                .is_err()
        );
    }
}

fn advance_auxiliary(
    runtime: &mut Runtime,
    meat: Id,
    ghost: Id,
    number: u64,
    terrain: &giants_formats::gti::Terrain,
    stamp: &mut giants_game::animation_epoch::Stamp,
) {
    let a = runtime.active.as_mut().unwrap();
    let npcs = a.payload.npcs.as_ref().unwrap().as_ref().unwrap();
    let q = giants_game::terrain_queries::StaticTerrainQuery::new(
        terrain,
        1. / terrain.spacing,
        giants_game::arithmetic::Precision::Double53,
    )
    .unwrap();
    a.resident_states
        .advance_vimp_chunk(
            meat,
            giants_game::vimp_chunks::Environment {
                number: number + 1,
                globals: &npcs.globals,
                global_seconds: 1. / 60.,
                areas: &[],
                offline: true,
            },
            |p| Ok(q.sample([p[0], p[1]])?.height),
        )
        .unwrap();
    a.resident_states
        .advance_vimp_ghost(ghost, number, 1. / 60., stamp)
        .unwrap();
}

/// Test boundary supplies a nonlethal trajectory/amount. It deliberately cannot
/// acknowledge death; ordinary authored pistol damage is not reduced by runtime.
fn inject_nonlethal(runtime: &mut Runtime, ticket: u64) -> Id {
    struct DeathUnavailable;
    impl giants_game::vimp_damage::Effects for DeathUnavailable {
        fn death(
            &mut self,
            _: &mut Session,
            _: giants_game::vimp_damage::DeathEffect,
            _: &mut giants_game::audio_parameters::Random,
        ) -> Result<(), String> {
            Err("nonlethal control has no death service".into())
        }
    }
    let draw = runtime.npc_draws(ticket).unwrap().remove(0);
    let super::DrawOwner::Actor(id) = draw.id else {
        panic!("nonlethal fixture selected an FX")
    };
    let a = runtime.active.as_mut().unwrap();
    let shooter = a.player_owner().unwrap();
    let source = Arc::clone(a.payload.plan.resources());
    let fields = a
        .resident_states
        .get(id)
        .unwrap()
        .construction_fields
        .as_ref()
        .unwrap();
    let point = [
        fields.position[0],
        fields.position[1],
        fields.position[2] + 3.,
    ];
    let hit = giants_game::mecc_pistol::WorldHit {
        source: None,
        object: 1,
        serial: 1,
        motion: giants_game::damage_impulse::Motion {
            current: point,
            previous: [point[0] - 10., point[1], point[2]],
        },
        older: [point[0] - 20., point[1], point[2]],
        point,
        damage: 1.,
    };
    let npcs = a.payload.npcs.as_mut().unwrap().as_mut().unwrap();
    let mut chunks = giants_game::vimp_chunks::Factory::new(&source);
    let proxy = giants_game::vimp_death_proxy::Factory::load(&source).unwrap();
    let mut sounds = super::sounds::Sounds::default();
    let outcome = a
        .resident_states
        .damage_vimp_from_partial_pistol(
            id,
            giants_game::vimp_damage::PartialPistolHit { shooter, hit },
            &mut a.variant_random,
            &mut giants_game::vimp_damage::Services {
                effects: &mut DeathUnavailable,
                sounds: &mut sounds,
                blood: &mut giants_game::vimp_damage::AttachedBlood {
                    particles: &mut npcs.blood.particles,
                    wounds: &mut npcs.blood.wounds,
                },
                chunks: &mut chunks,
                proxy: &proxy,
                globals: &npcs.globals,
            },
        )
        .unwrap();
    assert!(matches!(
        outcome,
        giants_game::vimp_damage::Outcome::Hurt { .. }
    ));
    assert_eq!(sounds.0.iter().filter(|event| matches!(event, crate::mission_audio::Event::ActorSound { owner, .. } if *owner == id)).count(), 2);
    id
}
