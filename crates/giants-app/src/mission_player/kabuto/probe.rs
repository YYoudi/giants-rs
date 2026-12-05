//! Explicit graphical control of the real menu-mounted source owner. Supplied
//! commands are not OS input; native Pending and frontend admission stay real.
use bevy::prelude::*;

pub(crate) fn input_requested() -> bool {
    std::env::var("GIANTS_MISSION_KABUTO_INPUT").as_deref() == Ok("1")
}
#[derive(Resource, Default)]
pub(crate) struct InputProbe {
    ticket: Option<u64>,
    seconds: f32,
    initial: Option<([f32; 3], [f32; 3])>,
    before_look: Option<[u32; 12]>,
    pub(crate) complete: bool,
}
/// Explicit physical-resource fixture. Uses the normal menu capability and real
/// input system; it neither calls advance_source nor supplies Windows events.
pub(crate) fn inject_input(world: &mut World) {
    if !input_requested() {
        return;
    }
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyW);
    if !crate::mission_showcase::kabuto_preview(world)
        || world.contains_resource::<crate::cinematic_camera::Cinematic>()
    {
        return;
    }
    let runtime = world.resource::<crate::mission_runtime::Runtime>();
    let Some((ticket, body)) = runtime.kabuto_body() else {
        return;
    };
    let position = [body.matrix[3], body.matrix[7], body.matrix[11]];
    let candidate = runtime.environment_candidate().unwrap().unwrap();
    let eye = candidate.eye;
    let rotation: [f32; 12] = candidate.camera.view[..12].try_into().unwrap();
    let rotation = rotation.map(f32::to_bits);
    let dt = world.resource::<Time>().delta_secs().min(0.1);
    world.resource_scope(|world, mut probe: Mut<InputProbe>| {
        if probe.ticket != Some(ticket) {
            *probe = InputProbe { ticket: Some(ticket), initial: Some((position, eye)), ..Default::default() };
        }
        if probe.complete { return; }
        probe.seconds += dt;
        if (0.5..2.).contains(&probe.seconds) {
            world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
        } else if (2.5..3.5).contains(&probe.seconds) {
            probe.before_look.get_or_insert(rotation);
            world.resource_mut::<bevy::input::mouse::AccumulatedMouseMotion>().delta = Vec2::new(1.5, 0.5);
        } else if probe.seconds >= 4. {
            let (initial, initial_eye) = probe.initial.unwrap();
            assert_ne!(probe.before_look.expect("mouse fixture was not sampled"), rotation, "source camera did not consume mouse input");
            assert!(Vec3::from_array(position).distance(Vec3::from_array(initial)) > 1., "normal Kabuto input did not move the actor");
            assert!(Vec3::from_array(eye).distance(Vec3::from_array(initial_eye)) > 1., "normal Kabuto source camera did not follow");
            assert!(world.resource::<super::Input>().failure.is_none(), "normal source input quarantined");
            assert!(world.resource::<crate::mission_runtime::Runtime>().startup().is_err());
            probe.complete = true;
            println!("kabuto_menu_input_finished ticket={ticket} initial={initial:?} position={position:?} initial_eye={initial_eye:?} eye={eye:?} saved_map_keyboard=true mouse_resource=true released=true supplied_input=true os_input=false native_initializer_ack=false ready=false");
        }
    });
}

#[derive(Resource, Default)]
pub(crate) struct State {
    ticket: Option<u64>,
    number: u64,
    remainder: f64,
    profile: Option<giants_game::kabuto_step_draw::Profile>,
    complete: bool,
}
impl State {
    pub(crate) fn complete(&self) -> bool {
        self.complete
    }
}
pub(super) fn update(world: &mut World) {
    let source = world
        .resource::<crate::mission_runtime::Runtime>()
        .kabuto_input_source();
    let Some((ticket, owner, executable)) = source else {
        return;
    };
    let front = world.resource::<crate::frontend_scene::Scene>();
    if front.flow.ticket != ticket
        || front.flow.phase != giants_game::mission_loading::Phase::AwaitingRuntime
    {
        return;
    }
    if world.contains_resource::<crate::cinematic_camera::Cinematic>()
        || !world
            .resource::<crate::mission_environment::State>()
            .presentation_ready()
        || !world.resource::<crate::PipelinesReady>().0
        || !world.contains_resource::<crate::world_scene::Scene>()
        || !world
            .query::<&super::super::DrawnPlayer>()
            .iter(world)
            .any(|p| p.ticket == ticket)
    {
        return;
    }
    world.resource_scope(|world,mut state:Mut<State>| {
        if state.ticket!=Some(ticket) {
            *state=State { ticket:Some(ticket),profile:Some(giants_game::kabuto_step_draw::Profile::read(&executable).expect("Kabuto motion profile")), ..Default::default() };
        }
        if state.complete {publish_camera(world);return;}
        state.remainder+=world.resource::<Time>().delta_secs_f64().min(0.1);
        let step=1./120.;
        while state.remainder+f64::EPSILON>=step && state.number<900 {
            let axes=match state.number {0..240=>[0;4],240..244=>[8,4,32,0],244..840=>[0,0,32,0],_=>[0;4]};
            let result=super::advance_source(world,ticket,owner,state.profile.as_ref().unwrap(),
                giants_game::player_input_channels::Commands {axes,buttons:0},step as f32);
            result.unwrap_or_else(|e|panic!("Kabuto graphical source cycle {} refused: {e}",state.number+1));
            state.number+=1;
            state.remainder-=step;
            let runtime=world.resource::<crate::mission_runtime::Runtime>();
            assert!(runtime.startup().is_err(),"source diagnostic cannot earn ordinary readiness");
            if matches!(state.number,1|240|244|840|900) {
                let (_,body)=runtime.kabuto_body().expect("current Kabuto source body");
                let candidate=runtime.environment_candidate().unwrap().unwrap();
                println!("kabuto_motion_source ticket={ticket} frame={} owner={owner:?} position={:?} eye={:?} supplied_commands=true os_input=false native_initializer_ack=false ready=false",
                    state.number,[body.matrix[3],body.matrix[7],body.matrix[11]],candidate.eye);
            }
        }
        publish_camera(world);
        world.resource_mut::<crate::world_scene::Scene>().cinematic_capture_ready=false;
        if state.number==900 {
            state.complete=true;
            println!("kabuto_motion_source_finished ticket={ticket} frames=900 idle=240 walk_turn=600 released=60 source_camera=true native_initializer_ack=false ready=false");
        }
    });
}

fn publish_camera(world: &mut World) {
    let candidate = world
        .resource::<crate::mission_runtime::Runtime>()
        .environment_candidate()
        .expect("current Kabuto camera")
        .expect("Kabuto scene candidate");
    let mut scene = world.resource_mut::<crate::world_scene::Scene>();
    scene.validation_camera = Some(candidate.camera);
    scene.camera_source = candidate.camera_source;
    scene.camera_origin = Some(candidate.eye);
}
