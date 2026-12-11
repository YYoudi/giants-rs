//! Experimental mission-owned primary driver. Real terrain/colliders and audio
//! are required inputs; no provider is acknowledged by a silent substitute.
use super::{Active, ActorId, Runtime};
use giants_game::{resident_states::Session, scene_resources::SceneResources};
use std::{path::Path, sync::Arc};

pub(crate) struct Input<'a> {
    pub root: &'a Path,
    pub number: u64,
    pub commands: giants_game::player_input_channels::Commands,
    pub seconds: f32,
    pub terrain: &'a giants_formats::gti::Terrain,
    pub objects: &'a [giants_game::player_world_collision::Object],
    pub materials: &'a std::collections::BTreeMap<(u32, u32), String>,
    pub first_person: bool,
}
pub(super) struct Driver {
    ticket: u64,
    actor: ActorId,
    number: u64,
    failure: Option<String>,
    globals: giants_formats::global_data::GlobalData,
    catalog: giants_formats::weapons::Catalog,
    wield: giants_game::mecc_wield::Cache,
    contexts: giants_game::attached_effect_context::Pool<ActorId>,
    stamp: giants_game::animation_epoch::Stamp,
    sequences: giants_game::mecc_jet_owned::Pool,
    actor_key: Option<u32>,
    children: giants_game::mecc_jet_presentation::Children,
    weapon_pose: giants_game::mecc_wield_pose::Producer,
    camera: giants_game::mecc_world_camera::State<ActorId>,
    model_settings: giants_game::mecc_model_draw::Settings,
    contact_live: bool,
}
impl Driver {
    fn prepare(active: &mut Active, input: &Input<'_>) -> Result<Self, String> {
        if input.number != 1 || active.controlled_mecc_owner.is_some() {
            return Err("owned Mecc must start before any development motion publication".into());
        }
        let root = input.root;
        let quality = std::env::var("GIANTS_MISSION_MODEL_QUALITY")
            .map(|v| {
                v.parse::<usize>()
                    .map_err(|_| "invalid inspection model quality")
            })
            .unwrap_or(Ok(2))?;
        let forced = std::env::var("GIANTS_MISSION_MODEL_SLOT")
            .map(|v| {
                v.parse::<i32>()
                    .map_err(|_| "invalid inspection forced model")
            })
            .unwrap_or(Ok(-1))?;
        if quality > 3 || forced >= 10 {
            return Err("inspection model settings outside acquired range".into());
        }
        let materials = giants_game::mecc_contact_materials::Catalog::from_prepared(
            input.objects,
            input.materials.clone(),
        )?;
        let actor = active.player_owner()?;
        let source = Arc::clone(active.payload.plan.resources());
        let globals = giants_formats::global_data::parse(
            &std::fs::read(root.join("Bin/GData.gbn")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let catalog = giants_formats::weapons::parse_with_profile(
            &std::fs::read(root.join("Bin/weapondefs.bin")).map_err(|e| e.to_string())?,
            giants_formats::weapons::Profile::Debug,
        )
        .map_err(|e| e.to_string())?;
        let specification = active
            .resident_states
            .specification(actor)
            .ok_or("owned Mecc specification absent")?
            .clone();
        let physics = giants_game::mecc_physical_cycle::Resources::load(&source, specification)?;
        active
            .resident_states
            .prepare_mecc_physics(actor, 1, &globals, &catalog)?;
        active
            .resident_states
            .prepare_mecc_physical_cycle(actor, physics)?;
        active
            .resident_states
            .bind_mecc_contact_materials(materials)?;
        if active.resident_states.mecc_countdown_world().is_none() {
            // Explicit fresh-runtime policy, not a claim about native level reset.
            active.resident_states.prepare_mecc_countdown_world(0.)?;
        }
        let children =
            giants_game::mecc_jet_presentation::Children::new(&active.resident_states, actor)?;
        Ok(Self::new(
            active.ticket,
            actor,
            source,
            globals,
            catalog,
            children,
            giants_game::mecc_model_draw::Settings { quality, forced },
        ))
    }
    fn new(
        ticket: u64,
        actor: ActorId,
        source: Arc<SceneResources>,
        globals: giants_formats::global_data::GlobalData,
        catalog: giants_formats::weapons::Catalog,
        children: giants_game::mecc_jet_presentation::Children,
        model_settings: giants_game::mecc_model_draw::Settings,
    ) -> Self {
        Self {
            ticket,
            actor,
            number: 0,
            failure: None,
            globals,
            catalog,
            wield: giants_game::mecc_wield::Cache::new(source.clone()),
            contexts: giants_game::attached_effect_context::Pool::from_active_resources(
                ticket, &source,
            ),
            stamp: giants_game::animation_epoch::Stamp(0),
            sequences: giants_game::mecc_jet_owned::Pool::new(ticket),
            actor_key: None,
            children,
            weapon_pose: giants_game::mecc_wield_pose::Producer::new(actor),
            camera: giants_game::mecc_world_camera::State::new(actor, None),
            model_settings,
            contact_live: false,
        }
    }
    fn advance(
        &mut self,
        session: &mut Session,
        random: &mut giants_game::audio_parameters::Random,
        input: Input<'_>,
        backend: &mut dyn giants_game::audio_sequence::Backend<Handle = u32>,
    ) -> Result<giants_game::mecc_presentation::Frame, String> {
        if self.failure.is_some()
            || self.number.checked_add(1) != Some(input.number)
            || input.commands.buttons & !0xc00 != 0
        {
            return Err(
                "owned Mecc frame is failed, stale or requires unacquired button callbacks".into(),
            );
        }
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            input.terrain,
            1. / input.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        if self.actor_key.is_none() {
            let mut key = u32::MAX;
            while input.objects.iter().any(|o| o.fields.id == key) {
                key = key
                    .checked_sub(1)
                    .filter(|k| *k != 0)
                    .ok_or("controlled collision identity exhausted")?;
            }
            self.actor_key = Some(key);
        }
        // Explicit inspection ordering: sound pass before the owned actor pass.
        // Complete native mode admission and world timing remain separate.
        if let Err(error) = self.sequences.update(
            input.number,
            input.seconds,
            false,
            giants_game::arithmetic::Precision::Double53,
            backend,
        ) {
            self.failure = Some(error.clone());
            return Err(error);
        }
        let mut wield = giants_game::mecc_wield::Factory::from_cache(&mut self.wield);
        session.begin_mecc_frame_history(self.actor, input.number)?;
        let result = session.advance_mecc_world_offline(
            self.actor,
            giants_game::mecc_physical_cycle::Environment {
                number: input.number,
                generation: 1,
                globals: &self.globals,
                catalog: &self.catalog,
                global_seconds: input.seconds,
                areas: &[],
                controls: [input.commands.axes[2], input.commands.axes[3]],
                facing_pitch: 0.,
                orientation: Some(giants_game::mecc_physical_cycle::Orientation {
                    controls: [input.commands.axes[0], input.commands.axes[1]],
                    control_factor: 1.,
                    skip_heading: false,
                    controlled_actor: true,
                }),
                actor_key: self.actor_key.unwrap(),
                objects: input.objects,
            },
            Some(self.actor),
            |point| {
                giants_game::physical_ground::Ground::from_sample(
                    query.sample(point)?,
                    input.terrain.width,
                )
            },
            giants_game::mecc_primary::Services {
                impact: None,
                impact_voice: None,
                damage_display: None,
                fire: None,
                animation: giants_game::mecc_animation_phase::Services {
                    contexts: &mut self.contexts,
                    random,
                    stamp: &mut self.stamp,
                    blending: giants_game::animation_channels::Blending::Enabled,
                },
                jet: giants_game::mecc_jet_owned::Services {
                    wield: &mut wield,
                    sequences: &mut self.sequences,
                    backend,
                    input: giants_game::mecc_jet_owned::Input {
                        buttons: input.commands.buttons,
                        audio_key: self.ticket,
                        ..Default::default()
                    },
                },
                collection: None,
            },
        );
        if let Some(body) = session
            .get(self.actor)
            .and_then(|actor| actor.seed.storage.data())
        {
            let live = body.get(0x1a8..0x1ac).is_some_and(|word| word != [0; 4]);
            if live != self.contact_live {
                println!(
                    "mission_owned_contact_effect ticket={} frame={} action={} queued_contexts={} active_fx_phase_bound=false ready=false",
                    self.ticket,
                    input.number,
                    if live { "prepared" } else { "released" },
                    self.contexts.active().len()
                );
                self.contact_live = live;
            }
        }
        let result = result.and_then(|projection| {
            if projection.outcome != giants_game::actor_world_tick::Outcome::UpdatedByPrimary {
                return Err("owned Mecc needs an unacquired inactive/admission service".into());
            }
            self.number = input.number;
            let mut frame = giants_game::mecc_presentation::sample(
                session,
                self.actor,
                input.number,
                input.first_person,
            )?;
            frame.children =
                self.children
                    .advance(session, input.number, input.seconds, frame.stamp)?;
            frame.world_weapon =
                self.weapon_pose
                    .advance(session, input.number, input.seconds, frame.stamp)?;
            let mut camera_world = giants_game::mecc_camera_wall::World::new(
                &query, self.actor_key.unwrap(), input.objects,
            );
            self.camera.outer(
                session,
                input.number,
                input.first_person,
                input.seconds,
                &mut camera_world,
            )?;
            let camera = self.camera.outer_output(input.number)?.clone();
            if input.number == 1 || input.number.is_multiple_of(128) {
                println!(
                    "mission_owned_camera ticket={} frame={} floor_queries={} mesh_candidates={} mesh_triangles={} mesh_hits={} prepared_meshes=true native_list_order=false live_callbacks=false",
                    self.ticket, input.number, camera.floor_queries,
                    camera_world.visits.candidates, camera_world.visits.triangles, camera_world.visits.hits,
                );
            }
            frame.camera = camera.pose;
            if !input.first_person
                && let Some(weapon) = &frame.world_weapon
            {
                frame.world_aim = Some(giants_game::mecc_aim::resolve(
                    &query,
                    giants_game::mecc_aim::View {
                        camera: camera.camera,
                        first_person: false,
                        force_owner_angles: false,
                        viewport_forward: None,
                        owner_pitch: frame.look_pitch,
                    },
                    frame.angles[0],
                    weapon.muzzle,
                    giants_game::mecc_aim::NORMAL_PISTOL_RANGE,
                )?);
            }
            frame.camera_cache = Some(camera);
            frame.draw_model = Some(giants_game::mecc_model_draw::prepare(
                session,
                self.camera.last().ok_or("completed draw camera absent")?,
                self.model_settings,
            )?);
            if input.number == 1 || input.number.is_multiple_of(128) {
                let draw = frame.draw_model.as_ref().unwrap();
                println!("mission_owned_model ticket={} frame={} slot={} vertices={} quality={} forced={} source=owned_channels shared_bank=true visibility_policy=false material_admission=false",
                    self.ticket, input.number, draw.slot(), draw.positions().map_or(0, <[_]>::len), self.model_settings.quality, self.model_settings.forced);
            }
            Ok(frame)
        });
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
}
impl Runtime {
    pub(crate) fn owned_body_models(
        &self,
        ticket: u64,
    ) -> Result<Vec<(usize, giants_game::scene_resources::ModelAsset)>, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("owned draw ticket absent")?;
        let player = active.payload.player.as_ref().map_err(Clone::clone)?;
        let actor = active.player_owner()?;
        let spec = active
            .resident_states
            .specification(actor)
            .ok_or("owned draw specification absent")?;
        let resources = active.payload.plan.resources();
        spec.models
            .iter()
            .enumerate()
            .filter_map(|(slot, model)| model.as_ref().map(|m| (slot, m)))
            .map(|(slot, model)| {
                let asset = resources
                    .model_slot_for_body(
                        player.start.kind,
                        slot,
                        giants_game::scene_resources::TextureEncoding::Rgb565OrArgb4444,
                    )
                    .map_err(|e| e.to_string())?
                    .ok_or("owned draw asset absent")?;
                if asset.name != model.name
                    || resources
                        .archives
                        .select_bin(&format!("{}.gbs", asset.name), &resources.language)
                        .map_err(|e| e.to_string())?
                        != &model.geometry_source
                    || asset.mesh.positions != model.prepared.mesh.positions
                    || asset.mesh.indices != model.prepared.mesh.indices
                    || asset.mesh.normal_count != 0
                {
                    return Err(
                        "owned model differs from its acquired unlit resource profile".into(),
                    );
                }
                Ok((slot, asset))
            })
            .collect()
    }

    pub(crate) fn owned_jet_models(
        &self,
        ticket: u64,
    ) -> Result<Vec<giants_game::scene_resources::ModelAsset>, String> {
        let active = self
            .active
            .as_ref()
            .filter(|v| v.ticket == ticket)
            .ok_or("jet render ticket absent")?;
        let source = active.payload.plan.resources();
        [84, 85, 781]
            .into_iter()
            .map(|class| {
                source
                    .model_slot_for_body(
                        class,
                        0,
                        giants_game::scene_resources::TextureEncoding::Rgb565OrArgb4444,
                    )
                    .map_err(|e| e.to_string())?
                    .ok_or("jet model absent".into())
            })
            .collect()
    }
    /// Supplied-test relocation of this mission's controlled Mecc. The owned
    /// driver keeps its frame numbering; nothing in it caches an absolute
    /// player location.
    pub(crate) fn test_relocate_player(
        &mut self,
        ticket: u64,
        position: [f32; 3],
    ) -> Result<(), String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("relocated Mecc mission ticket absent")?;
        if active.controlled_mecc_owner.is_some() && active.owned_mecc.is_some() {
            return Err("test relocation requires one owner of this mission's Mecc".into());
        }
        let actor = active.player_owner()?;
        active
            .resident_states
            .relocate_stepped_mecc(actor, position)
    }
    pub(crate) fn advance_owned_mecc(
        &mut self,
        ticket: u64,
        input: Input<'_>,
        backend: &mut dyn giants_game::audio_sequence::Backend<Handle = u32>,
    ) -> Result<giants_game::mecc_presentation::Frame, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("owned Mecc mission ticket absent")?;
        if active.controlled_mecc_owner.is_some() {
            return Err("development motion already owns this mission's Mecc".into());
        }
        if active.owned_mecc.is_none() {
            active.owned_mecc = Some(Driver::prepare(active, &input)?);
        }
        active.owned_mecc.as_mut().unwrap().advance(
            &mut active.resident_states,
            &mut active.variant_random,
            input,
            backend,
        )
    }
}
