//! Actual source-declared geometry shared by Kabuto camera and physical work.
//! Prototype PS2 `kabuto_move` remains an unknown parent attribution route.
//! This cohort does not stand for unprepared NPCs or complete native live lists.
use giants_game::{
    declared_mesh_scene, declared_residents,
    instances::Plan,
    kabuto_classification, kabuto_contact,
    resident_states::{Id, Session},
};
use std::collections::BTreeMap;

struct Peers {
    owner: u32,
    profiles: BTreeMap<u32, Result<kabuto_contact::Peer, String>>,
    // The acquired peer-side relationship is distinct from the moving body's
    // floor support. Keep the actual writes; do not overwrite collider support.
    relationships: BTreeMap<u32, u32>,
}
impl kabuto_classification::Peers for Peers {
    fn profile(&mut self, key: u32) -> Result<kabuto_contact::Peer, &'static str> {
        self.profiles
            .get(&key)
            .ok_or("Kabuto contact peer outside prepared geometry")?
            .as_ref()
            .copied()
            .map_err(|_| "Kabuto contact response policy is not prepared")
    }
    fn bind_support(&mut self, peer: u32, owner: u32) -> Result<(), &'static str> {
        if owner != self.owner || !self.profiles.contains_key(&peer) {
            return Err("Kabuto peer relationship outside prepared geometry");
        }
        self.relationships.insert(peer, owner);
        Ok(())
    }
}

pub(super) struct World {
    ticket: u64,
    actor_key: u32,
    geometry: declared_mesh_scene::Prepared,
    peers: Peers,
    source: std::sync::Arc<giants_game::scene_resources::SceneResources>,
    query_bounds: BTreeMap<Id, [f32; 6]>,
    contacts: Result<Vec<giants_game::kabuto_object_contacts::Peer<u32>>, String>,
    materials: Result<std::sync::Arc<giants_game::mecc_contact_materials::Catalog>, String>,
}
impl World {
    pub fn prepare(
        ticket: u64,
        plan: &Plan,
        terrain: &giants_formats::gti::Terrain,
        session: &Session,
    ) -> Result<Self, String> {
        let geometry = declared_mesh_scene::prepare_players(plan, terrain);
        if geometry.objects.len() != geometry.records.len()
            || geometry.player_objects.len() != geometry.records.len()
        {
            return Err("Kabuto prepared collision identities and records differ".into());
        }
        for need in &geometry.needs {
            println!(
                "mission_kabuto_world_mesh_omission ticket={ticket} key={:?} reason={}",
                need.key, need.reason
            );
        }
        let mut profiles = BTreeMap::new();
        let mut declarations = BTreeMap::new();
        let mut class_policy: BTreeMap<i32, Result<u32, String>> = BTreeMap::new();
        for (index, (object, record)) in geometry.objects.iter().zip(&geometry.records).enumerate()
        {
            let f = record.instance.fields;
            if object.fields.id == 0
                || f.class != record.class as u32
                || profiles.contains_key(&object.fields.id)
            {
                return Err("Kabuto prepared collision identity duplicated or foreign".into());
            }
            let key = declared_residents::Key {
                scope: if record.key.0 {
                    declared_residents::Scope::World
                } else {
                    declared_residents::Scope::Mission
                },
                index: record.key.1,
            };
            if let Some(id) = session.declaration(key) {
                if id.ticket() != ticket
                    || session
                        .get(id)
                        .is_none_or(|actor| actor.class != record.class)
                {
                    return Err("Kabuto geometry declaration belongs to another mission".into());
                }
                if declarations.insert(id, index).is_some() {
                    return Err("Kabuto source declarations alias collision records".into());
                }
            }
            // Physical membership and response policy are separate source
            // configuration words. The callback consumes response policy; using
            // the collider's membership flags here changes which planes stop it.
            let policy = if let Some(id) = session.declaration(key) {
                session
                    .get(id)
                    .and_then(|a| a.construction_fields.as_ref())
                    .map(|fields| fields.configuration[15])
                    .ok_or_else(|| "Kabuto peer header absent".to_string())
            } else {
                class_policy
                    .entry(record.class)
                    .or_insert_with(|| {
                        // Header policy consumes no animation parent/target.
                        // Preserve that separate dependency rather than trying
                        // to resolve another actor's ANM tree for a scalar flag.
                        let spec =
                            giants_game::specification::Prepared::load_registered_for_bindings(
                                plan.resources(),
                                record.class,
                            )?;
                        giants_game::actor_fields::Fields::load(
                            plan.resources(),
                            record.class,
                            &spec,
                        )
                        .map(|fields| fields.configuration[15])
                    })
                    .clone()
            };
            profiles.insert(
                object.fields.id,
                policy.map(|collision_mask| kabuto_contact::Peer {
                    class: record.class,
                    upper_z: f.bounds[5],
                    radius: f.radius,
                    collision_mask,
                }),
            );
        }
        let mut actor_key = u32::MAX;
        while profiles.contains_key(&actor_key) {
            actor_key = actor_key
                .checked_sub(1)
                .filter(|k| *k != 0)
                .ok_or("Kabuto collision identity exhausted")?;
        }
        let contacts = (|| {
            let mut contacts = Vec::new();
            for (record, object) in geometry.records.iter().zip(&geometry.objects) {
                let f = record.instance.fields;
                let flags = profiles[&object.fields.id]
                    .as_ref()
                    .map_err(Clone::clone)?
                    .collision_mask;
                if f.object_flags & 0x20 != 0 {
                    return Err("Kabuto static contact cache producer absent".into());
                }
                let bounds = if f.collision_flags & 0x80000 != 0 {
                    let b = plan
                        .resources()
                        .collision_resource_bounds(record.class, Some(1))
                        .map_err(|e| e.to_string())?
                        .primary;
                    Some(giants_game::volume_queries::Bounds {
                        min: b[..3].try_into().unwrap(),
                        max: b[3..].try_into().unwrap(),
                    })
                } else {
                    None
                };
                contacts.push(giants_game::kabuto_object_contacts::Peer {
                    contact: kabuto_contact::FollowupPeer {
                        identity: object.fields.id,
                        flags,
                        reference: (f.hit != 0).then_some(f.hit),
                    },
                    object_flags: f.object_flags,
                    collision_flags: f.collision_flags,
                    class_present: true,
                    parent: None,
                    upper_z: f.bounds[5],
                    radius: f.radius,
                    pose: giants_game::uncached_pose::Pose {
                        position: f.current,
                        angles: f.angles,
                        scale: f.scale,
                    },
                    affine: None,
                    bounds,
                });
            }
            Ok(contacts)
        })();
        let materials = (|| {
            let mut names = BTreeMap::new();
            for (record, object) in geometry.records.iter().zip(&geometry.objects) {
                let (_, mesh) = plan
                    .resources()
                    .collision_model_mesh(record.class)
                    .map_err(|e| e.to_string())?
                    .geometry
                    .ok_or("Kabuto contact material geometry absent")?;
                for (part, subobject) in mesh.subobjects.iter().enumerate() {
                    names.insert(
                        (object.fields.id, part as u32),
                        subobject.material.texture.clone(),
                    );
                }
            }
            giants_game::mecc_contact_materials::Catalog::from_prepared(
                &geometry.player_objects,
                names,
            )
            .map(std::sync::Arc::new)
        })();
        Ok(Self {
            ticket,
            actor_key,
            geometry,
            peers: Peers {
                owner: actor_key,
                profiles,
                relationships: BTreeMap::new(),
            },
            source: plan.resources().clone(),
            query_bounds: BTreeMap::new(),
            contacts,
            materials,
        })
    }
    pub fn actor_key(&self) -> u32 {
        self.actor_key
    }
    pub fn objects(&self) -> &[giants_game::player_world_collision::Object] {
        &self.geometry.player_objects
    }
    pub fn materials(
        &self,
    ) -> Result<std::sync::Arc<giants_game::mecc_contact_materials::Catalog>, String> {
        self.materials
            .as_ref()
            .map(std::sync::Arc::clone)
            .map_err(Clone::clone)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn additional_contacts(
        &mut self,
        factory: &giants_game::kabuto_initial::Factory,
        session: &mut Session,
        owner: Id,
        number: u64,
        disabled: bool,
        context: &giants_game::kabuto_geometry_mode::NotificationContext<'_>,
        execute: impl FnMut(
            &mut Session,
            kabuto_contact::Request<u32>,
            &mut [giants_game::kabuto_object_contacts::Peer<u32>],
        ) -> Result<(), &'static str>,
    ) -> Result<bool, String> {
        if owner.ticket() != self.ticket || session.get(owner).is_none() {
            return Err("Kabuto contact world belongs to another mission".into());
        }
        let peers = self.contacts.as_mut().map_err(|e| e.clone())?;
        for peer in peers.iter_mut() {
            if let Some(reference) = self.peers.relationships.get(&peer.contact.identity) {
                peer.contact.reference = Some(*reference);
            }
        }
        let result = factory.advance_object_contacts(
            session,
            owner,
            number,
            giants_game::kabuto_object_contacts::Scene {
                owner: self.actor_key,
                disabled,
                peers,
                context,
            },
            execute,
            |_| {},
        );
        // Retain actual peer effects even when a required action fails. This
        // is the same source cohort used by following physical callbacks.
        for peer in peers {
            if let Some(profile) = self
                .peers
                .profiles
                .get_mut(&peer.contact.identity)
                .and_then(|p| p.as_mut().ok())
            {
                profile.collision_mask = peer.contact.flags;
            }
            if let Some(reference) = peer.contact.reference {
                self.peers
                    .relationships
                    .insert(peer.contact.identity, reference);
            } else {
                self.peers.relationships.remove(&peer.contact.identity);
            }
        }
        result
    }

    pub fn classify(
        &mut self,
        factory: &giants_game::kabuto_initial::Factory,
        session: &mut Session,
        owner: Id,
        number: u64,
        terrain: &giants_formats::gti::Terrain,
    ) -> Result<(), String> {
        if owner.ticket() != self.ticket || session.get(owner).is_none() {
            return Err("Kabuto collision world belongs to another mission".into());
        }
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            terrain,
            1. / terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        factory.advance_classification(
            session,
            owner,
            number,
            kabuto_classification::Scene {
                owner: self.actor_key,
                objects: &self.geometry.player_objects,
                peers: &mut self.peers,
            },
            |point| {
                giants_game::physical_ground::Ground::from_sample(
                    query.sample(point)?,
                    terrain.width,
                )
            },
        )
    }

    /// Dimensions selected from the current animation wrapper, or the actual
    /// primary model when that wrapper is absent. No actor transform/scale.
    pub fn local_resource_bounds(&self, session: &Session, target: Id) -> Result<[f32; 6], String> {
        if target.ticket() != self.ticket {
            return Err("Kabuto local bounds belong to another geometry world".into());
        }
        let actor = session
            .get(target)
            .ok_or("Kabuto local bounds target retired")?;
        let f = actor
            .construction_fields
            .as_ref()
            .ok_or("Kabuto local bounds header absent")?;
        if f.object_flags & 0x4000c000 != 0 || actor.channels != Some(f.channels) {
            return Err("Kabuto local bounds target marked or channels differ".into());
        }
        let spec = session
            .specification(target)
            .ok_or("Kabuto local bounds specification absent")?;
        let binding = self
            .source
            .classes
            .models
            .first_selection(f.class)
            .ok_or("Kabuto local bounds class absent")?
            .as_ref()
            .map_err(Clone::clone)?;
        if spec.class != f.class
            || spec.class_catalog != binding.class_catalog
            || spec.specification_catalog != binding.spec_catalog
            || spec.specification != binding.spec_id
        {
            return Err("Kabuto local bounds resource owner differs".into());
        }
        let slot = u8::try_from(f.channels[0][0])
            .map_err(|_| "Kabuto local bounds animation slot invalid")?;
        let resource = self
            .source
            .collision_resource_bounds(f.class, Some(slot))
            .map_err(|e| e.to_string())?;
        Ok(if slot == 254 {
            resource.primary
        } else {
            resource.animation.unwrap_or(resource.primary)
        })
    }
    pub fn bounds(
        &mut self,
        session: &Session,
        target: Id,
    ) -> Result<giants_game::kabuto_reference_target::Bounds, String> {
        if target.ticket() != self.ticket {
            return Err("Kabuto target belongs to another geometry world".into());
        }
        let actor = session.get(target).ok_or("Kabuto target retired")?;
        let f = actor
            .construction_fields
            .as_ref()
            .ok_or("Kabuto target header absent")?;
        if f.object_flags & 0x4000c000 != 0 || actor.channels != Some(f.channels) {
            return Err("Kabuto target marked or channels differ from its header".into());
        }
        let values = if let Ok(collider) = session.actor_environment_collider(target) {
            let b = collider.mesh.fields.bounds;
            [b.min[0], b.min[1], b.min[2], b.max[0], b.max[1], b.max[2]]
        } else {
            // Execute the common current-pose bounds producer. Old declared
            // mesh bounds are not a fallback for an actor's changed pose/cache.
            let spec = session
                .specification(target)
                .ok_or("Kabuto target specification absent")?;
            let binding = self
                .source
                .classes
                .models
                .first_selection(f.class)
                .ok_or("Kabuto bounds class absent")?
                .as_ref()
                .map_err(Clone::clone)?;
            if spec.class != f.class
                || spec.class_catalog != binding.class_catalog
                || spec.specification_catalog != binding.spec_catalog
                || spec.specification != binding.spec_id
            {
                return Err("Kabuto target bounds belong to another resource context".into());
            }
            let slot = f.channels[0][0];
            let resource = self
                .source
                .collision_resource_bounds(
                    f.class,
                    Some(u8::try_from(slot).map_err(|_| "Kabuto target bounds slot invalid")?),
                )
                .map_err(|e| e.to_string())?;
            let models = Some(giants_game::collision_bounds::Models {
                primary: resource.primary,
                auxiliary: resource.animation,
                slot,
            });
            if f.object_flags & 0x20 != 0 {
                let affine = session.actor_current_affine(target)?;
                giants_game::collision_bounds::cached(
                    models,
                    affine.matrix[..12].try_into().unwrap(),
                    giants_game::arithmetic::Precision::Double53,
                )?
            } else {
                giants_game::collision_bounds::uncached(
                    models,
                    giants_game::uncached_pose::Pose {
                        position: f.position,
                        angles: f.angles,
                        scale: f.scale,
                    },
                    giants_game::arithmetic::Precision::Double53,
                )?
            }
        };
        self.query_bounds.insert(target, values);
        Ok(giants_game::kabuto_reference_target::Bounds {
            lower: values[..3].try_into().unwrap(),
            upper: values[3..].try_into().unwrap(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_ROOT; actual mission terrain/static geometry and source-owned response policies; bounded ordered source frame and current camera, no ordinary input or gameplay claim"]
    fn source_kabuto_world_motion_classifies_against_loaded_mission() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
        let source = giants_game::world_source::resolve(&root, "Kstory1").unwrap();
        let menu = giants_game::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
            u32::MAX,
            true,
        )
        .unwrap();
        let packet =
            giants_game::mission_loading::prepare(&root, menu.request("Kstory1", 0).unwrap())
                .unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let asset = giants_game::load_world(&root, "Kstory1").unwrap();
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let mut factory = giants_game::kabuto_initial::Factory::load(
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
            std::sync::Arc::new(globals),
        )
        .unwrap();
        let executable =
            std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_EXECUTABLE").unwrap());
        factory
            .prepare_animation_definitions(
                &giants_game::kabuto_animation_cache::Definitions::read(&executable).unwrap(),
            )
            .unwrap();
        let mut session = Session::new(1995);
        let owner = factory
            .construct_declared(
                &mut session,
                giants_game::animation_channels::Blending::Enabled,
                1,
            )
            .unwrap();
        giants_game::declared_residents::construct_acquired(&plan, &mut session);
        let mut world = World::prepare(1995, &plan, &asset.terrain, &session).unwrap();
        let mut camera = super::super::Camera::prepare_owner(
            &mut session,
            owner,
            &executable,
            &asset.terrain,
            &world,
        )
        .unwrap();
        assert!(!world.objects().is_empty());
        let mut distinct_policy = false;
        for (object, record) in world.geometry.objects.iter().zip(&world.geometry.records) {
            let key = declared_residents::Key {
                scope: if record.key.0 {
                    declared_residents::Scope::World
                } else {
                    declared_residents::Scope::Mission
                },
                index: record.key.1,
            };
            if let Some(fields) = session
                .declaration(key)
                .and_then(|id| session.get(id))
                .and_then(|a| a.construction_fields.as_ref())
            {
                let peer = world.peers.profiles[&object.fields.id].as_ref().unwrap();
                assert_eq!(peer.collision_mask, fields.configuration[15]);
                distinct_policy |= peer.collision_mask != record.instance.fields.collision_flags;
            }
        }
        assert!(
            distinct_policy,
            "control must distinguish policy from membership"
        );
        assert!(world.bounds(&Session::new(1996), owner).is_err()); // No foreign/default bounds.
        let actual_bounds = world.bounds(&session, owner).unwrap();
        assert!(
            actual_bounds
                .lower
                .into_iter()
                .zip(actual_bounds.upper)
                .all(|(a, b)| a <= b)
        );
        assert!(world.query_bounds.contains_key(&owner));
        let before = session
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .clone();
        assert!(
            session
                .begin_kabuto_motion_history(owner, 1, [3, 12, 32, 0, 0, 0, 0, 0])
                .unwrap()
        );
        factory
            .advance_motion_prefix(
                &mut session,
                owner,
                1,
                giants_game::kabuto_motion_prefix::Frame {
                    global_seconds: 1. / 120.,
                    areas: &[],
                    sensitivity: 1.,
                    local_owner: true,
                    skip_heading: false,
                    parent_present: false,
                },
            )
            .unwrap();
        world
            .classify(&factory, &mut session, owner, 1, &asset.terrain)
            .unwrap();
        let after = session
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        assert_ne!(after.angles[0].to_bits(), before.angles[0].to_bits());
        let group = session.kabuto_group(owner).unwrap();
        assert!(group.contact().floor.is_finite());
        assert!(group.contact().plane.into_iter().all(f32::is_finite));
        assert!(
            group
                .motion_prefix()
                .velocity
                .into_iter()
                .all(f32::is_finite)
        );
        assert!(session.actor_current_affine(owner).is_ok());
        assert_eq!(group.pending.len(), 4);
        let context = giants_game::kabuto_geometry_mode::NotificationContext {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: 0,
        };
        world
            .additional_contacts(
                &factory,
                &mut session,
                owner,
                1,
                false,
                &context,
                |_, request, _| {
                    eprintln!("Required source action in initial contact: {request:?}");
                    Err("source contact action backend not connected")
                },
            )
            .unwrap();
        factory
            .advance_model_motion(&mut session, owner, 1, 1. / 120., &[])
            .unwrap();
        let mut contexts = giants_game::attached_effect_context::Pool::from_active_resources(
            1995,
            plan.resources(),
        );
        let mut random = giants_game::audio_parameters::Random(1);
        let mut stamp = giants_game::animation_epoch::Stamp(0);
        let animation = factory
            .advance_animation_gravity(
                &mut session,
                owner,
                1,
                giants_game::kabuto_animation_gravity::Frame {
                    global_seconds: 1. / 120.,
                    areas: &[],
                    materials: Some(world.materials().unwrap()),
                },
                &mut giants_game::actor_animation_phase::Services {
                    contexts: &mut contexts,
                    random: &mut random,
                    stamp: &mut stamp,
                    blending: giants_game::animation_channels::Blending::Enabled,
                },
            )
            .unwrap();
        assert!(animation.animation_processed);
        factory
            .advance_control_force(&mut session, owner, 1)
            .unwrap();
        let body = giants_game::player_body::Prepared::from_kabuto_frame(
            plan.resources(),
            &mut session,
            owner,
            1,
        )
        .unwrap();
        assert!(body.current(&session));
        assert!(!body.positions.is_empty());
        use bevy::prelude::{App, AssetApp, AssetPlugin, AudioSource, MinimalPlugins};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>();
        let source = plan.resources();
        let (language, _) =
            giants_game::gameplay_sound_bank::voice_language(&source.archives, &source.language)
                .unwrap();
        let bank = giants_game::gameplay_sound_bank::Bank::prepare(
            &source.classes.visits,
            &source.archives,
            &language,
            false,
            [0x486, 0x472],
        )
        .unwrap();
        crate::mission_audio::mount_actor_bank_for_test(app.world_mut(), 1995, bank).unwrap();
        crate::mission_audio::with_actor_stops(app.world_mut(), 1995, |audio| {
            let mut sound = |s: &Session, id: Id, kind, cue| match kind {
                giants_game::kabuto_action_select::Sound::Stop => audio.stop(s, id, cue),
                giants_game::kabuto_action_select::Sound::Start => audio.start_owner(s, id, cue),
            };
            let mut services = super::super::services::Offline {
                world: &mut world,
                terrain: &asset.terrain,
                camera: camera.output.camera,
                owner,
                seconds: 1. / 120.,
                areas: &[],
                global_request: false,
                protocol_error: None,
                sound: &mut sound,
                receiver: &mut |_, _, _, _, _| {
                    Err("source query control has no hit recipient".into())
                },
            };
            let resources = factory
                .advance_resources(&mut session, owner, 1, &mut services)
                .unwrap();
            assert!(resources.resources.is_some());
            let ray = camera.query_ray(&session, services.world).unwrap();
            factory
                .advance_reference_query(&mut session, owner, 1, ray, &mut services)
                .unwrap();
            factory
                .advance_query_feedback(&mut session, owner, 1, &mut services)
                .unwrap();
            let extra =
                giants_game::kabuto_auxiliary::ExtraFactory::load(plan.resources()).unwrap();
            let geometry = factory
                .advance_query_geometry(
                    &mut session,
                    owner,
                    1,
                    &extra,
                    giants_game::kabuto_query_geometry::Frame {
                        global_seconds: 1. / 120.,
                        areas: &[],
                        network: &context,
                        materials: Some(services.world.materials().unwrap()),
                    },
                    &mut giants_game::actor_animation_phase::Services {
                        contexts: &mut contexts,
                        random: &mut random,
                        stamp: &mut stamp,
                        blending: giants_game::animation_channels::Blending::Enabled,
                    },
                    &mut services,
                )
                .unwrap();
            assert_eq!(
                geometry.next,
                giants_game::kabuto_query_geometry::Next::ReactionAdmission
            );
            assert!(services.protocol_error.is_none());
            let reaction = factory
                .advance_reaction_admission(&mut session, owner, 1, &mut services)
                .unwrap();
            assert_eq!(
                reaction.next,
                giants_game::kabuto_reaction_admission::Next::ResourceCharge
            );
            factory
                .advance_action_charge(&mut session, owner, 1, &mut services)
                .unwrap();
            let policy = factory
                .advance_action_policy(&mut session, owner, 1, &mut services)
                .unwrap();
            assert_eq!(
                policy.next,
                giants_game::kabuto_action_policy::Next::Locomotion
            );
            let selection = factory
                .select_admitted_actions(
                    &mut session,
                    owner,
                    1,
                    &mut super::super::services::Selector {
                        services: &mut services,
                        random: &mut random,
                    },
                )
                .unwrap();
            let continuation = factory.resolve_actions(&mut session, owner, 1).unwrap();
            eprintln!("Actual installed selector: {selection:?} / {continuation:?}");
            if continuation == giants_game::kabuto_action_select::Continuation::Commit {
                factory
                    .commit_resolved_actions(
                        &mut session,
                        owner,
                        1,
                        Some(services.world.materials().unwrap()),
                        &mut giants_game::actor_animation_phase::Services {
                            contexts: &mut contexts,
                            random: &mut random,
                            stamp: &mut stamp,
                            blending: giants_game::animation_channels::Blending::Enabled,
                        },
                        &mut services,
                    )
                    .unwrap();
            }

            let body = giants_game::player_body::Prepared::from_kabuto_frame(
                plan.resources(),
                &mut session,
                owner,
                1,
            )
            .unwrap();
            assert!(body.current(&session));
            let mut widgets = giants_game::kabuto_widgets::State::read(&executable).unwrap();
            let ranges = giants_game::kabuto_primary_tail::CameraRanges::read(&executable).unwrap();
            let completed = factory
                .complete_frame(
                    &mut session,
                    owner,
                    1,
                    &mut stamp,
                    &mut super::super::services::Tail {
                        services: &mut services,
                        camera: &mut camera,
                        widgets: &mut widgets,
                        ranges: &ranges,
                    },
                )
                .unwrap();
            assert!(completed.current(&session));
            assert_eq!(widgets.flags().len(), 21);
            Ok(())
        })
        .unwrap();
        assert!(!camera.current(&session));
        camera
            .advance(&mut session, &asset.terrain, &world, 2, 1. / 120.)
            .unwrap();
        assert!(camera.current(&session));
        assert!(camera.output.view.iter().all(|v| v.is_finite()));
        assert!(
            session
                .begin_kabuto_motion_history(owner, 2, [0; 8])
                .unwrap()
        );
        assert!(
            world
                .classify(&factory, &mut session, owner, 1, &asset.terrain)
                .is_err()
        );
        assert!(
            world
                .classify(&factory, &mut Session::new(1996), owner, 2, &asset.terrain)
                .is_err()
        );
    }
}
