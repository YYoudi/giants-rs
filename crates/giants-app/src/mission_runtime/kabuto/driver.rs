//! Ordered source driver for the ordinary mission's existing Kabuto owner.
//! Explicit missing services quarantine the cycle; they never earn history.
use super::{Camera, services, world::World};
use giants_game::{
    actor_animation_phase,
    animation_channels::Blending,
    animation_epoch::Stamp,
    attached_effect_context,
    audio_parameters::Random,
    instances::Plan,
    kabuto_action_policy, kabuto_action_select,
    kabuto_auxiliary::ExtraFactory,
    kabuto_geometry_mode::NotificationContext,
    kabuto_initial::Factory,
    kabuto_primary_tail::CameraRanges,
    kabuto_widgets,
    object_time_precision::Area,
    player_body,
    resident_states::{Id, Session},
};

pub(super) struct Driver {
    number: u64,
    failure: Option<String>,
    contexts: attached_effect_context::Pool<Id>,
    extra: ExtraFactory,
    pub widgets: kabuto_widgets::State,
    ranges: CameraRanges,
    impact_report: Option<giants_game::kabuto_step_impact::WorldReport>,
    impact_retired: usize,
    body_model: Option<player_body::ModelCache>,
    impact_draw: super::impact_draw::State,
    landing_impacts: Option<giants_game::kabuto_step_impact::Factory>,
}
pub(super) struct Frame<'a> {
    pub commands: [u8; 8],
    pub seconds: f32,
    pub areas: &'a [Area],
    pub slow_areas: &'a [giants_game::object_time::SlowArea],
    pub sensitivity: f32,
    pub global_request: bool,
    pub hit_context: &'a Result<giants_game::hit_routing::Context, String>,
    pub receiver: &'a mut giants_game::kabuto_hit::Receiver<'a>,
}
impl Driver {
    pub(super) fn number(&self) -> u64 {
        self.number
    }
    pub(super) fn landing_effects_initialized(&self) -> bool {
        self.landing_impacts.is_some() && self.failure.is_none()
    }
    pub(super) fn available(&self) -> bool {
        self.failure.is_none()
    }
    pub fn prepare(ticket: u64, plan: &Plan, executable: &std::path::Path) -> Result<Self, String> {
        Ok(Self {
            number: 0,
            failure: None,
            contexts: attached_effect_context::Pool::from_active_resources(
                ticket,
                plan.resources(),
            ),
            extra: ExtraFactory::load(plan.resources())?,
            widgets: kabuto_widgets::State::read(executable)?,
            ranges: CameraRanges::read(executable)?,
            impact_report: None,
            impact_retired: 0,
            body_model: None,
            impact_draw: super::impact_draw::State::new(ticket, plan.resources()),
            landing_impacts: None,
        })
    }
    pub(super) fn impact_draws(
        &mut self,
        session: &mut Session,
        view: [f32; 16],
    ) -> Result<Vec<super::super::NpcDraw>, String> {
        if let Some(error) = &self.failure {
            return Err(format!("Kabuto impact draw driver quarantined: {error}"));
        }
        if self.number == 0 {
            return Ok(vec![]);
        }
        self.impact_draw.draws(session, self.number, view)
    }
    #[allow(clippy::too_many_arguments)] // Explicit mission-owned providers, no global replacements.
    pub fn advance(
        &mut self,
        factory: &Factory,
        session: &mut Session,
        owner: Id,
        plan: &Plan,
        terrain: &giants_formats::gti::Terrain,
        world: &mut World,
        camera: &mut Camera,
        frame: Frame<'_>,
        random: &mut Random,
        stamp: &mut Stamp,
        sound: &mut services::OwnerSound<'_>,
        events: &mut dyn giants_game::animation_event_dispatch::Services,
    ) -> Result<player_body::Prepared, String> {
        if let Some(error) = &self.failure {
            return Err(format!("Kabuto source driver quarantined: {error}"));
        }
        let result = self.advance_inner(
            factory, session, owner, plan, terrain, world, camera, frame, random, stamp, sound,
            events,
        );
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    #[allow(clippy::too_many_arguments)]
    fn advance_inner(
        &mut self,
        factory: &Factory,
        session: &mut Session,
        owner: Id,
        plan: &Plan,
        terrain: &giants_formats::gti::Terrain,
        world: &mut World,
        camera: &mut Camera,
        frame: Frame<'_>,
        random: &mut Random,
        stamp: &mut Stamp,
        sound: &mut services::OwnerSound<'_>,
        events: &mut dyn giants_game::animation_event_dispatch::Services,
    ) -> Result<player_body::Prepared, String> {
        if camera.owner != owner || !camera.current(session) {
            return Err("Kabuto source driver requires the current owned camera".into());
        }
        let number = self
            .number
            .checked_add(1)
            .ok_or("Kabuto frame counter exhausted")?;
        let parent_present = session
            .get(owner)
            .ok_or("Kabuto driver owner absent")?
            .attachment
            .is_some();
        if !session.begin_kabuto_world_frame(owner, number, frame.commands)? {
            return Err("Kabuto source driver did not acquire fresh history".into());
        }
        factory.advance_motion_prefix(
            session,
            owner,
            number,
            giants_game::kabuto_motion_prefix::Frame {
                global_seconds: frame.seconds,
                areas: frame.slow_areas,
                sensitivity: frame.sensitivity,
                local_owner: true,
                skip_heading: false,
                parent_present,
            },
        )?;
        world.classify(factory, session, owner, number, terrain)?;
        let network = NotificationContext {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: 0,
        };
        world.additional_contacts(
            factory,
            session,
            owner,
            number,
            false,
            &network,
            |_, _, _| Err("Kabuto source contact action backend not connected"),
        )?;
        factory.advance_model_motion(session, owner, number, frame.seconds, frame.slow_areas)?;
        factory.advance_animation_gravity_with_events(
            session,
            owner,
            number,
            giants_game::kabuto_animation_gravity::Frame {
                global_seconds: frame.seconds,
                areas: frame.slow_areas,
                materials: Some(world.materials()?),
            },
            &mut actor_animation_phase::Services {
                contexts: &mut self.contexts,
                random,
                stamp,
                blending: Blending::Enabled,
            },
            events,
        )?;
        factory.advance_control_force(session, owner, number)?;
        session.prepare_actor_affine(owner)?;
        let mut services = services::Offline {
            world,
            terrain,
            camera: camera.output.camera,
            owner,
            seconds: frame.seconds,
            areas: frame.areas,
            global_request: frame.global_request,
            protocol_error: None,
            sound,
            receiver: frame.receiver,
        };
        factory.advance_resources(session, owner, number, &mut services)?;
        let ray = camera.query_ray(session, services.world)?;
        factory.advance_reference_query(session, owner, number, ray, &mut services)?;
        factory.advance_query_feedback(session, owner, number, &mut services)?;
        let geometry = factory.advance_query_geometry(
            session,
            owner,
            number,
            &self.extra,
            giants_game::kabuto_query_geometry::Frame {
                global_seconds: frame.seconds,
                areas: frame.areas,
                network: &network,
                materials: Some(services.world.materials()?),
            },
            &mut actor_animation_phase::Services {
                contexts: &mut self.contexts,
                random,
                stamp,
                blending: Blending::Enabled,
            },
            &mut services,
        )?;
        if let Some(error) = services.protocol_error.take() {
            return Err(error);
        }
        if geometry.next != giants_game::kabuto_query_geometry::Next::ReactionAdmission {
            return Err(format!(
                "Kabuto source geometry requires {:?}",
                geometry.next
            ));
        }
        let reaction = factory.advance_reaction_admission(session, owner, number, &mut services)?;
        let continuation = match reaction.next {
            giants_game::kabuto_reaction_admission::Next::CheckSelection
            | giants_game::kabuto_reaction_admission::Next::ChooseSelection
            | giants_game::kabuto_reaction_admission::Next::CommitSelection => {
                factory.resolve_reaction(session, owner, number)?
            }
            giants_game::kabuto_reaction_admission::Next::ResourceCharge => {
                factory.advance_action_charge(session, owner, number, &mut services)?;
                let policy = factory.advance_action_policy(
                    session,
                    owner,
                    number,
                    &mut services::Policy {
                        services: &mut services,
                        effects: &mut self.landing_impacts,
                        parameters: factory.contact_impact_parameters()?,
                        resources: plan.resources(),
                        epoch: stamp,
                        random,
                        hit_context: frame.hit_context,
                    },
                )?;
                match policy.next {
                    kabuto_action_policy::Next::Locomotion => {
                        factory.select_admitted_actions(
                            session,
                            owner,
                            number,
                            &mut services::Selector {
                                services: &mut services,
                                random,
                            },
                        )?;
                        factory.resolve_actions(session, owner, number)?
                    }
                    kabuto_action_policy::Next::Selection(_) => {
                        factory.resolve_action_policy(session, owner, number)?
                    }
                    kabuto_action_policy::Next::Required(required) => {
                        return Err(format!("Kabuto source policy requires {required:?}"));
                    }
                }
            }
            next => return Err(format!("Kabuto source reaction requires {next:?}")),
        };
        let continuation = if continuation == kabuto_action_select::Continuation::HeldReferences {
            factory.advance_captured_held_references(session, owner, number, &mut services)?;
            let policy = std::cell::RefCell::new(services::Policy {
                services: &mut services,
                effects: &mut self.landing_impacts,
                parameters: factory.contact_impact_parameters()?,
                resources: plan.resources(),
                epoch: stamp,
                random,
                hit_context: frame.hit_context,
            });
            factory.continue_held_actions_with_hit(
                session,
                owner,
                number,
                &mut |session, owner, request| {
                    let mut policy = policy.borrow_mut();
                    let services::Policy {
                        services, random, ..
                    } = &mut *policy;
                    services::idle(services, random, terrain, session, owner, request)
                },
                &mut |session, view| policy.borrow_mut().pending_hit(session, view),
            )?
        } else {
            continuation
        };
        match continuation {
            kabuto_action_select::Continuation::Commit => {
                factory.commit_resolved_actions(
                    session,
                    owner,
                    number,
                    Some(services.world.materials()?),
                    &mut actor_animation_phase::Services {
                        contexts: &mut self.contexts,
                        random,
                        stamp,
                        blending: Blending::Enabled,
                    },
                    &mut services,
                )?;
            }
            kabuto_action_select::Continuation::SkipCommit => {}
            kabuto_action_select::Continuation::HeldReferences => {
                return Err("Kabuto following caller did not resolve its held continuation".into());
            }
        }
        let body = player_body::Prepared::from_kabuto_frame_cached(
            plan.resources(),
            session,
            owner,
            number,
            &mut self.body_model,
        )?;
        factory.complete_frame(
            session,
            owner,
            number,
            stamp,
            &mut services::Tail {
                services: &mut services,
                camera,
                widgets: &mut self.widgets,
                ranges: &self.ranges,
            },
        )?;
        // Consume actual ANM births with this mission's clock, area owners and
        // shared epoch. List0 appends births behind this controlling actor;
        // the acquired subset therefore runs after its primary, in list order.
        // This does not acknowledge unrelated auxiliary or rendering services.
        let impacts = session.advance_kabuto_step_impact_world(
            factory.contact_impact_parameters()?,
            giants_game::kabuto_step_impact::WorldFrame {
                number,
                global_seconds: frame.seconds,
                areas: frame.slow_areas,
                controlled: owner,
            },
            stamp,
        )?;
        let retired = session.cleanup_kabuto_step_impacts(&impacts)?;
        self.impact_retired = self
            .impact_retired
            .checked_add(retired.len())
            .ok_or("Kabuto impact retirement counter exhausted")?;
        self.impact_report = Some(impacts);
        camera.advance(session, terrain, services.world, number + 1, frame.seconds)?;
        self.number = number;
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn same_body(a: &player_body::Prepared, b: &player_body::Prepared) {
        let bits = |v: &[[f32; 3]]| v.iter().flatten().map(|f| f.to_bits()).collect::<Vec<_>>();
        assert_eq!(a.owner, b.owner);
        assert_eq!(a.matrix.map(f32::to_bits), b.matrix.map(f32::to_bits));
        assert_eq!(bits(&a.positions), bits(&b.positions));
        assert_eq!(
            a.normals.as_deref().map(bits),
            b.normals.as_deref().map(bits)
        );
        assert_eq!(a.model.name, b.model.name);
        assert_eq!(a.model.mesh.indices, b.model.mesh.indices);
        assert_eq!(a.model.alpha_textures, b.model.alpha_textures);
        assert_eq!(a.model.mesh.subobjects.len(), b.model.mesh.subobjects.len());
        assert_eq!(a.model.textures.len(), b.model.textures.len());
        for (a, b) in a.model.textures.iter().zip(&b.model.textures) {
            assert_eq!(
                (&a.name, a.width, a.height, &a.words, &a.rgba),
                (&b.name, b.width, b.height, &b.words, &b.rgba)
            );
        }
    }
    #[test]
    #[ignore = "Requires supplied installation/metadata; real ordered source cycles, no device playback, ordinary input or gameplay claim."]
    fn source_kabuto_driver_retains_frames_and_quarantines_missing_event() {
        check_source_driver(true, false, false, false);
    }
    #[test]
    #[ignore = "Requires supplied installation/metadata; real bounded initial no-input cycles, no ordinary input or gameplay claim."]
    fn source_kabuto_driver_initial_idle_retains_completed_frames() {
        check_source_driver(false, false, false, false);
    }
    #[test]
    #[ignore = "Requires supplied installation/metadata; real foot texture/mesh assets and current scalar, no GPU/pixel or ordinary input acceptance"]
    fn source_kabuto_driver_walks_with_current_position_history() {
        check_source_driver(true, true, false, false);
    }
    #[test]
    #[ignore = "Requires installation/metadata; continuous source idle with real shared random/terrain/sound providers, no graphical/input acceptance"]
    fn source_kabuto_driver_continuous_idle_uses_owned_variations() {
        check_source_driver(false, true, true, false);
    }
    #[test]
    #[ignore = "Requires installation/metadata; source standing jump, landing and recovery, not OS-input/graphical acceptance."]
    fn source_kabuto_standing_jump_lands_and_recovers() {
        // Prototype PS2 kabuto_jump is an unknown navigation route. The PC
        // input-mask association is independent evidence, not routine identity.
        check_source_driver(false, true, false, true);
    }
    #[test]
    #[ignore = "Requires installation/metadata; source running jump and landing, not OS-input/graphical acceptance."]
    fn source_kabuto_running_jump_lands_and_recovers() {
        check_source_driver(true, true, false, true);
    }
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_ROOT and GIANTS_KABUTO_EXECUTABLE; installed unmatched attack request and released lifecycle, not delivered combat"]
    fn source_kabuto_unmatched_attack_keeps_actual_frames_without_inventing_target() {
        check_source_driver_action(false, true, false, false, 4);
    }
    fn check_source_driver(forward: bool, rendered_assets: bool, long_idle: bool, jump: bool) {
        check_source_driver_action(forward, rendered_assets, long_idle, jump, 0);
    }
    fn check_source_driver_action(
        forward: bool,
        rendered_assets: bool,
        long_idle: bool,
        jump: bool,
        button: u32,
    ) {
        use bevy::prelude::{App, AssetApp, AssetPlugin, AudioSource, MinimalPlugins};
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
        let executable =
            std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_EXECUTABLE").unwrap());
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
        let asset = std::sync::Arc::new(giants_game::load_world(&root, "Kstory1").unwrap());
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let mut factory = Factory::load(
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
            std::sync::Arc::new(globals),
        )
        .unwrap();
        factory
            .prepare_animation_definitions(
                &giants_game::kabuto_animation_cache::Definitions::read(&executable).unwrap(),
            )
            .unwrap();
        let mut session = Session::new(1997);
        let owner = factory
            .construct_declared(&mut session, Blending::Enabled, 1)
            .unwrap();
        giants_game::declared_residents::construct_acquired(&plan, &mut session);
        let mut world = World::prepare(1997, &plan, &asset.terrain, &session).unwrap();
        let mut camera =
            Camera::prepare_owner(&mut session, owner, &executable, &asset.terrain, &world)
                .unwrap();
        let mut driver = Driver::prepare(1997, &plan, &executable).unwrap();
        let mut random = Random(1);
        let mut stamp = Stamp(0);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_asset::<bevy::prelude::Mesh>()
            .init_asset::<bevy::prelude::Image>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_asset::<crate::rigid_attachment_scene::Material>();
        let mut projection = if rendered_assets {
            app.world_mut().insert_resource(crate::world_scene::Scene {
                asset: asset.clone(),
                oblique: false,
                validation_camera: Some(camera.validation()),
                camera_source: "kabuto_entry_world",
                camera_origin: Some(factory.declared_start().position),
                cinematic_capture_ready: false,
                no_fog: false,
                render_terrain: true,
                render_sky: true,
                render_underside: false,
                reflection_profile: false,
                water: None,
                render_water: false,
            });
            app.world_mut()
                .init_resource::<crate::source_view::SourceView>();
            Some(
                crate::mission_player::kabuto_steps::State::prepare_for_installed_control(
                    app.world_mut(),
                    1997,
                    owner,
                    plan.resources(),
                    &giants_game::kabuto_step_draw::Profile::read(&executable).unwrap(),
                    factory.contact_impact_parameters().unwrap(),
                )
                .unwrap(),
            )
        } else {
            None
        };
        let source = plan.resources();
        let (language, _) =
            giants_game::gameplay_sound_bank::voice_language(&source.archives, &source.language)
                .unwrap();
        let bank = giants_game::gameplay_sound_bank::Bank::prepare(
            &source.classes.visits,
            &source.archives,
            &language,
            false,
            [0x486, 0x472, 0x6dc, 0x6dd, 0x442, 0x444],
        )
        .unwrap();
        crate::mission_audio::mount_actor_bank_for_test(app.world_mut(), 1997, bank).unwrap();
        app.world_mut().resource_scope(|ecs,mut meshes:bevy::prelude::Mut<bevy::prelude::Assets<bevy::prelude::Mesh>>| crate::mission_audio::with_actor_stops(ecs, 1997, |audio| {
            let audio = std::cell::RefCell::new(audio);
            let mut sound = |s: &Session, id, kind, cue| match kind {
                kabuto_action_select::Sound::Stop => audio.borrow_mut().stop(s, id, cue),
                kabuto_action_select::Sound::Start => audio.borrow_mut().start_owner(s, id, cue),
            };
            let mut primary = |id,cue| audio.borrow_mut().enqueue_owner(id,cue);
            let profile = giants_game::kabuto_step_draw::Profile::read(&executable).unwrap();
            assert!(plan.resources().classes.textures.lookup(profile.texture_name()).is_some());
            let image = plan.resources().image_request(profile.texture_name()).decoded.unwrap();
            assert!(image.dimensions().into_iter().all(|n| n>0));
            let projection=std::cell::RefCell::new(&mut projection);
            let meshes=std::cell::RefCell::new(&mut *meshes);
            let mut contact=|session:&mut Session,actor:giants_game::animation_event_dispatch::Actor<'_>,kind,scalar,epoch:&mut Stamp| {
                projection.borrow_mut().as_mut().ok_or("source contact receiver not mounted")?.contact(session,actor,kind,scalar,epoch)
            };
            let draw_calls = std::cell::Cell::new(0);
            let mut draw = |packet: giants_game::kabuto_step_draw::Packet| {
                let mapping = packet.mapping().map_err(str::to_owned)?;
                let receiver = giants_game::cinematic_shadow_terrain::project_loaded(&asset.terrain,&mapping).map_err(str::to_owned)?;
                assert!(!receiver.vertices.is_empty());
                assert!(receiver.vertices.iter().all(|v| v.position.into_iter().chain(v.uv).all(f32::is_finite)));
                draw_calls.set(draw_calls.get()+1);
                if let Some(projection)=projection.borrow_mut().as_mut() {
                    projection.draw(1997,owner,&mut meshes.borrow_mut(),packet)?;
                    assert!(projection.vertex_count()>0,"actual event must update the owned nonempty mesh");
                    Ok(())
                }
                else {Err("Kabuto foot projection renderer not connected".into())}
            };
            let mut events = services::AnimationEvents {
                owner, primary: &mut primary, profile:&profile, draw:&mut draw,contact:&mut contact,
            };
            struct Capture<'a> {
                inner:&'a mut dyn giants_game::animation_event_dispatch::Services,
                seen:Vec<(Option<[f32;4]>,f32)>,
            }
            impl giants_game::animation_event_dispatch::Services for Capture<'_> {
                fn execute_in_session(&mut self,session:&mut Session,actor:giants_game::animation_event_dispatch::Actor<'_>,request:giants_game::animation_event_dispatch::Request,epoch:&mut Stamp)->Result<(),String> {
                    if let giants_game::animation_event_dispatch::Request::ContactFinish {scalar,..}=&request {self.seen.push((actor.model,*scalar));}
                    self.inner.execute_in_session(session,actor,request,epoch)
                }
                fn execute(&mut self,actor:giants_game::animation_event_dispatch::Actor<'_>,request:giants_game::animation_event_dispatch::Request)->Result<(),String> {
                    if let giants_game::animation_event_dispatch::Request::ContactFinish {scalar,..}=&request {self.seen.push((actor.model,*scalar));}
                    self.inner.execute(actor,request)
                }
                fn contact_scalar(&mut self,id:Id)->Result<f32,String> {self.inner.contact_scalar(id)}
            }
            let mut monitored=Capture {inner:&mut events,seen:vec![]};
            let initial = session.get(owner).unwrap().construction_fields.as_ref().unwrap().position;
            let steps=if button!=0 || jump {360} else if long_idle {1200} else if rendered_assets || forward {900} else {20};
            let mut highest_z=initial[2];
            let mut saw_air=false;
            let mut saw_landing_family=false;
            let started=std::time::Instant::now();
            let mut first_model=None;
            let mut first_foot_frame=None;
            for step in 1..=steps {
                if let Some(projection)=projection.borrow_mut().as_mut() {projection.begin_installed_control_frame(&mut meshes.borrow_mut()).unwrap();}
                // PC input catalog binds InpKbJump to this command bit. This
                // supplied request must expose its real missing consumer.
                let mut commands = if jump && step==21 { [0,0,u8::from(forward),0,0,0x10,0,0] }
                    else if forward { [0,0,32,0,0,0,0,0] } else { [0;8] };
                if button!=0 && ((21..=40).contains(&step) || step==120 || step==240) {commands[4..].copy_from_slice(&button.to_le_bytes());}
                let expected_gain=giants_game::kabuto_size::camera_gain(session.get(owner).unwrap().seed.storage.data().unwrap()).unwrap();
                let history=session.get(owner).unwrap().construction_fields.as_ref().unwrap().clone();
                if jump && step==21 {
                    let group=session.kabuto_group(owner).unwrap();
                    let physics=group.physics.expect("actual initialized physics").words()[0];
                    assert!(history.object_flags & 0x80000 != 0 || physics & 8 != 0,
                        "jump request must follow the actual standing contact producer");
                    eprintln!("Source jump boundary: header={} physics={} plane={:?}; earned_frames=20, request_not_applied_yet=true",history.object_flags,physics,group.contact().plane);
                    // This is the actual preceding published source camera.
                    // Do not replace it with current actor heading/look input.
                    assert!(camera.current(&session));
                    let terrain_query = giants_game::terrain_queries::StaticTerrainQuery::new(
                        &asset.terrain,
                        1. / asset.terrain.spacing,
                        giants_game::arithmetic::Precision::Double53,
                    ).unwrap();
                    let target = giants_game::kabuto_jump_destination::stationary(
                        &terrain_query,
                        camera.output.camera,
                    ).unwrap();
                    assert!(target.ray.point.is_some(), "installed source camera must reach its actual terrain destination");
                    eprintln!("Source jump camera target: camera={:?} distance={} point={:?}; animation_not_committed=true",camera.output.camera,target.ray.distance,target.ray.point);
                    let payload = session.get(owner).unwrap().seed.storage.data().unwrap();
                    let scalar = |at: usize| f32::from_le_bytes(payload[at..at+4].try_into().unwrap());
                    let selected = giants_game::kabuto_jump_destination::select_stationary(
                        target, history.position, scalar(0x1a4), scalar(0x1a0), scalar(0x1b4),
                    ).unwrap();
                    assert!(matches!(selected.slot, Some(166 | 167)), "actual initial request must select its acquired source slot: {selected:?}");
                    eprintln!("Source jump destination decision: {selected:?}; animation_not_committed=true");
                }
                let result = driver
                    .advance(
                        &factory,
                        &mut session,
                        owner,
                        &plan,
                        &asset.terrain,
                        &mut world,
                        &mut camera,
                        Frame {
                            commands,
                            seconds: 1. / 120.,
                            areas: &[],
                            slow_areas: &[],
                            sensitivity: 1.,
                            global_request: false,
                            hit_context: &Err("standalone source control has no process guard owner".into()),
                            receiver: &mut |_,_,_,_,_|Err("standalone source control has no hit recipient".into()),
                        },
                        &mut random,
                        &mut stamp,
                        &mut sound,
                        &mut monitored,
                    );
                let expected_failure = if forward && !rendered_assets && result.is_err() {
                    Some(("Kabuto foot projection renderer not connected",step-1))
                } else {None};
                if let Some((expected,last)) = expected_failure {
                    let error = result.err().expect("required event must refuse");
                    assert!(error.contains(expected), "{error}");
                    assert!(factory.captured_completed_frame(&session,owner,step).is_err());
                    let before_retry = (random.0, stamp.0, camera.output.view, driver.number);
                    let replay = driver.advance(&factory,&mut session,owner,&plan,&asset.terrain,&mut world,&mut camera,
                        Frame { commands:[0;8],seconds:1./120.,areas:&[],slow_areas:&[],sensitivity:1.,global_request:false,hit_context:&Err("standalone source control has no process guard owner".into()),receiver:&mut |_,_,_,_,_|Err("standalone source control has no hit recipient".into()) },
                        &mut random,&mut stamp,&mut sound,&mut monitored).err().expect("quarantined frame must refuse");
                    assert!(replay.starts_with("Kabuto source driver quarantined:"));
                    assert_eq!((random.0,stamp.0,camera.output.view,driver.number),before_retry);
                    assert_eq!(driver.number,last);
                    if forward {assert_eq!(audio.borrow().queued_owner_requests(owner,1056),1);}
                    break;
                }
                let body = result.unwrap_or_else(|e|panic!("Source frame {step}: {e}"));
                if button!=0 {assert!(session.kabuto_query_target_state(owner).unwrap().accepted.is_none());assert!(!session.kabuto_target_status(owner,None,7).unwrap());assert!(!session.kabuto_target_status(owner,Some(owner),7).unwrap());}
                if jump && step==21 {
                    assert_eq!(session.get(owner).unwrap().channels.unwrap()[0][0],if forward {170} else {167});
                    assert!(factory.captured_completed_frame(&session,owner,step).is_ok());
                    assert!(factory.captured_action_charge(&session,owner,step).is_err());
                    assert!(factory.captured_action_policy(&session,owner,step).is_err());
                    assert!(factory.resolve_reaction(&mut session,owner,step).is_err());
                    eprintln!("Source jump request committed animation={}, completed_frame21=true; skipped phases not fabricated; launch waits for retained source clock",session.get(owner).unwrap().channels.unwrap()[0][0]);
                }
                if let Some(model)=&first_model {assert!(std::sync::Arc::ptr_eq(model,&body.model));}
                else {first_model=Some(body.model.clone());}
                if step==1 || step==237 || step==steps {
                    let loaded=player_body::Prepared::from_kabuto_frame(plan.resources(),&mut session,owner,step).unwrap();
                    same_body(&body,&loaded);
                }
                if step==1 {
                    let foreign_plan=packet.instance_plan(&root,"English").unwrap();
                    assert!(!std::sync::Arc::ptr_eq(plan.resources(),foreign_plan.resources()));
                    let error=player_body::Prepared::from_kabuto_frame_cached(foreign_plan.resources(),&mut session,owner,step,&mut driver.body_model).err().unwrap();
                    assert!(error.contains("body model cache belongs to another"),"{error}");
                    let mut other=Session::new(1998);
                    let other_owner=factory.construct_declared(&mut other,Blending::Enabled,1).unwrap();
                    if button!=0 {assert!(session.kabuto_target_status(owner,Some(other_owner),7).is_err());assert!(session.kabuto_target_status(other_owner,None,7).is_err());}
                    let error=player_body::Prepared::from_kabuto_frame_cached(plan.resources(),&mut other,other_owner,step,&mut driver.body_model).err().unwrap();
                    assert!(error.contains("body model cache belongs to another"),"{error}");
                    other.clear();
                    let different=Factory::load(&plan,packet.world.as_ref().unwrap(),packet.mission.as_ref().unwrap(),std::sync::Arc::new(
                        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap()).unwrap()
                    )).unwrap();
                    let mut replaced=Session::new(1997);
                    let replacement=different.construct_declared(&mut replaced,Blending::Enabled,1).unwrap();
                    assert_eq!(replacement,owner);
                    assert!(!std::sync::Arc::ptr_eq(replaced.specification(replacement).unwrap(),session.specification(owner).unwrap()));
                    let error=player_body::Prepared::from_kabuto_frame_cached(plan.resources(),&mut replaced,replacement,step,&mut driver.body_model).err().unwrap();
                    assert!(error.contains("body model cache belongs to another"),"{error}");
                    replaced.clear();
                }
                let current=session.get(owner).unwrap().construction_fields.as_ref().unwrap();
                highest_z=highest_z.max(current.position[2]);
                if jump {
                    let group=session.kabuto_group(owner).unwrap();
                    saw_air|=current.position[2]>group.contact().floor+1.;
                    saw_landing_family|=session.list(0).into_iter().any(|id|session.kabuto_step_impact(id).is_some());
                }
                assert_eq!(current.current.map(f32::to_bits),history.position.map(f32::to_bits),"model speed must use the actual preceding frame pose");
                assert_eq!(current.previous.map(f32::to_bits),history.current.map(f32::to_bits));
                if [1,237,steps].contains(&step) {
                    let before=(current.current.map(f32::to_bits),current.previous.map(f32::to_bits));
                    assert!(session.begin_kabuto_world_frame(owner,step,commands).is_err());
                    let current=session.get(owner).unwrap().construction_fields.as_ref().unwrap();
                    assert_eq!((current.current.map(f32::to_bits),current.previous.map(f32::to_bits)),before,"rejected history replay cannot copy positions again");
                }
                assert!(body.current(&session));
                assert!(camera.current(&session));
                if rendered_assets {
                    if step==1 {
                        assert!(driver.impact_draws(&mut Session::new(1998),camera.output.view).is_err());
                        let mut view=camera.output.view;
                        view[0]=f32::NAN;
                        assert!(driver.impact_draws(&mut session,view).is_err());
                    }
                    let before=(random.0,stamp.0,session.counts());
                    let draws=driver.impact_draws(&mut session,camera.output.view).unwrap();
                    let ids=session.list(0).into_iter().filter(|&id| session.kabuto_step_impact(id).is_some()).collect::<Vec<_>>();
                    assert_eq!(draws.len(),ids.len(),"all surviving current impact actors must be submitted");
                    for (draw,id) in draws.iter().zip(ids) {
                        assert_eq!(draw.id,super::super::super::npc::DrawOwner::Actor(id));
                        assert_eq!(draw.frame,step);
                        assert!(!draw.positions.is_empty());
                        assert!(draw.positions.iter().flatten().all(|v|v.is_finite()));
                        assert_eq!(draw.positions.len(),draw.geometry.mesh.positions.len());
                        let source=session.kabuto_step_impact_draw(id,step).unwrap().unwrap();
                        assert_eq!(draw.transparency.to_bits(),source.transparency.to_bits());
                        assert_eq!(draw.center.map(f32::to_bits),source.position.map(f32::to_bits));
                        assert!(session.kabuto_step_impact_draw(id,step+1).is_err());
                    }
                    assert_eq!((random.0,stamp.0,session.counts()),before,"presentation cannot allocate actors or advance shared clocks/random");
                    if !draws.is_empty() && (step==300 || step==steps) {
                        let again=driver.impact_draws(&mut session,camera.output.view).unwrap();
                        for (a,b) in draws.iter().zip(&again) {
                            assert!(std::sync::Arc::ptr_eq(&a.geometry,&b.geometry));
                            assert_eq!(a.positions.iter().flatten().map(|x|x.to_bits()).collect::<Vec<_>>(),b.positions.iter().flatten().map(|x|x.to_bits()).collect::<Vec<_>>());
                        }
                        let mut view=camera.output.view;
                        // Rotate the actual view basis without changing simulation.
                        for row in 0..3 {view.swap(row*4,row*4+1);}
                        let turned=driver.impact_draws(&mut session,view).unwrap();
                        let mut facing_changed=false;
                        for (a,b) in again.iter().zip(&turned) {
                            if a.class==671 {assert_eq!(a.positions,b.positions,"child specification modifier cannot turn on actor billboard personality");}
                            if a.class==672 && a.positions!=b.positions {facing_changed=true;}
                        }
                        assert!(facing_changed,"real center facing consumes the supplied current camera");
                    }
                }
                if rendered_assets && forward && !monitored.seen.is_empty() && first_foot_frame.is_none() {
                    first_foot_frame=Some(step);
                    assert_eq!(monitored.seen.last().copied(),Some((Some(session.kabuto_group(owner).unwrap().motion_prefix().model),expected_gain)));
                    eprintln!("First actual source foot packet at frame={step} completed with gain={expected_gain}");
                }
                if !forward {
                    assert!(factory.continue_held_actions(&mut session,owner,step).is_err(),"completed caller continuation must reject replay");
                }
                assert!(
                    factory
                        .captured_completed_frame(&session, owner, step)
                        .unwrap()
                        .current(&session)
                );
            }
            if rendered_assets {
                if forward {
                    assert!(draw_calls.get()>2,"continuous source walk must submit both feet across animation cycles");
                    assert!(first_foot_frame.is_some(),"actual walk must reach its source foot callback");
                }
                if jump {
                    assert_eq!(driver.number,steps);
                    assert!(driver.failure.is_none());
                    assert!(saw_air,"must earn actual terrain-relative airborne motion");
                    assert!(saw_landing_family,"actual recovery must create the common source impact family");
                    assert!(driver.landing_impacts.is_some());
                    let actor=session.get(owner).unwrap();
                    let physics=session.kabuto_group(owner).unwrap().physics.unwrap().words()[0];
                    assert!(actor.construction_fields.as_ref().unwrap().object_flags&0x80000!=0 || physics&8!=0,"must regain actual ground contact");
                    assert!(!matches!(actor.channels.unwrap()[0][0],154|155|157|162|166..=171|188),"must leave the jump/recovery animation through its actual continuation");
                    assert!(highest_z>initial[2]+0.25,"actual source launch must produce a positive flight: initial={initial:?} highest={highest_z}");
                    eprintln!("Source jump complete: running={forward} completed_frames={} highest_z={highest_z} final_clip={} actual_ground=true actual_impact_family=true; CPU source path only",driver.number,actor.channels.unwrap()[0][0]);
                } else if button!=0 {
                    assert_eq!(driver.number,steps);
                    assert!(driver.failure.is_none());
                    assert!(session.kabuto_query_target_state(owner).unwrap().accepted.is_none());
                    assert!(factory.captured_completed_frame(&session,owner,steps).is_ok());
                    eprintln!("Unmatched attack complete: 360 actual source frames, held/released/repeated button4 requests, no target supplied or selected; positive combat remains unimplemented");
                } else {
                    assert_eq!(driver.number,if long_idle {1200} else {900});
                    assert_eq!(driver.impact_retired % 7,0);
                }
                assert_eq!(driver.impact_report.as_ref().unwrap().number,driver.number);
                let projection=projection.borrow();
                let families=projection.as_ref().unwrap().impact_families();
                // Positive impacts depend on actual speed/slope. A flat walk
                // must not fabricate a family merely to exercise retirement.
                for family in families {
                    if session.get(family.center).is_none() {
                        assert!(family.children.iter().all(|id| session.get(*id).is_none()));
                        continue;
                    }
                    assert_eq!(session.get(family.center).unwrap().class,672);
                    assert_eq!(session.incoming_actor_references(family.center).unwrap(),family.children);
                    for child in family.children {assert_eq!(session.get(child).unwrap().class,671);}
                }
                eprintln!("Source walk: frames={} projection_submissions={} tracked_impact_families={} retired_impact_actors={}; CPU assets/world callbacks/ANM/retirement only, rendering and native retained queue unverified",driver.number,draw_calls.get(),families.len(),driver.impact_retired);
            } else {assert_eq!(draw_calls.get(),usize::from(forward));}
            let position = session.get(owner).unwrap().construction_fields.as_ref().unwrap().position;
            if forward { assert_ne!(initial.map(f32::to_bits),position.map(f32::to_bits)); }
            eprintln!("Source-only actor: forward={forward} initial={initial:?} completed_frames={} current={position:?} elapsed_seconds={:.3} immutable_model_reused=true; no gameplay/device claim",driver.number,started.elapsed().as_secs_f64());
            Ok(())
        })).unwrap();
        if let Some(projection) = projection {
            projection.release_for_installed_control(app.world_mut());
            assert_eq!(
                app.world()
                    .resource::<bevy::prelude::Assets<bevy::prelude::Mesh>>()
                    .len(),
                0
            );
            assert_eq!(
                app.world()
                    .resource::<bevy::prelude::Assets<bevy::prelude::Image>>()
                    .len(),
                0
            );
            assert_eq!(
                app.world()
                    .resource::<bevy::prelude::Assets<crate::rigid_attachment_scene::Material>>()
                    .len(),
                0
            );
            // SourceView retains its three shared buffers; the private world
            // matrix owned by the projected draw has actually been retired.
            assert_eq!(
                app.world()
                    .resource::<bevy::prelude::Assets<bevy::render::storage::ShaderBuffer>>()
                    .len(),
                3
            );
            // Shared source allocation release, not native callback/retirement
            // or ordinary mission cancellation acceptance.
            session.clear();
            assert_eq!(session.counts(), Session::new(1997).counts());
            assert_eq!(session.actor_field_counts(), (0, 0, 0));
            assert_eq!(session.state_resource_counts(), (0, 0));
        }
    }
}
