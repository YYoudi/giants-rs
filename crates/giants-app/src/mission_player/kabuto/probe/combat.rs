//! Explicit command-only graphical pilot through the common source driver.
//! It never sets actor state, readiness, target relationships or damage.
use super::*;

pub(crate) fn requested() -> bool {
    std::env::var("GIANTS_MISSION_KABUTO_INPUT").as_deref() == Ok("attack")
}
/// Released source cycles observed after the earned hit. The pilot then turns
/// Kabuto aside until the death place leaves his silhouette and walks him
/// backwards, so the following source camera uncovers it for the capture.
const RELEASED: u64 = 36;
const ASIDE_DEGREES: f32 = 28.;
const ASIDE_MAX: u64 = 120;
const RETREAT: u64 = 60;
#[derive(Resource, Default)]
pub(crate) struct State {
    ticket: Option<u64>,
    target: Option<giants_game::resident_states::Id>,
    profile: Option<giants_game::kabuto_step_draw::Profile>,
    number: u64,
    remainder: f64,
    hit: Option<u64>,
    /// Source step at which the death place left Kabuto's silhouette.
    aside: Option<u64>,
    accepted: bool,
    complete: bool,
}
/// Signed heading error in degrees from the actual owner towards a point.
fn heading_error(position: [f32; 3], heading: f32, destination: [f32; 3]) -> f32 {
    let dx = destination[0] - position[0];
    let dy = destination[1] - position[1];
    (dx.atan2(-dy).to_degrees() - heading + 180.).rem_euclid(360.) - 180.
}
pub(crate) fn update(world: &mut World) {
    let Some((ticket, owner, executable)) = world
        .resource::<crate::mission_runtime::Runtime>()
        .kabuto_input_source()
    else {
        return;
    };
    // The common preview admission reads the ordinary input owner before it
    // grants source camera control. Prepare that owner without sampling input;
    // otherwise this pilot waits for a preview mode that can never be entered.
    world.resource_scope(|world, mut input: Mut<super::super::Input>| {
        if input.ticket != ticket {
            super::super::adopt_ticket(world, &mut input, ticket, &executable);
        }
    });
    let front = world.resource::<crate::frontend_scene::Scene>();
    if front.flow.ticket != ticket
        || !crate::mission_showcase::kabuto_preview(world)
        || world.contains_resource::<crate::cinematic_camera::Cinematic>()
        || !world
            .resource::<crate::mission_environment::State>()
            .presentation_ready()
        || !world.resource::<crate::PipelinesReady>().0
        || !world.contains_resource::<crate::world_scene::Scene>()
        || !world
            .query::<&super::super::super::DrawnPlayer>()
            .iter(world)
            .any(|p| p.ticket == ticket)
    {
        return;
    }
    world.resource_scope(|world, mut state: Mut<State>| {
        if state.ticket != Some(ticket) {
            *state = State { ticket: Some(ticket), profile: Some(
                giants_game::kabuto_step_draw::Profile::read(&executable).expect("actual Kabuto event profile")
            ), ..Default::default() };
            let mut probe=world.resource_mut::<InputProbe>();
            let entries=probe.entries+1;
            *probe=InputProbe {ticket: Some(ticket), entries, ..Default::default()};
        }
        if state.complete { super::super::publish_camera(world); return; }
        // Explicit diagnostic length of the backward walk before the capture.
        let retreat=std::env::var("GIANTS_KABUTO_COMBAT_RETREAT").ok().map_or(RETREAT,|value| {
            let steps: u64=value.parse().expect("explicit retreat step count");
            assert!(steps<=240,"retreat diagnostic is bounded to 240 steps");
            steps
        });
        state.remainder += world.resource::<Time>().delta_secs_f64().min(0.1);
        let step=1./120.;
        while state.remainder+f64::EPSILON>=step && !state.complete {
            let after=state.hit.map(|at|state.number-at);
            let mut buttons=0;
            let axes=match after {
                None => {
                    // Before this ticket's first source step no reference query exists.
                    // Steer by roster eligibility alone; visual acceptance is read once
                    // an actual step has produced it.
                    let target=world.resource::<crate::mission_runtime::Runtime>()
                        .kabuto_attack_target(ticket,state.target,state.number>0).expect("actual Kabuto pilot owners");
                    state.target=Some(target.target);
                    state.accepted |= target.accepted==Some(true);
                    let error=heading_error(target.position,target.heading,target.destination);
                    let dx=target.destination[0]-target.position[0];
                    let dy=target.destination[1]-target.position[1];
                    let turn=error.clamp(-32.,32.) as i8;
                    let forward=if error.abs()<25. && dx*dx+dy*dy>400. {32} else {0};
                    // Diagnostic: hold the ordinary attack before visual acceptance.
                    let early=std::env::var_os("GIANTS_KABUTO_COMBAT_EARLY").is_some();
                    buttons=if (state.accepted||early) && dx*dx+dy*dy<900. {4} else {0};
                    [turn,0,forward,0]
                }
                Some(after) if after<RELEASED => [0;4],
                Some(after) if state.aside.is_none() && after<RELEASED+ASIDE_MAX => {
                    let target=world.resource::<crate::mission_runtime::Runtime>()
                        .kabuto_attack_target(ticket,state.target,true).expect("actual Kabuto pilot owners");
                    let error=heading_error(target.position,target.heading,target.destination);
                    if error.abs()>=ASIDE_DEGREES { state.aside=Some(state.number); }
                    [32,0,0,0]
                }
                // Ordinary backward walk from the turned heading.
                Some(_) => [0,0,-32,0],
            };
            super::super::advance_source(world,ticket,owner,state.profile.as_ref().unwrap(),
                giants_game::player_input_channels::Commands { axes,buttons },step as f32)
                .unwrap_or_else(|e|panic!("Kabuto graphical attack frame{} refused: {e}",state.number+1));
            state.number+=1;
            state.remainder-=step;
            let runtime=world.resource::<crate::mission_runtime::Runtime>();
            assert!(runtime.startup().is_err(),"source pilot must not earn native admission");
            let contact=runtime.kabuto_attack_contact(ticket,state.target.unwrap()).expect("actual Kabuto pilot contact owners");
            if contact.damage.is_some_and(|(damage,limit)|damage>=limit) {
                if state.hit.is_none() {
                    println!("kabuto_graphical_attack_contact ticket={ticket} frame={} target={:?} damage={:?} score={} counter={} death_effects={} death_bodies={} owner={:?} target_position={:?} death_bounds={:?} supplied_commands=true os_input=false",state.number,state.target,contact.damage,contact.score,contact.counter,contact.death_effects,contact.death_bodies,contact.owner_position,contact.target_position,contact.death_bounds);
                    state.hit=Some(state.number);
                }
                assert!(contact.death_bodies>1,"actual shared death children required");
            }
            if let Some(at)=state.hit {
                // Released continuation, the turn and the retreat never replay credit.
                assert_eq!((contact.score,contact.counter),(40,0));
                let after=state.number-at;
                let settled=state.aside.is_some_and(|since|state.number>=since+retreat);
                if matches!(after,RELEASED) || state.aside==Some(state.number) || settled {
                    println!("kabuto_graphical_death_observation ticket={ticket} frame={} cycles_after_hit={} death_effects={} death_bodies={} owner={:?} owner_heading={:?} target_position={:?} death_bounds={:?} observation_only=true",state.number,after,contact.death_effects,contact.death_bodies,contact.owner_position,contact.owner_heading,contact.target_position,contact.death_bounds);
                }
                if settled {
                    state.complete=true;
                    world.resource_mut::<InputProbe>().complete=true;
                    println!("kabuto_graphical_attack_finished ticket={ticket} frames={} released_cycles={RELEASED} aside_cycles={:?} retreat_cycles={retreat} actual_hit=true hit_score={} objective_counter={} target_injected=false pose_injected=false native_ready=false supplied_commands=true os_input=false",state.number,state.aside.map(|since|since-at),contact.score,contact.counter);
                }
            }
            assert!(state.number<3600,"real approach/contact did not reach its endpoint");
        }
        super::super::publish_camera(world);
        assert_world_camera(world);
        world.resource_mut::<crate::world_scene::Scene>().cinematic_capture_ready=false;
    });
}
