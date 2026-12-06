//! Explicit graphical control of the real menu-mounted source owner. Supplied
//! commands are not OS input; native Pending and frontend admission stay real.
use bevy::prelude::*;
pub(crate) mod combat;

pub(crate) fn input_requested() -> bool {
    matches!(
        std::env::var("GIANTS_MISSION_KABUTO_INPUT").as_deref(),
        Ok("1" | "attack")
    )
}
#[derive(Resource, Default)]
pub(crate) struct InputProbe {
    ticket: Option<u64>,
    seconds: f32,
    initial: Option<([f32; 3], [f32; 3])>,
    before_look: Option<[u32; 12]>,
    entries: u32,
    saw_air: bool,
    landed: bool,
    attacking: bool,
    pub(crate) complete: bool,
}
/// Explicit physical-resource fixture. Uses the normal menu capability and real
/// input system; it neither calls advance_source nor supplies Windows events.
pub(crate) fn inject_input(world: &mut World) {
    if !input_requested() || combat::requested() {
        return;
    }
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyW);
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::AltLeft);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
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
    assert_world_camera(world);
    let eye = candidate.eye;
    let jump = runtime.kabuto_jump_observation(ticket);
    let pending = runtime.kabuto_attack_pending(ticket);
    let rotation: [f32; 12] = candidate.camera.view[..12].try_into().unwrap();
    let rotation = rotation.map(f32::to_bits);
    let dt = world.resource::<Time>().delta_secs().min(0.1);
    world.resource_scope(|world, mut probe: Mut<InputProbe>| {
        if probe.ticket != Some(ticket) {
            let entries=probe.entries+1;
            *probe = InputProbe { ticket: Some(ticket), initial: Some((position, eye)), entries, ..Default::default() };
        }
        if probe.complete { return; }
        probe.seconds += dt;
        if probe.seconds>=2.2 && let Some((height,floor,clip,grounded,effect))=jump {
            probe.saw_air|=height>floor+1.;
            probe.landed|=probe.saw_air && grounded && effect && !matches!(clip,154|155|157|162|166..=171|188);
        }
        if (2.25..2.45).contains(&probe.seconds) {
            world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::AltLeft);
        }
        if (0.5..2.).contains(&probe.seconds) || (probe.entries.is_multiple_of(2) && (2.2..3.).contains(&probe.seconds)) {
            world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
        } else if (3.5..4.5).contains(&probe.seconds) {
            probe.before_look.get_or_insert(rotation);
            world.resource_mut::<bevy::input::mouse::AccumulatedMouseMotion>().delta = Vec2::new(1.5, 0.5);
        } else if (4.6..5.8).contains(&probe.seconds) {
            // Ordinary configured attack through the real input system.
            world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            probe.attacking |= pending;
        } else if probe.seconds >= 6. {
            let (initial, initial_eye) = probe.initial.unwrap();
            assert_ne!(probe.before_look.expect("mouse fixture was not sampled"), rotation, "source camera did not consume mouse input");
            assert!(Vec3::from_array(position).distance(Vec3::from_array(initial)) > 1., "normal Kabuto input did not move the actor");
            assert!(Vec3::from_array(eye).distance(Vec3::from_array(initial_eye)) > 1., "normal Kabuto source camera did not follow");
            assert!(world.resource::<super::Input>().failure.is_none(), "normal source input quarantined");
            assert!(world.resource::<crate::mission_runtime::Runtime>().startup().is_err());
            assert!(probe.saw_air && probe.landed,"normal jump input did not complete actual airborne/ground/effect/recovery path");
            probe.complete = true;
            println!("kabuto_menu_input_finished ticket={ticket} initial={initial:?} position={position:?} initial_eye={initial_eye:?} eye={eye:?} saved_map_keyboard=true mouse_resource=true jump_airborne_landing=true running_jump={} released=true supplied_input=true attack_resource=true attack_definition_retained={} os_input=false native_initializer_ack=false ready=false",probe.entries.is_multiple_of(2),probe.attacking);
        }
    });
}

/// Inspect the actual material uploads, not only the camera resource. Terrain
/// owns separate clip/UV buffers from the object SourceView.
fn assert_world_camera(world: &World) {
    use bevy::render::storage::{ShaderBuffer, ShaderBufferData};
    let scene = world.resource::<crate::world_scene::Scene>();
    let camera = scene.validation_camera.as_ref().expect("published camera");
    let buffers = world.resource::<Assets<ShaderBuffer>>();
    let terrain = world.resource::<Assets<crate::world_scene::WorldColorMaterial>>();
    let mut count = 0;
    for (_, material) in terrain.iter() {
        for (handle, expected) in [
            (&material.clip_from_bevy, camera.clip_from_bevy()),
            (
                &material.uv_from_bevy,
                camera.uv_from_bevy(material.class, material.reciprocal),
            ),
            (
                &material.additional_uv_from_bevy,
                camera.uv_from_bevy(material.class, material.additional_reciprocal),
            ),
        ] {
            let ShaderBufferData::Initialized { data, .. } =
                &buffers.get(handle).expect("terrain camera buffer").data
            else {
                panic!("terrain camera buffer uninitialized")
            };
            let values: Vec<_> = data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|v| f32::from_le_bytes(*v))
                .collect();
            assert_eq!(
                values.as_slice(),
                expected.to_cols_array(),
                "terrain camera upload is stale"
            );
        }
        count += 1;
    }
    assert!(
        count > 0,
        "graphical control requires actual terrain materials"
    );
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
    super::publish_camera(world);
}
