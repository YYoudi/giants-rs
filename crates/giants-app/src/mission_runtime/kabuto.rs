//! Common mission-owned Kabuto startup resources. Native material/device and
//! primary admission remain separate; this is not a successful controller stub.
use super::{Active, Runtime};
use giants_game::kabuto_geometry_registry::Registry;
mod driver;
mod impact_draw;
mod services;
mod world;
pub(crate) use services::AnimationEvents;

pub(super) struct Entry {
    pub(super) registry: Registry,
    pub camera: Result<Camera, String>,
    world: Result<world::World, String>,
    driver: Result<driver::Driver, String>,
    // This parsed counter is the sole Kabuto progress owner. A later campaign
    // adapter must move it rather than allocate a second counter or reset it.
    pub(super) progress: Result<giants_game::mission_notice::Loaded, String>,
    pub(super) objectives: Result<giants_game::mission_objectives::Program, String>,
}
impl Entry {
    pub(super) fn validate_world(&self) -> Result<(), String> {
        self.world.as_ref().map_err(Clone::clone)?;
        self.driver.as_ref().map(|_| ()).map_err(Clone::clone)
    }
}

pub(super) struct Camera {
    pub owner: super::ActorId,
    pub output: giants_game::mecc_camera_update::Output,
    projection: giants_game::camera_projection::Output,
    signature: [u32; 9],
    // Keep the actual source lifecycle for subsequent ordinary camera passes.
    _modes: giants_game::camera_mode::State,
    _owners: giants_game::camera_owner::State<super::ActorId>,
    _pose: giants_game::mecc_camera_update::State,
    catalog: giants_game::camera_profile::ExecutableCatalog,
    query_context: giants_game::kabuto_reference_ray::Initial,
    scaled_input: bool,
}

impl Camera {
    fn signature(
        session: &giants_game::resident_states::Session,
        owner: super::ActorId,
    ) -> Result<[u32; 9], String> {
        let actor = session
            .get(owner)
            .ok_or("Kabuto camera owner absent or foreign")?;
        let group = session
            .kabuto_group(owner)
            .ok_or("Kabuto camera group absent")?;
        let f = actor
            .construction_fields
            .as_ref()
            .ok_or("Kabuto camera header absent")?;
        if actor.class != 1
            || actor.seed.storage.state() != 1
            || group.cleaned_up()
            || f.object_flags & 0x8000 != 0
        {
            return Err("Kabuto camera requires its live class-1 owner".into());
        }
        Ok([
            f.position[0].to_bits(),
            f.position[1].to_bits(),
            f.position[2].to_bits(),
            f.angles[0].to_bits(),
            session.camera_look_angle(owner)?.to_bits(),
            f.scale.to_bits(),
            f.object_flags,
            f.configuration[22],
            giants_game::kabuto_size::camera_gain(
                actor.seed.storage.data().ok_or("Kabuto payload absent")?,
            )?
            .to_bits(),
        ])
    }
    fn prepare(
        active: &mut Active,
        owner: super::ActorId,
        geometry: &world::World,
    ) -> Result<Self, String> {
        let executable = active
            .payload
            .kabuto
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref()
            .ok_or("Kabuto factory absent")?
            .executable
            .clone();
        let asset = active.payload.world.as_ref().map_err(Clone::clone)?.clone();
        Self::prepare_owner(
            &mut active.resident_states,
            owner,
            &executable,
            &asset.terrain,
            geometry,
        )
    }
    fn prepare_owner(
        session: &mut giants_game::resident_states::Session,
        owner: super::ActorId,
        executable: &std::path::Path,
        terrain: &giants_formats::gti::Terrain,
        geometry: &world::World,
    ) -> Result<Self, String> {
        use giants_game::{
            camera_initial, camera_mode, camera_owner, camera_profile, camera_projection,
        };
        Self::signature(session, owner)?;
        let catalog = camera_profile::ExecutableCatalog::read(executable)?;
        let cold = camera_initial::Cold::read(executable)?;
        // Explicit fresh Rust runtime policy: select this mission's controlled
        // player and request third person. Loader words seed this lifecycle;
        // they do not prove the native warm/reset/mission-entry writers.
        let owners = camera_owner::State::new(Some(owner), cold.reference_status);
        let mut modes = cold.modes()?;
        let mut projection = None;
        session.change_camera_mode(
            &mut modes,
            &owners,
            camera_mode::Command {
                request: 1,
                extended: cold.extended_modes,
                controlled: Some(owner),
                scaled_input: cold.scaled_input,
            },
            &catalog,
            &mut |fov| {
                projection = Some(camera_projection::build(
                    fov,
                    cold.projection([1920., 1080.]),
                )?);
                Ok(())
            },
        )?;
        let signature = Self::signature(session, owner)?;
        let profile = catalog
            .record(camera_profile::from_session(
                session,
                &owners,
                &modes,
                Some(owner),
                cold.scaled_input,
            )?)?
            .camera
            .for_kabuto(f32::from_bits(signature[8]))?;
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            terrain,
            1. / terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let mut world = giants_game::mecc_camera_wall::World::new(
            &query,
            geometry.actor_key(),
            geometry.objects(),
        );
        let f = session
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        let mut pose = giants_game::mecc_camera_update::State::default();
        let output = pose.advance(
            giants_game::mecc_camera_update::Input {
                number: 1,
                position: f.position,
                yaw: f.angles[0],
                pitch: session.camera_look_angle(owner)?,
                look_height: f32::from_bits(f.configuration[22]),
                scale: f.scale,
                skip_floor: f.object_flags & 0x10 != 0,
                seconds: 0.,
                profile,
            },
            &mut world,
        )?;
        Ok(Self {
            owner,
            output,
            projection: projection.ok_or("Kabuto projection absent")?,
            signature,
            _modes: modes,
            _owners: owners,
            _pose: pose,
            catalog,
            query_context: giants_game::kabuto_reference_ray::Initial::read(executable)?,
            scaled_input: cold.scaled_input,
        })
    }
    /// Outer camera pass after the actor's current physical/animation work.
    /// Query preparation still consumes the preceding published viewport.
    fn advance(
        &mut self,
        session: &mut giants_game::resident_states::Session,
        terrain: &giants_formats::gti::Terrain,
        geometry: &world::World,
        number: u64,
        seconds: f32,
    ) -> Result<(), String> {
        let signature = Self::signature(session, self.owner)?;
        self._owners.select_from_session(
            session,
            giants_game::camera_owner::Input {
                controlled: Some(self.owner),
                reference: self.query_context.reference,
                override_enabled: 0,
                override_owner: None,
            },
            &mut |_, _, _| Err("Kabuto authored camera reference producer not connected".into()),
        )?;
        let profile = self
            .catalog
            .record(giants_game::camera_profile::from_session(
                session,
                &self._owners,
                &self._modes,
                Some(self.owner),
                self.scaled_input,
            )?)?
            .camera
            .for_kabuto(f32::from_bits(signature[8]))?;
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            terrain,
            1. / terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let mut world = giants_game::mecc_camera_wall::World::new(
            &query,
            geometry.actor_key(),
            geometry.objects(),
        );
        let f = session
            .get(self.owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        let output = self._pose.advance(
            giants_game::mecc_camera_update::Input {
                number,
                position: f.position,
                yaw: f.angles[0],
                pitch: session.camera_look_angle(self.owner)?,
                look_height: f32::from_bits(f.configuration[22]),
                scale: f.scale,
                skip_floor: f.object_flags & 0x10 != 0,
                seconds,
                profile,
            },
            &mut world,
        )?;
        self.output = output;
        self.signature = signature;
        Ok(())
    }
    fn clear_reference_request(&mut self) {
        self.query_context.word = 0;
        self.query_context.reference = -1;
        self._owners.clear_reference_status();
        self.query_context.word204 = 0;
    }
    fn query_ray(
        &self,
        session: &giants_game::resident_states::Session,
        world: &mut world::World,
    ) -> Result<giants_game::kabuto_reference_query::Ray, String> {
        use giants_game::kabuto_reference_ray as ray;
        let actor = session
            .get(self.owner)
            .ok_or("Kabuto query camera owner retired")?;
        let parameters = ray::Parameters::from_owned_payload(
            actor
                .seed
                .storage
                .data()
                .ok_or("Kabuto query payload absent")?,
        )?;
        struct Geometry<'a> {
            camera: &'a Camera,
            session: &'a giants_game::resident_states::Session,
            world: &'a mut world::World,
        }
        impl ray::Geometry for Geometry<'_> {
            fn actor(&mut self) -> Result<ray::ActorGeometry, String> {
                let bounds = self.world.bounds(self.session, self.camera.owner)?;
                let affine = self.session.actor_current_affine(self.camera.owner)?;
                Ok(ray::ActorGeometry {
                    lower: bounds.lower,
                    upper: bounds.upper,
                    basis_y: [affine.matrix[1], affine.matrix[5], affine.matrix[9]],
                })
            }
            fn viewport(&mut self) -> Result<ray::Viewport, String> {
                Ok(ray::Viewport {
                    origin: self.camera.output.viewport_origin,
                    direction: self.camera.output.viewport_forward,
                })
            }
        }
        ray::prepare(
            ray::Context {
                words: [
                    self.query_context.word,
                    self._modes.mode(),
                    self._modes.view(),
                ],
                active: u8::from(self.scaled_input),
                current_state: Some(u32::from(actor.seed.storage.state())),
            },
            session
                .kabuto_reference_state(self.owner)?
                .reference
                .is_some(),
            parameters,
            &mut Geometry {
                camera: self,
                session,
                world,
            },
        )
    }
    pub fn current(&self, session: &giants_game::resident_states::Session) -> bool {
        Self::signature(session, self.owner).is_ok_and(|s| s == self.signature)
    }
    pub fn validation(&self) -> crate::validation_camera::ValidationCamera {
        crate::validation_camera::ValidationCamera {
            view: self.output.view,
            projection: self.projection.matrix,
            viewport: bevy::prelude::UVec4::new(0, 0, 1920, 1080),
        }
    }
}

/// Actual roster and pose facts read by the explicit command-only graphical
/// pilot before a source step. They supply no pose, target relationship or
/// completion phase.
pub(crate) struct AttackTarget {
    pub target: super::ActorId,
    pub position: [f32; 3],
    pub heading: f32,
    pub destination: [f32; 3],
    /// `None` until a real source step of this ticket has produced its
    /// reference query. That absent producer is not reported as a rejection.
    pub accepted: Option<bool>,
}
/// Actual contact results, read only after a source step.
pub(crate) struct AttackContact {
    pub damage: Option<(f32, f32)>,
    pub score: u32,
    pub counter: u32,
    pub death_effects: usize,
    pub death_bodies: usize,
    pub owner_position: Option<[f32; 3]>,
    pub owner_heading: Option<f32>,
    pub target_position: Option<[f32; 3]>,
    pub death_bounds: Option<([f32; 3], [f32; 3])>,
}

impl Runtime {
    /// Read actual owners for the explicit command-only graphical pilot.
    /// `queried` states that this ticket already advanced a source step, so its
    /// reference-query producer may be read.
    pub(crate) fn kabuto_attack_target(
        &self,
        ticket: u64,
        selected: Option<super::ActorId>,
        queried: bool,
    ) -> Result<AttackTarget, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("Kabuto attack observation ticket absent")?;
        let session = &active.resident_states;
        let owner = active.player_owner()?;
        let fields = session
            .get(owner)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("Kabuto attack observation fields absent")?;
        let target = match selected {
            Some(target) => target,
            None => {
                let mut candidates = Vec::new();
                for id in session.list(0).into_iter().filter(|&id| id != owner) {
                    if session.kabuto_target_status(owner, Some(id), 2)? {
                        let p = session
                            .get(id)
                            .and_then(|a| a.construction_fields.as_ref())
                            .ok_or("Eligible Kabuto target fields absent")?
                            .position;
                        candidates.push((
                            id,
                            (p[0] - fields.position[0]).powi(2)
                                + (p[1] - fields.position[1]).powi(2),
                        ));
                    }
                }
                candidates
                    .into_iter()
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|v| v.0)
                    .ok_or("Kabuto graphical pilot has no real eligible target")?
            }
        };
        let destination = session
            .get(target)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("Kabuto graphical pilot target retired")?
            .position;
        Ok(AttackTarget {
            target,
            position: fields.position,
            heading: fields.angles[0],
            destination,
            accepted: queried
                .then(|| session.kabuto_query_target_state(owner))
                .transpose()?
                .map(|state| state.accepted.is_some()),
        })
    }
    /// Whether the ordinary input's source step currently retains a pending
    /// attack target for the explicit input fixture.
    pub(crate) fn kabuto_attack_pending(&self, ticket: u64) -> bool {
        self.active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .and_then(|active| {
                active
                    .player_owner()
                    .ok()
                    .and_then(|owner| active.resident_states.kabuto_action_target(owner).ok())
            })
            .is_some_and(|target| target.is_some())
    }
    /// Read the actual recipient and shared death owners for the explicit
    /// command-only graphical pilot, after one of its source steps.
    pub(crate) fn kabuto_attack_contact(
        &self,
        ticket: u64,
        target: super::ActorId,
    ) -> Result<AttackContact, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("Kabuto attack observation ticket absent")?;
        let session = &active.resident_states;
        let progress = active
            .kabuto_resources
            .as_ref()
            .ok_or("Kabuto resources absent")?
            .as_ref()
            .map_err(Clone::clone)?
            .progress
            .as_ref()
            .map_err(Clone::clone)?;
        let rippers = active
            .payload
            .rippers
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref()
            .ok_or("Kabuto graphical pilot Ripper owners absent")?;
        let (effects, bodies, _) = rippers.death_effect_observation()?;
        Ok(AttackContact {
            damage: session.state23_combat(target).map(|s| (s.damage, s.limit)),
            score: progress.hit_score(),
            counter: progress.counter,
            death_bodies: bodies,
            death_effects: effects,
            owner_position: active
                .player_owner()
                .ok()
                .and_then(|owner| session.get(owner))
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.position),
            owner_heading: active
                .player_owner()
                .ok()
                .and_then(|owner| session.get(owner))
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.angles[0]),
            target_position: session
                .get(target)
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.position),
            death_bounds: rippers.death_effect_bounds(session),
        })
    }
    /// How many currently drawn effect objects belong to an actual death
    /// population. Read-only observation for the common effect renderer.
    pub(crate) fn death_draw_count(
        &self,
        ticket: u64,
        ids: impl IntoIterator<Item = super::ActorId>,
    ) -> Result<usize, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("death draw observation ticket absent")?;
        let rippers = active.payload.rippers.as_ref().map_err(Clone::clone)?;
        Ok(rippers
            .as_ref()
            .map_or(0, |rippers| rippers.death_draw_count(ids)))
    }
    /// Read-only current source state for the explicit menu/input diagnostic.
    /// No history, phase completion or native admission is supplied here.
    pub(crate) fn kabuto_jump_observation(
        &self,
        ticket: u64,
    ) -> Option<(f32, f32, u32, bool, bool)> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        let (body_ticket, body) = self.kabuto_body()?;
        if body_ticket != ticket || !body.current(&active.resident_states) {
            return None;
        }
        let group = active.resident_states.kabuto_group(body.owner)?;
        let actor = active.resident_states.get(body.owner)?;
        let fields = actor.construction_fields.as_ref()?;
        let driver = active
            .kabuto_resources
            .as_ref()?
            .as_ref()
            .ok()?
            .driver
            .as_ref()
            .ok()?;
        let grounded = fields.object_flags & 0x80000 != 0 || group.physics?.words()[0] & 8 != 0;
        Some((
            fields.position[2],
            group.contact().floor,
            fields.channels[0][0],
            grounded,
            driver.landing_effects_initialized(),
        ))
    }
    /// Bounded source locomotion capability, separate from native initialization
    /// and campaign admission. No pending requirement is acknowledged here.
    pub(crate) fn kabuto_movement_candidate(&self, ticket: u64) -> bool {
        (|| -> Option<()> {
            let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
            if !active.payload.packet.needs.is_empty()
                || active.payload.kabuto_camera_inspection.is_some()
            {
                return None;
            }
            let (body_ticket, body) = self.kabuto_body()?;
            if body_ticket != ticket {
                return None;
            }
            let group = active.resident_states.kabuto_group(body.owner)?;
            let entry = active.kabuto_resources.as_ref()?.as_ref().ok()?;
            entry.validate_world().ok()?;
            if group.cleaned_up()
                || !entry.camera.as_ref().ok()?.current(&active.resident_states)
                || !entry.driver.as_ref().ok()?.available()
                || entry
                    .registry
                    .owner(group.geometry_registration.as_ref()?)
                    .ok()?
                    != body.owner
            {
                return None;
            }
            Some(())
        })()
        .is_some()
    }
    /// Actual current source listener, without the Mecc controller's mirror or
    /// an inspection-camera/default-matrix substitution.
    pub(crate) fn kabuto_audio_view(&self, ticket: u64) -> Option<[f32; 16]> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        if active.payload.kabuto_camera_inspection.is_some() || self.kabuto_body()?.0 != ticket {
            return None;
        }
        let camera = active
            .kabuto_resources
            .as_ref()?
            .as_ref()
            .ok()?
            .camera
            .as_ref()
            .ok()?;
        camera
            .current(&active.resident_states)
            .then_some(camera.output.view)
    }

    pub(crate) fn kabuto_impact_draws(
        &mut self,
        ticket: u64,
        view: [f32; 16],
    ) -> Result<Vec<super::NpcDraw>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("Kabuto impact draw mission ticket absent")?;
        if !matches!(active.payload.kabuto, Ok(Some(_))) {
            return Ok(vec![]);
        }
        let entry = active
            .kabuto_resources
            .as_mut()
            .ok_or("Kabuto impact resources have not run")?
            .as_mut()
            .map_err(|e| e.clone())?;
        entry
            .driver
            .as_mut()
            .map_err(|e| e.clone())?
            .impact_draws(&mut active.resident_states, view)
    }
    pub(crate) fn kabuto_step_resources(
        &self,
        ticket: u64,
        owner: super::ActorId,
    ) -> Result<
        (
            std::sync::Arc<giants_game::scene_resources::SceneResources>,
            &giants_formats::gti::Terrain,
            giants_game::kabuto_step_impact::Parameters,
        ),
        String,
    > {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("Kabuto foot resources ticket absent")?;
        if active.player_owner()? != owner
            || active
                .resident_states
                .kabuto_group(owner)
                .is_none_or(|g| g.cleaned_up())
        {
            return Err("Kabuto foot resources owner absent or foreign".into());
        }
        Ok((
            active.payload.plan.resources().clone(),
            // Same postprocessed terrain as the physical driver, camera and
            // rendered WorldAsset. The packet retains the raw GTI decode;
            // native terrain preparation can change its tags before use.
            &active.payload.world.as_ref().map_err(Clone::clone)?.terrain,
            active
                .payload
                .kabuto
                .as_ref()
                .map_err(Clone::clone)?
                .as_ref()
                .ok_or("Kabuto preparation absent")?
                .factory
                .contact_impact_parameters()?,
        ))
    }
    pub(crate) fn kabuto_input_source(&self) -> Option<(u64, super::ActorId, std::path::PathBuf)> {
        let active = self.active.as_ref()?;
        let prepared = active.payload.kabuto.as_ref().ok()?.as_ref()?;
        let owner = active.player_owner().ok()?;
        active
            .resident_states
            .kabuto_group(owner)
            .filter(|g| !g.cleaned_up())?;
        Some((active.ticket, owner, prepared.executable.clone()))
    }
    /// Runs once after the ordinary mission publishes its actual player owner,
    /// using the same random stream as its subsequent animation/audio phases.
    pub(super) fn initialize_kabuto_resources(&mut self, ticket: u64) {
        let Some(active) = self.active.as_mut().filter(|a| a.ticket == ticket) else {
            return;
        };
        if active.kabuto_resources.is_some() || !matches!(active.payload.kabuto, Ok(Some(_))) {
            return;
        }
        let result = (|| {
            let owner = active.player_owner()?;
            let prepared = active
                .payload
                .kabuto
                .as_ref()
                .map_err(Clone::clone)?
                .as_ref()
                .ok_or("Kabuto factory absent")?;
            prepared
                .animation_definitions
                .as_ref()
                .map_err(Clone::clone)?;
            let mut registry = Registry::new(ticket);
            prepared.factory.register_geometry(
                &mut active.resident_states,
                owner,
                &mut registry,
                &mut active.variant_random,
            )?;
            Ok(registry)
        })();
        let result = result.map(|registry| {
            let world = active
                .payload
                .world
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|asset| {
                    world::World::prepare(
                        active.ticket,
                        &active.payload.plan,
                        &asset.terrain,
                        &active.resident_states,
                    )
                });
            let camera = world.as_ref().map_err(Clone::clone).and_then(|geometry| {
                active
                    .player_owner()
                    .and_then(|owner| Camera::prepare(active, owner, geometry))
            });
            let driver = active
                .payload
                .kabuto
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|p| {
                    p.as_ref()
                        .ok_or_else(|| "Kabuto factory absent".to_string())
                })
                .and_then(|p| {
                    driver::Driver::prepare(active.ticket, &active.payload.plan, &p.executable)
                });
            Entry {
                registry,
                camera,
                world,
                driver,
                progress: giants_game::mission_notice::Loaded::from_parsed(&active.payload.packet),
                objectives: giants_game::mission_objectives::Program::prepare(
                    &active.payload.packet,
                    &active.payload.plan,
                ),
            }
        });
        match &result {
            Ok(entry) => println!(
                "mission_kabuto_resources ticket={ticket} registered={} shared_random=true gpu_material=false controller=false ready=false",
                entry.registry.len(),
            ),
            Err(error) => active
                .blocked
                .push(format!("Kabuto owned resources: {error}")),
        }
        if let Ok(entry) = &result
            && let Err(reason) = &entry.objectives
        {
            active
                .blocked
                .push(format!("Kabuto objective consumer: {reason}"));
        }
        // A failed attempt is retained. Ordinary frame polling must not replay
        // completed resource effects or repeatedly advance the shared stream.
        active.kabuto_resources = Some(result);
    }

    /// Ordered source cycles on the actual ordinary menu-owned actor. Real
    /// caller input, clock and event/audio backends remain required; exposing
    /// this service does not admit the normal keyboard schedule or fake Ready.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn advance_kabuto(
        &mut self,
        ticket: u64,
        commands: giants_game::player_input_channels::Commands,
        seconds: f32,
        sensitivity: f32,
        global_request: bool,
        sound: &mut services::OwnerSound<'_>,
        events: &mut dyn giants_game::animation_event_dispatch::Services,
    ) -> Result<(), String> {
        // Resolve lazily: missing launch configuration must refuse a reached
        // hit, without blocking a movement-only inspection or inventing zeros.
        let hit_context = self.kabuto_hit_context(ticket);
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("Kabuto source frame ticket is not active")?;
        if active.payload.kabuto_camera_inspection.is_some() {
            return Err("Kabuto ordinary frame cannot consume an inspection camera".into());
        }
        let owner = active.player_owner()?;
        let areas = active.payload.signals.areas.snapshot(|id| {
            active
                .resident_states
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.dispatch_context)
                .ok_or_else(|| "Kabuto slow-area owner absent".into())
        })?;
        let query_areas: Vec<_> = areas
            .iter()
            .map(|area| giants_game::object_time_precision::Area {
                radius_squared: area.radius_squared,
                multiplier: area.factor,
                owner_id: area.source_owner,
                center: area.center[..2].try_into().unwrap(),
            })
            .collect();
        let entry = active
            .kabuto_resources
            .as_mut()
            .ok_or("Kabuto mission resources have not run")?
            .as_mut()
            .map_err(|e| e.clone())?;
        let prepared = active
            .payload
            .kabuto
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref()
            .ok_or("Kabuto factory absent")?;
        let terrain = &active.payload.world.as_ref().map_err(Clone::clone)?.terrain;
        let hit_camera = entry.camera.as_ref().map_err(Clone::clone)?.output.pose.eye;
        let mut hit_progress = entry.progress.as_mut().map_err(|e| e.clone());
        let mut rippers = active
            .payload
            .rippers
            .as_mut()
            .map_err(|e| e.clone())
            .map(Option::as_mut);
        let mut shared_blood = active
            .payload
            .npcs
            .as_mut()
            .map_err(|e| e.clone())
            .map(|npc| npc.as_mut().map(super::npc::State::shared_particles_mut));
        let mut receiver =
            |session: &mut giants_game::resident_states::Session,
             view,
             action,
             context,
             random: &mut giants_game::audio_parameters::Random| {
                let rippers = rippers
                    .as_mut()
                    .map_err(|e| e.clone())?
                    .as_deref_mut()
                    .ok_or("Kabuto hit actual Ripper component absent")?;
                let blood = shared_blood.as_mut().map_err(|e| e.clone())?.as_deref_mut();
                let progress = hit_progress.as_mut().map_err(|e| e.clone())?;
                rippers.hit_from_kabuto(
                    session, view, action, context, hit_camera, progress, blood, random,
                )
            };
        let body = entry.driver.as_mut().map_err(|e| e.clone())?.advance(
            &prepared.factory,
            &mut active.resident_states,
            owner,
            &active.payload.plan,
            terrain,
            entry.world.as_mut().map_err(|e| e.clone())?,
            entry.camera.as_mut().map_err(|e| e.clone())?,
            driver::Frame {
                commands: commands.bytes(),
                seconds,
                areas: &query_areas,
                slow_areas: &areas,
                sensitivity,
                global_request,
                hit_context: &hit_context,
                receiver: &mut receiver,
            },
            &mut active.variant_random,
            &mut active.cinematic_epoch,
            sound,
            events,
        )?;
        active.payload.kabuto_body = Some(std::sync::Arc::new(body));
        if let Ok(Some(rippers)) = rippers {
            rippers.advance_kabuto_corpses(
                &mut active.resident_states,
                owner,
                active.payload.world.as_ref().map_err(Clone::clone)?,
                seconds,
                &areas,
                &mut active.variant_random,
            )?;
            rippers.advance_death_effects_world(
                &mut active.resident_states,
                super::rippers::DeathWorldFrame {
                    ticket,
                    sample: entry.driver.as_ref().map_err(Clone::clone)?.number(),
                    resources: active.payload.plan.resources(),
                    world: active.payload.world.as_ref().map_err(Clone::clone)?,
                    objects: None,
                    seconds,
                    areas: &areas,
                },
                &mut active.variant_random,
            )?;
        }
        // Consume current source geometry before another fixed actor step, as
        // the common Mecc schedule does. Rendering reuses these actual owners;
        // expired effects cannot be acknowledged without their geometry phase.
        let view = entry.camera.as_ref().map_err(Clone::clone)?.output.view;
        self.prepare_ripper_impact_geometry(view)?;
        Ok(())
    }
}

pub(super) fn release(active: &mut Active) {
    let Some(Ok(entry)) = active.kabuto_resources.as_mut() else {
        return;
    };
    let registry = &mut entry.registry;
    let owners: Vec<_> = registry.order().collect();
    for owner in owners {
        match active
            .resident_states
            .cleanup_registered_kabuto(owner, registry)
        {
            Ok(cleanup) => println!(
                "mission_kabuto_resources_released ticket={} marked={} material_retired={} remaining={} gpu_material=false",
                active.ticket,
                cleanup.marked.len(),
                cleanup.material_retired,
                registry.len(),
            ),
            Err(error) => bevy::log::error!(
                "mission_kabuto_resource_release_refused ticket={} error={error}",
                active.ticket
            ),
        }
    }
}
