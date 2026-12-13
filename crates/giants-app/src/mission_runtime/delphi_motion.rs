//! Mission-owned controlled physical component. Full primary admission is separate.
use super::*;
#[path = "delphi_motion/landing.rs"]
mod landing;
#[path = "delphi_motion/sequence.rs"]
mod sequence;
#[path = "delphi_motion/splash.rs"]
mod splash;
#[path = "delphi_motion/target.rs"]
mod target;

/// Last completed local target phase of the owner, for the HUD. The icon rule
/// follows the prototype callback: a retained target shows the target image,
/// otherwise an available point shows the surface image, otherwise none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Crosshair {
    /// Acquired crosshair position (the owner's aim point).
    pub point: [f32; 3],
    pub target: bool,
    /// The published point exceeds the owner's reserve.
    pub ready: bool,
}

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
    /// Post-physical and swimming world of the controlled owner.
    swim_controls: giants_game::delphi_post_physical::World,
    landing: landing::Effects,
    definitions: giants_game::projectile_definition::DebugDefinitions,
    proxy: giants_game::delphi_target_proxy::Template,
    pending: giants_game::delphi_pending_target::Parameters,
    movement: giants_game::delphi_target_movement::Constants,
    sequences: giants_game::mecc_jet_owned::Pool,
    voices: sequence::Voices,
    cues: sequence::Catalog,
    crosshair: Option<Crosshair>,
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
        let definitions =
            giants_game::delphi_animation_definitions::Definitions::read(&executable)?;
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
        .with_post_physical()?
        .with_reserve()?
        .with_primary_tail()?
        .with_local_target_phase()?
        .with_target_movement(
            definitions.sword_target_movement()?,
            definitions.sword_target_recovery()?,
        )?
        .with_authored_camera()?
        .with_swimming(definitions.sword_swimming()?)?
        .with_water_requests()?
        .with_swim_boost(definitions.sword_swim_boost()?)?
        .with_landing(definitions.sword_landing()?)?;
        let contexts = giants_game::attached_effect_context::Pool::from_active_resources(
            active.ticket,
            source,
        );
        let spell_definitions = giants_game::projectile_definition::DebugDefinitions::parse(
            &std::fs::read(root.join("Bin/weapondefs.bin")).map_err(|error| error.to_string())?,
        )?;
        let proxy = giants_game::delphi_target_proxy::Template::load(source)?;
        let pending = giants_game::delphi_pending_target::Parameters::from_globals(&globals)?;
        let movement = giants_game::delphi_target_movement::Constants::read(&executable)?;
        let cues = sequence::Catalog::prepare(active)?;
        // The local target phase reads the owned geometry of the listed
        // Rippers. Give the ones no component drives their acquired late
        // initialization once, as their construction does.
        let world = active.payload.world.as_ref().map_err(Clone::clone)?;
        let terrain = giants_game::terrain_queries::StaticTerrainQuery::new(
            &world.terrain,
            1. / world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        let initialized = active
            .resident_states
            .prepare_unowned_ripper_environments(active.payload.plan.resources(), &terrain)?;
        println!(
            "mission_delphi_list_geometry_initialized ticket={} unowned_rippers={initialized}",
            active.ticket
        );
        active
            .resident_states
            .initialize_delphi_physics(owner, &globals)?;
        active
            .resident_states
            .prepare_delphi_physical(owner, resources)?;
        println!(
            "mission_delphi_motion_prepared ticket={} owner={owner:?} objects={} partial_schedule=true gameplay_ready=false local_target_phase=true",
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
            definitions: spell_definitions,
            proxy,
            pending,
            movement,
            sequences: giants_game::mecc_jet_owned::Pool::new(active.ticket),
            voices: sequence::Voices::default(),
            cues,
            crosshair: None,
            // Explicit preview display lifecycle, matching the normal camera
            // policy. This does not claim the native global startup/reset.
            display: giants_game::delphi_display::State::new([[0; 9]; 4]),
        })
    }
    pub fn take_sounds(&mut self) -> Vec<crate::mission_audio::Event> {
        std::mem::take(&mut self.sounds)
    }
    pub fn crosshair(&self) -> Option<Crosshair> {
        self.crosshair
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
        use giants_game::{delphi_items, delphi_post_physical, delphi_reserve, resident_states::*};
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
            println!(
                "mission_delphi_target_camera frame={number} preceding_physical={} camera_sample={} selected={:?} camera_owner={:?} viewport_producer={:?} origin={origin:?} forward={forward:?} item_bypass={item_bypass} local_target_phase=true",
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
        // The acquired local target caller precedes the owner's physical frame.
        let mut inputs = target::Inputs {
            owner,
            seconds,
            globals: &self.globals,
            query: &query,
            resources: active.payload.plan.resources(),
            definitions: &self.definitions,
            template: &self.proxy,
            pending: self.pending,
            exponent: self.movement.exponent,
            half: self.movement.half,
            modes: target_inputs.modes,
            camera: target_inputs.camera_state,
            published: target::Published {
                camera: target_camera.camera,
                viewport_origin: target_camera.viewport.0,
                viewport_forward: target_camera.viewport.1,
                fallback: target_camera.fallback,
            },
            selected: target_camera.selected,
            item_word: target_inputs.items,
        };
        let phase = active.resident_states.advance_delphi_local_target(
            owner,
            DelphiLocalTargetContext {
                number,
                current_player: Some(target_camera.selected),
                // The shared suppression word has no producer in this profile.
                suppressed: false,
                // Reset by the caller before any read.
                terrain_selected: 0,
                globals: &self.globals,
                exponent: self.movement.exponent,
            },
            &mut inputs,
        )?;
        let crosshair = (phase.state.point_available != 0).then_some(Crosshair {
            point: phase.state.aim_point,
            target: phase.state.highlighted.is_some() || phase.state.candidate.is_some(),
            ready: phase.state.movement_ready != 0,
        });
        if crosshair != self.crosshair || number == 1 {
            println!(
                "mission_delphi_crosshair frame={number} point={:?} target={} ready={}",
                crosshair.map(|c| c.point),
                crosshair.is_some_and(|c| c.target),
                crosshair.is_some_and(|c| c.ready)
            );
        }
        let sounds = &mut self.sounds;
        let mut request_sounds = vec![];
        let mut splash = self.effects.requests(&mut request_sounds);
        let mut landing = self.landing.requests(self.owner);
        let ticket = active.ticket;
        // The frame's stop requests and the dash sequence keep separate
        // queues; both join the owner's ordered requests after the frame.
        let mut sequence_sounds = vec![];
        let mut transport = sequence::Transport::new(
            ticket,
            owner,
            &mut sequence_sounds,
            &self.cues.seconds,
            &mut self.voices,
        );
        let mut post_sounds = vec![];
        let result = active.resident_states.advance_delphi_world_controlled(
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
            giants_game::delphi_camera::LiveContext {
                state: target_inputs.camera_state,
                current_player: Some(target_camera.selected),
                dialogs: target_inputs.dialogs,
                aspect: target_inputs.aspect,
                // Target selection has no ordinary producer in this profile.
                target: None,
            },
            giants_game::delphi_dry_reset::Context {
                // Living owned health makes visibility independent of the
                // unbound opaque shared mode. The service refuses otherwise.
                view_mode: None,
                stop_sound: &mut |sound| {
                    sounds.push(crate::mission_audio::Event::StopActorSound { owner, sound });
                    Ok(())
                },
            },
            DelphiTargetedSwimmingContext {
                targeted: DelphiTargetedContext {
                    landing: Some(&mut landing),
                    items: delphi_items::Context {
                        reserve: delphi_reserve::Context {
                            post: delphi_post_physical::Context {
                                world: &mut self.swim_controls,
                                // Unread: the entry's explicit reset context
                                // owns the held-visibility gate.
                                view_mode: 0,
                                stop_sound: &mut |sound| {
                                    post_sounds.push(crate::mission_audio::Event::StopActorSound {
                                        owner,
                                        sound,
                                    });
                                    Ok(())
                                },
                            },
                            recharge_inhibited: false,
                            // Unread: the typed movement reserve wraps these.
                            services: &mut delphi_reserve::EmptyContext,
                        },
                        // Offline single-owner session of the ordinary path.
                        session_mode: 0,
                        peer_ids: &[],
                        local_peer: 0,
                        owner_word: None,
                    },
                    movement: DelphiMovementContext {
                        services: DelphiMovementServices {
                            sequences: &mut self.sequences,
                            backend: &mut transport,
                            audio_key: ticket,
                            constants: self.movement,
                            notification_context: &giants_game::world_authority::Context::offline(),
                            // The offline guard never requests transport.
                            notify: &mut |_, _, _| {
                                Err("Delphi movement transport is offline".to_owned())
                            },
                        },
                        display: &mut |_, id| self.display.gate(number, camera_owner, id),
                    },
                },
                splash: &mut splash,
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
        self.sounds.extend(post_sounds);
        result?;
        // The dash sequence passes after its owner frame, as in the acquired
        // component order; its pass number stays contiguous with the frames.
        if let Err(error) = self.sequences.update(
            number,
            seconds,
            false,
            giants_game::arithmetic::Precision::Double53,
            &mut sequence::Transport::new(
                ticket,
                owner,
                &mut sequence_sounds,
                &self.cues.seconds,
                &mut self.voices,
            ),
        ) {
            return Err(format!("Delphi dash sound pass failed: {error}"));
        }
        self.effects
            .advance(active, &mut self.contexts, number, seconds)?;
        self.sounds.extend(sequence_sounds);
        self.number = number;
        self.crosshair = crosshair;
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
