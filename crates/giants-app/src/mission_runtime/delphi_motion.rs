//! Mission-owned controlled physical component. Full primary admission is separate.
use super::*;
#[path = "delphi_motion/landing.rs"]
mod landing;
#[path = "delphi_motion/splash.rs"]
mod splash;

pub(super) struct Driver {
    owner: ActorId,
    number: u64,
    globals: giants_formats::global_data::GlobalData,
    objects: Vec<giants_game::player_world_collision::Object>,
    contexts: giants_game::attached_effect_context::Pool<ActorId>,
    failure: Option<String>,
    pending_effects: usize,
    last_commands: [u8; 8],
    sounds: Vec<crate::mission_audio::Event>,
    effects: splash::Effects,
    swim_controls: giants_game::delphi_post_physical::World,
    landing: landing::Effects,
    pub(super) display: giants_game::delphi_display::State,
}
impl Driver {
    pub fn prepare(active: &mut Active, root: &std::path::Path) -> Result<Self, String> {
        let effects = splash::Effects::prepare(active)?;
        let owner = active.player_owner()?;
        if active.resident_states.delphi_physical(owner).is_some() {
            return Err("Delphi physical component already belongs to another driver".into());
        }
        let world = active.payload.world.as_ref().map_err(Clone::clone)?;
        let source = active.payload.plan.resources();
        let prepared =
            giants_game::declared_mesh_scene::prepare_players(&active.payload.plan, &world.terrain);
        // Admission must retain every missing candidate. A partial static cohort
        // cannot silently become the complete physical scene.
        if !prepared.needs.is_empty() {
            return Err(format!(
                "Delphi physical scene has {} unresolved declarations: {}",
                prepared.needs.len(),
                prepared
                    .needs
                    .iter()
                    .map(|need| {
                        let class = if need.key.0 {
                            active
                                .payload
                                .plan
                                .world_entries
                                .get(need.key.1)
                                .map(|entry| entry.declaration.object_type)
                        } else {
                            active
                                .payload
                                .plan
                                .entries
                                .get(need.key.1)
                                .map(|entry| entry.serialized.object_type)
                        };
                        format!("{:?} class={class:?}: {}", need.key, need.reason)
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        let mut names = std::collections::BTreeMap::new();
        for (record, object) in prepared.records.iter().zip(&prepared.player_objects) {
            let (_, mesh) = source
                .collision_model_mesh(record.class)
                .map_err(|error| error.to_string())?
                .geometry
                .ok_or("Delphi contact geometry absent")?;
            for (part, subobject) in mesh.subobjects.iter().enumerate() {
                names.insert(
                    (object.fields.id, part as u32),
                    subobject.material.texture.clone(),
                );
            }
        }
        let materials = Arc::new(giants_game::mecc_contact_materials::Catalog::from_prepared(
            &prepared.player_objects,
            names,
        )?);
        let globals = giants_formats::global_data::parse(
            &std::fs::read(root.join("Bin/GData.gbn")).map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        let executable = std::env::var_os("GIANTS_DELPHI_EXECUTABLE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("Giants.exe"));
        let resources = giants_game::delphi_physical::Resources::load_locomotion(
            source,
            active
                .resident_states
                .specification(owner)
                .ok_or("Delphi specification absent")?
                .clone(),
            materials,
            &executable,
        )?
        .with_manual_rotation()?
        .with_authored_camera()?
        .with_swimming(
            giants_game::delphi_animation_definitions::Definitions::read(&executable)?
                .sword_swimming()?,
        )?
        .with_water_requests()?
        .with_swim_boost(
            giants_game::delphi_animation_definitions::Definitions::read(&executable)?
                .sword_swim_boost()?,
        )?
        .with_landing(
            giants_game::delphi_animation_definitions::Definitions::read(&executable)?
                .sword_landing()?,
        )?;
        let contexts = giants_game::attached_effect_context::Pool::from_active_resources(
            active.ticket,
            source,
        );
        active
            .resident_states
            .initialize_delphi_physics(owner, &globals)?;
        active
            .resident_states
            .prepare_delphi_physical(owner, resources)?;
        println!(
            "mission_delphi_motion_prepared ticket={} owner={owner:?} objects={} partial_schedule=true gameplay_ready=false",
            active.ticket,
            prepared.player_objects.len()
        );
        Ok(Self {
            owner,
            number: 0,
            globals,
            objects: prepared.player_objects,
            contexts,
            failure: None,
            pending_effects: 0,
            last_commands: [0; 8],
            sounds: Vec::new(),
            effects,
            swim_controls: Default::default(),
            landing: Default::default(),
            // Explicit preview display lifecycle, matching the normal camera
            // policy. This does not claim the native global startup/reset.
            display: giants_game::delphi_display::State::new([[0; 9]; 4]),
        })
    }
    pub fn take_sounds(&mut self) -> Vec<crate::mission_audio::Event> {
        std::mem::take(&mut self.sounds)
    }
    pub fn landing_has_work(&self) -> bool {
        self.landing.has_work()
    }
    pub fn landing_contains(&self, id: ActorId) -> bool {
        self.landing.contains(id)
    }
    pub fn slide_contains(&self, id: ActorId) -> bool {
        self.landing.contains_slide(id)
    }
    pub fn slide_particles(&self) -> &[ActorId] {
        self.landing.slide_particles()
    }
    pub fn slide_emitter(&self) -> Option<ActorId> {
        self.landing.slide_emitter()
    }
    pub fn advance_landing(
        &mut self,
        active: &mut Active,
        seconds: f32,
        backend: &mut (
                 impl giants_game::positional_impact::Cue
                 + giants_game::positional_impact::Stop
                 + giants_game::actor_retirement::Services
             ),
    ) -> Result<(), String> {
        if self.failure.is_some() {
            return Err("Delphi motion driver is quarantined".into());
        }
        let result =
            self.landing
                .advance(active, &mut self.contexts, self.number, seconds, backend);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    pub fn advance(
        &mut self,
        active: &mut Active,
        commands: giants_game::player_input_channels::Commands,
        seconds: f32,
        sensitivity: f32,
        camera: giants_game::mecc_subjective::PreWorldCamera<'_>,
        target_inputs: TargetInputs<'_>,
    ) -> Result<(), String> {
        if self.failure.is_some() {
            return Err("Delphi motion driver is quarantined".into());
        }
        let result = self.step(
            active,
            commands,
            seconds,
            sensitivity,
            camera,
            target_inputs,
        );
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    fn step(
        &mut self,
        active: &mut Active,
        commands: giants_game::player_input_channels::Commands,
        seconds: f32,
        sensitivity: f32,
        camera: giants_game::mecc_subjective::PreWorldCamera<'_>,
        target_inputs: TargetInputs<'_>,
    ) -> Result<(), String> {
        let target_camera = &target_inputs.camera;
        let item_bypass = target_inputs.items.word()?;
        if active.player_owner()? != self.owner || !seconds.is_finite() || seconds <= 0. {
            return Err("Delphi motion owner or clock changed".into());
        }
        let world = active.payload.world.as_ref().map_err(Clone::clone)?;
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            &world.terrain,
            1. / world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        let number = self
            .number
            .checked_add(1)
            .ok_or("Delphi frame counter exhausted")?;
        if target_camera.selected != self.owner
            || target_camera.owner != camera.owner
            || target_camera.physical_number.checked_add(1) != Some(number)
        {
            return Err("Delphi target camera does not precede this physical frame".into());
        }
        if number == 1 || number.is_multiple_of(32) {
            let (origin, forward) = target_camera.viewport;
            let sample = match target_camera.publication {
                Publication::Normal { number, .. } => number.to_string(),
                Publication::Forced { .. } => "forced".to_owned(),
            };
            let fallback = target_camera
                .fallback
                .map_or_else(|| "none".to_owned(), |value| format!("{value:?}"));
            println!(
                "mission_delphi_target_camera frame={number} preceding_physical={} camera_sample={} selected={:?} camera_owner={:?} viewport_producer={:?} origin={origin:?} forward={forward:?} fallback={fallback} item_bypass={item_bypass} app_targeting_ready=false",
                target_camera.physical_number,
                sample,
                target_camera.selected,
                target_camera.owner,
                target_camera.view_owner
            );
        }
        let owner = self.owner;
        let camera_owner = Some(camera.owner);
        self.display
            .prepare(number, &active.resident_states, camera)?;
        let sounds = &mut self.sounds;
        let mut request_sounds = vec![];
        let mut splash = self.effects.requests(&mut request_sounds);
        let mut landing = self.landing.requests(self.owner);
        let result = active.resident_states.advance_delphi_camera_water_landing(
            self.owner,
            giants_game::delphi_physical::Environment {
                number,
                actor_key: 1,
                globals: &self.globals,
                global_seconds: seconds,
                areas: &[],
                commands: commands.bytes(),
                launch_blocked: false,
                objects: &self.objects,
            },
            giants_game::delphi_physical::ManualRotation {
                sensitivity,
                local_owner: true,
                paused: false,
            },
            giants_game::delphi_camera::WaterContext {
                camera: target_inputs.authored_camera,
                water: giants_game::resident_states::DelphiLandingWater {
                    landing: &mut landing,
                    display: Some(giants_game::delphi_display::Current {
                        state: &self.display,
                        camera_owner,
                    }),
                    water: giants_game::delphi_water::Context {
                        controls: Some(&mut self.swim_controls),
                        reset: giants_game::delphi_dry_reset::Context {
                            // Living owned health makes visibility independent of the
                            // unbound opaque shared mode. The service refuses otherwise.
                            view_mode: None,
                            stop_sound: &mut |sound| {
                                sounds.push(crate::mission_audio::Event::StopActorSound {
                                    owner,
                                    sound,
                                });
                                Ok(())
                            },
                        },
                        splash: &mut splash,
                    },
                },
            },
            |xy| {
                giants_game::physical_ground::Ground::from_sample(
                    query.sample(xy)?,
                    world.terrain.width,
                )
            },
            &mut giants_game::actor_animation_phase::Services {
                contexts: &mut self.contexts,
                random: &mut active.variant_random,
                stamp: &mut active.cinematic_epoch,
                blending: giants_game::animation_channels::Blending::Enabled,
            },
        );
        self.sounds.extend(request_sounds);
        result?;
        self.effects
            .advance(active, &mut self.contexts, number, seconds)?;
        self.number = number;
        let pending_effects = self.contexts.active().len();
        if pending_effects != self.pending_effects {
            println!(
                "mission_delphi_effect_contexts_prepared ticket={} frame={number} contexts={pending_effects} scene_transport=false",
                active.ticket
            );
            self.pending_effects = pending_effects;
        }
        active.payload.delphi_body = Some(Arc::new(
            giants_game::player_body::Prepared::from_delphi_frame(
                active.payload.plan.resources(),
                &mut active.resident_states,
                self.owner,
                number,
            )?,
        ));
        if number == 1 || number.is_multiple_of(32) || commands.bytes() != self.last_commands {
            let position = active
                .resident_states
                .get(self.owner)
                .ok_or("Delphi owner absent after motion")?
                .construction_fields
                .as_ref()
                .ok_or("Delphi fields absent after motion")?
                .position;
            println!(
                "mission_delphi_motion_frame ticket={} frame={number} commands={:?} position={position:?} evaluated_body=true pre_world_display_active={} partial_schedule=true gameplay_ready=false",
                active.ticket,
                commands.bytes(),
                self.display.gate(number, camera_owner, owner)?
            );
        }
        self.last_commands = commands.bytes();
        Ok(())
    }
}
