//! Scene-aware ordered Delphi entry component. This is not gameplay admission.
use super::*;
#[path = "delphi_motion.rs"]
mod motion;
use giants_game::{
    camera_mode, camera_override, camera_profile, camera_projection, camera_view,
    mecc_camera_update, player_camera, player_shell,
};

pub(super) trait EntryCamera:
    player_shell::Camera + giants_game::delphi_player::ProjectionReset
{
}
impl<T: player_shell::Camera + giants_game::delphi_player::ProjectionReset> EntryCamera for T {}
pub(super) struct CameraRef<'a>(pub &'a mut dyn EntryCamera);
impl player_shell::Camera for CameraRef<'_> {
    fn change_view(
        &mut self,
        s: &mut giants_game::resident_states::Session,
        id: ActorId,
        request: i32,
    ) -> Result<(), String> {
        self.0.change_view(s, id, request)
    }
    fn update_camera(
        &mut self,
        s: &mut giants_game::resident_states::Session,
        id: ActorId,
    ) -> Result<(), String> {
        self.0.update_camera(s, id)
    }
}
impl giants_game::delphi_player::ProjectionReset for CameraRef<'_> {
    fn reset_projection(
        &mut self,
        s: &giants_game::resident_states::Session,
        id: ActorId,
    ) -> Result<(), String> {
        self.0.reset_projection(s, id)
    }
}

pub(super) struct State {
    root: std::path::PathBuf,
    motion: Option<motion::Driver>,
    motion_failure: Option<String>,
    audio_view: Option<[f32; 16]>,
    camera_stamp: Option<CameraStamp>,
    forced_logged: bool,
    catalog: camera_profile::ExecutableCatalog,
    target_parameters: giants_game::delphi_target_camera::Parameters,
    objects: Vec<giants_game::player_world_collision::Object>,
    modes: camera_mode::State,
    camera: camera_override::State<ActorId>,
    pose: mecc_camera_update::State,
    sequence: Option<player_camera::Sequence>,
    pub pending: bool,
    failure: Option<String>,
}
/// View the render sink consumed during one camera invocation.
#[derive(Clone, Copy)]
enum Receipt {
    /// Ordinary camera output, identified by its pose invocation.
    Normal { owner: ActorId, number: u64 },
    /// Converted forced view with its viewport components.
    Forced {
        owner: ActorId,
        output: camera_view::Output,
    },
}
impl Receipt {
    fn owner(self) -> ActorId {
        match self {
            Self::Normal { owner, .. } | Self::Forced { owner, .. } => owner,
        }
    }
}
/// One camera publication admitted after its physical frame.
#[derive(Clone, Copy)]
enum Publication {
    /// Ordinary camera output, identified by its pose invocation.
    Normal { owner: ActorId, number: u64 },
    /// Forced authored view and the components that were published.
    Forced {
        owner: ActorId,
        output: camera_view::Output,
    },
}
impl Publication {
    fn owner(self) -> ActorId {
        match self {
            Self::Normal { owner, .. } | Self::Forced { owner, .. } => owner,
        }
    }
}
#[derive(Clone, Copy)]
struct CameraStamp {
    physical_number: u64,
    publication: Publication,
}
/// Actual preceding camera publication. This supplies no override selector or
/// target hit; the local target phase reads both from their owners.
struct TargetCamera {
    selected: ActorId,
    owner: ActorId,
    view_owner: ActorId,
    physical_number: u64,
    publication: Publication,
    /// Viewport origin and forward axis of the actual preceding publication.
    viewport: ([f32; 3], [f32; 3]),
    /// Target point of an ordinary output, or a forced view's own origin and
    /// third axis. There is no default.
    fallback: Option<[f32; 3]>,
    /// Ordinary camera pose of the last normal output; a forced publication
    /// has none and never selects the viewport route.
    camera: Option<giants_game::first_person::Camera>,
}
struct TargetInputs<'a> {
    camera: TargetCamera,
    items: &'a giants_game::spell_access::Process,
    modes: &'a camera_mode::State,
    camera_state: &'a mut camera_override::State<ActorId>,
    dialogs: &'a dyn giants_game::delphi_camera::DialogLevel,
    aspect: f32,
}
impl State {
    fn accept_camera(&mut self, physical_number: u64, receipt: Receipt) -> Result<(), String> {
        let owner = receipt.owner();
        let publication = match receipt {
            Receipt::Normal { number, .. } => {
                let output = self.pose.output().ok_or("Delphi camera output absent")?;
                if output.number != number {
                    return Err("Delphi camera publication differs from its source owner".into());
                }
                Publication::Normal { owner, number }
            }
            Receipt::Forced { output, .. } => Publication::Forced { owner, output },
        };
        if self.pose.failure().is_some()
            || self.modes.failure().is_some()
            || self.camera.failure().is_some()
            || self.camera.owner() != Some(owner)
        {
            return Err("Delphi camera publication differs from its source owner".into());
        }
        self.camera_stamp = Some(CameraStamp {
            physical_number,
            publication,
        });
        Ok(())
    }
    /// Forced-branch inputs of the acquired dispatcher, or `None` while the
    /// override is unforced. Its owner/vector route stays unbound.
    fn forced_view(&self) -> Result<Option<player_camera::Forced>, String> {
        if !self.camera.enabled {
            return Ok(None);
        }
        let matrix = self
            .camera
            .active_view()?
            .ok_or("Delphi forced camera requires its selected view")?;
        Ok(Some(player_camera::Forced {
            view: matrix.values,
            override_fov: self.camera.vertical_fov,
        }))
    }
    /// Resolve selection independently of camera ownership. Frame numbers are
    /// explicit host correspondence, not an assumption that both clocks match.
    fn target_camera(&self, active: &Active) -> Result<TargetCamera, String> {
        if self.pending || self.failure.is_some() || self.motion_failure.is_some() {
            return Err("Delphi target camera is pending or quarantined".into());
        }
        let forced = self.forced_view()?;
        if forced.is_none() && self.camera.reference()? >= 0 {
            return Err(
                "Delphi normal camera requires its unforced negative-reference route".into(),
            );
        }
        let selected = active.player_owner()?;
        let physical = active
            .resident_states
            .delphi_physical(selected)
            .ok_or("Delphi target camera physical owner unprepared")?;
        let stamp = self
            .camera_stamp
            .ok_or("Delphi target camera publication absent")?;
        // Current selection/owner/mode can change before the following view
        // pass. Keep the actual viewport producer distinct from them.
        let owner = self
            .camera
            .owner()
            .ok_or("Delphi target camera owner absent")?;
        if physical.failure.is_some()
            || physical.number != stamp.physical_number
            || self.pose.failure().is_some()
            || self.modes.failure().is_some()
            || self.camera.failure().is_some()
            || active.resident_states.get(owner).is_none()
            || active
                .resident_states
                .get(stamp.publication.owner())
                .is_none()
        {
            return Err("Delphi target camera is stale or has a foreign owner".into());
        }
        let stale = || "Delphi target camera is stale or has a foreign owner".to_owned();
        let camera = self
            .pose
            .output()
            .map(|output| output.camera)
            .filter(|_| forced.is_none());
        let (publication, viewport, fallback) = match (&forced, stamp.publication) {
            // The preceding publication must be this override's current selection.
            (Some(current), publication @ Publication::Forced { output, .. }) => {
                let view = camera_view::from_authored(
                    current.view,
                    giants_game::arithmetic::Precision::Double53,
                )
                .map_err(str::to_owned)?;
                if view.view != output.view {
                    return Err(stale());
                }
                (
                    publication,
                    (output.origin, output.axes[2]),
                    Some(
                        self.target_parameters
                            .point(output.origin, output.axes[2])?,
                    ),
                )
            }
            (Some(_), Publication::Normal { .. }) => {
                return Err("Delphi forced view has no publication".into());
            }
            (None, Publication::Forced { .. }) => {
                return Err(
                    "Delphi target camera publication differs from the current override".into(),
                );
            }
            (None, publication @ Publication::Normal { number, .. }) => {
                let output = self
                    .pose
                    .output()
                    .ok_or("Delphi target camera output absent")?;
                if output.number != number {
                    return Err(stale());
                }
                let fallback = self.target_parameters.from_camera(output)?;
                (
                    publication,
                    (output.viewport_origin, output.viewport_forward),
                    Some(fallback),
                )
            }
        };
        Ok(TargetCamera {
            selected,
            owner,
            view_owner: publication.owner(),
            physical_number: stamp.physical_number,
            publication,
            viewport,
            fallback,
            camera,
        })
    }
    pub fn prepare(
        root: &std::path::Path,
        plan: &Plan,
        packet: &PreparedMission,
    ) -> Result<Self, String> {
        let executable = std::env::var_os("GIANTS_DELPHI_EXECUTABLE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("Giants.exe"));
        let catalog = camera_profile::ExecutableCatalog::read(&executable)?;
        let target_parameters = giants_game::delphi_target_camera::Parameters::read(&executable)?;
        let terrain = packet.terrain.as_ref().ok_or("Delphi terrain absent")?;
        let prepared = giants_game::declared_mesh_scene::prepare_camera(plan, terrain);
        if !prepared.needs.is_empty() {
            return Err(format!(
                "Delphi camera mesh preparation has {} unresolved declarations: {}",
                prepared.needs.len(),
                prepared
                    .needs
                    .iter()
                    .take(3)
                    .map(|n| format!("{:?}: {}", n.key, n.reason))
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        if prepared
            .player_objects
            .iter()
            .any(|o| o.fields.id == 1 || o.fields.parent == 1)
        {
            return Err("Delphi reserved local camera key overlaps prepared geometry".into());
        }
        Ok(Self {
            root: root.to_owned(),
            motion: None,
            motion_failure: None,
            audio_view: None,
            camera_stamp: None,
            forced_logged: false,
            catalog,
            target_parameters,
            objects: prepared.player_objects,
            // Explicit normal-profile inspection lifecycle. This does not
            // certify the original enclosing global reset or authored startup.
            modes: camera_mode::State::new(0, 1, 0.)?,
            camera: {
                let mut camera = camera_override::State::default();
                // Actual acquired clear writer in this explicit inspection
                // lifecycle; not a claim about original global startup.
                camera.clear_override()?;
                camera
            },
            pose: Default::default(),
            sequence: Some(Default::default()),
            pending: true,
            failure: None,
        })
    }
}

struct Sink<'a> {
    scene: &'a mut crate::world_scene::Scene,
    view: &'a crate::source_view::SourceView,
    buffers: &'a mut Assets<bevy::render::storage::ShaderBuffer>,
    parameters: camera_projection::Parameters,
    published: Option<Receipt>,
}
impl Sink<'_> {
    fn publish(&mut self) -> Result<(), String> {
        let camera = self
            .scene
            .validation_camera
            .as_ref()
            .ok_or("Delphi render camera absent")?;
        let clip = camera.clip_from_bevy();
        if !clip.is_finite() {
            return Err("Delphi render clip is nonfinite".into());
        }
        if !self.buffers.contains(self.view.buffer.id())
            || !self.buffers.contains(self.view.source_buffer.id())
        {
            return Err("Delphi source-view upload resources absent".into());
        }
        {
            let mut buffer = self.buffers.get_mut(&self.view.buffer).unwrap();
            buffer.clear();
            buffer.extend_from_slice(&[clip.to_cols_array()]);
        }
        let mut source = self.buffers.get_mut(&self.view.source_buffer).unwrap();
        source.clear();
        source.extend_from_slice(&[crate::source_view::source_clip(clip).to_cols_array()]);
        Ok(())
    }
}
impl player_camera::Sink for Sink<'_> {
    fn projection_parameters(&mut self) -> Result<camera_projection::Parameters, String> {
        let camera = self
            .scene
            .validation_camera
            .as_ref()
            .ok_or("Delphi live viewport absent")?;
        self.parameters.viewport = [camera.viewport.z as f32, camera.viewport.w as f32];
        Ok(self.parameters)
    }
    fn projection(&mut self, output: camera_projection::Output) -> Result<(), String> {
        self.scene
            .validation_camera
            .as_mut()
            .ok_or("Delphi projection consumer absent")?
            .projection = output.matrix;
        self.publish()
    }
    fn view(&mut self, owner: ActorId, output: &mecc_camera_update::Output) -> Result<(), String> {
        self.scene
            .validation_camera
            .as_mut()
            .ok_or("Delphi view consumer absent")?
            .view = output.view;
        self.scene.camera_origin = Some(output.viewport_origin);
        self.parameters.depth_reference = output.viewport_origin;
        self.parameters.depth_axis = output.viewport_forward;
        self.publish()?;
        self.published = Some(Receipt::Normal {
            owner,
            number: output.number,
        });
        Ok(())
    }
    /// A forced view reaches the same view/projection upload resources as an
    /// ordinary one. GPU/render acceptance remains separate.
    fn forced_view(&mut self, owner: ActorId, output: &camera_view::Output) -> Result<(), String> {
        self.scene
            .validation_camera
            .as_mut()
            .ok_or("Delphi forced-view consumer absent")?
            .view = output.view;
        self.scene.camera_origin = Some(output.origin);
        self.parameters.depth_reference = output.origin;
        self.parameters.depth_axis = output.axes[2];
        self.publish()?;
        self.published = Some(Receipt::Forced {
            owner,
            output: *output,
        });
        Ok(())
    }
}
impl Runtime {
    pub(crate) fn retain_delphi_motion_failure(&mut self, reason: &str) {
        if let Some(state) = self
            .active
            .as_mut()
            .and_then(|active| active.payload.delphi_entry.as_mut())
        {
            state.motion_failure = Some(reason.to_owned());
        }
    }
    pub(crate) fn prepare_delphi_motion(&mut self) -> Result<bool, String> {
        let Some(active) = self.active.as_mut() else {
            return Ok(false);
        };
        let Some(mut state) = active.payload.delphi_entry.take() else {
            return Ok(false);
        };
        let result = if state.pending || state.failure.is_some() {
            Ok(false)
        } else if let Some(error) = &state.motion_failure {
            Err(error.clone())
        } else if state.motion.is_some() {
            Ok(true)
        } else {
            match motion::Driver::prepare(active, &state.root) {
                Ok(driver) => {
                    state.motion = Some(driver);
                    Ok(true)
                }
                Err(error) => {
                    state.motion_failure = Some(error.clone());
                    Err(error)
                }
            }
        };
        active.payload.delphi_entry = Some(state);
        result
    }
    pub(crate) fn take_delphi_sounds(&mut self, ticket: u64) -> Vec<crate::mission_audio::Event> {
        self.active
            .as_mut()
            .filter(|active| active.ticket == ticket)
            .and_then(|active| active.payload.delphi_entry.as_mut()?.motion.as_mut())
            .map(motion::Driver::take_sounds)
            .unwrap_or_default()
    }
    /// Actual last successful normal-camera output, qualified by this ticket
    /// and completed controlled physical component. No default view is supplied.
    pub(crate) fn delphi_audio_view(&self, ticket: u64) -> Option<[f32; 16]> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        let state = active.payload.delphi_entry.as_ref()?;
        let owner = active.player_owner().ok()?;
        let frame = active.resident_states.delphi_physical(owner)?;
        if state.pending
            || state.failure.is_some()
            || state.motion_failure.is_some()
            || frame.number == 0
            || frame.failure.is_some()
        {
            return None;
        }
        state.audio_view
    }
    /// Actual crosshair of the last successful controlled frame, qualified by
    /// this ticket. The aim point is a world position; `target` is set when a
    /// highlighted or candidate object owns it, `ready` when the acquired
    /// movement activation reports a published point within the reserve.
    pub(crate) fn delphi_crosshair(&self, ticket: u64) -> Option<motion::Crosshair> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        let state = active.payload.delphi_entry.as_ref()?;
        let owner = active.player_owner().ok()?;
        let frame = active.resident_states.delphi_physical(owner)?;
        if state.pending
            || state.failure.is_some()
            || state.motion_failure.is_some()
            || frame.number == 0
            || frame.failure.is_some()
        {
            return None;
        }
        state.motion.as_ref()?.crosshair()
    }
    pub(crate) fn delphi_landing_owner(&self, ticket: u64) -> Option<ActorId> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        active.payload.delphi_entry.as_ref()?.motion.as_ref()?;
        active.player_owner().ok()
    }
    pub(crate) fn delphi_landing_supported(&self, ticket: u64) -> bool {
        self.delphi_landing_owner(ticket).is_some()
    }
    pub(crate) fn delphi_landing_has_work(&self, ticket: u64) -> bool {
        self.active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .and_then(|a| a.payload.delphi_entry.as_ref())
            .and_then(|entry| entry.motion.as_ref())
            .is_some_and(|driver| driver.landing_has_work())
    }
    pub(crate) fn delphi_landing_contains(&self, ticket: u64, id: ActorId) -> bool {
        self.active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .and_then(|a| a.payload.delphi_entry.as_ref())
            .and_then(|entry| entry.motion.as_ref())
            .is_some_and(|driver| driver.landing_contains(id))
    }
    pub(crate) fn delphi_slide_contains(&self, ticket: u64, id: ActorId) -> bool {
        self.active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .and_then(|a| a.payload.delphi_entry.as_ref())
            .and_then(|entry| entry.motion.as_ref())
            .is_some_and(|driver| driver.slide_contains(id))
    }
    pub(crate) fn delphi_slide_particles(&self, ticket: u64) -> Option<&[ActorId]> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        Some(
            active
                .payload
                .delphi_entry
                .as_ref()?
                .motion
                .as_ref()?
                .slide_particles(),
        )
    }
    pub(crate) fn delphi_slide_emitter(&self, ticket: u64) -> Option<ActorId> {
        let active = self.active.as_ref().filter(|a| a.ticket == ticket)?;
        let driver = active.payload.delphi_entry.as_ref()?.motion.as_ref()?;
        let id = driver.slide_emitter()?;
        (active.resident_states.smoke_effect_stopped(id) == Some(false)
            && active.resident_states.retained_emitter_sound(id).is_some())
        .then_some(id)
    }
    pub(crate) fn advance_delphi_landing_world(
        &mut self,
        ticket: u64,
        seconds: f32,
        backend: &mut (
                 impl giants_game::positional_impact::Cue
                 + giants_game::positional_impact::Stop
                 + giants_game::actor_retirement::Services
             ),
    ) -> Result<(), String> {
        self.delphi_landing_owner(ticket)
            .ok_or("Delphi landing owner absent or foreign")?;
        let active = self.active.as_mut().unwrap();
        let mut entry = active.payload.delphi_entry.take().unwrap();
        let result = entry
            .motion
            .as_mut()
            .unwrap()
            .advance_landing(active, seconds, backend);
        if let Err(error) = &result {
            entry.motion_failure = Some(error.clone());
        }
        active.payload.delphi_entry = Some(entry);
        result
    }
    pub(crate) fn delphi_swim_boost_state(&self) -> Result<(bool, i32), String> {
        let active = self.active.as_ref().ok_or("Delphi mission absent")?;
        let owner = active.player_owner()?;
        let frame = active
            .resident_states
            .delphi_physical(owner)
            .ok_or("Delphi physical frame absent")?;
        if frame.number == 0 || frame.failure.is_some() {
            return Err("Delphi boost observation requires a completed physical frame".into());
        }
        let actor = active
            .resident_states
            .get(owner)
            .ok_or("Delphi owner absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("Delphi fields absent")?;
        let payload = actor.seed.storage.data().ok_or("Delphi payload absent")?;
        Ok((
            fields.control_flags & 0x8000 != 0,
            u32::from_le_bytes(payload[0x5c..0x60].try_into().unwrap()) as i32,
        ))
    }
    /// Completed owned held visibility, independent of GPU pose/fidelity.
    pub(crate) fn delphi_shore_held_visible(&self) -> Result<bool, String> {
        self.delphi_swim_boost_state()?;
        let active = self.active.as_ref().ok_or("Delphi mission absent")?;
        let owner = active.player_owner()?;
        let held = active
            .resident_states
            .delphi_special(owner)
            .ok_or("Delphi shore group absent")?
            .held;
        let binding = active
            .resident_states
            .wield_binding(held)
            .ok_or("Delphi shore held binding absent")?;
        if binding.parent != owner
            || binding.reference != 1
            || !active.resident_states.list(6).contains(&held)
        {
            return Err("Delphi shore held ownership changed".into());
        }
        let fields = active
            .resident_states
            .get(held)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("Delphi shore held fields absent")?;
        Ok(fields.object_flags & 0x40000000 == 0)
    }
    pub(crate) fn delphi_in_water(&self) -> Result<bool, String> {
        let active = self.active.as_ref().ok_or("Delphi mission absent")?;
        let actor = active
            .resident_states
            .get(active.player_owner()?)
            .ok_or("Delphi owner absent")?;
        let payload = actor
            .seed
            .storage
            .data()
            .ok_or("Delphi physical payload absent")?;
        Ok(u32::from_le_bytes(payload[0xd00..0xd04].try_into().unwrap()) & 0x40 != 0)
    }
    pub(crate) fn advance_delphi_motion(
        &mut self,
        commands: giants_game::player_input_channels::Commands,
        seconds: f32,
        sensitivity: f32,
        scene: &mut crate::world_scene::Scene,
        view: &crate::source_view::SourceView,
        buffers: &mut Assets<bevy::render::storage::ShaderBuffer>,
    ) -> Result<(), String> {
        let items = self.spell_access.as_ref();
        let dialogs = self.dialogs.as_ref();
        let active = self.active.as_mut().ok_or("Delphi mission absent")?;
        let mut state = active
            .payload
            .delphi_entry
            .take()
            .ok_or("Delphi entry absent")?;
        let result = (|| -> Result<(), String> {
            if let Some(error) = &state.motion_failure {
                return Err(error.clone());
            }
            let world = active.payload.world.as_ref().map_err(Clone::clone)?;
            if !Arc::ptr_eq(world, &scene.asset) {
                return Err("Delphi motion scene changed".into());
            }
            let target_camera = state.target_camera(active)?;
            let controlled = Some(target_camera.selected);
            let viewport = scene
                .validation_camera
                .as_ref()
                .ok_or("Delphi live viewport absent")?
                .viewport;
            if viewport.z == 0 || viewport.w == 0 {
                return Err("Delphi live viewport has zero extent".into());
            }
            let aspect = viewport.z as f32 / viewport.w as f32;
            match state.motion.as_mut() {
                Some(driver) => driver.advance(
                    active,
                    commands,
                    seconds,
                    sensitivity,
                    giants_game::mecc_subjective::PreWorldCamera {
                        modes: &state.modes,
                        forced: u32::from(state.camera.enabled),
                        profile: 0,
                        controlled,
                        owner: target_camera.owner,
                    },
                    TargetInputs {
                        camera: target_camera,
                        items: items.ok_or("Delphi item access requires actual process startup")?,
                        modes: &state.modes,
                        camera_state: &mut state.camera,
                        dialogs: dialogs
                            .ok_or("Delphi authored camera requires actual launch dialog owner")?,
                        aspect,
                    },
                ),
                None => Err("Delphi motion component is not prepared".into()),
            }?;
            let world = active.payload.world.as_ref().map_err(Clone::clone)?;
            let query = giants_game::terrain_queries::StaticTerrainQuery::new(
                &world.terrain,
                1. / world.terrain.spacing,
                giants_game::arithmetic::Precision::Double53,
            )
            .map_err(str::to_owned)?;
            let camera = scene
                .validation_camera
                .as_ref()
                .ok_or("Delphi live camera absent")?;
            let parameters = camera_projection::Parameters {
                aspect: None,
                viewport: [camera.viewport.z as f32, camera.viewport.w as f32],
                near: 1.,
                far: 25000.,
                limit_far: true,
                depth_reference: scene.camera_origin.ok_or("Delphi live eye absent")?,
                depth_axis: [camera.view[2], camera.view[6], camera.view[10]],
            };
            let mut world = giants_game::mecc_camera_wall::World::new(&query, 1, &state.objects);
            let mut sink = Sink {
                scene,
                view,
                buffers,
                parameters,
                published: None,
            };
            // Acquired dispatcher branch: a forced override publishes its
            // selected matrix; its owner/vector route has no consumer here.
            let forced = state.forced_view()?;
            let reference = state.camera.reference()?;
            let mut owners = state.camera.borrow_owner()?;
            let mut camera = player_camera::Normal::resume(
                player_camera::Components {
                    modes: &mut state.modes,
                    owners: owners.state(),
                    pose: &mut state.pose,
                    catalog: &state.catalog,
                },
                &mut world,
                &mut sink,
                player_camera::Controls {
                    seconds,
                    transition_input: false,
                    skip_floor: false,
                    reference,
                },
                state
                    .sequence
                    .take()
                    .ok_or("Delphi live camera sequence absent")?,
            );
            let player = active.bindings.player.ok_or("Delphi player absent")?;
            let result = match forced {
                Some(forced) => camera
                    .advance_forced(&mut active.resident_states, player, forced)
                    .map(|_| ()),
                None => camera.advance(&mut active.resident_states, player),
            };
            state.sequence = Some(camera.into_sequence());
            drop(owners);
            result?;
            let physical_number = active
                .resident_states
                .delphi_physical(active.player_owner()?)
                .ok_or("Delphi completed physical owner absent")?
                .number;
            state.accept_camera(
                physical_number,
                sink.published
                    .ok_or("Delphi camera view was not published")?,
            )?;
            if state.forced_logged != forced.is_some() {
                state.forced_logged = forced.is_some();
                println!(
                    "mission_delphi_view_route ticket={} physical={physical_number} forced={} authored_lens={} render_upload=true gpu_verified=false",
                    active.ticket,
                    forced.is_some(),
                    forced.is_some_and(|forced| forced.override_fov.is_some())
                );
            }
            sink.scene.camera_source = if forced.is_some() {
                "delphi_source_forced_view"
            } else {
                "delphi_source_live"
            };
            state.audio_view = Some(
                sink.scene
                    .validation_camera
                    .as_ref()
                    .ok_or("Delphi completed camera output absent")?
                    .view,
            );
            Ok(())
        })();
        if let Err(error) = &result {
            state.motion_failure = Some(error.clone());
        }
        active.payload.delphi_entry = Some(state);
        result
    }
    pub(crate) fn delphi_entry_pending(&self) -> bool {
        self.active.as_ref().is_some_and(|active| {
            active
                .payload
                .delphi_entry
                .as_ref()
                .is_some_and(|state| state.pending)
        })
    }

    /// Consume an actual scene and source-view buffers. Projection/view requests
    /// reach Bevy's upload resources; GPU/render acceptance remains separate.
    pub(crate) fn enter_delphi_scene(
        &mut self,
        scene: &mut crate::world_scene::Scene,
        view: &crate::source_view::SourceView,
        buffers: &mut Assets<bevy::render::storage::ShaderBuffer>,
    ) -> Result<bool, String> {
        let Some(active) = self.active.as_mut() else {
            return Ok(false);
        };
        if !active
            .payload
            .delphi_entry
            .as_ref()
            .is_some_and(|state| state.pending)
        {
            return Ok(false);
        }
        let world = active.payload.world.as_ref().map_err(Clone::clone)?;
        if !Arc::ptr_eq(world, &scene.asset)
            || scene.validation_camera.is_none()
            || scene.camera_origin.is_none()
            || !buffers.contains(view.buffer.id())
            || !buffers.contains(view.source_buffer.id())
        {
            return Ok(false);
        }
        let Some(mut state) = active.payload.delphi_entry.take() else {
            return Ok(false);
        };
        if !state.pending {
            active.payload.delphi_entry = Some(state);
            return Ok(false);
        }
        let result = (|| -> Result<bool, String> {
            let camera = scene
                .validation_camera
                .as_ref()
                .ok_or("Delphi initial render camera unavailable")?;
            let origin = scene
                .camera_origin
                .ok_or("Delphi initial render origin unavailable")?;
            let parameters = camera_projection::Parameters {
                aspect: None,
                viewport: [camera.viewport.z as f32, camera.viewport.w as f32],
                // The common renderer's existing inspection clipping policy.
                near: 1.,
                far: 25000.,
                limit_far: true,
                depth_reference: origin,
                depth_axis: [camera.view[2], camera.view[6], camera.view[10]],
            };
            let world = active.payload.world.as_ref().map_err(Clone::clone)?.clone();
            let query = giants_game::terrain_queries::StaticTerrainQuery::new(
                &world.terrain,
                1. / world.terrain.spacing,
                giants_game::arithmetic::Precision::Double53,
            )
            .map_err(str::to_owned)?;
            let mut camera_world =
                giants_game::mecc_camera_wall::World::new(&query, 1, &state.objects);
            let mut sink = Sink {
                scene,
                view,
                buffers,
                parameters,
                published: None,
            };
            let reference = state.camera.reference()?;
            // The generic shell entry runs its own ordinary camera sequence. No
            // producer can select a forced view before the motion driver exists.
            if state.camera.enabled {
                return Err("Delphi scene entry requires an unforced camera override".into());
            }
            let mut owners = state.camera.borrow_owner()?;
            let mut camera = player_camera::Normal::resume(
                player_camera::Components {
                    modes: &mut state.modes,
                    owners: owners.state(),
                    pose: &mut state.pose,
                    catalog: &state.catalog,
                },
                &mut camera_world,
                &mut sink,
                player_camera::Controls {
                    // Initial component invocation, no simulated world time step.
                    seconds: 0.,
                    transition_input: false,
                    skip_floor: false,
                    reference,
                },
                state
                    .sequence
                    .take()
                    .ok_or("Delphi camera sequence ownership absent")?,
            );
            state.pending = false;
            let mut blocked = Vec::new();
            let (mut session, bindings) = construct_residents(
                active.ticket,
                &mut active.payload,
                &mut blocked,
                Some(&mut camera),
            );
            let result = (|| -> Result<(), String> {
                if bindings.delphi_projection
                    != Some(giants_game::delphi_player::ProjectionStatus::Completed)
                    || active.payload.delphi_body.is_none()
                {
                    return Err(blocked
                        .last()
                        .cloned()
                        .unwrap_or_else(|| "Delphi ordered entry incomplete".into()));
                }
                camera.advance(
                    &mut session,
                    bindings.player.ok_or("Delphi source owner absent")?,
                )?;
                Ok(())
            })();
            state.sequence = Some(camera.into_sequence());
            drop(owners);
            active.resident_states = session;
            active.bindings = bindings;
            active.reported = false;
            active
                .blocked
                .retain(|b| b != "Delphi entry is waiting for the scene camera");
            active.blocked.extend(blocked);
            result?;
            // Explicit pre-physical entry epoch. The reader subsequently
            // requires the actually prepared fresh physical owner at epoch0.
            state.accept_camera(
                0,
                sink.published
                    .ok_or("Delphi camera view was not published")?,
            )?;
            sink.scene.camera_source = "delphi_source_entry_inspection";
            println!(
                "mission_delphi_scene_entry ticket={} source_view_upload=true source_terrain=true prepared_meshes={} same_owner=true primary=false controls=false ready=false",
                active.ticket,
                state.objects.len()
            );
            Ok(true)
        })();
        if let Err(error) = &result {
            state.pending = false;
            state.failure = Some(error.clone());
            active.blocked.push(format!("Delphi scene entry: {error}"));
        }
        active.payload.delphi_entry = Some(state);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{ecs::world::CommandQueue, render::storage::ShaderBuffer};

    fn current_entry(runtime: &Runtime) -> &State {
        runtime
            .active
            .as_ref()
            .unwrap()
            .payload
            .delphi_entry
            .as_ref()
            .unwrap()
    }
    /// Ordinary publication: the retained pose output is the published view.
    fn check_target_camera(runtime: &Runtime, scene: &crate::world_scene::Scene) {
        let active = runtime.active.as_ref().unwrap();
        let entry = current_entry(runtime);
        let sample = entry.target_camera(active).unwrap();
        assert_eq!(sample.selected, active.player_owner().unwrap());
        assert_eq!(Some(sample.owner), entry.camera.owner());
        assert_eq!(
            sample.physical_number,
            active
                .resident_states
                .delphi_physical(sample.selected)
                .unwrap()
                .number
        );
        let Publication::Normal { owner, number } = sample.publication else {
            panic!("ordinary publication expected")
        };
        let output = entry.pose.output().unwrap();
        assert_eq!(Some(owner), entry.camera.owner());
        assert_eq!(number, output.number);
        assert_eq!(output.view, scene.validation_camera.as_ref().unwrap().view);
        assert_eq!(Some(sample.viewport.0), scene.camera_origin);
        assert_eq!(sample.viewport.1, output.viewport_forward);
        assert_eq!(
            sample.fallback,
            Some(entry.target_parameters.from_camera(output).unwrap())
        );
        assert_eq!(
            sample.camera.map(|camera| (camera.position, camera.angles)),
            Some((output.camera.position, output.camera.angles))
        );
    }
    /// Forced publication of the override's current selection.
    fn check_forced_camera(runtime: &Runtime, scene: &crate::world_scene::Scene) {
        let active = runtime.active.as_ref().unwrap();
        let entry = current_entry(runtime);
        let sample = entry.target_camera(active).unwrap();
        assert_eq!(sample.selected, active.player_owner().unwrap());
        let Publication::Forced { owner, output } = sample.publication else {
            panic!("forced publication expected")
        };
        let matrix = entry.camera.active_view().unwrap().unwrap();
        let expected = giants_game::camera_view::from_authored(
            matrix.values,
            giants_game::arithmetic::Precision::Double53,
        )
        .unwrap();
        // The forced branch still runs the owner selection of its frame.
        assert_eq!(Some(owner), entry.camera.owner());
        assert_eq!(owner, sample.selected);
        assert_eq!(
            (output.view, output.origin, output.axes),
            (expected.view, expected.origin, expected.axes)
        );
        assert_eq!(output.view, scene.validation_camera.as_ref().unwrap().view);
        assert_eq!(Some(output.origin), scene.camera_origin);
        assert_eq!(sample.viewport, (output.origin, output.axes[2]));
        // A forced publication carries no ordinary pose; its fallback is the
        // view's own origin and third axis.
        assert!(sample.camera.is_none());
        assert_eq!(
            sample.fallback,
            Some(
                entry
                    .target_parameters
                    .point(output.origin, output.axes[2])
                    .unwrap()
            )
        );
    }

    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT and GIANTS_DELPHI_EXECUTABLE; source menu/environment/upload integration, no GPU/input claim"]
    fn source_delphi_scene_entry_preserves_owner_and_reenters() {
        delphi_scene_entry("Rstory1", false, false, false);
    }
    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT and GIANTS_DELPHI_EXECUTABLE; source commands/world, not GPU or OS input"]
    fn source_delphi_fast_water_owns_splash_fade_retirement_and_reentry() {
        delphi_scene_entry("Rstory1", false, true, false);
    }
    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT and GIANTS_DELPHI_EXECUTABLE; source live-effect cancellation/reentry, not GPU"]
    fn source_delphi_fast_water_cancels_live_splash_and_reenters() {
        delphi_scene_entry("Rstory1", false, true, true);
    }
    /// Entry, crosshair and held Turbo request of every other Delphi world.
    /// A refusal is reported per world; this is a survey, not an acceptance.
    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT and GIANTS_DELPHI_EXECUTABLE; CPU survey of the other Delphi worlds"]
    fn source_delphi_worlds_survey_crosshair_and_turbo() {
        for world in [
            "Rstory2",
            "Rstory3_race_1",
            "Rstory3_race_2",
            "Rstory3_race_3",
            "Rstory4",
            "Rstory5",
        ] {
            // An entry refusal of one world is reported; the others still run.
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                delphi_scene_entry(world, true, false, false);
            }));
            if let Err(payload) = outcome {
                let message = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                println!("source_delphi_world_survey world={world} entry_refused={message}");
            }
        }
    }
    fn delphi_world_survey(
        runtime: &mut Runtime,
        scene: &mut crate::world_scene::Scene,
        view: &crate::source_view::SourceView,
        buffers: &mut Assets<bevy::render::storage::ShaderBuffer>,
        ticket: u64,
        world: &str,
    ) {
        let owner = runtime.active.as_ref().unwrap().player_owner().unwrap();
        let position = |runtime: &Runtime| {
            runtime
                .active
                .as_ref()
                .unwrap()
                .resident_states
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .position
        };
        let mut previous = position(runtime);
        let (mut shown, mut ready, mut starts, mut travelled) = (0, 0, 0, 0f32);
        let mut failure = None;
        for step in 0..608 {
            // The land request only; in water the driver sends the swim boost.
            let request = if step >= 8 && !runtime.delphi_in_water().unwrap_or(true) {
                0x10
            } else {
                0
            };
            let was_ready = runtime.delphi_crosshair(ticket).is_some_and(|c| c.ready);
            let before = starts;
            if let Err(error) = runtime.advance_delphi_motion(
                giants_game::player_input_channels::Commands {
                    axes: [0; 4],
                    buttons: request,
                },
                1. / 60.,
                1.,
                scene,
                view,
                buffers,
            ) {
                failure = Some(error);
                break;
            }
            if let Some(crosshair) = runtime.delphi_crosshair(ticket) {
                shown += 1;
                ready += usize::from(crosshair.ready);
            }
            for event in runtime.take_delphi_sounds(ticket) {
                if matches!(
                    event,
                    crate::mission_audio::Event::ActorSound { sound: 0x33e, .. }
                ) {
                    starts += 1;
                }
            }
            let _ = (was_ready, before);
            let now = position(runtime);
            travelled += Vec2::new(now[0] - previous[0], now[1] - previous[1]).length();
            previous = now;
        }
        println!(
            "source_delphi_world_survey world={world} step_failure={failure:?} frames_shown={shown} frames_ready={ready} dash_starts={starts} travelled={travelled} in_water={}",
            runtime.delphi_in_water().unwrap_or(true)
        );
    }
    fn delphi_scene_entry(world: &str, survey: bool, fast_water: bool, cancel_splash: bool) {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_DELPHI_ROOT").unwrap());
        let source = giants_game::world_source::resolve(&root, world).unwrap();
        let menu = giants_game::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
            u32::MAX,
            true,
        )
        .unwrap();
        let asset = Arc::new(giants_game::load_world(&root, world).unwrap());
        let mut ecs = World::new();
        ecs.init_resource::<Assets<ShaderBuffer>>();
        let view = crate::source_view::SourceView::from_world(&mut ecs);
        let mut buffers = ecs.remove_resource::<Assets<ShaderBuffer>>().unwrap();
        let mut scene = crate::world_scene::Scene {
            asset: asset.clone(),
            oblique: false,
            validation_camera: Some(crate::validation_camera::ValidationCamera {
                view: Mat4::IDENTITY.to_cols_array(),
                projection: Mat4::IDENTITY.to_cols_array(),
                viewport: UVec4::new(0, 0, 960, 540),
            }),
            camera_source: "test_initial_inspection",
            camera_origin: Some([0.; 3]),
            cinematic_capture_ready: false,
            no_fog: false,
            render_terrain: true,
            render_sky: true,
            render_underside: false,
            reflection_profile: false,
            water: None,
            render_water: false,
        };
        let mut config = crate::startup_configuration::Configuration::begin();
        let mut runtime = Runtime {
            spell_access: config.take_spell_access(),
            input_context: config.take_input_context(),
            clock: config.take_clock(),
            dialogs: config.take_dialogs(),
            ..Default::default()
        };
        // Observe an actual frontend camera and its transition using the same
        // UI synchronizer as production; never inject a base-level snapshot.
        let mut frontend = App::new();
        frontend
            .insert_resource(runtime)
            .add_systems(Update, crate::mission_runtime::dialogs::sync);
        let frontend_camera = frontend
            .world_mut()
            .spawn((Camera::default(), crate::frontend_scene::FrontendCamera))
            .id();
        frontend.update();
        assert_eq!(
            frontend
                .world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .unwrap(),
            0
        );
        frontend
            .world_mut()
            .entity_mut(frontend_camera)
            .get_mut::<Camera>()
            .unwrap()
            .is_active = false;
        frontend.update();
        runtime = frontend.world_mut().remove_resource::<Runtime>().unwrap();
        assert_eq!(runtime.dialogs.as_ref().unwrap().level().unwrap(), -1);
        assert!(config.take_spell_access().is_none());
        assert!(config.take_input_context().is_none());
        let baseline = ecs.query::<Entity>().iter(&ecs).count();
        assert!(
            !runtime
                .enter_delphi_scene(&mut scene, &view, &mut buffers)
                .unwrap()
        );
        let tickets: [u64; 4] = [1201, 1202, 1203, 1204];
        for ticket in tickets.into_iter().take(if survey { 1 } else { 4 }) {
            let characters = runtime.input_context.as_mut().unwrap();
            characters.append(65);
            assert_eq!(characters.snapshot().unwrap().count, (ticket - 1200) as u32);
            if ticket == 1202 {
                assert_eq!(
                    runtime
                        .spell_access
                        .as_mut()
                        .unwrap()
                        .try_command("ineedspells", 0)
                        .unwrap(),
                    giants_game::spell_access::Command::Toggled
                );
            }
            let expected_item_word = u32::from(ticket >= 1202);
            assert_eq!(
                runtime.spell_access.as_ref().unwrap().word().unwrap(),
                expected_item_word
            );
            let packet = Arc::new(
                giants_game::mission_loading::prepare(&root, menu.request(world, 0).unwrap())
                    .unwrap(),
            );
            let plan = packet.instance_plan(&root, "English").unwrap();
            let factory = prepare_delphi(&root, &plan, &packet).unwrap().unwrap();
            let start = factory.declared_start().clone();
            let entry = State::prepare(&root, &plan, &packet).unwrap();
            let mut payload = super::super::tests::payload();
            payload.world = Ok(asset.clone());
            payload.packet = packet;
            payload.plan = plan;
            payload.delphi = Ok(Some(factory));
            payload.start_candidate = Ok(start);
            payload.delphi_entry = Some(entry);
            let mut queue = CommandQueue::default();
            let (scene_root, actors, blocked, residents, bindings) =
                spawn(&mut Commands::new(&mut queue, &ecs), ticket, &mut payload);
            queue.apply(&mut ecs);
            assert_eq!(residents.counts().residents, 0);
            assert!(bindings.player.is_none());
            runtime.active = Some(Active {
                ticket,
                root: scene_root,
                actors,
                blocked,
                payload,
                resident_states: residents,
                start: StartState {
                    intent: LaunchIntent::SavedMission,
                    progress: Progress::load(None, None).unwrap(),
                },
                reported: false,
                pickup: None,
                variant_random: giants_game::audio_parameters::Random(1),
                cinematic_epoch: Default::default(),
                audio_registry: None,
                bindings,
                controlled_mecc_owner: None,
                owned_mecc: None,
                kabuto_resources: None,
                landing: None,
                campaign: None,
            });
            let candidate = runtime.environment_candidate().unwrap().unwrap();
            assert!(Arc::ptr_eq(&candidate.asset, &scene.asset));
            scene.validation_camera = Some(candidate.camera);
            scene.camera_origin = None;
            assert!(
                !runtime
                    .enter_delphi_scene(&mut scene, &view, &mut buffers)
                    .unwrap()
            );
            assert!(
                runtime
                    .active
                    .as_ref()
                    .unwrap()
                    .payload
                    .delphi_entry
                    .as_ref()
                    .unwrap()
                    .pending
            );
            scene.camera_origin = Some(candidate.eye);
            assert!(
                !runtime
                    .enter_delphi_scene(&mut scene, &view, &mut Assets::default())
                    .unwrap()
            );
            if ticket == 1203 {
                scene.validation_camera.as_mut().unwrap().viewport.z = 0;
                assert!(
                    runtime
                        .enter_delphi_scene(&mut scene, &view, &mut buffers)
                        .is_err()
                );
                assert!(
                    runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .payload
                        .delphi_entry
                        .as_ref()
                        .unwrap()
                        .failure
                        .is_some()
                );
                assert!(
                    !runtime
                        .enter_delphi_scene(&mut scene, &view, &mut buffers)
                        .unwrap()
                );
                let mut queue = CommandQueue::default();
                clear(&mut runtime, &mut Commands::new(&mut queue, &ecs));
                queue.apply(&mut ecs);
                assert_eq!(ecs.query::<Entity>().iter(&ecs).count(), baseline);
                continue;
            }
            assert!(
                runtime
                    .enter_delphi_scene(&mut scene, &view, &mut buffers)
                    .unwrap()
            );
            let counts = runtime.active.as_ref().unwrap().resident_states.counts();
            assert!(runtime.prepare_delphi_motion().unwrap());
            assert!(runtime.prepare_delphi_motion().unwrap());
            if survey {
                delphi_world_survey(&mut runtime, &mut scene, &view, &mut buffers, ticket, world);
                let mut queue = CommandQueue::default();
                clear(&mut runtime, &mut Commands::new(&mut queue, &ecs));
                queue.apply(&mut ecs);
                assert_eq!(ecs.query::<Entity>().iter(&ecs).count(), baseline);
                continue;
            }
            check_target_camera(&runtime, &scene);
            // Controlled selection checks independent current and published
            // owners; it is not native possession/override/startup proof.
            {
                let active = runtime.active.as_mut().unwrap();
                let selected = active.player_owner().unwrap();
                let other = active
                    .resident_states
                    .delphi_special(selected)
                    .unwrap()
                    .copies[0]
                    .actor;
                let mut entry = active.payload.delphi_entry.take().unwrap();
                let original = std::mem::replace(
                    &mut entry.camera,
                    camera_override::State {
                        owner: Some(other),
                        ..Default::default()
                    },
                );
                let physical_number = active
                    .resident_states
                    .delphi_physical(selected)
                    .unwrap()
                    .number;
                entry.camera.bind_owner(Some(other), 4).unwrap();
                assert!(entry.target_camera(active).is_err());
                assert_eq!(
                    active
                        .resident_states
                        .delphi_physical(selected)
                        .unwrap()
                        .number,
                    physical_number
                );
                entry
                    .camera
                    .select_matrix(giants_game::procedural_aim::Matrix::identity())
                    .unwrap();
                assert!(entry.target_camera(active).is_err());
                entry.camera.clear_override().unwrap();
                let sample = entry.target_camera(active).unwrap();
                assert_eq!(sample.selected, selected);
                assert_eq!(sample.owner, other);
                assert_eq!(sample.view_owner, selected);
                entry.camera = original;
                active.payload.delphi_entry = Some(entry);
            }
            let display = &runtime
                .active
                .as_ref()
                .unwrap()
                .payload
                .delphi_entry
                .as_ref()
                .unwrap()
                .motion
                .as_ref()
                .unwrap()
                .display;
            assert!(display.header().is_none());
            assert_eq!(
                runtime.active.as_ref().unwrap().resident_states.counts(),
                counts
            );
            let active = runtime.active.as_ref().unwrap();
            let owner = active.player_owner().unwrap();
            let actor = active.resident_states.get(owner).unwrap();
            assert_eq!(actor.class, 3);
            assert_eq!(
                actor.construction_fields.as_ref().unwrap().dispatch_context,
                1
            );
            assert_eq!(
                active.bindings.delphi_projection,
                Some(giants_game::delphi_player::ProjectionStatus::Completed)
            );
            assert!(
                active
                    .payload
                    .delphi_body
                    .as_ref()
                    .unwrap()
                    .current(&active.resident_states)
            );
            assert_eq!(scene.camera_source, "delphi_source_entry_inspection");
            let clip = scene.validation_camera.as_ref().unwrap().clip_from_bevy();
            for (handle, expected) in [
                (&view.buffer, clip),
                (&view.source_buffer, crate::source_view::source_clip(clip)),
            ] {
                let bevy::render::storage::ShaderBufferData::Initialized { data, .. } =
                    &buffers.get(handle).unwrap().data
                else {
                    panic!("camera upload absent")
                };
                let expected: Vec<u8> = expected
                    .to_cols_array()
                    .into_iter()
                    .flat_map(f32::to_ne_bytes)
                    .collect();
                assert_eq!(data.as_slice(), expected);
            }
            assert_ne!(
                scene.validation_camera.as_ref().unwrap().view,
                Mat4::IDENTITY.to_cols_array()
            );
            assert!(
                !runtime
                    .enter_delphi_scene(&mut scene, &view, &mut buffers)
                    .unwrap()
            );
            assert!(runtime.startup().is_err());
            assert!(runtime.actor_audio_position(ticket, owner).is_none());
            assert!(runtime.delphi_audio_view(ticket).is_none());
            let start_position = runtime
                .active
                .as_ref()
                .unwrap()
                .resident_states
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .position;
            let mut draw_meshes = Assets::<Mesh>::default();
            let draw_handles: Vec<_> = runtime
                .delphi_body()
                .unwrap()
                .1
                .model
                .mesh
                .subobjects
                .iter()
                .enumerate()
                .map(|(part, subobject)| {
                    // Match the real mounted draw's initial vertex topology;
                    // the shared refresh rejects missing/changing consumers.
                    let body = runtime.delphi_body().unwrap().1;
                    let positions = if body.normals.is_some() {
                        subobject
                            .triangles
                            .iter()
                            .flatten()
                            .map(|id| {
                                body.positions
                                    [usize::from(body.model.mesh.indices[usize::from(*id)])]
                            })
                            .collect::<Vec<_>>()
                    } else {
                        body.vertices(part)
                    };
                    draw_meshes.add(
                        Mesh::new(
                            bevy::render::render_resource::PrimitiveTopology::TriangleList,
                            bevy::asset::RenderAssetUsages::default(),
                        )
                        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions),
                    )
                })
                .collect();
            runtime
                .active
                .as_mut()
                .unwrap()
                .payload
                .delphi_entry
                .as_mut()
                .unwrap()
                .camera
                .vertical_fov = Some(45.);
            for number in 1..=32 {
                let expected_display = runtime
                    .active
                    .as_ref()
                    .unwrap()
                    .payload
                    .delphi_entry
                    .as_ref()
                    .unwrap()
                    .modes
                    .display_eligible(0, 0, Some(3))
                    .unwrap();
                let preceding_position = runtime
                    .active
                    .as_ref()
                    .unwrap()
                    .resident_states
                    .get(owner)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .position;
                runtime
                    .advance_delphi_motion(
                        giants_game::player_input_channels::Commands {
                            axes: [0, 0, if number == 1 { 0 } else { 32 }, 0],
                            buttons: 0,
                        },
                        1. / 60.,
                        1.,
                        &mut scene,
                        &view,
                        &mut buffers,
                    )
                    .unwrap();
                let active = runtime.active.as_ref().unwrap();
                let entry = active.payload.delphi_entry.as_ref().unwrap();
                let display = &entry.motion.as_ref().unwrap().display;
                check_target_camera(&runtime, &scene);
                if number == 1 {
                    println!(
                        "source_delphi_display_frame ticket={ticket} mode={} view={} active={expected_display} camera_owner={:?}",
                        entry.modes.mode(),
                        entry.modes.view(),
                        entry.camera.owner()
                    );
                }
                assert_eq!(entry.camera.owner(), Some(owner));
                assert_eq!(
                    entry.camera.vertical_fov, None,
                    "pre-heading callback clears the canonical lens"
                );
                assert_eq!(
                    display.gate(number, entry.camera.owner(), owner).unwrap(),
                    expected_display
                );
                assert!(
                    display
                        .gate(number + 1, entry.camera.owner(), owner)
                        .is_err()
                );
                if expected_display {
                    let header = display.header().unwrap();
                    assert_eq!(header.source, owner);
                    assert_eq!(header.fields.position, preceding_position);
                    assert!(Arc::ptr_eq(
                        &header.specification,
                        active
                            .resident_states
                            .state_resources(owner)
                            .unwrap()
                            .specification(0xfb4)
                            .unwrap()
                    ));
                }
                let (_, body) = runtime.delphi_body().unwrap();
                assert_eq!(body.completed_frame(), Some(number));
                crate::mission_player::refresh_body_meshes(body, &draw_handles, &mut draw_meshes)
                    .unwrap();
                assert_eq!(draw_meshes.len(), draw_handles.len());
                for (part, handle) in draw_handles.iter().enumerate() {
                    let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = draw_meshes
                        .get(handle)
                        .unwrap()
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                    else {
                        panic!("updated body positions absent")
                    };
                    let expected = if body.normals.is_some() {
                        body.model.mesh.subobjects[part]
                            .triangles
                            .iter()
                            .flatten()
                            .map(|id| {
                                body.positions
                                    [usize::from(body.model.mesh.indices[usize::from(*id)])]
                            })
                            .collect()
                    } else {
                        body.vertices(part)
                    };
                    assert_eq!(*positions, expected);
                }
            }
            let position = runtime
                .active
                .as_ref()
                .unwrap()
                .resident_states
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .position;
            assert_ne!(position[..2], start_position[..2]);
            assert_eq!(runtime.actor_audio_position(ticket, owner), Some(position));
            assert_eq!(
                runtime.delphi_audio_view(ticket),
                Some(scene.validation_camera.as_ref().unwrap().view)
            );
            assert!(runtime.delphi_audio_view(ticket + 1).is_none());
            assert!(runtime.actor_audio_position(ticket + 1, owner).is_none());
            assert_eq!(scene.camera_source, "delphi_source_live");
            if ticket == 1202 {
                // Continue from the actual source start and completed motion;
                // no position, floor or water flag is supplied to the actor.
                let mut wet_frames = 0;
                let mut dry_after_water = false;
                let mut splash_frames = 0;
                let mut gradient_seen = false;
                let mut splash_retired = false;
                for step in 0..960 {
                    runtime
                        .advance_delphi_motion(
                            giants_game::player_input_channels::Commands {
                                axes: [0, 0, if step < 320 { -32 } else { 32 }, 0],
                                buttons: if fast_water && step == 200 { 0x200 } else { 0 },
                            },
                            1. / 60.,
                            1.,
                            &mut scene,
                            &view,
                            &mut buffers,
                        )
                        .unwrap_or_else(|error| {
                            panic!("source water step={step} wet_frames={wet_frames}: {error}")
                        });
                    check_target_camera(&runtime, &scene);
                    let active = runtime.active.as_ref().unwrap();
                    let actor = active.resident_states.get(owner).unwrap();
                    let payload = actor.seed.storage.data().unwrap();
                    let wet =
                        u32::from_le_bytes(payload[0xd00..0xd04].try_into().unwrap()) & 0x40 != 0;
                    if wet {
                        wet_frames += 1;
                    }
                    if !wet && wet_frames > 0 {
                        dry_after_water = true;
                    }
                    assert!(runtime.delphi_body().is_some());
                    let (_, draws) = runtime
                        .smoke_draws(scene.validation_camera.as_ref().unwrap().view)
                        .unwrap_or_else(|e| panic!("splash geometry step={step}: {e}"))
                        .unwrap();
                    let splashes: Vec<_> =
                        draws.iter().filter(|d| d.geometry.class == 966).collect();
                    if !splashes.is_empty() {
                        splash_frames += 1;
                        gradient_seen |= splashes.iter().any(|d| {
                            d.frame.vertex_alpha
                                && d.frame.colors.iter().any(|c| c[3] > 0.)
                                && d.frame.colors.windows(2).any(|c| c[0][3] != c[1][3])
                        });
                    } else if splash_frames > 0 {
                        splash_retired = true;
                    }
                    if cancel_splash && splash_frames == 10 {
                        assert!(!splash_retired);
                        assert!(
                            !runtime
                                .active
                                .as_ref()
                                .unwrap()
                                .resident_states
                                .particle_draw_ids()
                                .is_empty()
                        );
                        assert!(!runtime.smoke_geometry.is_empty());
                        break;
                    }
                    if dry_after_water && (!fast_water || splash_retired) {
                        break;
                    }
                }
                println!(
                    "delphi_source_water_round_trip wet_frames={wet_frames} dry_after_water={dry_after_water}"
                );
                if cancel_splash {
                    assert!(wet_frames > 0);
                } else {
                    assert!(wet_frames >= 32);
                    assert!(dry_after_water);
                }
                if fast_water {
                    println!(
                        "delphi_fast_water splash_frames={splash_frames} gradient_seen={gradient_seen} retired={splash_retired}"
                    );
                    assert!(splash_frames > 0 && gradient_seen);
                    assert_eq!(splash_retired, !cancel_splash);
                    assert_eq!(
                        runtime
                            .active
                            .as_ref()
                            .unwrap()
                            .resident_states
                            .particle_draw_ids()
                            .is_empty(),
                        !cancel_splash
                    );
                }
                let sounds = runtime.take_delphi_sounds(ticket);
                if fast_water {
                    assert!(sounds.iter().any(|e| matches!(e,
                    crate::mission_audio::Event::ActorSound {owner: actual, sound: 0x6df | 0x6e0, ..} if *actual == owner)));
                }
                if !cancel_splash {
                    assert!(sounds.iter().any(|event| matches!(event,
                    crate::mission_audio::Event::StopActorSound { owner: actual, sound: 0x34c } if *actual == owner)));
                }
                assert!(runtime.take_delphi_sounds(ticket).is_empty());
            }
            // Held authored-view input selects the override's matrix. The
            // dispatcher then publishes that view with its lens instead of a
            // pose; the ordinary pose history resumes when the input is released.
            {
                let pose_number = current_entry(&runtime).pose.output().unwrap().number;
                let transition = current_entry(&runtime).modes.transition();
                let idle = |buttons| giants_game::player_input_channels::Commands {
                    axes: [0; 4],
                    buttons,
                };
                for held in 1..=4u64 {
                    runtime
                        .advance_delphi_motion(
                            idle(0x8000),
                            1. / 60.,
                            1.,
                            &mut scene,
                            &view,
                            &mut buffers,
                        )
                        .unwrap_or_else(|error| panic!("source forced view held={held}: {error}"));
                    check_forced_camera(&runtime, &scene);
                    let state = current_entry(&runtime);
                    assert_eq!(scene.camera_source, "delphi_source_forced_view");
                    assert!(state.camera.enabled);
                    assert!(state.camera.vertical_fov.is_some_and(|angle| angle > 0.));
                    // A forced invocation runs no pose and keeps the transition.
                    assert_eq!(state.pose.output().unwrap().number, pose_number);
                    assert_eq!(state.modes.transition(), transition);
                    let physical = runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .delphi_physical(owner)
                        .unwrap()
                        .number;
                    // The pre-world display of each frame reads the override
                    // before that frame's callback writes it.
                    assert!(
                        !state
                            .motion
                            .as_ref()
                            .unwrap()
                            .display
                            .gate(physical, state.camera.owner(), owner)
                            .unwrap()
                    );
                    assert_eq!(
                        runtime.delphi_audio_view(ticket),
                        Some(scene.validation_camera.as_ref().unwrap().view)
                    );
                }
                let clip = scene.validation_camera.as_ref().unwrap().clip_from_bevy();
                for (handle, expected) in [
                    (&view.buffer, clip),
                    (&view.source_buffer, crate::source_view::source_clip(clip)),
                ] {
                    let bevy::render::storage::ShaderBufferData::Initialized { data, .. } =
                        &buffers.get(handle).unwrap().data
                    else {
                        panic!("forced camera upload absent")
                    };
                    let expected: Vec<u8> = expected
                        .to_cols_array()
                        .into_iter()
                        .flat_map(f32::to_ne_bytes)
                        .collect();
                    assert_eq!(data.as_slice(), expected);
                }
                for _ in 0..2 {
                    runtime
                        .advance_delphi_motion(
                            idle(0),
                            1. / 60.,
                            1.,
                            &mut scene,
                            &view,
                            &mut buffers,
                        )
                        .unwrap();
                    check_target_camera(&runtime, &scene);
                    assert_eq!(scene.camera_source, "delphi_source_live");
                    let state = current_entry(&runtime);
                    assert!(!state.camera.enabled);
                    assert_eq!(state.camera.vertical_fov, None);
                }
                assert_eq!(
                    current_entry(&runtime).pose.output().unwrap().number,
                    pose_number + 2
                );
            }
            // Acquired local target publication and held turbo request. The
            // crosshair is the caller's aim point, on the idle publication's
            // axis; the request starts the dash only while the point is ready.
            // The fast-water variant ends inside water, where the request is the swim boost.
            if ticket == 1202 && !fast_water {
                let idle = |buttons| giants_game::player_input_channels::Commands {
                    axes: [0; 4],
                    buttons,
                };
                let position = |runtime: &Runtime| {
                    runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .get(owner)
                        .unwrap()
                        .construction_fields
                        .as_ref()
                        .unwrap()
                        .position
                };
                let reserve = |runtime: &Runtime| {
                    let actor = runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .get(owner)
                        .unwrap();
                    f32::from_le_bytes(
                        actor.seed.storage.data().unwrap()[0x28..0x2c]
                            .try_into()
                            .unwrap(),
                    )
                };
                let dashing = |runtime: &Runtime| {
                    runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .delphi_movement(owner)
                        .is_some_and(|movement| movement.sequence.is_some())
                };
                let camera = scene.validation_camera.as_ref().unwrap().clone();
                let clip = camera.clip_from_bevy();
                let _started = position(&runtime);
                let (mut shown, mut targeted, mut ready) = (0, 0, 0);
                let mut axis = 0f32;
                for _ in 0..8 {
                    runtime
                        .advance_delphi_motion(
                            idle(0),
                            1. / 60.,
                            1.,
                            &mut scene,
                            &view,
                            &mut buffers,
                        )
                        .unwrap();
                    if let Some(crosshair) = runtime.delphi_crosshair(ticket) {
                        let hom = clip
                            * Vec3::new(
                                crosshair.point[0],
                                crosshair.point[2],
                                -crosshair.point[1],
                            )
                            .extend(1.);
                        assert!(hom.w > 0., "crosshair behind the publication");
                        let offset = Vec2::new(hom.x / hom.w, hom.y / hom.w).abs().max_element();
                        axis = axis.max(offset);
                        shown += 1;
                        targeted += usize::from(crosshair.target);
                        ready += usize::from(crosshair.ready);
                    }
                }
                // Idle frames still carry the preceding motion; only the
                // crosshair's own values are asserted here.
                println!(
                    "source_delphi_crosshair frames=8 shown={shown} targeted={targeted} ready={ready} axis_offset={axis} reserve={} targeted_owner=false",
                    reserve(&runtime)
                );
                let (mut dashes, mut starts, mut releases, mut linked) = (0, 0, 0, 0);
                let mut travelled = 0f32;
                let mut lowest = reserve(&runtime);
                let mut previous = position(&runtime);
                let mut dash_frame = None;
                for step in 0..600 {
                    let was_ready = runtime.delphi_crosshair(ticket).is_some_and(|c| c.ready);
                    let was_dashing = dashing(&runtime);
                    runtime
                        .advance_delphi_motion(
                            idle(0x10),
                            1. / 60.,
                            1.,
                            &mut scene,
                            &view,
                            &mut buffers,
                        )
                        .unwrap_or_else(|error| panic!("source turbo step={step}: {error}"));
                    for event in runtime.take_delphi_sounds(ticket) {
                        match event {
                            crate::mission_audio::Event::ActorSound { sound: 0x33e, .. } => {
                                starts += 1
                            }
                            crate::mission_audio::Event::ActorSound { sound: 0x33c, .. } => {
                                releases += 1
                            }
                            _ => {}
                        }
                    }
                    let movement = runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .delphi_movement(owner)
                        .unwrap();
                    if was_ready && !was_dashing && dash_frame.is_none() {
                        assert!(
                            movement.sequence.is_some(),
                            "ready request did not start the dash"
                        );
                        dashes += 1;
                        dash_frame = Some(step);
                    }
                    if movement.sequence.is_some() && movement.active_target.is_some() {
                        linked += 1;
                    }
                    let now = position(&runtime);
                    travelled += Vec2::new(now[0] - previous[0], now[1] - previous[1]).length();
                    previous = now;
                    lowest = lowest.min(reserve(&runtime));
                }
                println!(
                    "source_delphi_turbo frames=600 dashes={dashes} dash_frame={dash_frame:?} starts={starts} releases={releases} linked_frames={linked} travelled={travelled} reserve_lowest={lowest} reserve_final={} dashing_final={}",
                    reserve(&runtime),
                    dashing(&runtime)
                );
                assert!(dashes >= 1, "no ready point started a surface dash");
            }
            // Refuse missing process, stale view and an actual unbound writer
            // before another physical prefix; retain failure without replay.
            let before = runtime
                .active
                .as_ref()
                .unwrap()
                .resident_states
                .delphi_physical(owner)
                .unwrap()
                .number;
            let detached_items = if ticket == 1201 {
                runtime.spell_access.take()
            } else {
                None
            };
            let detached_dialogs = if ticket == 1203 {
                let mut unobserved = crate::startup_configuration::Configuration::begin();
                let previous = runtime.dialogs.replace(unobserved.take_dialogs().unwrap());
                runtime
                    .active
                    .as_mut()
                    .unwrap()
                    .payload
                    .delphi_entry
                    .as_mut()
                    .unwrap()
                    .camera
                    .vertical_fov = Some(45.);
                previous
            } else {
                None
            };
            let expected_error = if ticket == 1201 {
                "actual process startup"
            } else if ticket == 1203 {
                "no observed UI owner"
            } else if ticket == 1204 {
                runtime
                    .spell_access
                    .as_mut()
                    .unwrap()
                    .require_unbound_writer("unported item command");
                "actual producer"
            } else {
                runtime
                    .active
                    .as_mut()
                    .unwrap()
                    .payload
                    .delphi_entry
                    .as_mut()
                    .unwrap()
                    .camera_stamp
                    .as_mut()
                    .unwrap()
                    .physical_number += 1;
                "stale"
            };
            for _ in 0..2 {
                let error = runtime
                    .advance_delphi_motion(
                        giants_game::player_input_channels::Commands {
                            axes: [0; 4],
                            buttons: 0,
                        },
                        1. / 60.,
                        1.,
                        &mut scene,
                        &view,
                        &mut buffers,
                    )
                    .unwrap_err();
                assert!(error.contains(expected_error), "{error}");
                assert_eq!(
                    runtime
                        .active
                        .as_ref()
                        .unwrap()
                        .resident_states
                        .delphi_physical(owner)
                        .unwrap()
                        .number,
                    before
                );
            }
            if let Some(items) = detached_items {
                runtime.spell_access = Some(items);
            }
            if let Some(dialogs) = detached_dialogs {
                let active = runtime.active.as_ref().unwrap();
                assert!(
                    active
                        .resident_states
                        .delphi_physical(owner)
                        .unwrap()
                        .failure
                        .is_some()
                );
                assert_eq!(
                    active
                        .payload
                        .delphi_entry
                        .as_ref()
                        .unwrap()
                        .camera
                        .vertical_fov,
                    Some(45.)
                );
                runtime.dialogs = Some(dialogs);
            }
            let mut queue = CommandQueue::default();
            clear(&mut runtime, &mut Commands::new(&mut queue, &ecs));
            queue.apply(&mut ecs);
            assert!(runtime.active.is_none());
            assert!(runtime.smoke_geometry.is_empty());
            assert_eq!(ecs.query::<Entity>().iter(&ecs).count(), baseline);
            let item_word = runtime.spell_access.as_ref().unwrap().word();
            if ticket == 1204 {
                assert!(item_word.is_err());
            } else {
                assert_eq!(item_word.unwrap(), expected_item_word);
            }
        }
    }
}
