//! Explicit graphical control of the real menu-mounted source owner. Supplied
//! commands are not OS input; native Pending and frontend admission stay real.
use bevy::prelude::*;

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
