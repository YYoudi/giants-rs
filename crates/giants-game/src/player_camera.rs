//! Ordered local normal-camera binding for the generic player and its Delphi
//! replacement. The caller must establish which acquired dispatcher branch it
//! runs: the direct-angle, ordinary-world branch without authored overrides,
//! shake or scaled input, or the forced branch that publishes the override's
//! selected authored view. Global initialization and ordinary player admission
//! remain separate. Reuses the confirmed `SetupCameraDataNormal` /
//! `chase_value_time` kernels and the probable `camera_get_curcamdef` selector
//! relationship; this binding establishes no additional prototype PS2 routine
//! identity. The forced branch and its publication have unknown prototype PS2
//! counterparts.
use crate::{
    camera_mode, camera_owner, camera_profile, camera_projection, camera_view, delphi_player,
    mecc_camera_update, player_shell,
    resident_states::{Id, Session},
};

/// Borrow the actual persistent owners; retyping must not replace these states.
/// Their initialization/reset provenance belongs to the enclosing lifecycle.
pub struct Components<'a> {
    pub modes: &'a mut camera_mode::State,
    pub owners: &'a mut camera_owner::State<Id>,
    pub pose: &'a mut mecc_camera_update::State,
    pub catalog: &'a camera_profile::ExecutableCatalog,
}
#[derive(Clone, Copy)]
pub struct Controls {
    pub seconds: f32,
    pub transition_input: bool,
    pub skip_floor: bool,
    /// Only the acquired negative-reference local branch is admitted here.
    pub reference: i32,
}
/// Inputs of the acquired forced branch of the camera dispatcher.
#[derive(Clone, Copy)]
pub struct Forced {
    /// Authored view retained by the override, before the renderer conversion.
    pub view: [f32; 16],
    /// Lens written together with that view. `None` keeps the selected
    /// profile's lens; a value replaces it without consuming the transition.
    pub override_fov: Option<f32>,
}
/// Required consumers. A completed CPU matrix is not device publication.
pub trait Sink {
    /// Read current viewport/depth caches on every submission. The preceding
    /// view may have changed them before type activation or the next frame.
    fn projection_parameters(&mut self) -> Result<camera_projection::Parameters, String>;
    fn projection(&mut self, output: camera_projection::Output) -> Result<(), String>;
    fn view(&mut self, owner: Id, output: &mecc_camera_update::Output) -> Result<(), String>;
    /// Publish the converted forced view and its viewport components after
    /// this invocation's projection. It has no pose, chase or floor work.
    fn forced_view(&mut self, owner: Id, output: &camera_view::Output) -> Result<(), String>;
}
/// Move-only camera phase ownership retained when a caller reborrows its world
/// and renderer on another frame. This does not reset the shared chase state.
#[derive(Default)]
pub struct Sequence {
    last_view_owner: Option<Id>,
    activated: Option<Id>,
    projection: Option<camera_projection::Output>,
    failure: Option<String>,
}
pub struct Normal<'a, W, S> {
    parts: Components<'a>,
    world: &'a mut W,
    sink: &'a mut S,
    controls: Controls,
    sequence: Sequence,
}
impl<'a, W: mecc_camera_update::World, S: Sink> Normal<'a, W, S> {
    pub fn new(
        parts: Components<'a>,
        world: &'a mut W,
        sink: &'a mut S,
        controls: Controls,
    ) -> Self {
        Self {
            parts,
            world,
            sink,
            controls,
            sequence: Sequence::default(),
        }
    }
    /// Resume the same phase ownership with the same persistent components.
    pub fn resume(
        parts: Components<'a>,
        world: &'a mut W,
        sink: &'a mut S,
        controls: Controls,
        sequence: Sequence,
    ) -> Self {
        Self {
            parts,
            world,
            sink,
            controls,
            sequence,
        }
    }
    pub fn into_sequence(self) -> Sequence {
        self.sequence
    }
    pub fn set_controls(&mut self, controls: Controls) {
        self.controls = controls;
    }
    pub fn failure(&self) -> Option<&str> {
        self.sequence.failure.as_deref()
    }
    /// Retained even when the required sink or a later world service fails.
    pub fn projection(&self) -> Option<&camera_projection::Output> {
        self.sequence.projection.as_ref()
    }
    pub fn output(&self) -> Option<&mecc_camera_update::Output> {
        self.parts.pose.output()
    }
    /// Identity of the last successfully consumed view, including after a later
    /// failure. The caller must retain the ticket/lifetime and failure checks.
    pub fn view_owner(&self) -> Option<Id> {
        self.sequence.last_view_owner
    }
    fn check(&self) -> Result<(), String> {
        if self.sequence.failure.is_some()
            || self.parts.modes.failure().is_some()
            || self.parts.pose.failure().is_some()
        {
            return Err("normal player camera is quarantined".into());
        }
        if self.controls.reference >= 0 {
            return Err("normal player camera requires its negative-reference branch".into());
        }
        Ok(())
    }
    fn retain<T>(&mut self, result: Result<T, String>) -> Result<T, String> {
        if let Err(error) = &result {
            self.sequence.failure = Some(error.clone());
        }
        result
    }
    fn fields<'s>(
        &self,
        session: &'s Session,
        owner: Id,
    ) -> Result<&'s crate::actor_fields::Fields, String> {
        let actor = session
            .get(owner)
            .ok_or("normal camera actor absent or foreign")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("normal camera fields absent")?;
        if !matches!((actor.class, actor.seed.storage.state()), (0, 7) | (3, 3))
            || fields.dispatch_context != 1
            || fields.object_flags & 0x8000 != 0
            || crate::camera_profile::World::parent(session, owner)?.is_some()
        {
            return Err("normal camera requires its local generic/Delphi owner".into());
        }
        if actor.class == 0 {
            session.check_player_shell(owner)?;
        }
        Ok(fields)
    }
    /// Run a following normal camera invocation on these same persistent states.
    /// Real floor/mesh providers and projection/view consumers are mandatory.
    pub fn advance(&mut self, session: &mut Session, controlled: Id) -> Result<(), String> {
        self.check()?;
        let result = self.advance_inner(session, controlled);
        self.retain(result)
    }
    /// Run the acquired forced branch for one camera invocation: owner
    /// selection, profile query, lens, then the selected authored view instead
    /// of a pose. The caller has established a forced override with a selected
    /// matrix and no pending camera reset. The forced owner/vector route, the
    /// unacquired special-camera flag, shake and device publication are excluded.
    pub fn advance_forced(
        &mut self,
        session: &mut Session,
        controlled: Id,
        forced: Forced,
    ) -> Result<camera_view::Output, String> {
        self.check()?;
        let result = self.forced_inner(session, controlled, forced);
        self.retain(result)
    }
    /// Owner selection and profile query shared by the acquired branches.
    fn select_profile(
        &mut self,
        session: &mut Session,
        controlled: Id,
    ) -> Result<camera_profile::Record, String> {
        self.parts.owners.select_from_session(
            session,
            camera_owner::Input {
                controlled: Some(controlled),
                reference: self.controls.reference,
                override_enabled: 0,
                override_owner: None,
            },
            &mut |_, _, _| Err("normal camera reference provider outside acquired branch".into()),
        )?;
        let selected = camera_profile::from_session(
            session,
            self.parts.owners,
            self.parts.modes,
            Some(controlled),
            false,
        )?;
        self.parts.catalog.record(selected)
    }
    /// Lens, then its projection. A completed lens survives a later refusal.
    /// The forced word selects the release branch and withholds input scale in
    /// the acquired lens, so that branch passes no transition input.
    fn project(
        &mut self,
        session: &Session,
        controlled: Id,
        profile_fov: f32,
        override_fov: Option<f32>,
        transition_input: bool,
    ) -> Result<(), String> {
        let fov = self.parts.modes.advance_lens(crate::camera_lens::Input {
            profile_fov,
            override_fov,
            seconds: self.controls.seconds,
            inhibited: false,
            transition_input,
            scaled_input: false,
            mode: self.parts.modes.mode() as i32,
            profile_index: self.parts.modes.view(),
            selected_kind: Some(
                session
                    .get(controlled)
                    .ok_or("normal camera actor absent or foreign")?
                    .seed
                    .storage
                    .state() as i32,
            ),
            input_scale: 1.,
        })?;
        let projection = camera_projection::build(fov, self.sink.projection_parameters()?)
            .map_err(str::to_owned)?;
        self.sequence.projection = Some(projection);
        self.sink.projection(projection)
    }
    fn forced_inner(
        &mut self,
        session: &mut Session,
        controlled: Id,
        forced: Forced,
    ) -> Result<camera_view::Output, String> {
        let record = self.select_profile(session, controlled)?;
        self.project(
            session,
            controlled,
            record.camera.vertical_fov,
            forced.override_fov,
            false,
        )?;
        // Measured PC profile, as for the ordinary view and the App's queries.
        let output =
            camera_view::from_authored(forced.view, crate::arithmetic::Precision::Double53)?;
        self.sink.forced_view(controlled, &output)?;
        self.sequence.last_view_owner = Some(controlled);
        Ok(output)
    }
    fn advance_inner(&mut self, session: &mut Session, controlled: Id) -> Result<(), String> {
        let fields = self.fields(session, controlled)?;
        let class = fields.class;
        if self.parts.modes.mode() != 0
            || self.parts.modes.view() != 0
            || (class == 3
                && (self.sequence.activated != Some(controlled)
                    || session.delphi_special(controlled).is_none()
                    || fields.configuration[14] & 1 == 0))
        {
            return Err(
                "normal camera requires its acquired mode and ordered type projection".into(),
            );
        }
        let record = self.select_profile(session, controlled)?;
        self.project(
            session,
            controlled,
            record.camera.vertical_fov,
            None,
            self.controls.transition_input,
        )?;
        let fields = self.fields(session, controlled)?;
        let number = self
            .parts
            .pose
            .output()
            .map_or(Some(1), |v| v.number.checked_add(1))
            .ok_or("normal camera invocation exhausted")?;
        let input = mecc_camera_update::Input {
            number,
            position: fields.position,
            yaw: fields.angles[0],
            pitch: session.camera_look_angle(controlled)?,
            look_height: f32::from_bits(fields.configuration[22]),
            scale: fields.scale,
            skip_floor: self.controls.skip_floor || fields.object_flags & 0x10 != 0,
            seconds: self.controls.seconds,
            profile: record.camera,
        };
        let flags = fields.control_flags;
        let output = if class == 3 {
            if let Some(physical) = session.delphi_physical(controlled) {
                self.parts.pose.advance_delphi_third_person_with_subject(
                    input,
                    flags,
                    crate::delphi_camera_floor::Subject {
                        personality: fields.configuration[14],
                        damage: physical.accumulated_damage,
                        maximum_damage: f32::from_bits(fields.configuration[12]),
                    },
                    self.world,
                )?
            } else {
                self.parts
                    .pose
                    .advance_delphi_third_person(input, flags, self.world)?
            }
        } else {
            self.parts.pose.advance(input, self.world)?
        };
        self.sink.view(controlled, &output)?;
        self.sequence.last_view_owner = Some(controlled);
        Ok(())
    }
}
impl<W: mecc_camera_update::World, S: Sink> player_shell::Camera for Normal<'_, W, S> {
    fn change_view(
        &mut self,
        session: &mut Session,
        controlled: Id,
        request: i32,
    ) -> Result<(), String> {
        self.check()?;
        let result = session.change_camera_mode(
            self.parts.modes,
            self.parts.owners,
            camera_mode::Command {
                request,
                extended: false,
                controlled: Some(controlled),
                scaled_input: false,
            },
            self.parts.catalog,
            &mut |fov| {
                let output = camera_projection::build(fov, self.sink.projection_parameters()?)
                    .map_err(str::to_owned)?;
                self.sequence.projection = Some(output);
                self.sink.projection(output)
            },
        );
        self.retain(result)
    }
    fn update_camera(&mut self, session: &mut Session, controlled: Id) -> Result<(), String> {
        self.advance(session, controlled)
    }
}
impl<W: mecc_camera_update::World, S: Sink> delphi_player::ProjectionReset for Normal<'_, W, S> {
    fn reset_projection(&mut self, session: &Session, controlled: Id) -> Result<(), String> {
        self.check()?;
        let result = (|| {
            self.fields(session, controlled)?;
            if session.get(controlled).unwrap().class != 3
                || self.sequence.last_view_owner != Some(controlled)
                || self.sequence.activated.is_some()
                || self.parts.owners.owner_from_session(session)? != Some(controlled)
            {
                return Err(
                    "type projection requires the same completed generic camera owner".into(),
                );
            }
            struct Reset<'a, S> {
                session: &'a Session,
                controlled: Id,
                owner: Id,
                catalog: &'a camera_profile::ExecutableCatalog,
                retained: &'a mut Option<camera_projection::Output>,
                sink: &'a mut S,
            }
            impl<S: Sink> camera_mode::Services<()> for Reset<'_, S> {
                fn profile(&mut self, _: u32, view: u32) -> Result<camera_mode::Profile, String> {
                    camera_profile::select(
                        camera_profile::Input {
                            owner: Some(self.owner),
                            controlled: Some(self.controlled),
                            view,
                            scaled_input: false,
                        },
                        self.session,
                    )?
                    .resolve(self.catalog)
                }
                fn scale(&mut self, _: (), _: f32) -> Result<(), String> {
                    Err("type projection cannot write owner look".into())
                }
                fn projection(&mut self, fov: f32) -> Result<(), String> {
                    let output = camera_projection::build(fov, self.sink.projection_parameters()?)
                        .map_err(str::to_owned)?;
                    *self.retained = Some(output);
                    self.sink.projection(output)
                }
            }
            self.parts.modes.reset_projection(&mut Reset {
                session,
                controlled,
                owner: controlled,
                catalog: self.parts.catalog,
                retained: &mut self.sequence.projection,
                sink: self.sink,
            })?;
            self.sequence.activated = Some(controlled);
            Ok(())
        })();
        self.retain(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reborrow<W: mecc_camera_update::World, S: Sink>(
        camera: Normal<'_, W, S>,
    ) -> Normal<'_, W, S> {
        let Normal {
            parts,
            world,
            sink,
            controls,
            sequence,
        } = camera;
        Normal::resume(parts, world, sink, controls, sequence)
    }
    struct World {
        fail_height: bool,
        height_calls: usize,
        clip_calls: usize,
    }
    impl mecc_camera_update::World for World {
        fn height(&mut self, _: [f32; 2]) -> Result<f32, String> {
            self.height_calls += 1;
            if self.fail_height {
                Err("supplied terrain failure".into())
            } else {
                Ok(0.)
            }
        }
        fn clip(&mut self, _: &mut [f32; 3], _: [f32; 3]) -> Result<(), String> {
            self.clip_calls += 1;
            Ok(()) // Explicit empty-mesh component fixture.
        }
    }
    struct Capture {
        owner: Id,
        parameters: camera_projection::Parameters,
        projections: Vec<camera_projection::Output>,
        views: Vec<mecc_camera_update::Output>,
        forced: Vec<camera_view::Output>,
        parameter_reads: Vec<camera_projection::Parameters>,
        fail_projection: Option<usize>,
        fail_view: bool,
        fail_forced_view: bool,
    }
    impl Capture {
        fn new(owner: Id, parameters: camera_projection::Parameters) -> Self {
            Self {
                owner,
                parameters,
                projections: Vec::new(),
                views: Vec::new(),
                forced: Vec::new(),
                parameter_reads: Vec::new(),
                fail_projection: None,
                fail_view: false,
                fail_forced_view: false,
            }
        }
    }
    impl Sink for Capture {
        fn projection_parameters(&mut self) -> Result<camera_projection::Parameters, String> {
            self.parameter_reads.push(self.parameters);
            Ok(self.parameters)
        }
        fn projection(&mut self, output: camera_projection::Output) -> Result<(), String> {
            self.projections.push(output);
            if self.fail_projection == Some(self.projections.len()) {
                Err("supplied projection transport failure".into())
            } else {
                Ok(())
            }
        }
        fn view(&mut self, owner: Id, output: &mecc_camera_update::Output) -> Result<(), String> {
            assert_eq!(owner, self.owner);
            self.views.push(output.clone());
            self.parameters.depth_reference = output.viewport_origin;
            self.parameters.depth_axis = output.viewport_forward;
            if self.fail_view {
                Err("supplied view transport failure".into())
            } else {
                Ok(())
            }
        }
        fn forced_view(&mut self, owner: Id, output: &camera_view::Output) -> Result<(), String> {
            assert_eq!(owner, self.owner);
            self.forced.push(*output);
            self.parameters.depth_reference = output.origin;
            self.parameters.depth_axis = output.axes[2];
            if self.fail_forced_view {
                Err("supplied forced-view transport failure".into())
            } else {
                Ok(())
            }
        }
    }
    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT/EXECUTABLE; real source resources with supplied normal context, pose, clock, flat/empty world and matrix sinks; no ordinary input/GPU"]
    fn source_delphi_camera_keeps_generic_owner_history_and_live_projection_caches() {
        let root = std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap());
        let executable =
            std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_EXECUTABLE").unwrap());
        let resources =
            crate::scene_resources::SceneResources::load(&root, "w_Rstory1.bin", "English")
                .unwrap();
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let weapons = giants_formats::weapons::parse_with_profile(
            &std::fs::read(root.join("Bin/weapondefs.bin")).unwrap(),
            giants_formats::weapons::Profile::Debug,
        )
        .unwrap();
        let factory = crate::delphi_special::Factory::load(&resources, &globals, &weapons).unwrap();
        let shell = player_shell::Factory::load(&resources).unwrap();
        let catalog = camera_profile::ExecutableCatalog::read(&executable).unwrap();
        let declared_world = giants_formats::world::parse_world(
            &std::fs::read(root.join("Bin/w_Rstory1.bin")).unwrap(),
        )
        .unwrap();
        for case in 0..5 {
            let mut session = Session::new(3540 + case);
            let mut entry = shell.construct(&mut session).unwrap();
            let owner = entry.owner();
            let mut modes = camera_mode::State::new(0, 1, 0.75).unwrap();
            let mut owners = camera_owner::State::new(None, 0);
            // Supplied acquired fresh-pose-cache boundary; the enclosing global
            // reset/initialization writer is not provided by this fixture.
            let mut pose = mecc_camera_update::State::default();
            let mut world = World {
                fail_height: case == 3,
                height_calls: 0,
                clip_calls: 0,
            };
            let mut sink = Capture::new(
                owner,
                camera_projection::Parameters {
                    aspect: None,
                    viewport: [960., 540.],
                    near: 1.,
                    far: 10_000.,
                    limit_far: true,
                    depth_reference: [0.; 3],
                    depth_axis: [0.; 3],
                },
            );
            sink.fail_projection = (case == 1).then_some(3);
            sink.fail_view = case == 2;
            {
                let mut camera = Normal::new(
                    Components {
                        modes: &mut modes,
                        owners: &mut owners,
                        pose: &mut pose,
                        catalog: &catalog,
                    },
                    &mut world,
                    &mut sink,
                    Controls {
                        seconds: 1. / 60.,
                        transition_input: false,
                        skip_floor: false,
                        reference: -1,
                    },
                );
                let entered = if case == 4 {
                    entry.initialize_declared_world_pose(&mut session, &declared_world, &mut camera)
                } else {
                    entry.initialize(
                        &mut session,
                        player_shell::WorldPose {
                            position: [7., 8., 9.],
                            heading: 32.,
                        },
                        &mut camera,
                    )
                };
                let mut camera = reborrow(camera);
                if matches!(case, 2 | 3) {
                    assert!(entered.is_err());
                    assert_eq!(entry.checkpoint(), player_shell::Checkpoint::PoseApplied);
                    assert!(camera.projection().is_some());
                    assert!(camera.failure().is_some());
                    assert_eq!(camera.output().is_some(), case == 2);
                    assert!(camera.advance(&mut session, owner).is_err());
                    assert!(
                        entry
                            .initialize(
                                &mut session,
                                player_shell::WorldPose {
                                    position: [7., 8., 9.],
                                    heading: 32.,
                                },
                                &mut camera
                            )
                            .is_err()
                    );
                } else {
                    entered.unwrap();
                    assert_eq!(entry.checkpoint(), player_shell::Checkpoint::CameraApplied);
                    let generic = camera.output().unwrap().clone();
                    assert_eq!(generic.number, 1);
                    assert_eq!(camera.view_owner(), Some(owner));
                    let attempt = factory.retype_player_shell_with_projection(
                        &mut session,
                        owner,
                        crate::animation_channels::Blending::Disabled,
                        &mut camera,
                    );
                    assert_eq!(attempt.owner, Some(owner));
                    let mut camera = reborrow(camera);
                    if case == 1 {
                        assert_eq!(attempt.projection, delphi_player::ProjectionStatus::Failed);
                        assert!(
                            attempt
                                .result
                                .unwrap_err()
                                .contains("projection transport failure")
                        );
                        assert!(session.delphi_special(owner).is_none());
                        assert!(camera.failure().is_some());
                        assert_eq!(camera.output().unwrap().number, 1);
                        assert!(camera.advance(&mut session, owner).is_err());
                    } else {
                        let initialized = attempt.result.unwrap();
                        assert_eq!(initialized.owner, owner);
                        assert!(!initialized.camera_projection_reset_required);
                        assert_eq!(camera.output().unwrap().number, 1);
                        camera.advance(&mut session, owner).unwrap();
                        let next = camera.output().unwrap();
                        assert_eq!(next.number, 2);
                        let selected = camera_profile::from_session(
                            &session,
                            camera.parts.owners,
                            camera.parts.modes,
                            Some(owner),
                            false,
                        )
                        .unwrap();
                        let target = catalog.record(selected).unwrap().camera.distance;
                        assert_ne!(generic.chase[0], target);
                        assert_ne!(
                            next.chase[0], target,
                            "the generic chase must not reset on retype"
                        );
                        assert!(camera.failure().is_none());
                        let counts = session.counts();
                        assert!(
                            factory
                                .retype_player_shell_with_projection(
                                    &mut session,
                                    owner,
                                    crate::animation_channels::Blending::Disabled,
                                    &mut camera,
                                )
                                .result
                                .is_err()
                        );
                        assert_eq!(session.counts(), counts);
                        assert_eq!(camera.output().unwrap().number, 2);
                        session.clear();
                        assert!(camera.advance(&mut session, owner).is_err());
                        assert_eq!(camera.output().unwrap().number, 2);
                    }
                }
            }
            assert_eq!(owners.owner(), Some(owner));
            assert_eq!(
                sink.projections.len(),
                if matches!(case, 0 | 1 | 4) {
                    if case == 1 { 3 } else { 4 }
                } else {
                    2
                }
            );
            assert_eq!(sink.parameter_reads.len(), sink.projections.len());
            if matches!(case, 0 | 1 | 4) {
                assert_eq!(
                    sink.parameter_reads[2].depth_reference,
                    sink.views[0].viewport_origin
                );
                assert_eq!(
                    sink.parameter_reads[2].depth_axis,
                    sink.views[0].viewport_forward
                );
            }
            assert_eq!(
                sink.views.len(),
                match case {
                    0 | 4 => 2,
                    1 | 2 => 1,
                    _ => 0,
                }
            );
            assert!(world.height_calls > 0);
            session.clear();
            assert!(session.get(owner).is_none());
            let fresh = shell.construct(&mut session).unwrap();
            assert_ne!(fresh.owner(), owner);
        }
    }

    fn source() -> (
        player_shell::Factory,
        crate::delphi_special::Factory,
        camera_profile::ExecutableCatalog,
    ) {
        let root = std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap());
        let executable =
            std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_EXECUTABLE").unwrap());
        let resources =
            crate::scene_resources::SceneResources::load(&root, "w_Rstory1.bin", "English")
                .unwrap();
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let weapons = giants_formats::weapons::parse_with_profile(
            &std::fs::read(root.join("Bin/weapondefs.bin")).unwrap(),
            giants_formats::weapons::Profile::Debug,
        )
        .unwrap();
        (
            player_shell::Factory::load(&resources).unwrap(),
            crate::delphi_special::Factory::load(&resources, &globals, &weapons).unwrap(),
            camera_profile::ExecutableCatalog::read(&executable).unwrap(),
        )
    }
    /// Generic shell entry, the acquired Delphi type projection and one ordinary
    /// camera invocation. Real source data, flat/empty world and recording sinks;
    /// no ordinary input or GPU.
    fn entered_delphi(
        shell: &player_shell::Factory,
        factory: &crate::delphi_special::Factory,
        catalog: &camera_profile::ExecutableCatalog,
        ticket: u64,
    ) -> (
        Session,
        Id,
        camera_mode::State,
        camera_owner::State<Id>,
        mecc_camera_update::State,
        Sequence,
    ) {
        let mut session = Session::new(ticket);
        let mut entry = shell.construct(&mut session).unwrap();
        let owner = entry.owner();
        let mut modes = camera_mode::State::new(0, 1, 0.).unwrap();
        let mut owners = camera_owner::State::new(None, 0);
        // Supplied fresh-pose-cache boundary, as in the ordinary control above.
        let mut pose = mecc_camera_update::State::default();
        let sequence = {
            let mut world = World {
                fail_height: false,
                height_calls: 0,
                clip_calls: 0,
            };
            let mut sink = Capture::new(owner, supplied_parameters());
            let mut camera = Normal::new(
                Components {
                    modes: &mut modes,
                    owners: &mut owners,
                    pose: &mut pose,
                    catalog,
                },
                &mut world,
                &mut sink,
                Controls {
                    seconds: 1. / 60.,
                    transition_input: false,
                    skip_floor: false,
                    reference: -1,
                },
            );
            entry
                .initialize(
                    &mut session,
                    player_shell::WorldPose {
                        position: [7., 8., 9.],
                        heading: 32.,
                    },
                    &mut camera,
                )
                .unwrap();
            let mut camera = reborrow(camera);
            let attempt = factory.retype_player_shell_with_projection(
                &mut session,
                owner,
                crate::animation_channels::Blending::Disabled,
                &mut camera,
            );
            attempt.result.unwrap();
            let mut camera = reborrow(camera);
            camera.advance(&mut session, owner).unwrap();
            camera.into_sequence()
        };
        (session, owner, modes, owners, pose, sequence)
    }
    fn supplied_parameters() -> camera_projection::Parameters {
        camera_projection::Parameters {
            aspect: None,
            viewport: [960., 540.],
            near: 1.,
            far: 10_000.,
            limit_far: true,
            depth_reference: [0.; 3],
            depth_axis: [0.; 3],
        }
    }
    #[test]
    #[ignore = "Requires GIANTS_CAMERA_FORCED_CONTROL, GIANTS_DELPHI_ROOT and GIANTS_DELPHI_EXECUTABLE; complete original PC dispatcher, lens, projection and forced-view bodies over a recording device boundary; no original renderer, input or fidelity claim"]
    fn original_pc_forced_dispatcher_matches_the_rust_forced_publication() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_CAMERA_FORCED_CONTROL").unwrap())
                .unwrap();
        let (shell, factory, catalog) = source();
        let (mut session, owner, _, _, _, _) = entered_delphi(&shell, &factory, &catalog, 3560);
        let mut count = 0;
        for line in text.lines() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|word| u32::from_str_radix(word, 16).unwrap())
                .collect();
            assert_eq!(w.len(), 83, "case {count}");
            let (forced, mode, status) = (w[0], w[1], w[2]);
            let float = |at: usize| f32::from_bits(w[at]);
            // Observed dispatcher route. The ordinary camera runs only while
            // unforced outside the alternate mode; otherwise a selected matrix
            // is published, and the remaining owner/vector route is separate.
            let route = if forced == 0 && mode == 0 {
                0
            } else if status != 0 {
                1
            } else {
                2
            };
            assert_eq!(w[35], route, "case {count}");
            let admitted = crate::camera_override::State::<Id> {
                enabled: forced != 0,
                reference_status: status,
                retained_view: Some(crate::procedural_aim::Matrix {
                    flags: 0,
                    values: std::array::from_fn(|i| float(19 + i)),
                }),
                ..Default::default()
            }
            .active_view();
            let mut modes = camera_mode::State::new(mode, 0, float(4)).unwrap();
            let mut owners = camera_owner::State::new(Some(owner), status);
            let mut pose = mecc_camera_update::State::default();
            let mut world = World {
                fail_height: false,
                height_calls: 0,
                clip_calls: 0,
            };
            let mut sink = Capture::new(
                owner,
                camera_projection::Parameters {
                    aspect: None,
                    viewport: [float(9), float(10)],
                    near: float(11),
                    far: float(12),
                    limit_far: true,
                    depth_reference: [float(13), float(14), float(15)],
                    depth_axis: [float(16), float(17), float(18)],
                },
            );
            let mut camera = Normal::new(
                Components {
                    modes: &mut modes,
                    owners: &mut owners,
                    pose: &mut pose,
                    catalog: &catalog,
                },
                &mut world,
                &mut sink,
                Controls {
                    seconds: float(5),
                    transition_input: w[6] != 0,
                    skip_floor: false,
                    reference: -1,
                },
            );
            if forced != 0 {
                // Only a forced override with a selected matrix reaches the
                // forced publication; its owner/vector route stays unbound.
                if status == 0 {
                    assert!(admitted.is_err(), "case {count}");
                } else {
                    let output = camera
                        .advance_forced(
                            &mut session,
                            owner,
                            Forced {
                                view: admitted.unwrap().unwrap().values,
                                // A zero override word selects the profile lens.
                                override_fov: (float(3) != 0.).then_some(float(3)),
                            },
                        )
                        .unwrap();
                    assert_eq!(camera.view_owner(), Some(owner));
                    assert!(camera.output().is_none());
                    // This binding excludes scaled input; the profile lens of
                    // a scaled original invocation belongs to another binding.
                    if w[7] == 0 {
                        let projection = &sink.projections[0];
                        let actual: Vec<u32> = projection
                            .matrix
                            .iter()
                            .map(|value| value.to_bits())
                            .chain([
                                projection.vertical_fov.to_bits(),
                                projection.aspect.to_bits(),
                                modes.transition().to_bits(),
                            ])
                            .collect();
                        assert_eq!(actual, w[36..55], "case {count}");
                    }
                    let published: Vec<u32> = output
                        .view
                        .iter()
                        .chain(&output.origin)
                        .chain(output.axes.iter().flatten())
                        .map(|value| value.to_bits())
                        .collect();
                    assert_eq!(published, w[55..83], "case {count}");
                    assert_eq!(sink.forced.len(), 1, "case {count}");
                    assert_eq!(
                        (sink.views.len(), world.height_calls, world.clip_calls),
                        (0, 0, 0)
                    );
                }
            } else {
                assert!(admitted.unwrap().is_none(), "case {count}");
                // The unforced publication of an alternate mode is outside this
                // binding; its ordinary camera refuses that mode.
                if mode != 0 {
                    assert!(
                        camera
                            .advance(&mut session, owner)
                            .unwrap_err()
                            .contains("acquired mode"),
                        "case {count}"
                    );
                }
            }
            count += 1;
        }
        assert_eq!(count, 256);
    }
    /// One camera phase over the persistent components, recording sinks and
    /// the caller's retained sequence.
    fn phase<'a>(
        modes: &'a mut camera_mode::State,
        owners: &'a mut camera_owner::State<Id>,
        pose: &'a mut mecc_camera_update::State,
        catalog: &'a camera_profile::ExecutableCatalog,
        world: &'a mut World,
        sink: &'a mut Capture,
        sequence: Sequence,
    ) -> Normal<'a, World, Capture> {
        Normal::resume(
            Components {
                modes,
                owners,
                pose,
                catalog,
            },
            world,
            sink,
            Controls {
                seconds: 1. / 60.,
                transition_input: false,
                skip_floor: false,
                reference: -1,
            },
            sequence,
        )
    }
    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT/EXECUTABLE; real entered Delphi owner, supplied authored views, lens, clock, empty world and recording sinks; no ordinary input, GPU or authored-reference producer claim"]
    fn source_delphi_forced_view_publishes_its_lens_and_keeps_the_ordinary_pose() {
        let (shell, factory, catalog) = source();
        let (mut session, owner, mut modes, mut owners, mut pose, mut sequence) =
            entered_delphi(&shell, &factory, &catalog, 3561);
        let before = pose.output().unwrap().clone();
        // Right, up and back columns with the inverse rigid translation row.
        let authored = [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., -1., 0., -10., 0., 0., 1.,
        ];
        let mut world = World {
            fail_height: false,
            height_calls: 0,
            clip_calls: 0,
        };
        let mut sink = Capture::new(owner, supplied_parameters());
        let transition = modes.transition();
        {
            let mut camera = phase(
                &mut modes,
                &mut owners,
                &mut pose,
                &catalog,
                &mut world,
                &mut sink,
                sequence,
            );
            // The entered owner keeps its ordinary pose history.
            assert_eq!(camera.output().unwrap().number, before.number);
            camera
                .advance_forced(
                    &mut session,
                    owner,
                    Forced {
                        view: authored,
                        override_fov: Some(44.),
                    },
                )
                .unwrap();
            assert_eq!(camera.view_owner(), Some(owner));
            sequence = camera.into_sequence();
        }
        assert_eq!(sink.forced.len(), 1);
        assert_eq!(sink.forced[0].origin, [10., 0., 0.]);
        assert_eq!(
            sink.forced[0].axes,
            [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]
        );
        assert_eq!(sink.projections.last().unwrap().vertical_fov, 44.);
        // The authored lens replaces the profile lens without consuming the
        // transition.
        assert_eq!(modes.transition(), transition);
        {
            let mut camera = phase(
                &mut modes,
                &mut owners,
                &mut pose,
                &catalog,
                &mut world,
                &mut sink,
                sequence,
            );
            camera
                .advance_forced(
                    &mut session,
                    owner,
                    Forced {
                        view: authored,
                        override_fov: None,
                    },
                )
                .unwrap();
            sequence = camera.into_sequence();
        }
        // Without an authored lens, the selected profile's lens is published.
        let record = catalog
            .record(
                camera_profile::from_session(&session, &owners, &modes, Some(owner), false)
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(
            sink.projections.last().unwrap().vertical_fov,
            record.camera.vertical_fov
        );
        assert_eq!(sink.forced.len(), 2);
        // No pose, chase, floor or mesh work belongs to a forced invocation.
        assert_eq!(
            (sink.views.len(), world.height_calls, world.clip_calls),
            (0, 0, 0)
        );
        assert_eq!(pose.output().unwrap().number, before.number);
        assert_eq!(pose.output().unwrap().chase, before.chase);
        {
            // A following ordinary invocation resumes the same pose history.
            let mut camera = phase(
                &mut modes,
                &mut owners,
                &mut pose,
                &catalog,
                &mut world,
                &mut sink,
                sequence,
            );
            camera.advance(&mut session, owner).unwrap();
            assert_eq!(camera.output().unwrap().number, before.number + 1);
        }
        assert_eq!(sink.views.len(), 1);
        let mut published = sink.projections.len();
        {
            // An unusable authored lens refuses before any publication of that
            // invocation and quarantines the phase, as the ordinary view does.
            let mut camera = phase(
                &mut modes,
                &mut owners,
                &mut pose,
                &catalog,
                &mut world,
                &mut sink,
                Sequence::default(),
            );
            assert!(
                camera
                    .advance_forced(
                        &mut session,
                        owner,
                        Forced {
                            view: authored,
                            override_fov: Some(200.),
                        }
                    )
                    .unwrap_err()
                    .contains("override outside acquired projection profile")
            );
            assert!(camera.failure().is_some());
            assert!(
                camera
                    .advance_forced(
                        &mut session,
                        owner,
                        Forced {
                            view: authored,
                            override_fov: None,
                        }
                    )
                    .is_err()
            );
            assert!(camera.advance(&mut session, owner).is_err());
            assert_eq!(camera.output().unwrap().number, before.number + 1);
        }
        assert_eq!(sink.projections.len(), published);
        // The lens and projection finish before the view consumer fails.
        sink.fail_forced_view = true;
        {
            let mut camera = phase(
                &mut modes,
                &mut owners,
                &mut pose,
                &catalog,
                &mut world,
                &mut sink,
                Sequence::default(),
            );
            assert!(
                camera
                    .advance_forced(
                        &mut session,
                        owner,
                        Forced {
                            view: authored,
                            override_fov: None,
                        }
                    )
                    .unwrap_err()
                    .contains("forced-view transport failure")
            );
            assert!(camera.failure().is_some());
        }
        sink.fail_forced_view = false;
        published += 1;
        assert_eq!(sink.projections.len(), published);
        // The consumer recorded the submitted view before its transport failed.
        assert_eq!(sink.forced.len(), 3);
        {
            // A nonfinite authored word refuses its own publication.
            let mut camera = phase(
                &mut modes,
                &mut owners,
                &mut pose,
                &catalog,
                &mut world,
                &mut sink,
                Sequence::default(),
            );
            let mut invalid = authored;
            invalid[7] = f32::NAN;
            assert!(
                camera
                    .advance_forced(
                        &mut session,
                        owner,
                        Forced {
                            view: invalid,
                            override_fov: None,
                        }
                    )
                    .is_err()
            );
            assert!(camera.failure().is_some());
        }
        published += 1;
        assert_eq!(sink.projections.len(), published);
        assert_eq!(sink.forced.len(), 3);
        assert_eq!(sink.views.len(), 1);
        assert_eq!(owners.owner(), Some(owner));
    }
}
