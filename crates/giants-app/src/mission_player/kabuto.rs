//! Ordinary profile input to the menu-owned Kabuto driver. Loading/film/menu
//! gates stay real: this system never supplies Ready or enables F7 gameplay.
//! Prototype PS2 kabuto_move/turn/look/strafe remain unknown parent routes.
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use giants_game::{
    control_layout, control_options::ControlOptions, player_input_channels as channels,
};

#[derive(Resource, Default)]
pub(super) struct Input {
    ticket: u64,
    channels: channels::State,
    mouse: Vec2,
    remainder: f64,
    profile: Option<Result<giants_game::kabuto_step_draw::Profile, String>>,
    failure: Option<String>,
    cursor_owned: bool,
    jump_press: crate::mecc_input::ActionPress,
}
fn release_cursor(world: &mut World, input: &mut Input) {
    if input.cursor_owned {
        for mut cursor in world
            .query::<&mut bevy::window::CursorOptions>()
            .iter_mut(world)
        {
            cursor.visible = true;
            cursor.grab_mode = bevy::window::CursorGrabMode::None;
        }
        input.cursor_owned = false;
    }
}
/// Bind the ordinary input owner to a new mission ticket and read its event
/// profile from the actual reference executable. The common preview admission
/// (`mission_showcase::finish_preview` -> `resident`) reads this owner, so the
/// explicit command-only pilots prepare it too without sampling any input.
fn adopt_ticket(world: &mut World, input: &mut Input, ticket: u64, executable: &std::path::Path) {
    release_cursor(world, input);
    *input = Input {
        ticket,
        profile: Some(giants_game::kabuto_step_draw::Profile::read(executable)),
        ..Default::default()
    };
}
fn held(
    options: &ControlOptions,
    name: &str,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
) -> bool {
    binding_pressed(options, name, keys, mouse, false)
}
fn binding_pressed(
    options: &ControlOptions,
    name: &str,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    edge: bool,
) -> bool {
    let (row, (_, initial, _)) = control_layout::KABUTO
        .iter()
        .enumerate()
        .find(|(_, v)| v.0 == name)
        .expect("source Kabuto movement binding");
    let physical = options.0[2]
        .get(&(row as u8))
        .map_or(*initial, String::as_str);
    crate::mecc_input::physical_pressed(physical, keys, mouse, edge)
}
pub(crate) mod probe;
pub(crate) fn failure(world: &World) -> Option<String> {
    let input = world.resource::<Input>();
    input
        .failure
        .clone()
        .or_else(|| input.profile.as_ref()?.as_ref().err().cloned())
}
pub(crate) fn resident(world: &mut World, ticket: u64) -> bool {
    let runtime = world.resource::<crate::mission_runtime::Runtime>();
    let Some((source_ticket, owner, _)) = runtime.kabuto_input_source() else {
        return false;
    };
    if source_ticket != ticket
        || !runtime.kabuto_movement_candidate(ticket)
        || !world
            .resource::<super::kabuto_steps::State>()
            .resident(ticket, owner)
        || world.resource::<Input>().failure.is_some()
        || !matches!(world.resource::<Input>().profile, Some(Ok(_)))
    {
        return false;
    }
    world
        .query::<&super::DrawnPlayer>()
        .iter(world)
        .any(|p| p.ticket == ticket)
}
pub(crate) fn publish_camera(world: &mut World) {
    let Ok(Some(candidate)) = world
        .resource::<crate::mission_runtime::Runtime>()
        .environment_candidate()
    else {
        return;
    };
    let ticket = candidate.ticket;
    let mut scene = world.resource_mut::<crate::world_scene::Scene>();
    scene.validation_camera = Some(candidate.camera);
    scene.camera_source = candidate.camera_source;
    scene.camera_origin = Some(candidate.eye);
    world
        .resource_mut::<crate::mission_environment::State>()
        .inspect(ticket, candidate.eye);
    world
        .run_system_cached(apply_camera)
        .expect("Kabuto camera materials");
}
fn apply_camera(
    scene: Res<crate::world_scene::Scene>,
    mut materials: crate::world_scene::SceneMaterials,
) {
    crate::world_scene::apply_camera(&scene, &mut materials);
}
fn movement(
    options: &ControlOptions,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
) -> [bool; 4] {
    // The acquired side target is +actor X, whereas this source view projects
    // +actor X to screen left. Resolve physical actions at the host boundary;
    // keep the shared native channel/force kernels and saved bindings intact.
    ["InpRunFwd", "InpRunBkwd", "InpSideLeft", "InpSideRight"]
        .map(|name| held(options, name, keys, mouse))
}
/// Common source step for real input and the explicitly isolated graphical
/// control. Neither caller can acknowledge native startup requirements.
pub(super) fn advance_source(
    world: &mut World,
    ticket: u64,
    owner: giants_game::resident_states::Id,
    profile: &giants_game::kabuto_step_draw::Profile,
    command: channels::Commands,
    seconds: f32,
) -> Result<(), String> {
    world.resource_scope(|world, mut steps: Mut<super::kabuto_steps::State>| {
        world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            world.resource_scope(|world, mut runtime: Mut<crate::mission_runtime::Runtime>| {
                let result = crate::mission_audio::with_actor_stops(world, ticket, |audio| {
                    let audio = std::cell::RefCell::new(audio);
                    let mut sound =
                        |session: &giants_game::resident_states::Session, id, kind, cue| match kind
                        {
                            giants_game::kabuto_action_select::Sound::Stop => {
                                audio.borrow_mut().stop(session, id, cue)
                            }
                            giants_game::kabuto_action_select::Sound::Start => {
                                audio.borrow_mut().start_owner(session, id, cue)
                            }
                        };
                    let mut primary = |id, cue| audio.borrow_mut().enqueue_owner(id, cue);
                    let target = std::cell::RefCell::new((&mut *steps, &mut *meshes));
                    let mut draw = |packet| {
                        let mut target = target.borrow_mut();
                        let (steps, meshes) = &mut *target;
                        steps.draw(ticket, owner, meshes, packet)
                    };
                    let mut contact =
                        |session: &mut giants_game::resident_states::Session,
                         actor: giants_game::animation_event_dispatch::Actor<'_>,
                         kind,
                         scalar,
                         epoch: &mut giants_game::animation_epoch::Stamp| {
                            target
                                .borrow_mut()
                                .0
                                .contact(session, actor, kind, scalar, epoch)
                        };
                    let mut events = crate::mission_runtime::kabuto::AnimationEvents {
                        owner,
                        primary: &mut primary,
                        profile,
                        draw: &mut draw,
                        contact: &mut contact,
                    };
                    runtime.advance_kabuto(
                        ticket,
                        command,
                        seconds,
                        1.,
                        false,
                        &mut sound,
                        &mut events,
                    )
                });
                // Retain every callback's completed audio prefix, including a
                // later failure. These are real common-bank requests, never
                // an AudioSink/playback acknowledgment or a replayed contact.
                for event in runtime.take_normal_ripper_sounds(ticket) {
                    world.write_message(crate::mission_audio::Request { ticket, event });
                }
                result
            })
        })
    })
}
pub(super) fn update(world: &mut World) {
    if probe::combat::requested() {
        probe::combat::update(world);
        return;
    }
    if crate::frontend_scene::kabuto_motion_probe() {
        probe::update(world);
        return;
    }

    let source = world
        .resource::<crate::mission_runtime::Runtime>()
        .kabuto_input_source();
    let frontend = world.resource::<crate::frontend_scene::Scene>();
    let controls = frontend.mecc_controls().clone(); // Aggregate profile contains all three character maps.
    let enabled = source
        .as_ref()
        .is_some_and(|(ticket, _, _)| *ticket == frontend.flow.ticket)
        && world
            .resource::<crate::mission_showcase::State>()
            .kabuto_controls(frontend.flow.phase)
        && !crate::mission_showcase::free(world)
        && !world.contains_resource::<crate::cinematic_camera::Cinematic>()
        && world.contains_resource::<crate::world_scene::Scene>();
    world.resource_scope(|world, mut input: Mut<Input>| {
        let Some((ticket,owner,executable))=source else {
            release_cursor(world,&mut input);
            *input=Input::default();
            return;
        };
        if input.ticket!=ticket {
            adopt_ticket(world,&mut input,ticket,&executable);
        }
        if !enabled || input.failure.is_some() {
            release_cursor(world,&mut input);
            input.mouse=Vec2::ZERO;
            input.channels=channels::State::default();
            input.remainder=0.;
            input.jump_press.clear();
            return;
        }
        let mut focused=false;
        for (window,mut cursor) in world.query::<(&Window,&mut bevy::window::CursorOptions)>().iter_mut(world) {
            focused |= window.focused;
            cursor.visible = !window.focused;
            cursor.grab_mode=if window.focused { bevy::window::CursorGrabMode::Locked } else { bevy::window::CursorGrabMode::None };
        }
        input.cursor_owned=true;
        let keys=world.resource::<ButtonInput<KeyCode>>();
        let buttons=world.resource::<ButtonInput<MouseButton>>();
        let movement=if focused {
            movement(&controls,keys,buttons)
        } else { [false;4] };
        let jump=focused && held(&controls,"InpKbJump",keys,buttons);
        input.jump_press.sample_edge(binding_pressed(&controls,"InpKbJump",keys,buttons,true),focused);
        // The ordinary input never sends the adrenaline button, so the source
        // selector ranges over owned base/alternate definitions only. A
        // positive adrenaline signal would select the paired capture
        // continuation, whose consumer is still required, and would latch
        // input refusal.
        let attack=focused && held(&controls,"InpAttack",keys,buttons);
        if focused {
            input.mouse+=world.resource::<AccumulatedMouseMotion>().delta;
        } else {
            input.mouse=Vec2::ZERO;
        }
        // Same bounded source-host policy as the shared player schedule. These
        // are actual Time/input samples, not replay commands or earned history.
        input.remainder+=world.resource::<Time>().delta_secs_f64().min(0.1);
        let step=1./120.;
        while input.remainder+f64::EPSILON>=step {
            let jump=input.jump_press.take(jump);
            let result=(||->Result<(),String> {
                let mut counters=[0;3];
                for (out,value) in counters[..2].iter_mut().zip(input.mouse.to_array()) {
                    let value=f64::from(value).trunc();
                    if !value.is_finite() || value<f64::from(i32::MIN) || value>f64::from(i32::MAX) {
                        return Err("Kabuto mouse requires finite signed device counters".into());
                    }
                    *out=value as i32;
                }
                input.mouse-=Vec2::new(counters[0] as f32,counters[1] as f32);
                let command=input.channels.assemble(channels::Frame {
                    axes:[0;4],buttons:(u32::from(jump)*0x1000)|(u32::from(attack)*4),movement,
                    mouse:channels::Mouse::from_raw(if focused { channels::MouseGate::Enabled } else { channels::MouseGate::Blocked },
                        counters,controls.1,[1,4,0],[false,!controls.2,false])?,
                }).map_err(str::to_owned)?;
                let profile=input.profile.as_ref().ok_or("Kabuto event profile not prepared")?
                    .as_ref().map_err(Clone::clone)?;
                advance_source(world,ticket,owner,profile,command,step as f32)
            })();
            if let Err(error)=result {
                error!("mission_kabuto_input_refused ticket={ticket} error={error} ready_not_synthesized=true");
                input.failure=Some(error);
                release_cursor(world,&mut input);
                break;
            }
            input.remainder-=step;
        }
        if input.failure.is_none() { publish_camera(world); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configured_strafe_moves_to_the_named_screen_side_at_different_headings() {
        use giants_game::{arithmetic::Precision, mecc_camera_update::Profile};
        let mut options = ControlOptions::default();
        for (action, key) in [
            ("InpSideLeft", KeyCode::KeyJ),
            ("InpSideRight", KeyCode::KeyL),
        ] {
            let row = control_layout::KABUTO
                .iter()
                .position(|v| v.0 == action)
                .unwrap();
            options.bind(2, row, if key == KeyCode::KeyJ { "KeyJ" } else { "KeyL" });
            for yaw in [0., 45., 90., 180., 270.] {
                let mut keys = ButtonInput::default();
                keys.press(key);
                let controls =
                    channels::movement_commands(movement(&options, &keys, &ButtonInput::default()));
                let affine = giants_game::uncached_pose::matrix(
                    giants_game::uncached_pose::Pose {
                        position: [0.; 3],
                        angles: [yaw, 0., 0.],
                        scale: 1.,
                    },
                    Precision::Double53,
                )
                .unwrap();
                let mut matrix = [0.; 16];
                matrix[..12].copy_from_slice(&affine);
                matrix[15] = 1.;
                let displacement = giants_game::mecc_control_target::direct(
                    matrix,
                    1.,
                    controls,
                    [1.; 2],
                    Precision::Double53,
                )
                .unwrap();
                let pose = Profile::normal(false)
                    .unclipped_pose([0.; 3], yaw, 0.)
                    .unwrap();
                let view = Mat4::from_cols_array(
                    &giants_game::mecc_camera_update::view(pose.eye, pose.forward, pose.up)
                        .unwrap(),
                );
                let screen_side = view.transform_vector3(Vec3::from_array(displacement)).x;
                assert!(
                    if action == "InpSideLeft" {
                        screen_side < -0.99
                    } else {
                        screen_side > 0.99
                    },
                    "{action} yaw={yaw} screen={screen_side}"
                );
            }
        }
    }
    #[test]
    fn brief_configured_jump_survives_release_and_zero_steps_but_not_focus_loss() {
        let mut options = ControlOptions::default();
        let row = control_layout::KABUTO
            .iter()
            .position(|v| v.0 == "InpKbJump")
            .unwrap();
        options.bind(2, row, "KeyJ");
        let mut keys = ButtonInput::default();
        let mouse = ButtonInput::default();
        let mut press = crate::mecc_input::ActionPress::default();
        keys.press(KeyCode::KeyJ);
        keys.release(KeyCode::KeyJ);
        assert!(!held(&options, "InpKbJump", &keys, &mouse));
        press.sample_edge(
            binding_pressed(&options, "InpKbJump", &keys, &mouse, true),
            true,
        );
        keys.clear();
        press.sample_edge(false, true); // Host update with no source step.
        assert!(press.take(false));
        assert!(!press.take(false)); // Several source steps must not repeat the edge.
        press.sample_edge(true, true);
        press.sample_edge(false, false);
        assert!(!press.take(false));
        press.sample_edge(true, true);
        press.clear(); // Menu/mission cancellation.
        assert!(!press.take(false));
    }
    #[test]
    fn attack_uses_kabuto_profile_binding() {
        let mut options = ControlOptions::default();
        let row = control_layout::KABUTO
            .iter()
            .position(|v| v.0 == "InpAttack")
            .unwrap();
        options.bind(2, row, "KeyK");
        let keys = ButtonInput::default();
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        assert!(!held(&options, "InpAttack", &keys, &mouse));
        mouse.clear();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyK);
        assert!(held(&options, "InpAttack", &keys, &mouse));
    }
    #[test]
    fn movement_uses_kabuto_profile_without_mecc_binding_aliases() {
        let mut options = ControlOptions::default();
        let row = control_layout::KABUTO
            .iter()
            .position(|v| v.0 == "InpRunFwd")
            .unwrap();
        options.bind(2, row, "KeyJ");
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        let mouse = ButtonInput::default();
        assert!(!held(&options, "InpRunFwd", &keys, &mouse));
        assert!(crate::mecc_input::pressed(
            Some(&options),
            crate::mecc_input::Action::Forward,
            &keys,
            &mouse,
            false
        ));
        keys.release(KeyCode::KeyW);
        keys.press(KeyCode::KeyJ);
        assert!(held(&options, "InpRunFwd", &keys, &mouse));
        assert!(!crate::mecc_input::pressed(
            Some(&options),
            crate::mecc_input::Action::Forward,
            &keys,
            &mouse,
            false
        ));
    }
}
