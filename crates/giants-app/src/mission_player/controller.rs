//! Selected-mission movement and animation, gated by real gameplay ownership.
//! The explicit internal replay exercises the same controller while staging;
//! it does not advance the campaign flow or synthesize readiness messages.
use super::*;
use bevy::input::mouse::AccumulatedMouseMotion;

/// Explicit input fixture only: routes by ordinary movement to an actual shop
/// anchor. It never writes position, stock, ownership, ammo or damage.
fn shop_probe() -> bool {
    std::env::var("GIANTS_MISSION_SHOP_PROBE").as_deref() == Ok("1")
}
fn shop_fire_probe() -> bool {
    shop_probe() && std::env::var("GIANTS_MISSION_WEAPON_FIRE_PROBE").as_deref() == Ok("1")
}
fn shop_fire_delay() -> u32 {
    if std::env::var("GIANTS_MISSION_WEAPON_CYCLE_PROBE").as_deref() == Ok("1") {
        120
    } else {
        0
    }
}
/// Combine the two supplied-input pilots without moving either actor directly.
fn shop_building_probe() -> bool {
    shop_fire_probe() && crate::frontend_scene::building_interaction_probe()
}

type PlayerDraw<'a> = (
    &'a Mesh3d,
    &'a mut Visibility,
    Option<&'a DrawnPlayer>,
    Option<&'a HeldPart>,
    Option<&'a super::DrawnArms>,
);

#[derive(Component)]
pub(crate) struct Controller {
    ticket: u64,
    audio_active: bool,
    audio_special: i32,
    state: crate::mecc_dev_scene::State,
    remainder: f64,
    flight_audio_dt: f32,
    boost_press: crate::mecc_input::ActionPress,
    fire_press: crate::mecc_input::ActionPress,
    next_weapon_press: crate::mecc_input::ActionPress,
    /// Supplied press edge of the declared grenade binding.
    grenade_press: crate::mecc_input::ActionPress,
    previous_weapon_press: crate::mecc_input::ActionPress,
    steps: u32,
    replay: bool,
    input_handoff: bool,
    staging_replay: bool,
    fire_replay: bool,
    finish_step: u32,
    pub(crate) replay_done: bool,
    was_active: bool,
    owned_motion_failed: bool,
    normal_health_bound: bool,
    world_signals_failed: bool,
    weapon_effect_failed: bool,
    npc_failed: bool,
    ripper_failed: bool,
    building_failed: bool,
    building_probe_target: Option<u32>,
    building_probe_entry: Option<[f32; 3]>,
    building_probe_terminal: bool,
    // Input-fixture memory only: release RMB long enough to recharge, as a
    // player would. Never changes fuel, actor pose or the ordinary jet service.
    probe_recharge: bool,
    shop_fire_start: Option<u32>,
    /// First tick after the purchase of the throw control.
    throw_probe_start: Option<u32>,
    shop_fire_release: Option<u32>,
    ripper_navigation: ripper_probe::Navigation,
    probe_route: Option<route_probe::Route>,
    probe_hunt_route: Option<route_probe::Route>,
    probe_was_defending: bool,
    probe_escape: route_probe::Escape,
    owned_backend: bool,
    owned_audio_backend: bool,
    owned_jet_probe: bool,
    normal_jet: Option<Result<super::jet::Presentation, String>>,
    normal_jet_frames: Vec<giants_game::mecc_jet_presentation::Frame>,
    owned_replay: bool,
    descent_replay: bool,
    descent_capture: bool,
    landing_failed: bool,
    landing_capture: bool,
    owned_draw_reported: bool,
    owned_input: giants_game::player_input_channels::State,
    pending_mouse: Vec2,
    initial: [f32; 3],
    minimum_fuel: f32,
    maximum_height: f32,
    animated: bool,
    initial_weapon: Option<[f32; 16]>,
    weapon_changed: bool,
    subjective: giants_game::subjective_player::Playback,
    subjective_error: bool,
    subjective_last_slot: Option<u8>,
    subjective_updates: u32,
    subjective_draw_visible: Option<bool>,
    reticle_error: Option<String>,
    reticle_probe_fire: u32,
    reticle_capture_scheduled: bool,
    // Supplied-test relocations, consumed in list order.
    teleports: Vec<test_teleport::Teleport>,
    teleported: bool,
    teleport_failure: Option<String>,
    // Ground chosen near the selected building by an earlier relocation.
    relocation_stand: Option<[f32; 3]>,
    // Held state of the relocation keys at the previous controlled step.
    teleport_keys_down: Vec<KeyCode>,
}
impl Controller {
    pub(crate) fn equipment_ticket(&self) -> u64 {
        self.ticket
    }
    pub(crate) fn equip_weapon_art(
        &mut self,
        icon: i32,
        weapon: giants_game::held_weapon::Weapon,
    ) -> Result<(), String> {
        if self.owned_backend || self.owned_motion_failed {
            return Err("ordinary weapon art requires its unfailed presentation controller".into());
        }
        self.state.weapon = weapon;
        self.state.presented_weapon_icon = icon;
        self.subjective.frame = None;
        self.state.set_subjective_weapon(None);
        Ok(())
    }
    pub(crate) fn equipment_pose(&self) -> Result<Option<[f32; 16]>, String> {
        if !self.state.alive() || self.state.first_person_view() {
            return Ok(None);
        }
        self.state.render_weapon_matrix().map_err(|e| e.to_string())
    }
    pub(crate) fn equipment_visibility(&self) -> (bool, bool) {
        (self.state.alive(), self.state.first_person_view())
    }
    /// Standable ground at `distance` from a declared anchor, starting on the
    /// side the player currently is. Navigation only: the ordinary movement,
    /// collision and mission services stay the only writers afterwards.
    fn place_near(
        &mut self,
        anchor: test_teleport::Anchor,
        distance: f32,
        runtime: &mut Runtime,
        shops: &crate::mission_shops::State,
        terrain: &giants_formats::gti::Terrain,
    ) -> Result<[f32; 3], String> {
        let position = self.state.mission_snapshot().0;
        let center = match anchor {
            test_teleport::Anchor::Shop => shops.probe_goal(runtime, self.ticket)?,
            test_teleport::Anchor::Building => {
                let objectives = crate::frontend_scene::building_objectives_probe()
                    .then(|| runtime.campaign_death_targets(self.ticket));
                let (id, point) = self
                    .state
                    .buildings
                    .probe_target(position, self.building_probe_target, objectives.as_deref())
                    .ok_or("no declared damageable building to relocate near")?;
                // The building fixture then keeps this selected owner.
                self.building_probe_target = Some(id);
                point
            }
        };
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            terrain,
            1. / terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        let toward = [position[0] - center[0], position[1] - center[1]];
        let toward = if toward[0].hypot(toward[1]) < 1. {
            [1., 0.]
        } else {
            toward.map(|v| v / toward[0].hypot(toward[1]))
        };
        let colliders = self.state.mission_colliders();
        (0..=12i32)
            .flat_map(|step| [step, -step])
            .find_map(|eighths| {
                let angle = eighths as f32 * std::f32::consts::FRAC_PI_8;
                let (sin, cos) = angle.sin_cos();
                let side = [
                    toward[0] * cos - toward[1] * sin,
                    toward[0] * sin + toward[1] * cos,
                ];
                let at = [
                    center[0] + side[0] * distance,
                    center[1] + side[1] * distance,
                ];
                let sample = query.sample(at).ok()?;
                let obstructed = colliders.iter().any(|object| {
                    let bounds = object.fields.bounds;
                    at[0] >= bounds.min[0] - 8.
                        && at[0] <= bounds.max[0] + 8.
                        && at[1] >= bounds.min[1] - 8.
                        && at[1] <= bounds.max[1] + 8.
                        && sample.height + 20. >= bounds.min[2]
                        && sample.height <= bounds.max[2] + 8.
                });
                (sample.in_bounds && sample.height >= 0. && sample.plane[2] >= 0.5 && !obstructed)
                    .then(|| [at[0], at[1], sample.height + 12.])
            })
            .ok_or_else(|| "no standable ground near the declared anchor".to_string())
    }
    /// Supplied-test relocation: run the first pending request whose trigger
    /// is met. The ordinary route to that point is skipped, never validated.
    fn apply_test_teleport(
        &mut self,
        runtime: &mut Runtime,
        shops: &crate::mission_shops::State,
        keys: &ButtonInput<KeyCode>,
        terrain: &giants_formats::gti::Terrain,
    ) {
        if let Some(error) = &self.teleport_failure {
            eprintln!(
                "mission_test_teleport_refused ticket={} reason={error:?} applied=false",
                self.ticket
            );
            self.teleport_failure = None;
        }
        // One relocation per physical press: the held state is compared with
        // the previous controlled step, not with the render frame.
        let pressed: Vec<KeyCode> = self
            .teleports
            .iter()
            .filter_map(|request| match request.trigger {
                test_teleport::Trigger::Key(code) => keys.pressed(code).then_some(code),
                _ => None,
            })
            .collect();
        let fresh: Vec<KeyCode> = pressed
            .iter()
            .copied()
            .filter(|code| !self.teleport_keys_down.contains(code))
            .collect();
        self.teleport_keys_down = pressed;
        // Ordered requests wait for their turn; keys never block them and stay.
        let ticket = self.ticket;
        let mut waiting = false;
        let Some(index) = self
            .teleports
            .iter()
            .enumerate()
            .find_map(|(index, request)| {
                if waiting {
                    return None;
                }
                match request.trigger {
                    test_teleport::Trigger::Key(code) => fresh.contains(&code).then_some(index),
                    test_teleport::Trigger::Step(step) => {
                        waiting = self.steps < step;
                        (!waiting).then_some(index)
                    }
                    test_teleport::Trigger::ShopClosed => {
                        waiting = !(shops.probe_complete && !shops.captures(ticket));
                        (!waiting).then_some(index)
                    }
                    test_teleport::Trigger::BuildingContacted => {
                        waiting = !self
                            .building_probe_target
                            .is_some_and(|id| self.state.buildings.probe_contacts(id) > 0);
                        (!waiting).then_some(index)
                    }
                }
            })
        else {
            return;
        };
        let request = self.teleports[index];
        let from = self.state.mission_snapshot().0;
        let placed = match request.place {
            test_teleport::Place::At(at) => Ok(at),
            test_teleport::Place::Start => Ok(self.initial),
            test_teleport::Place::Stand => self
                .relocation_stand
                .ok_or_else(|| "no earlier building stand to return to".to_string()),
            test_teleport::Place::Near { anchor, distance } => {
                self.place_near(anchor, distance, runtime, shops, terrain)
            }
        };
        let placed = placed.and_then(|at| runtime.test_relocate_player(ticket, at).map(|()| at));
        if !matches!(request.trigger, test_teleport::Trigger::Key(_)) {
            self.teleports.remove(index);
        }
        match placed {
            Ok(at) => {
                // The development backend owns its motion copy; the owned
                // backend reads the relocated actor on its next frame.
                self.state.accept_test_relocation(at);
                self.probe_route = None;
                self.probe_hunt_route = None;
                self.probe_escape = Default::default();
                // A building stand is kept for the relocation after contact.
                if matches!(
                    request.place,
                    test_teleport::Place::Near {
                        anchor: test_teleport::Anchor::Building,
                        ..
                    }
                ) {
                    self.relocation_stand = Some(at);
                }
                self.teleported = true;
                test_teleport::mark_applied();
                println!(
                    "mission_test_teleport ticket={} step={} trigger={:?} place={:?} from={from:?} to={at:?} motion_restarted_at_rest=true inventory_health_equipment_untouched=true ordinary_route_skipped=true",
                    self.ticket, self.steps, request.trigger, request.place
                );
            }
            Err(error) => {
                eprintln!(
                    "mission_test_teleport_refused ticket={} step={} trigger={:?} place={:?} reason={error:?} applied=false",
                    self.ticket, self.steps, request.trigger, request.place
                );
            }
        }
    }
    fn refresh_contacts(
        &mut self,
        runtime: &mut crate::mission_runtime::Runtime,
    ) -> Result<(), String> {
        let mut contacts = Vec::new();
        if !self.npc_failed {
            match runtime.npc_contact_snapshots(self.ticket) {
                Ok(vimps) => contacts.extend(vimps),
                Err(error) => {
                    self.npc_failed = true;
                    error!(
                        "mission_vimp_contacts_refused ticket={} error={error} fallback=false",
                        self.ticket
                    );
                }
            }
        }
        if !self.ripper_failed {
            match runtime.ripper_contact_snapshots(self.ticket) {
                Ok(rippers) => contacts.extend(rippers),
                Err(error) => {
                    self.ripper_failed = true;
                    error!(
                        "mission_ripper_contacts_refused ticket={} error={error} fallback=false",
                        self.ticket
                    );
                }
            }
        }
        // A quarantined family contributes no stale shapes. The other family's
        // real completed submissions remain independent of that failure.
        let contacts = runtime.order_npc_contacts(self.ticket, contacts)?;
        self.state.set_mission_contacts(self.ticket, contacts)
    }

    pub(crate) fn building_cancel_snapshot(&self) -> Option<(u64, u64, usize)> {
        (self.replay_done && self.building_probe_terminal && !self.building_failed).then_some((
            self.state.buildings.effects.births,
            self.state.buildings.effects.retired,
            self.state.buildings.effects.active(),
        ))
    }
    pub(crate) fn building_effect_draws(
        &self,
        ticket: u64,
        view: [f32; 16],
        detail: Option<([f32; 3], f32)>,
    ) -> Result<Vec<crate::mission_runtime::NpcDraw>, String> {
        if self.ticket != ticket || self.building_failed {
            return Ok(vec![]);
        }
        self.state.buildings.draws(view, detail)
    }
}
impl Controller {
    fn campaign_probe() -> bool {
        crate::frontend_scene::objective_interaction_probe()
            || Self::meat_probe()
                && std::env::var("GIANTS_MISSION_CAMPAIGN_PROBE").as_deref() == Ok("1")
    }
    fn meat_probe() -> bool {
        crate::frontend_scene::vimp_interaction_probe()
            && std::env::var("GIANTS_MISSION_MEAT_PROBE").as_deref() == Ok("1")
    }
    fn vimp_contact_probe() -> bool {
        crate::frontend_scene::vimp_interaction_probe()
            && std::env::var("GIANTS_MISSION_VIMP_CONTACT_PROBE").as_deref() == Ok("1")
    }
    pub(crate) fn vimp_contact_capture_done(&self) -> bool {
        Self::vimp_contact_probe()
            && self.replay_done
            && self.state.mission_npc_contact_responses() > 0
    }
    pub(crate) fn vimp_death_capture_done(&self) -> bool {
        crate::frontend_scene::vimp_interaction_probe()
            && std::env::var("GIANTS_MISSION_VIMP_DEATH_CAPTURE").as_deref() == Ok("1")
            && self.replay_done
            && self.finish_step < 6000
    }
    pub(crate) fn jet_clock_source(&self) -> &'static str {
        if self.owned_backend {
            "owned_world"
        } else {
            "ordinary_presentation"
        }
    }
    pub(crate) fn jet_frames(
        &self,
    ) -> Option<(u64, u64, &[giants_game::mecc_jet_presentation::Frame])> {
        if !self.was_active {
            return None;
        }
        let frames = if self.owned_backend {
            self.state.owned_jet_frames()?
        } else {
            self.normal_jet.as_ref()?.as_ref().ok()?;
            self.normal_jet_frames.as_slice()
        };
        (!frames.is_empty()).then_some((self.ticket, u64::from(self.steps), frames))
    }
    /// Explicit diagnostic endpoint: stop the replay once the purchased shop
    /// weapon's reticle first reaches the requested advisory state.
    fn reticle_capture() -> Option<&'static str> {
        match std::env::var("GIANTS_MISSION_RETICLE_CAPTURE")
            .ok()
            .as_deref()
        {
            Some("lock") => Some("lock"),
            Some("range") => Some("range"),
            _ => None,
        }
    }
    /// Acquired local-player prepass for the reticle of the selected weapon.
    /// The view is this controller's own camera-center aim, the ray its shots
    /// follow. A refusal keeps the reticle neutral and is reported once per
    /// distinct cause; no header, pose or collision mesh is ever substituted.
    fn update_reticle(
        &mut self,
        runtime: &mut crate::mission_runtime::Runtime,
        terrain: Option<&giants_game::terrain_queries::StaticTerrainQuery<'_>>,
    ) {
        let ticket = self.ticket;
        let step = u64::from(self.steps) + 1;
        let probe = Controller::reticle_capture().is_some()
            && (self.steps.is_multiple_of(600) || self.reticle_probe_fire > 0);
        let result = match (terrain, self.pistol()) {
            (Some(terrain), Some(pistol)) => {
                let (camera, _, _) = self.state.subjective_inputs();
                match giants_game::mecc_aim::direction(camera.angles) {
                    Ok(forward) => runtime.update_controlled_reticle(
                        ticket,
                        crate::mission_runtime::ReticleView {
                            camera,
                            viewport_origin: camera.position,
                            viewport_forward: forward,
                        },
                        giants_game::mecc_target_owned::Declaration {
                            selector: pistol.definition.id,
                            range: pistol.definition.range,
                        },
                        // Supplied per-step collision-vertex epoch: it lets the
                        // shared buffer re-check animation time. It is not an
                        // inferred simulation frame.
                        u32::try_from(step).unwrap_or(u32::MAX).max(1),
                        terrain,
                    ),
                    Err(error) => Err(error.to_owned()),
                }
            }
            _ => Err("reticle requires its terrain query and prepared weapon".to_owned()),
        };
        match result {
            Ok(scan) => {
                self.reticle_error = None;
                if self.reticle_probe_fire > 0 {
                    self.reticle_probe_fire -= 1;
                }
                if probe
                    && let Ok(text) = runtime.reticle_diagnostics(
                        ticket,
                        &scan,
                        std::env::var("GIANTS_MISSION_BUILDING_CLASS")
                            .ok()
                            .and_then(|class| class.parse().ok())
                            .unwrap_or(-1),
                    )
                {
                    println!(
                        "mission_reticle_probe ticket={ticket} step={step} range={} firing={} {text}",
                        self.pistol().map_or(0., |pistol| pistol.definition.range),
                        self.reticle_probe_fire > 0
                    );
                }
            }
            Err(error) => {
                if self.reticle_error.as_deref() != Some(error.as_str()) {
                    self.reticle_error = Some(error.clone());
                    eprintln!(
                        "mission_reticle_refused ticket={ticket} step={step} reason={error:?} neutral=true"
                    );
                }
            }
        }
    }
    fn update_normal_jet(&mut self, runtime: &mut crate::mission_runtime::Runtime) {
        if self.owned_motion_failed {
            self.normal_jet_frames.clear();
            return;
        }
        if matches!(self.normal_jet, Some(Err(_))) {
            return;
        }
        let result = (|| {
            let (session, owner) = runtime.controlled_jet_session_mut(self.ticket)?;
            if self.normal_jet.is_none() {
                self.normal_jet = Some(super::jet::Presentation::new(session, owner));
            }
            let producer = self
                .normal_jet
                .as_mut()
                .unwrap()
                .as_mut()
                .map_err(|error| error.clone())?;
            producer.advance(
                session,
                u64::from(self.steps) + 1,
                1. / 120.,
                self.state.normal_jet_parent(),
            )
        })();
        match result {
            Ok(frames) => self.normal_jet_frames = frames,
            Err(error) => {
                eprintln!(
                    "mission_normal_jet_refused ticket={} reason={error:?}",
                    self.ticket
                );
                self.normal_jet = Some(Err(error));
                self.normal_jet_frames.clear();
            }
        }
    }
    fn update_subjective(
        &mut self,
        player: &giants_game::player_initial::Prepared,
        runtime: &crate::mission_runtime::Runtime,
        dt: f32,
        held: bool,
    ) {
        let (camera, scale, motion) = self.state.subjective_inputs();
        if self.state.weapon.class != player.weapon.class {
            self.subjective.frame = None;
            self.state.set_subjective_weapon(None);
            self.subjective.observe(camera);
            return;
        }
        if !self.state.first_person_view() || !self.state.alive() {
            self.subjective.observe(camera);
            self.state.set_subjective_weapon(None);
            return;
        }
        let result = (|| -> Result<(), String> {
            let resources = player.subjective.as_ref().map_err(Clone::clone)?;
            let spec = runtime.player_state_specification(self.ticket, 0x70)?;
            self.subjective.step(
                resources,
                spec,
                &player.weapon,
                player.equipment.weapons[0],
                camera,
                scale,
                motion,
                held,
                dt,
            )
        })();
        match result {
            Ok(()) => {
                self.subjective_updates += 1;
                let frame = self.subjective.frame.as_ref().unwrap();
                self.state.set_subjective_weapon(Some(frame.weapon_matrix));
                if self.subjective_last_slot != Some(frame.slot) {
                    println!(
                        "mission_subjective_pose ticket={} slot={} tick={} seconds={} updates={} weapon_reference=1 corrections_applied=true unblended=true input_flag_phase_verified=false actor_backend_ready=false",
                        self.ticket, frame.slot, frame.tick, frame.seconds, self.subjective_updates
                    );
                    self.subjective_last_slot = Some(frame.slot);
                }
            }
            Err(error) => {
                self.subjective.frame = None;
                self.state.set_subjective_weapon(None);
                if !self.subjective_error {
                    println!(
                        "mission_subjective_refused ticket={} reason={error:?} actor_backend_ready=false",
                        self.ticket
                    );
                    self.subjective_error = true;
                }
            }
        }
    }
    pub(crate) fn actor_audio_position(&self) -> [f32; 3] {
        self.state.mission_snapshot().0
    }
    pub(crate) fn set_carried_load(&mut self, carried: bool) -> Result<(), &'static str> {
        if let Some([mass, gravity]) = self.state.set_carried_load(carried)? {
            println!(
                "mission_carried_load ticket={} enabled={carried} mass_bits={} gravity_bits={} source=owned_pickup_state actor_backend_ready=false",
                self.ticket,
                mass.to_bits(),
                gravity.to_bits()
            );
        }
        Ok(())
    }
    pub(crate) fn carried_matrix(
        &self,
        actor: &giants_game::carried_actor::Prepared,
        child_seconds: f32,
    ) -> Result<[f32; 16], Box<dyn std::error::Error>> {
        self.state.carried_matrix(actor, child_seconds)
    }
    pub(crate) fn carried_parent_point(
        &self,
        actor: &giants_game::carried_actor::Prepared,
    ) -> Result<[f32; 3], String> {
        self.state
            .carried_parent_point(actor)
            .map_err(|e| e.to_string())
    }
    pub(crate) fn carried_matrix_from_reference(
        &self,
        actor: &giants_game::carried_actor::Prepared,
        child: giants_game::procedural_aim::Matrix,
    ) -> Result<[f32; 16], Box<dyn std::error::Error>> {
        self.state.carried_matrix_from_reference(actor, child)
    }
    pub(crate) fn flight_audio_replay_delta(&self) -> Option<f32> {
        self.replay.then_some(self.flight_audio_dt)
    }
    pub(crate) fn audio_listener(&self) -> [f32; 3] {
        self.state.camera().1
    }
    pub(crate) fn audio_view(&self) -> [f32; 16] {
        self.state.camera().0.view
    }
    pub(crate) fn pistol(&self) -> Option<&giants_game::mecc_pistol::Pistol> {
        self.state.mission_pistol.as_ref()
    }
    pub(crate) fn hud(&self) -> (f32, f32, f32) {
        self.state.mission_hud()
    }
    pub(crate) fn message_time(&self) -> f32 {
        self.state.mission_snapshot().3
    }
    pub(crate) fn prepared(&self, ticket: u64) -> bool {
        let (position, fuel, _, seconds, _) = self.state.mission_snapshot();
        self.ticket == ticket
            && position.into_iter().all(f32::is_finite)
            && fuel.is_finite()
            && seconds.is_finite()
    }
    pub(crate) fn input_handed_off(&self) -> bool {
        self.input_handoff
    }
    pub(crate) fn diagnostic_motion_complete(&self) -> bool {
        self.replay_done
    }
    pub(crate) fn new(ticket: u64, state: crate::mecc_dev_scene::State) -> Self {
        let initial = state.mission_snapshot().0;
        Self {
            normal_jet: None,
            normal_jet_frames: Vec::new(),
            owned_jet_probe: std::env::var("GIANTS_MISSION_OWNED_JET_PROBE").as_deref() == Ok("1"),
            owned_audio_backend: std::env::var("GIANTS_MISSION_MECC_AUDIO").as_deref()
                == Ok("reserved"),
            owned_replay: crate::frontend_scene::owned_inspection_replay(),
            descent_replay: std::env::var("GIANTS_MISSION_REPLAY").as_deref()
                == Ok("owned-player-descent-inspection"),
            owned_draw_reported: false,
            owned_backend: std::env::var("GIANTS_MISSION_MECC_BACKEND").as_deref()
                == Ok("owned-inspection"),
            owned_input: Default::default(),
            pending_mouse: Vec2::ZERO,
            ticket,
            audio_active: false,
            audio_special: -1,
            state,
            normal_health_bound: false,
            remainder: 0.,
            flight_audio_dt: 0.,
            boost_press: Default::default(),
            fire_press: Default::default(),
            next_weapon_press: Default::default(),
            grenade_press: Default::default(),
            previous_weapon_press: Default::default(),
            steps: 0,
            reticle_error: None,
            reticle_probe_fire: 0,
            reticle_capture_scheduled: false,
            teleported: false,
            teleport_failure: None,
            relocation_stand: None,
            teleport_keys_down: Vec::new(),
            teleports: test_teleport::pending().inspect_err(|error| {
                eprintln!("mission_test_teleport_refused ticket={ticket} reason={error:?} applied=false");
            }).unwrap_or_default(),
            input_handoff: false,
            replay: matches!(
                std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref(),
                Some(
                    "player-motion"
                        | "owned-player-descent-inspection"
                        | "owned-player-inspection"
                        | "owned-player-inspection-cycles"
                        | "player-motion-cycles"
                        | "player-motion-air"
                        | "campaign-entry"
                        | "campaign-entry-cycles"
                        | "campaign-fire"
                        | "campaign-fire-cycles"
                        | "campaign-audio-cancel-cycles"
                        | "campaign-audio-impact-cycles"
                        | "campaign-flight-cycles"
                        | "campaign-ambient-cycles"
                        | "campaign-fire-pose"
                        | "campaign-descent-pose"
                        | "campaign-landing-pose"
                        | "showcase-mecc"
                )
            ),
            staging_replay: matches!(
                std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref(),
                Some(
                    "player-motion"
                        | "owned-player-descent-inspection"
                        | "player-motion-cycles"
                        | "player-motion-air"
                        | "owned-player-inspection"
                        | "owned-player-inspection-cycles"
                )
            ),
            fire_replay: !ripper_probe::enabled()
                && matches!(
                    std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref(),
                    Some(
                        "campaign-fire"
                            | "campaign-fire-cycles"
                            | "campaign-fire-pose"
                            | "campaign-audio-cancel-cycles"
                            | "campaign-audio-impact-cycles"
                            | "campaign-flight-cycles"
                            | "campaign-ambient-cycles"
                            | "showcase-mecc"
                    )
                ),
            descent_capture: std::env::var("GIANTS_MISSION_REPLAY").as_deref()
                == Ok("campaign-descent-pose"),
            landing_failed: false,
            landing_capture: std::env::var("GIANTS_MISSION_REPLAY").as_deref()
                == Ok("campaign-landing-pose"),
            finish_step: if ripper_probe::enabled() || shop_probe() {
                // Observe repeated source attack/orbit cycles after approach.
                // The capture predicate and ordinary runtime are unchanged.
                24000
            } else if Self::campaign_probe() || crate::frontend_scene::building_objectives_probe() {
                120000
            } else if Self::vimp_contact_probe() {
                12000
            } else if crate::frontend_scene::building_interaction_probe() {
                // Diagnostic command budget includes the distant authored
                // barracks route, normal weapon cooldowns and effect expiry.
                24000
            } else if crate::frontend_scene::vimp_interaction_probe() {
                6000
            } else if matches!(
                std::env::var("GIANTS_MISSION_REPLAY").as_deref(),
                Ok("campaign-descent-pose" | "campaign-landing-pose")
            ) {
                1600
            } else if std::env::var("GIANTS_MISSION_REPLAY").as_deref()
                == Ok("owned-player-descent-inspection")
            {
                145
            } else if crate::frontend_scene::owned_inspection_replay() {
                std::env::var("GIANTS_MISSION_OWNED_JET_CAPTURE_STEP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(128)
            } else if std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref()
                == Some("campaign-fire-pose")
            {
                64
            } else if std::env::var("GIANTS_MISSION_REPLAY")
                .ok()
                .is_some_and(|m| {
                    matches!(
                        m.as_str(),
                        "campaign-audio-cancel-cycles"
                            | "showcase-mecc"
                            | "campaign-audio-impact-cycles"
                            | "campaign-flight-cycles"
                            | "campaign-ambient-cycles"
                    )
                })
            {
                275
            } else if std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref()
                == Some("player-motion-air")
            {
                480
            } else {
                720
            },
            replay_done: false,
            was_active: false,
            owned_motion_failed: false,
            world_signals_failed: false,
            weapon_effect_failed: false,
            npc_failed: false,
            ripper_failed: false,
            building_failed: false,
            building_probe_target: None,
            building_probe_entry: None,
            building_probe_terminal: false,
            probe_recharge: false,
            shop_fire_start: None,
            throw_probe_start: None,
            shop_fire_release: None,
            ripper_navigation: Default::default(),
            probe_route: None,
            probe_hunt_route: None,
            probe_was_defending: false,
            probe_escape: Default::default(),
            initial,
            minimum_fuel: 100.,
            maximum_height: initial[2],
            animated: false,
            initial_weapon: None,
            weapon_changed: false,
            subjective: Default::default(),
            subjective_error: false,
            subjective_last_slot: None,
            subjective_updates: 0,
            subjective_draw_visible: None,
        }
    }
}
#[derive(Component)]
pub(crate) struct HeldPart {
    pub ticket: u64,
    pub index: usize,
    pub buffer: Handle<bevy::render::storage::ShaderBuffer>,
}
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct HostTime<'w> {
    shops: ResMut<'w, crate::mission_shops::State>,
    equipment: Res<'w, crate::mission_equipment::State>,
}
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct AudioRequests<'w, 's> {
    building_pose: MessageWriter<'w, crate::mission_buildings::ordinary::Pose>,
    building: MessageWriter<'w, crate::mission_buildings::Update>,
    pub(super) local: MessageWriter<'w, crate::mission_audio::Request>,
    flight: MessageWriter<'w, crate::mission_flight_audio::Born>,
    pub(super) owned: crate::mission_audio::OwnedAudio<'w, 's>,
}
#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut controllers: Query<(&PlayerInitial, &mut Controller)>,
    mut runtime: ResMut<Runtime>,
    host_time: HostTime,
    frontend: Res<crate::frontend_scene::Scene>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mouse: Res<AccumulatedMouseMotion>,
    mut windows: Query<(&Window, &mut bevy::window::CursorOptions)>,
    scene: Option<ResMut<crate::world_scene::Scene>>,
    mut environment: ResMut<crate::mission_environment::State>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: crate::world_scene::SceneMaterials,
    mut cursor_owner: Local<Option<u64>>,
    mut audio: AudioRequests,
    showcase: Res<crate::mission_showcase::State>,
    mut draws: Query<PlayerDraw<'_>>,
) {
    use crate::mecc_input::{self, Action};
    let HostTime {
        mut shops,
        equipment,
    } = host_time;
    let cursor_ticket = runtime.active_ticket().filter(|ticket| {
        *ticket == frontend.flow.ticket
            && showcase.controls(frontend.flow.phase)
            && scene.is_some()
            && !showcase.is_free()
    });
    if cursor_owner.is_some() && *cursor_owner != cursor_ticket {
        for (_, mut cursor) in &mut windows {
            cursor.visible = true;
            cursor.grab_mode = bevy::window::CursorGrabMode::None;
        }
        *cursor_owner = None;
    }
    let Some(mut scene) = scene else {
        return;
    };
    for (prepared, mut controller) in &mut controllers {
        if Some(controller.ticket) != runtime.active_ticket()
            || controller.ticket != frontend.flow.ticket
        {
            continue;
        }
        controller.flight_audio_dt = 0.;
        if shops.captures(controller.ticket) {
            controller.remainder = 0.;
            controller.pending_mouse = Vec2::ZERO;
            controller.fire_press.clear();
            controller.next_weapon_press.clear();
            controller.grenade_press.clear();
            controller.previous_weapon_press.clear();
            controller.boost_press.clear();
            // The source callback clears both advisory flags before each
            // prepass; a captured overlay runs none, so the reticle stays neutral.
            if let Err(error) = runtime.reset_controlled_reticle(controller.ticket)
                && controller.reticle_error.as_deref() != Some(error.as_str())
            {
                controller.reticle_error = Some(error.clone());
                eprintln!(
                    "mission_reticle_reset_refused ticket={} reason={error:?}",
                    controller.ticket
                );
            }
            if shop_probe()
                && !shop_fire_probe()
                && shops.probe_complete
                && equipment.ready_for_probe(controller.ticket)
            {
                controller.replay_done = true;
            }
            continue;
        }
        if controller.replay
            && shops.probe_complete
            && equipment.ready_for_probe(controller.ticket)
            && std::env::var("GIANTS_MISSION_WEAPON_HANDOFF").as_deref() == Ok("1")
        {
            // Relinquish this explicit fixture's commands; actual ordinary
            // window input, simulation time and feature gates take over.
            controller.input_handoff = true;
            controller.replay = false;
            controller.staging_replay = false;
            controller.fire_replay = false;
            controller.shop_fire_start = None;
            controller.remainder = 0.;
            println!(
                "mission_shop_input_handoff ticket={} actual_purchase=true ordinary_window_input=true actor_pose_written=false",
                controller.ticket
            );
        }
        let preview =
            controller.staging_replay && scene.camera_source == "mission_player_inspection";
        let replay_running = controller.replay
            && !matches!(
                frontend.flow.phase,
                giants_game::mission_loading::Phase::Cinematic
                    | giants_game::mission_loading::Phase::MissionFailure
            )
            && (preview || controller.was_active || showcase.controls(frontend.flow.phase));
        let active = showcase.controls(frontend.flow.phase) || replay_running;
        if !active {
            controller.fire_press.clear();
            controller.next_weapon_press.clear();
            controller.grenade_press.clear();
            controller.previous_weapon_press.clear();
            controller.boost_press.clear();
            controller.pending_mouse = Vec2::ZERO;
            // Subjective geometry belongs to the controlled view, including
            // the held weapon. Do not leave it floating during free inspection.
            for (_, mut visibility, _, gun, arms) in &mut draws {
                if arms.is_some_and(|p| p.ticket == controller.ticket)
                    || controller.state.first_person_view()
                        && gun.is_some_and(|p| p.ticket == controller.ticket)
                {
                    *visibility = Visibility::Hidden;
                }
            }
            controller.state.set_subjective_weapon(None);
            controller.subjective_draw_visible = None;
            if controller.was_active {
                for (_, mut cursor) in &mut windows {
                    cursor.visible = true;
                    cursor.grab_mode = bevy::window::CursorGrabMode::None;
                }
                controller.was_active = false;
            }
            continue;
        }
        controller.was_active = true;
        if !controller.owned_backend && !controller.normal_health_bound {
            if !controller.owned_motion_failed {
                let result =
                    runtime.initialize_normal_mecc_health(controller.ticket, &mut controller.state);
                match result {
                    Ok(()) => controller.normal_health_bound = true,
                    Err(error) => {
                        controller.owned_motion_failed = true;
                        error!(
                            "mission_mecc_initial_health_refused ticket={} error={error}",
                            controller.ticket
                        );
                    }
                }
            }
            if !controller.normal_health_bound {
                continue;
            }
        }
        if !controller.owned_backend
            && let Err(error) = controller.refresh_contacts(&mut runtime)
        {
            controller.npc_failed = true;
            controller.ripper_failed = true;
            error!(
                "mission_npc_contact_registry_refused ticket={} error={error} fallback=false",
                controller.ticket
            );
        }
        if controller.world_signals_failed {
            continue;
        }
        let clock_seconds = match runtime.publish_world_clock(controller.ticket) {
            Ok(clock) => clock.seconds,
            Err(error) => {
                controller.world_signals_failed = true;
                error!(
                    "mission_world_clock_refused ticket={} error={error}",
                    controller.ticket
                );
                continue;
            }
        };
        let focused = windows.iter().any(|(w, _)| w.focused);
        if !controller.owned_backend
            && !controller.building_failed
            && !controller.world_signals_failed
        {
            let mut events = Vec::new();
            let mut updates = Vec::new();
            if let Err(error) = runtime.initialize_normal_buildings(
                controller.ticket,
                &mut controller.state,
                &mut events,
                &mut updates,
            ) {
                controller.building_failed = true;
                error!(
                    "mission_building_initial_refused ticket={} error={error}",
                    controller.ticket
                );
            }
            for update in updates {
                audio.building.write(update);
            }
            // Preserve accepted requests even if a later owner refused its
            // initial branch. Backend starts remain separately observable.
            for event in events {
                audio.local.write(crate::mission_audio::Request {
                    ticket: controller.ticket,
                    event,
                });
            }
        }
        if !controller.owned_backend
            && !controller.building_failed
            && !controller.world_signals_failed
        {
            match runtime.advance_normal_building_bodies(controller.ticket, &mut controller.state) {
                Ok(poses) => {
                    for pose in poses {
                        audio.building_pose.write(pose);
                    }
                }
                Err(error) => {
                    controller.building_failed = true;
                    error!(
                        "mission_pub_body_refused ticket={} shared_clock=true error={error}",
                        controller.ticket
                    );
                }
            }
        }
        let look_ready = windows
            .iter()
            .any(|(w, c)| w.focused && c.grab_mode == bevy::window::CursorGrabMode::Locked);
        let controls = Some(frontend.mecc_controls());
        let ordinary_input = focused && !replay_running && !controller.owned_backend;
        controller
            .fire_press
            .sample(controls, Action::Fire, &keys, &buttons, ordinary_input);
        controller.next_weapon_press.sample(
            controls,
            Action::NextWeapon,
            &keys,
            &buttons,
            ordinary_input,
        );
        controller.previous_weapon_press.sample(
            controls,
            Action::PreviousWeapon,
            &keys,
            &buttons,
            ordinary_input,
        );
        controller
            .grenade_press
            .sample(controls, Action::Grenade, &keys, &buttons, ordinary_input);
        let held =
            |action| focused && mecc_input::pressed(controls, action, &keys, &buttons, false);
        let mut axes = if focused {
            mecc_input::movement_axes(controls, &keys, &buttons)
        } else {
            Vec2::ZERO
        };
        let mut thrust = held(Action::Thrust);
        controller.boost_press.sample(
            controls,
            Action::Boost,
            &keys,
            &buttons,
            focused && !replay_running,
        );
        if !replay_running {
            *cursor_owner = Some(controller.ticket);
            let vertical = if controls.is_some_and(|o| o.2) {
                -1.
            } else {
                1.
            };
            let gain = mecc_input::mouse_gain(controls);
            let development_look_ready = look_ready && !controller.owned_backend;
            controller.state.mission_look(
                if development_look_ready {
                    Vec2::new(mouse.delta.x * gain, mouse.delta.y * gain * vertical)
                } else {
                    Vec2::ZERO
                },
                focused && mecc_input::pressed(controls, Action::View, &keys, &buttons, true),
            );
            for (window, mut cursor) in &mut windows {
                cursor.visible = !window.focused;
                cursor.grab_mode = if window.focused {
                    bevy::window::CursorGrabMode::Locked
                } else {
                    bevy::window::CursorGrabMode::None
                };
            }
        }
        if controller.owned_backend {
            if focused && look_ready {
                controller.pending_mouse += mouse.delta;
            } else {
                controller.pending_mouse = Vec2::ZERO;
            }
        }
        if controller.owned_backend
            && controller.owned_audio_backend
            && !audio.owned.ready(controller.ticket)
        {
            if !controller.owned_motion_failed
                && let Some(error) = audio.owned.failure(controller.ticket)
            {
                controller.owned_motion_failed = true;
                audio.owned.quarantine(controller.ticket);
                eprintln!(
                    "mission_owned_primary_refused ticket={} step={} reason={error:?} fallback=false ready=false",
                    controller.ticket,
                    controller.steps + 1
                );
            }
            // Waiting admits no simulation time or input edge and acknowledges
            // no voice. Raw mouse accumulation remains owned by this controller.
            continue;
        }
        controller.remainder += if replay_running {
            if controller.replay_done {
                0.
            } else if controller.owned_replay {
                1. / 60.
            } else if crate::frontend_scene::vimp_interaction_probe()
                || crate::frontend_scene::objective_interaction_probe()
                || ripper_probe::enabled()
                || crate::frontend_scene::building_interaction_probe()
            {
                // Keep a many-actor/audio probe to one fixed step per render
                // host frame. Accelerating four steps ahead of asynchronous
                // sink creation stresses a different transport than normal input.
                1. / 120.
            } else {
                4. / 120.
            }
        } else {
            f64::from(clock_seconds.min(0.1))
        };
        let reticle_terrain = (!controller.owned_backend).then(|| {
            giants_game::terrain_queries::StaticTerrainQuery::new(
                &scene.asset.terrain,
                1. / scene.asset.terrain.spacing,
                giants_game::arithmetic::Precision::Double53,
            )
        });
        let flight_before = controller.steps;
        let mut owned_advanced_seconds = 0.;
        while (if controller.owned_backend {
            controller.remainder > 0.
        } else {
            controller.remainder >= 1. / 120.
        }) && !controller.replay_done
            && !(controller.owned_backend && controller.owned_motion_failed)
        {
            let tick = controller.steps;
            let mut building_fire = false;
            let mut ripper_fire = false;
            let mut objective_defense_fire = false;
            controller.apply_test_teleport(&mut runtime, &shops, &keys, &scene.asset.terrain);
            if replay_running {
                let probe = std::env::var("GIANTS_SUBJECTIVE_PROBE").ok();
                let toggle = match probe.as_deref() {
                    Some("first") => tick == 0,
                    Some("cycle" | "cycle-cancel") => [0, 80, 140, 210, 240].contains(&tick),
                    _ => false,
                };
                if toggle {
                    controller.state.mission_look(Vec2::ZERO, true);
                    println!(
                        "mission_subjective_view ticket={} tick={tick} first={} internal_probe=true os_input=false",
                        controller.ticket,
                        controller.state.first_person_view()
                    );
                }
            }
            if replay_running
                && !controller.owned_backend
                && tick == 230
                && std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref()
                    == Some("campaign-flight-cycles")
            {
                controller.state.mission_look(Vec2::new(0., -1.6), false);
                println!(
                    "mission_flight_probe ticket={} aim=upward_for_final_shot supplied_controller=true",
                    controller.ticket
                );
            }
            if replay_running
                && !controller.owned_backend
                && tick == 40
                && matches!(
                    std::env::var("GIANTS_MISSION_REPLAY").ok().as_deref(),
                    Some(
                        "campaign-audio-impact-cycles"
                            | "campaign-flight-cycles"
                            | "campaign-ambient-cycles"
                    )
                )
            {
                controller.state.mission_look(Vec2::new(0., 0.8), false);
                println!(
                    "mission_impact_probe ticket={} aim=downward supplied_controller=true",
                    controller.ticket
                );
            }
            let mut boost = controller.boost_press.take(false);
            if replay_running {
                axes = if controller.owned_replay {
                    if (15..95).contains(&tick) {
                        Vec2::Y
                    } else {
                        Vec2::ZERO
                    }
                } else {
                    match tick {
                        60..=119 => Vec2::Y,
                        120..=179 => Vec2::ONE,
                        _ => Vec2::ZERO,
                    }
                };
                thrust = !controller.owned_replay && (240..360).contains(&tick);
                boost = !controller.owned_replay && tick == 270;
                if controller.descent_capture || controller.landing_capture {
                    // Exercise the same sustained flight/release as the installed
                    // body/jet control. The real selector must request clip41;
                    // this probe never writes an animation or native readiness.
                    axes = if (64..96).contains(&tick) {
                        Vec2::Y
                    } else {
                        Vec2::ZERO
                    };
                    thrust = (16..420).contains(&tick);
                    boost = tick == 32;
                }
                if controller.owned_replay && controller.owned_jet_probe {
                    axes = Vec2::ZERO;
                    thrust = (16..48).contains(&tick);
                    boost = tick == 32;
                }
            }
            if replay_running && ripper_probe::enabled() {
                let ticket = controller.ticket;
                let Controller {
                    state,
                    ripper_navigation,
                    ..
                } = &mut *controller;
                let input = ripper_probe::input(
                    state,
                    ripper_navigation,
                    &mut runtime,
                    ticket,
                    tick,
                    &scene.asset.terrain,
                )
                .expect("ordinary Ripper input diagnostic failed");
                axes = input.axes;
                thrust = input.thrust;
                ripper_fire = input.fire;
                boost = input.boost;
                if input.capture {
                    controller.finish_step = tick + 1;
                    println!(
                        "mission_ripper_input_probe_observed ticket={ticket} step={tick} flight_revision={} impact_step={:?} supplied_mecc_commands=true forced_actor_pose=false os_input=false probe_wrote_damage=false",
                        input.flight_revision, input.impact_step
                    );
                }
            }
            if replay_running
                && (crate::frontend_scene::vimp_interaction_probe()
                    || crate::frontend_scene::objective_interaction_probe())
            {
                axes = Vec2::ZERO;
                thrust = false;
                boost = false;
                let return_target = Controller::campaign_probe()
                    .then(|| runtime.campaign_return_target(controller.ticket))
                    .flatten();
                let meat_target = (Controller::meat_probe() && return_target.is_none())
                    .then(|| runtime.meat_target(controller.ticket))
                    .flatten();
                let route_target = return_target.map(|goal| {
                    let position = controller.state.mission_snapshot().0;
                    if controller.probe_route.is_none() {
                        controller.probe_route = Some(
                            route_probe::Route::prepare(
                                &scene.asset.terrain,
                                position,
                                goal,
                                scene.asset.config.slope_thresholds[0],
                            )
                            .or_else(|_| {
                                route_probe::Route::prepare(
                                    &scene.asset.terrain,
                                    position,
                                    goal,
                                    scene.asset.config.slope_thresholds[1],
                                )
                            })
                            .or_else(|_| {
                                route_probe::Route::prepare(
                                    &scene.asset.terrain,
                                    position,
                                    goal,
                                    0.35,
                                )
                            })
                            .expect("sampled terrain input route with jet-assisted slopes"),
                        );
                    }
                    controller
                        .probe_route
                        .as_mut()
                        .unwrap()
                        .next(position)
                        .unwrap_or(goal)
                });
                let hunt_target = (return_target.is_none()
                    && meat_target.is_none()
                    && !crate::frontend_scene::objective_interaction_probe())
                .then(|| runtime.npc_target(controller.ticket))
                .flatten();
                let hunt_waypoint =
                    hunt_target
                        .filter(|_| Controller::campaign_probe())
                        .map(|goal| {
                            let position = controller.state.mission_snapshot().0;
                            if controller.probe_hunt_route.is_none() {
                                let obstacles = controller
                                    .state
                                    .mission_colliders()
                                    .iter()
                                    .filter(|o| o.fields.object_flags & 0x8000 == 0)
                                    .map(|o| [o.fields.bounds.min, o.fields.bounds.max])
                                    .collect::<Vec<_>>();
                                controller.probe_hunt_route =
                                    Some(
                                        [
                                            scene.asset.config.slope_thresholds[0],
                                            scene.asset.config.slope_thresholds[1],
                                            0.35,
                                        ]
                                        .into_iter()
                                        .find_map(|normal| {
                                            route_probe::Route::prepare_avoiding(
                                                &scene.asset.terrain,
                                                position,
                                                goal,
                                                normal,
                                                &obstacles,
                                            )
                                            .ok()
                                        })
                                        .unwrap_or_else(
                                            || {
                                                route_probe::Route::direct(
                            &scene.asset.terrain, position, goal,
                        ).expect("diagnostic hunt flight approach within source terrain")
                                            },
                                        ),
                                    );
                            }
                            if let Some(waypoint) =
                                controller.probe_hunt_route.as_mut().unwrap().next(position)
                            {
                                waypoint
                            } else {
                                // Replan from the current actor to a new live target only
                                // after traversing the sampled route. No actor is moved.
                                controller.probe_hunt_route = None;
                                goal
                            }
                        });
                if hunt_target.is_none() {
                    controller.probe_hunt_route = None;
                }
                let following_route = route_target.is_some() || hunt_waypoint.is_some();
                if let Some(target) = route_target
                    .or(meat_target)
                    .or(hunt_waypoint)
                    .or(hunt_target)
                {
                    let position = controller.state.mission_snapshot().0;
                    let dx = target[0] - position[0];
                    let dy = target[1] - position[1];
                    let distance = dx.hypot(dy);
                    let camera = controller.state.subjective_inputs().0;
                    let yaw = camera.angles[0].to_radians();
                    let desired = dx.atan2(-dy);
                    let aim = if let Some(mut live) =
                        hunt_target.filter(|_| Controller::campaign_probe())
                    {
                        live[2] += 8.;
                        ripper_probe::pistol_look_target(&controller.state, live)
                            .expect("diagnostic live hunt aim from actual muzzle")
                    } else {
                        [target[0], target[1], target[2] + 8.]
                    };
                    let aim_yaw = if hunt_target.is_some() && Controller::campaign_probe() {
                        (aim[0] - camera.position[0]).atan2(-(aim[1] - camera.position[1]))
                    } else {
                        desired
                    };
                    let horizontal =
                        (aim[0] - camera.position[0]).hypot(aim[1] - camera.position[1]);
                    let pitch = (camera.position[2] - aim[2]).atan2(horizontal.max(1.));
                    controller.state.mission_look(
                        Vec2::new(
                            (yaw - aim_yaw + std::f32::consts::PI)
                                .rem_euclid(std::f32::consts::TAU)
                                - std::f32::consts::PI,
                            pitch + camera.angles[1].to_radians(),
                        ),
                        false,
                    );
                    if (following_route && target[2] - position[2] > 5.)
                        || distance
                            > if meat_target.is_some() || following_route {
                                2.
                            } else if Controller::vimp_contact_probe() {
                                0.
                            } else {
                                60.
                            }
                    {
                        axes = Vec2::Y;
                        thrust = position[2]
                            < target[2]
                                + if Controller::campaign_probe() {
                                    32.
                                } else {
                                    80.
                                }
                            && controller.state.mission_snapshot().1 > 0.3
                            && (!Controller::vimp_contact_probe() || distance > 120.)
                            && meat_target.is_none();
                        boost = distance > 300. && tick % 360 == 0;
                        if Controller::campaign_probe() {
                            let fuel = controller.state.mission_snapshot().1;
                            if return_target.is_some() || meat_target.is_none() {
                                let pilot = &mut *controller;
                                let commands = pilot.probe_escape.commands(
                                    position,
                                    target,
                                    fuel,
                                    &mut pilot.probe_recharge,
                                );
                                axes = Vec2::from_array(commands.0);
                                thrust = commands.1;
                                boost = commands.2;
                            } else {
                                if fuel < 10. {
                                    controller.probe_recharge = true;
                                }
                                if fuel >= 95. {
                                    controller.probe_recharge = false;
                                }
                                if controller.probe_recharge {
                                    thrust = false;
                                    boost = false;
                                }
                            }
                            if tick % 600 == 0 {
                                println!(
                                    "mission_campaign_navigation ticket={} step={tick} position={position:?} target={target:?} fuel={fuel} recharge={} axes={axes:?} thrust={thrust} boost={boost} return_target={} physical={:?} supplied_input_only=true",
                                    controller.ticket,
                                    controller.probe_recharge,
                                    return_target.is_some(),
                                    controller.state.mission_physical_snapshot()
                                );
                            }
                        }
                    }
                    // Aim at the live actor while following the sampled route.
                    // Rotate only the supplied keyboard axes into that look frame.
                    axes = Vec2::from_array(route_probe::look_relative_axes(
                        axes.to_array(),
                        desired,
                        aim_yaw,
                    ));
                }
            }
            if replay_running
                && crate::frontend_scene::building_interaction_probe()
                && (!shop_probe() || shops.probe_complete)
            {
                if shop_building_probe() && controller.shop_fire_start.is_none() {
                    controller.shop_fire_start = Some(tick);
                    // The completed shop route is fixture state, never gameplay
                    // position, inventory, aim eligibility or building health.
                    controller.probe_route = None;
                    println!(
                        "mission_shop_building_approach ticket={} tick={tick} source=ordinary_purchase supplied_commands=true forced_pose={}",
                        controller.ticket,
                        crate::mission_player::test_teleport::forced_pose()
                    );
                }
                let objectives = crate::frontend_scene::building_objectives_probe()
                    .then(|| runtime.campaign_death_targets(controller.ticket));
                axes = Vec2::ZERO;
                thrust = false;
                boost = false;
                let position = controller.state.mission_snapshot().0;
                if let Some((id, target)) = controller.state.buildings.probe_target(
                    position,
                    controller.building_probe_target,
                    objectives.as_deref(),
                ) {
                    if controller.building_probe_target.is_none() {
                        controller.building_probe_entry = controller
                            .state
                            .buildings
                            .probe_entry_waypoint(id, position);
                    }
                    controller.building_probe_target = Some(id);
                    if controller.building_probe_entry.is_some_and(|entry| {
                        (entry[0] - position[0]).hypot(entry[1] - position[1]) < 4.
                    }) {
                        controller.building_probe_entry = None;
                        println!(
                            "mission_building_entry_waypoint_reached ticket={} supplied_input_only=true positions_written=false",
                            controller.ticket
                        );
                    }
                    let contacts = controller.state.buildings.probe_contacts(id);
                    let target = controller.building_probe_entry.unwrap_or(target);
                    let target = if contacts == 0
                        && controller.state.buildings.probe_terrain_route(id)
                    {
                        if controller.probe_route.is_none() {
                            let obstacles = if std::env::var("GIANTS_MISSION_BUILDING_CLASS")
                                .as_deref()
                                == Ok("53")
                                || crate::frontend_scene::building_objectives_probe()
                            {
                                controller
                                    .state
                                    .mission_colliders()
                                    .iter()
                                    .filter(|o| {
                                        o.fields.id != id && o.fields.object_flags & 0x8000 == 0
                                    })
                                    .map(|o| [o.fields.bounds.min, o.fields.bounds.max])
                                    .collect::<Vec<_>>()
                            } else {
                                vec![]
                            };
                            controller.probe_route = Some(
                                [
                                    scene.asset.config.slope_thresholds[0],
                                    scene.asset.config.slope_thresholds[1],
                                    0.35,
                                ]
                                .into_iter()
                                .find_map(|normal| {
                                    route_probe::Route::prepare_avoiding(
                                        &scene.asset.terrain,
                                        position,
                                        target,
                                        normal,
                                        &obstacles,
                                    )
                                    .ok()
                                })
                                .or_else(|| route_probe::Route::prepare_shore(
                                    &scene.asset.terrain, position, target, 0.35,
                                ).ok())
                                .unwrap_or_else(|| {
                                    println!("mission_building_probe_disconnected_walk_route ticket={} object={id} ordinary_movement_and_thrust=true", controller.ticket);
                                    route_probe::Route::direct(&scene.asset.terrain, position, target)
                                        .expect("diagnostic flight approach within source terrain")
                                }),
                            );
                        }
                        controller
                            .probe_route
                            .as_mut()
                            .unwrap()
                            .next(position)
                            .unwrap_or(target)
                    } else {
                        target
                    };
                    let camera = controller.state.subjective_inputs().0;
                    let dx = target[0] - position[0];
                    let dy = target[1] - position[1];
                    let distance = dx.hypot(dy);
                    let yaw = camera.angles[0].to_radians();
                    let desired = dx.atan2(-dy);
                    let physical = controller.state.buildings.probe_requires_contact(id);
                    // Supplied input fixture only. The current partial pistol
                    // converges on a distant camera point; a thin surface can
                    // lie above its actual muzzle ray. Aim through the real
                    // muzzle using ordinary look commands, without writing a
                    // projectile, pose, collider or gameplay aim producer.
                    let aim = if (std::env::var("GIANTS_MISSION_BUILDING_CAPTURE").as_deref()
                        == Ok("unchanged")
                        || controller.state.buildings.probe_thin_tree(id))
                        && contacts > 0
                        && distance >= 70.
                    {
                        ripper_probe::pistol_look_target(&controller.state, target)
                            .expect("building input fixture requires its real pistol aim")
                    } else {
                        target
                    };
                    let horizontal =
                        (aim[0] - camera.position[0]).hypot(aim[1] - camera.position[1]);
                    let pitch = (camera.position[2] - aim[2]).atan2(horizontal.max(1.));
                    let desired = if aim != target {
                        (aim[0] - camera.position[0]).atan2(-(aim[1] - camera.position[1]))
                    } else {
                        desired
                    };
                    controller.state.mission_look(
                        Vec2::new(
                            (yaw - desired + std::f32::consts::PI)
                                .rem_euclid(std::f32::consts::TAU)
                                - std::f32::consts::PI,
                            pitch + camera.angles[1].to_radians(),
                        ),
                        false,
                    );
                    let approach = !physical
                        && controller
                            .pistol()
                            .is_some_and(|p| distance > p.definition.range * 0.6);
                    if contacts == 0 && physical || approach {
                        if controller.state.buildings.probe_terrain_route(id) {
                            let fuel = controller.state.mission_snapshot().1;
                            let pilot = &mut *controller;
                            let commands = pilot.probe_escape.commands(
                                position,
                                target,
                                fuel,
                                &mut pilot.probe_recharge,
                            );
                            axes = Vec2::from_array(commands.0);
                            thrust = commands.1;
                            boost = commands.2;
                        } else {
                            axes = Vec2::Y;
                            thrust = tick > 1200 && position[2] < target[2];
                        }
                    } else if distance < 70. {
                        axes = -Vec2::Y;
                    } else if !controller.building_probe_terminal {
                        building_fire = true;
                        if Controller::reticle_capture().is_some() {
                            controller.reticle_probe_fire = controller.reticle_probe_fire.max(5);
                        }
                    }
                    if tick % 600 == 0 {
                        println!(
                            "mission_building_input_probe ticket={} tick={tick} object={id} position={position:?} target={target:?} contacts={contacts} fire={building_fire} supplied_input_only=true",
                            controller.ticket
                        );
                    }
                } else if controller.building_probe_terminal
                    && std::env::var("GIANTS_MISSION_BUILDING_CAPTURE").as_deref() == Ok("settled")
                    && let Some((id, target, contacts)) = controller
                        .building_probe_target
                        .and_then(|old| controller.state.buildings.probe_replacement(old))
                {
                    // Post-destruction acceptance uses ordinary movement only.
                    // Keep the old shot target as the historical alias and
                    // observe a fresh contact against the new collision ID.
                    let camera = controller.state.subjective_inputs().0;
                    let dx = target[0] - position[0];
                    let dy = target[1] - position[1];
                    let distance = dx.hypot(dy);
                    let desired = dx.atan2(-dy);
                    let yaw = camera.angles[0].to_radians();
                    controller.state.mission_look(
                        Vec2::new(
                            (yaw - desired + std::f32::consts::PI)
                                .rem_euclid(std::f32::consts::TAU)
                                - std::f32::consts::PI,
                            camera.angles[1].to_radians(),
                        ),
                        false,
                    );
                    if contacts == 0 {
                        axes = Vec2::Y;
                    } else if distance < 70. {
                        axes = -Vec2::Y;
                    }
                    if tick % 600 == 0 {
                        println!(
                            "mission_building_replacement_input_probe object={id} tick={tick} position={position:?} target={target:?} contacts={contacts} supplied_input_only=true"
                        );
                    }
                } else if controller.building_probe_terminal {
                    // Finish the supplied capture pilot with an ordinary look
                    // command toward the horizon after the old roof retires.
                    let camera = controller.state.subjective_inputs().0;
                    controller
                        .state
                        .mission_look(Vec2::new(0., camera.angles[1].to_radians()), false);
                }
            }
            if replay_running && shop_probe() && !(shop_fire_probe() && shops.probe_complete) {
                let position = controller.state.mission_snapshot().0;
                let goal = shops
                    .probe_goal(&runtime, controller.ticket)
                    .expect("ordinary shop pilot requires a real declaration");
                if controller.probe_route.is_none() {
                    controller.probe_route = Some(
                        route_probe::Route::prepare_shore(
                            &scene.asset.terrain,
                            position,
                            goal,
                            0.5,
                        )
                        .or_else(|_| {
                            route_probe::Route::prepare_shore(
                                &scene.asset.terrain,
                                position,
                                goal,
                                0.3,
                            )
                        })
                        .expect("shop diagnostic terrain route"),
                    );
                }
                let target = controller
                    .probe_route
                    .as_mut()
                    .unwrap()
                    .next(position)
                    .unwrap_or(goal);
                let camera = controller.state.subjective_inputs().0;
                let yaw = camera.angles[0].to_radians();
                let desired = (target[0] - position[0]).atan2(-(target[1] - position[1]));
                controller.state.mission_look(
                    Vec2::new(
                        (yaw - desired + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                            - std::f32::consts::PI,
                        camera.angles[1].to_radians(),
                    ),
                    false,
                );
                let fuel = controller.state.mission_snapshot().1;
                let pilot = &mut *controller;
                let input =
                    pilot
                        .probe_escape
                        .commands(position, target, fuel, &mut pilot.probe_recharge);
                axes = Vec2::from_array(input.0);
                thrust = input.1;
                boost = input.2;
                if tick.is_multiple_of(600) {
                    println!(
                        "mission_shop_input_probe ticket={} step={tick} position={position:?} target={target:?} anchor={goal:?} supplied_commands=true forced_pose={}",
                        controller.ticket,
                        crate::mission_player::test_teleport::forced_pose()
                    );
                }
            }
            if replay_running && shop_fire_probe() && !shop_building_probe() && shops.probe_complete
            {
                axes = Vec2::ZERO;
                thrust = false;
                boost = false;
                controller.shop_fire_start.get_or_insert(tick);
                if tick - controller.shop_fire_start.unwrap() >= shop_fire_delay() + 120 {
                    let fired = controller.pistol().unwrap().fired;
                    controller.shop_fire_release.get_or_insert(fired);
                }
            }
            if replay_running
                && std::env::var("GIANTS_MISSION_THROW_PROBE").as_deref() == Ok("1")
                && shops.probe_complete
            {
                // Explicit test command only: one press of the declared grenade
                // binding one second after the purchased overlay closed.
                controller.throw_probe_start.get_or_insert(tick);
                if tick - controller.throw_probe_start.unwrap() == 120 {
                    controller.grenade_press.sample_edge(true, true);
                    println!("mission_throw_press_supplied ticket={}", controller.ticket);
                }
            }
            let defense = if replay_running
                && (crate::frontend_scene::building_objectives_probe()
                    || crate::frontend_scene::objective_interaction_probe()
                    || Controller::campaign_probe())
            {
                let ticket = controller.ticket;
                let Controller {
                    state,
                    ripper_navigation,
                    ..
                } = &mut *controller;
                ripper_probe::objective_defense(
                    state,
                    ripper_navigation,
                    &mut runtime,
                    ticket,
                    tick,
                )
                .expect("ordinary mission defense input failed")
            } else {
                None
            };
            if defense.is_none() && std::mem::take(&mut controller.probe_was_defending) {
                // A retreat can leave the sampled route's previous segment.
                // Replan from the actual current player before resuming the
                // objective pilot; no pose or collision owner is changed.
                controller.probe_route = None;
                controller.probe_hunt_route = None;
                controller.probe_escape = Default::default();
            }
            if let Some(defense) = defense {
                controller.probe_was_defending = true;
                axes = defense.axes;
                thrust = defense.thrust;
                boost = false;
                objective_defense_fire = true;
            }
            if controller.owned_backend {
                let seconds = controller.remainder.min(0.1) as f32;
                let delta = if controller.owned_replay && controller.owned_jet_probe {
                    Vec2::ZERO
                } else if controller.owned_replay && (15..95).contains(&tick) {
                    Vec2::new(2., -1.)
                } else {
                    std::mem::take(&mut controller.pending_mouse)
                };
                let result = (|| -> Result<(), String> {
                    if held(Action::Fire) {
                        return Err("owned inspection weapon callbacks are not bound".into());
                    }
                    let sample_mouse = controller.owned_replay || focused && look_ready;
                    let commands = mecc_input::owned_commands(
                        controls,
                        &mut controller.owned_input,
                        delta,
                        sample_mouse,
                        axes,
                        thrust,
                        boost,
                    )?;
                    let input = crate::mission_runtime::OwnedMeccInput {
                        root: frontend.data_root(),
                        number: u64::from(controller.steps) + 1,
                        commands,
                        seconds,
                        terrain: &scene.asset.terrain,
                        objects: controller.state.mission_colliders(),
                        materials: controller.state.mission_contact_materials(),
                        first_person: controller.state.first_person_view(),
                    };
                    let frame = if controller.owned_audio_backend {
                        audio.owned.with_backend(
                            controller.ticket,
                            frontend.feedback_volume(),
                            |backend| runtime.advance_owned_mecc(controller.ticket, input, backend),
                        )?
                    } else {
                        runtime.advance_owned_mecc(
                            controller.ticket,
                            input,
                            &mut crate::mission_audio::UnavailableDevice,
                        )?
                    };
                    controller.state.accept_owned_pose(frame)
                })();
                controller.remainder = 0.;
                match result {
                    Ok(()) => {
                        controller.steps += 1;
                        let (position, fuel, _, _, _) = controller.state.mission_snapshot();
                        controller.minimum_fuel = controller.minimum_fuel.min(fuel);
                        controller.maximum_height = controller.maximum_height.max(position[2]);
                        owned_advanced_seconds += seconds;
                        controller.update_subjective(&prepared.prepared, &runtime, seconds, false);
                        if (controller.owned_replay || controller.descent_replay)
                            && controller.steps == controller.finish_step
                        {
                            let position = controller.state.mission_snapshot().0;
                            let distance =
                                Vec3::from(position).distance(Vec3::from(controller.initial));
                            if controller.owned_jet_probe {
                                if controller.finish_step == 128 {
                                    assert!(
                                        controller.maximum_height > controller.initial[2] + 1.
                                            && controller.minimum_fuel < 99.,
                                        "owned jet inspection did not exercise lift and fuel use"
                                    );
                                } else {
                                    assert_eq!(
                                        controller.state.mission_audio_jet().0,
                                        controller.finish_step < 49,
                                        "jet snapshot command phase differs from owned thrust flag"
                                    );
                                }
                            } else {
                                assert!(
                                    distance > 1.,
                                    "owned inspection did not exercise movement"
                                );
                            }
                            if controller.descent_replay {
                                let clip = controller.state.mission_snapshot().2;
                                assert_eq!(
                                    clip, 41,
                                    "descent endpoint must retain the owned descent clip"
                                );
                                println!(
                                    "mission_owned_descent_snapshot ticket={} steps={} clip={clip} supplied_commands=true primary_owned=true contact_landing_validated=false ready=false",
                                    controller.ticket, controller.steps
                                );
                            }
                            controller.replay_done = true;
                            println!(
                                "mission_owned_inspection_finished ticket={} steps={} distance={distance} position_bits={:?} supplied_counters=true primary_owned=true ready=false",
                                controller.ticket,
                                controller.steps,
                                position.map(f32::to_bits)
                            );
                            if controller.owned_jet_probe {
                                println!(
                                    "mission_owned_jet_controller_{} ticket={} steps={} initial_height={} maximum_height={} minimum_fuel={} actual_controller=true supplied_commands=true ready=false",
                                    if controller.finish_step == 128 {
                                        "finished"
                                    } else {
                                        "snapshot"
                                    },
                                    controller.ticket,
                                    controller.steps,
                                    controller.initial[2],
                                    controller.maximum_height,
                                    controller.minimum_fuel
                                );
                            }
                        }
                    }
                    Err(error) => {
                        controller.owned_motion_failed = true;
                        if controller.owned_audio_backend {
                            audio.owned.quarantine(controller.ticket);
                        }
                        eprintln!(
                            "mission_owned_primary_refused ticket={} step={} reason={error:?} fallback=false ready=false",
                            controller.ticket,
                            controller.steps + 1
                        );
                    }
                }
                continue;
            }
            let motion = controller
                .state
                .step(1. / 120., axes, &scene.asset.terrain, thrust, boost)
                .expect("selected mission controller step failed");
            if !controller.owned_motion_failed
                && let Err(error) = runtime.publish_controlled_mecc_motion(
                    controller.ticket,
                    u64::from(controller.steps) + 1,
                    motion,
                )
            {
                controller.owned_motion_failed = true;
                eprintln!(
                    "mission_controlled_actor_motion_refused ticket={} step={} reason={error:?} actor_backend_ready=false",
                    controller.ticket,
                    controller.steps + 1
                );
            }
            let mut weapon_commands = [
                controller.next_weapon_press.take(false),
                controller.previous_weapon_press.take(false),
            ];
            if replay_running
                && shop_fire_probe()
                && !shop_building_probe()
                && std::env::var("GIANTS_MISSION_WEAPON_CYCLE_PROBE").as_deref() == Ok("1")
                && let Some(start) = controller.shop_fire_start
            {
                // Diagnostic commands pass through the same inventory/audio
                // consumer. They supply no item, reserve, pose or cooldown.
                weapon_commands[1] |= tick - start == 12;
                weapon_commands[0] |= tick - start == 72;
            }
            if weapon_commands.into_iter().any(|pressed| pressed)
                && !controller.owned_motion_failed
                && !controller.weapon_effect_failed
            {
                let ticket = controller.ticket;
                match runtime.cycle_controlled_weapon(
                    ticket,
                    u64::from(controller.steps) + 1,
                    weapon_commands,
                ) {
                    Ok(events) => {
                        for event in events {
                            audio
                                .local
                                .write(crate::mission_audio::Request { ticket, event });
                        }
                    }
                    Err(error) => {
                        controller.weapon_effect_failed = true;
                        error!("mission_weapon_command_refused ticket={ticket} error={error}");
                    }
                }
            }
            // One physical step of the grenade throw wind-up. The launch of the
            // projectile is not acquired, so a decided throw changes nothing.
            if !controller.owned_motion_failed {
                let request = controller.grenade_press.take(false).then_some(8);
                let step = u64::from(controller.steps) + 1;
                match runtime.step_controlled_throw(controller.ticket, step, 1. / 120., request) {
                    Ok(Some(throw)) => println!(
                        "mission_throw_decided ticket={} step={step} icon={} speed={} launch=unacquired inventory_unchanged=true",
                        controller.ticket, throw.0, throw.1
                    ),
                    Err(error) => {
                        error!(
                            "mission_throw_step_refused ticket={} step={step} error={error}",
                            controller.ticket
                        )
                    }
                    Ok(None) => {}
                }
            }
            controller.update_normal_jet(&mut runtime);
            shops.observe_step(
                &mut runtime,
                controller.ticket,
                u64::from(controller.steps) + 1,
            );
            controller.update_reticle(
                &mut runtime,
                reticle_terrain
                    .as_ref()
                    .and_then(|query| query.as_ref().ok()),
            );
            if replay_running
                && shop_building_probe()
                && shops.probe_complete
                && !controller.building_probe_terminal
                && controller.pistol().is_some_and(|pistol| pistol.fired == 0)
                && let Some(wanted) = Controller::reticle_capture()
                && let Ok(Some((target, terrain))) = runtime.controlled_reticle(controller.ticket)
                && (if wanted == "lock" {
                    target
                } else {
                    !target && terrain
                })
            {
                controller.building_probe_terminal = true;
                controller.reticle_capture_scheduled = true;
                // Physics steps, a few after the first observed state.
                controller.finish_step = controller.steps + 3;
                println!(
                    "mission_reticle_capture_scheduled ticket={} step={} state={wanted} target={target} terrain={terrain} shots=0 selected_shop_weapon=true",
                    controller.ticket, controller.steps
                );
            }
            if !controller.owned_motion_failed && !controller.npc_failed {
                match runtime.collect_normal_meat(
                    frontend.data_root(),
                    controller.ticket,
                    u64::from(controller.steps) + 1,
                    1. / 120.,
                    frontend.flow.phase == giants_game::mission_loading::Phase::Gameplay,
                ) {
                    Ok(events) => {
                        for event in events {
                            audio.local.write(crate::mission_audio::Request {
                                ticket: controller.ticket,
                                event,
                            });
                        }
                    }
                    Err(error) => {
                        controller.npc_failed = true;
                        error!(
                            "mission_meat_collection_refused ticket={} error={error}",
                            controller.ticket
                        );
                    }
                }
            }
            let landing = controller.state.take_landing_impact();
            if !controller.landing_failed
                && (landing.is_some() || runtime.normal_landing_has_work(controller.ticket))
            {
                let result = (|| -> Result<(), String> {
                    let local = runtime
                        .normal_landing_owner(controller.ticket)
                        .ok_or("landing source owner absent")?;
                    let cues = runtime.owned_impact_cues(controller.ticket)?;
                    if !audio.owned.impact_ready(controller.ticket, &cues) {
                        return Err("landing requires actual reserved impact sinks".into());
                    }
                    audio.owned.with_impact(
                        controller.ticket,
                        frontend.feedback_volume(),
                        controller.state.camera().0.view,
                        local,
                        |device| {
                            runtime.advance_normal_landing(
                                controller.ticket,
                                1. / 120.,
                                landing,
                                device,
                            )
                        },
                    )
                })();
                if let Err(error) = result {
                    controller.landing_failed = true;
                    error!(
                        "mission_landing_refused ticket={} step={} error={error} replay=false",
                        controller.ticket,
                        controller.steps + 1
                    );
                }
            }
            let fire = if replay_running && shop_building_probe() && shops.probe_complete {
                building_fire
            } else if replay_running && shop_fire_probe() && shops.probe_complete {
                let elapsed = tick
                    - controller
                        .shop_fire_start
                        .expect("purchased weapon fire input start");
                (shop_fire_delay()..shop_fire_delay() + 120).contains(&elapsed)
            } else if replay_running && objective_defense_fire {
                true
            } else if replay_running && ripper_probe::enabled() {
                ripper_fire
            } else if replay_running && crate::frontend_scene::building_interaction_probe() {
                building_fire
            } else if replay_running && crate::frontend_scene::objective_interaction_probe() {
                false
            } else if replay_running && crate::frontend_scene::vimp_interaction_probe() {
                !Controller::vimp_contact_probe()
                    && !(Controller::campaign_probe()
                        && runtime.campaign_return_target(controller.ticket).is_some())
                    && !(Controller::meat_probe()
                        && runtime.meat_target(controller.ticket).is_some())
            } else if controller.fire_replay {
                (60..300).contains(&tick)
            } else {
                !replay_running && controller.fire_press.take(held(Action::Fire))
            };
            // Only acquired straight profiles execute here. Other purchased
            // items cannot silently emit the preceding weapon's projectile.
            let fire = fire
                && !controller.weapon_effect_failed
                && (!shop_probe() || shop_fire_probe() && shops.probe_complete)
                && runtime
                    .weapon_hud(controller.ticket)
                    .is_ok_and(|hud| matches!(hud.slots.icons[hud.slots.selected], 1 | 3 | 5))
                && !shops.captures(controller.ticket);
            controller.update_subjective(&prepared.prepared, &runtime, 1. / 120., fire);
            let footsteps = controller.state.mission_audio_steps();
            if showcase.controls(frontend.flow.phase) {
                for cue in footsteps {
                    audio.local.write(crate::mission_audio::Request {
                        ticket: controller.ticket,
                        event: crate::mission_audio::Event::Footstep(cue),
                    });
                }
                let (active, boost_started, special) = controller.state.mission_audio_jet();
                if boost_started {
                    audio.local.write(crate::mission_audio::Request {
                        ticket: controller.ticket,
                        event: crate::mission_audio::Event::Boost,
                    });
                }
                if active != controller.audio_active || special != controller.audio_special {
                    audio.local.write(crate::mission_audio::Request {
                        ticket: controller.ticket,
                        event: crate::mission_audio::Event::Jet { active, special },
                    });
                    controller.audio_active = active;
                    controller.audio_special = special;
                }
                let before = controller.pistol().unwrap().cooldown;
                let ticket = controller.ticket;
                let physical_step = u64::from(controller.steps) + 1;
                let result = runtime
                    .step_controlled_weapon(
                        ticket,
                        physical_step,
                        1. / 120.,
                        |icon, available, random| {
                            controller.state.mission_selected_fire_step(
                                1. / 120.,
                                icon,
                                available,
                                fire,
                                random,
                                &scene.asset.terrain,
                            )
                        },
                    )
                    .expect("selected mission fire failed");
                if result.fired {
                    if !controller.world_signals_failed
                        && let Err(error) = runtime.publish_player_noise(controller.ticket)
                    {
                        controller.world_signals_failed = true;
                        error!(
                            "mission_player_noise_refused ticket={} error={error}",
                            controller.ticket
                        );
                    }
                    if controller.pistol().unwrap().definition.id == 6 {
                        match runtime.rpg_effect(ticket, &mut controller.state, None, [0.; 3]) {
                            Ok(events) => {
                                for event in events {
                                    audio
                                        .local
                                        .write(crate::mission_audio::Request { ticket, event });
                                }
                            }
                            Err(error) => {
                                controller.weapon_effect_failed = true;
                                error!(
                                    "mission_weapon_effect_refused ticket={ticket} phase=nozzle error={error}"
                                );
                            }
                        }
                    }
                    if matches!(controller.pistol().unwrap().definition.id, 6 | 17) {
                        audio.local.write(crate::mission_audio::Request {
                            ticket: controller.ticket,
                            event: crate::mission_audio::Event::Fire(
                                controller.pistol().unwrap().definition.id,
                            ),
                        });
                    }
                    let origin = controller
                        .state
                        .combat_pose()
                        .expect("selected mission muzzle")
                        .0;
                    let pistol = controller.pistol().unwrap();
                    if pistol.definition.id == 17 {
                        audio.flight.write(crate::mission_flight_audio::Born {
                            ticket: controller.ticket,
                            serial: pistol.fired,
                            origin,
                        });
                    }
                    println!(
                        "mission_player_fire ticket={} tick={tick} shot={} interval_bits={} before_bits={} cooldown_bits={} held={fire} alive={} origin={:?} ripper_parent={:?} aim_profile=camera_center_500 effects_native=false",
                        controller.ticket,
                        pistol.fired,
                        pistol.definition.interval.to_bits(),
                        before.to_bits(),
                        pistol.cooldown.to_bits(),
                        controller.state.alive(),
                        origin,
                        controller.state.ripper_held_source()
                    );
                }
                for hit in result.world_hits {
                    if let Some(owner) = controller.state.mission_npc_hit_owner(hit.object) {
                        if matches!(
                            controller.state.mission_npc_hit_class(hit.object),
                            Some(73 | 230)
                        ) {
                            match runtime.hit_normal_ripper(
                                controller.ticket,
                                u64::from(controller.steps) + 1,
                                owner,
                                hit,
                                controller.state.subjective_inputs().0.position,
                            ) {
                                Ok(events) => {
                                    for event in events {
                                        audio.local.write(crate::mission_audio::Request {
                                            ticket: controller.ticket,
                                            event,
                                        });
                                    }
                                }
                                Err(error) => {
                                    error!(
                                        "mission_ripper_hit_refused ticket={} owner={owner:?} error={error}",
                                        controller.ticket
                                    );
                                    for event in
                                        runtime.take_normal_ripper_sounds(controller.ticket)
                                    {
                                        audio.local.write(crate::mission_audio::Request {
                                            ticket: controller.ticket,
                                            event,
                                        });
                                    }
                                }
                            }
                            continue;
                        }
                        let local = runtime
                            .normal_landing_owner(controller.ticket)
                            .ok_or_else(|| "NPC shooter absent".to_owned());
                        let response = local.and_then(|local| {
                            audio.owned.with_impact(
                                controller.ticket,
                                frontend.feedback_volume(),
                                controller.state.camera().0.view,
                                local,
                                |device| {
                                    runtime.hit_normal_vimp(
                                        controller.ticket,
                                        owner,
                                        hit,
                                        controller.state.subjective_inputs().0.position,
                                        device,
                                    )
                                },
                            )
                        });
                        match response {
                            Ok((dead, events)) => {
                                for event in events {
                                    audio.local.write(crate::mission_audio::Request {
                                        ticket: controller.ticket,
                                        event,
                                    });
                                }
                                if dead {
                                    if crate::frontend_scene::vimp_interaction_probe()
                                        && std::env::var("GIANTS_MISSION_VIMP_DEATH_CAPTURE")
                                            .as_deref()
                                            == Ok("1")
                                        && controller.finish_step == 6000
                                    {
                                        controller.finish_step = tick + 16;
                                        println!(
                                            "mission_vimp_death_capture_requested ticket={} finish_step={} screenshot_only=true normal_feature_enablement=false",
                                            controller.ticket, controller.finish_step
                                        );
                                    }
                                    match controller.refresh_contacts(&mut runtime) {
                                        Ok(()) => {}
                                        Err(e) => {
                                            controller.npc_failed = true;
                                            controller.ripper_failed = true;
                                            error!("NPC contact registry after Vimp death: {e}");
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                controller.npc_failed = true;
                                error!("Vimp hit refused: {e}");
                            }
                        }
                    } else if !controller.building_failed {
                        let camera = controller.state.subjective_inputs().0.position;
                        let ticket = controller.ticket;
                        match runtime.hit_normal_building(
                            ticket,
                            &mut controller.state,
                            hit,
                            camera,
                        ) {
                            Ok(Some(result)) => {
                                if replay_running
                                    && crate::frontend_scene::building_interaction_probe()
                                    && controller.building_probe_target == Some(result.object)
                                    && !controller.building_probe_terminal
                                {
                                    let phase = std::env::var("GIANTS_MISSION_BUILDING_CAPTURE")
                                        .unwrap_or_else(|_| "destroyed".into());
                                    let reached = if phase == "damaged" {
                                        result
                                            .update
                                            .geometry
                                            .as_ref()
                                            .is_some_and(|g| g.fraction < 1.)
                                    } else {
                                        result.update.geometry.is_none()
                                    };
                                    if reached {
                                        if crate::frontend_scene::building_objectives_probe() {
                                            // Select the next actual source owner; only normal
                                            // movement/aim/fire inputs produce further damage.
                                            controller.building_probe_target = None;
                                            controller.building_probe_entry = None;
                                            controller.probe_route = None;
                                        } else {
                                            controller.building_probe_terminal = true;
                                            controller.finish_step = if phase == "settled" {
                                                120000
                                            } else {
                                                tick + 60
                                            };
                                        }
                                    }
                                }
                                audio.building.write(result.update);
                                for event in result.sounds {
                                    audio
                                        .local
                                        .write(crate::mission_audio::Request { ticket, event });
                                }
                            }
                            Ok(None) => {
                                if replay_running
                                    && crate::frontend_scene::building_interaction_probe()
                                    && std::env::var("GIANTS_MISSION_BUILDING_CAPTURE").as_deref()
                                        == Ok("unchanged")
                                    && controller.building_probe_target.is_some_and(|id| {
                                        controller.state.buildings.probe_no_shot_hits(id) >= 3
                                    })
                                    && !controller.building_probe_terminal
                                {
                                    controller.building_probe_terminal = true;
                                    controller.finish_step = tick + 60;
                                }
                            }
                            Err(error) => {
                                controller.building_failed = true;
                                error!(
                                    "mission_building_hit_refused ticket={ticket} error={error}"
                                );
                            }
                        }
                    }
                }
                for impact in result.impacts {
                    let (code, point) = match &impact {
                        giants_game::mecc_pistol::Impact::World(q, _) => (2, q.point),
                        giants_game::mecc_pistol::Impact::Ground(p, _) => (3, *p),
                    };
                    if impact.profile().definition() == 6 && !controller.weapon_effect_failed {
                        let ticket = controller.ticket;
                        match runtime.rpg_effect(ticket, &mut controller.state, Some(code), point) {
                            Ok(events) => {
                                for event in events {
                                    audio
                                        .local
                                        .write(crate::mission_audio::Request { ticket, event });
                                }
                            }
                            Err(error) => {
                                controller.weapon_effect_failed = true;
                                error!(
                                    "mission_weapon_effect_refused ticket={ticket} phase=impact error={error}"
                                );
                            }
                        }
                    } else if impact.profile().definition() != 6
                        && let Some(cue) = controller.state.impact_sound(code, point)
                    {
                        audio.local.write(crate::mission_audio::Request {
                            ticket: controller.ticket,
                            event: crate::mission_audio::Event::Impact(cue),
                        });
                    }
                    match impact {
                        giants_game::mecc_pistol::Impact::World(q, _) => println!(
                            "mission_player_projectile_hit ticket={} object={:?} point={:?} tag={} damage_dispatch=ordinary_supported_owner",
                            controller.ticket, q.selected, q.point, q.tag
                        ),
                        giants_game::mecc_pistol::Impact::Ground(point, _) => println!(
                            "mission_player_projectile_ground ticket={} point={point:?} native_broad_phase=false",
                            controller.ticket
                        ),
                    }
                }
            }
            controller.steps += 1;
            if shop_fire_probe()
                && !shop_building_probe()
                && controller
                    .shop_fire_start
                    .is_some_and(|start| controller.steps - start >= shop_fire_delay() + 180)
            {
                let hud = runtime
                    .weapon_hud(controller.ticket)
                    .expect("actual purchased weapon HUD");
                let pistol = controller.pistol().unwrap();
                let icon = crate::mission_shops::probe_icon();
                assert_eq!(hud.slots.icons[hud.slots.selected], icon);
                assert_eq!(pistol.definition.id, if icon == 3 { 6 } else { 16 });
                assert_eq!(
                    controller.shop_fire_release,
                    Some(pistol.fired),
                    "release emitted additional projectiles"
                );
                assert!(!controller.weapon_effect_failed);
                if icon == 3 {
                    assert_eq!(pistol.fired, 1);
                    assert_eq!(hud.amounts[hud.slots.selected], 24);
                } else {
                    assert!(
                        pistol.fired >= 5 && (790..800).contains(&hud.amounts[hud.slots.selected])
                    );
                }
                println!(
                    "mission_shop_fire_probe_completed ticket={} shots={} ammo={} projectile={} held_then_release=true source=ordinary_purchase partial_transport=true native_nozzle_audio=false os_input=false",
                    controller.ticket,
                    pistol.fired,
                    hud.amounts[hud.slots.selected],
                    pistol.definition.id
                );
                controller.finish_step = controller.steps;
            }
            controller.remainder -= 1. / 120.;
            if shops.captures(controller.ticket) {
                controller.remainder = 0.;
                break;
            }
            let (position, fuel, clip, seconds, responses) = controller.state.mission_snapshot();
            assert!(position.into_iter().all(f32::is_finite) && fuel.is_finite());
            controller.minimum_fuel = controller.minimum_fuel.min(fuel);
            controller.maximum_height = controller.maximum_height.max(position[2]);
            controller.animated |= clip != 1 && seconds != 0.;
            if replay_running
                && ([60, 240, 360, 480, 720].contains(&controller.steps)
                    || crate::frontend_scene::building_interaction_probe()
                        && controller.steps.is_multiple_of(1200))
            {
                let (carried, [mass, gravity]) = controller.state.carried_load();
                println!(
                    "mission_player_load_consumed ticket={} steps={} carried={carried} mass_bits={} gravity_bits={} actor_backend_ready=false",
                    controller.ticket,
                    controller.steps,
                    mass.to_bits(),
                    gravity.to_bits()
                );
                println!(
                    "mission_player_motion ticket={} steps={} position={position:?} fuel={fuel} clip={clip} animation_seconds={seconds} mesh_responses={responses} ready=false",
                    controller.ticket, controller.steps
                );
            }
            if replay_running && controller.descent_capture && controller.steps > 420 && clip == 41
            {
                println!(
                    "mission_player_descent_observed ticket={} step={} position={position:?} fuel={fuel} clip={clip} animation_seconds={seconds} supplied_commands=true forced_pose={} os_input=false",
                    controller.ticket,
                    controller.steps,
                    crate::mission_player::test_teleport::forced_pose()
                );
                controller.finish_step = controller.steps;
            }
            if replay_running
                && controller.landing_capture
                && controller.steps > 420
                && runtime
                    .normal_landing_visible(controller.ticket)
                    .expect("landing diagnostic draw state refused")
            {
                println!(
                    "mission_player_landing_observed ticket={} step={} position={position:?} canonical_draw=true scripted_birth=false os_input=false",
                    controller.ticket, controller.steps
                );
                controller.finish_step = controller.steps;
            }
            if replay_running && controller.steps == controller.finish_step {
                assert!(
                    !controller.landing_capture
                        || runtime
                            .normal_landing_visible(controller.ticket)
                            .expect("landing diagnostic draw state refused"),
                    "ordinary sustained flight/release did not produce a visible canonical landing effect"
                );
                assert!(
                    !controller.descent_capture || clip == 41,
                    "ordinary sustained flight/release did not reach the acquired descent pose"
                );
                let distance = Vec3::from(position).distance(Vec3::from(controller.initial));
                if ripper_probe::enabled() {
                    assert!(
                        controller.finish_step < 24000,
                        "ordinary Ripper navigation did not reach its actual projectile draw endpoint"
                    );
                    assert!(
                        distance > 1. && controller.animated,
                        "Ripper diagnostic did not use actual player movement/animation"
                    );
                    println!(
                        "mission_ripper_input_probe_finished ticket={} steps={} distance={distance} supplied_commands=true forced_actor_pose=false os_input=false reciprocal_combat_verified=false",
                        controller.ticket, controller.steps
                    );
                } else if controller.fire_replay {
                    let pistol = controller.pistol().unwrap();
                    let expected = if controller.finish_step == 64 { 1 } else { 4 };
                    if let Some(wanted) = Controller::reticle_capture()
                        .filter(|_| controller.reticle_capture_scheduled)
                    {
                        // Diagnostic endpoint before any shot: the purchase and
                        // the advisory flags are the only accepted results.
                        let hud = runtime
                            .weapon_hud(controller.ticket)
                            .expect("reticle capture endpoint HUD");
                        assert_eq!(hud.slots.icons[hud.slots.selected], 3);
                        assert_eq!(pistol.definition.id, 6);
                        assert_eq!(pistol.fired, 0);
                        let (target, terrain) = runtime
                            .controlled_reticle(controller.ticket)
                            .expect("reticle capture endpoint flags")
                            .expect("published reticle flags");
                        // The supplied aim may drift during the settle delay;
                        // the flags at the capture step are recorded, not forced.
                        let held = if wanted == "lock" {
                            target
                        } else {
                            !target && terrain
                        };
                        println!(
                            "mission_reticle_capture_observed ticket={} state={wanted} held_at_capture={held} target={target} terrain={terrain} shots=0 ammo={} ordinary_purchase=true supplied_commands=true os_input=false",
                            controller.ticket, hud.amounts[hud.slots.selected]
                        );
                    } else if crate::frontend_scene::building_interaction_probe() {
                        if shop_building_probe() {
                            let hud = runtime
                                .weapon_hud(controller.ticket)
                                .expect("purchased weapon building endpoint HUD");
                            let icon = crate::mission_shops::probe_icon();
                            assert_eq!(hud.slots.icons[hud.slots.selected], icon);
                            assert_eq!(pistol.definition.id, if icon == 3 { 6 } else { 16 });
                            assert!(!controller.weapon_effect_failed);
                            assert!(pistol.fired > 0);
                            if icon == 3 {
                                assert_eq!(
                                    hud.amounts[hud.slots.selected],
                                    25 - pistol.fired as i32
                                );
                            }
                            println!(
                                "mission_shop_building_weapon_verified ticket={} projectile={} shots={} ammo={} ordinary_purchase=true partial_transport=true radial_damage_verified=false os_input=false",
                                controller.ticket,
                                pistol.definition.id,
                                pistol.fired,
                                hud.amounts[hud.slots.selected]
                            );
                        }
                        assert!(
                            controller.building_probe_terminal && !controller.building_failed,
                            "building probe did not reach its observed source stage"
                        );
                        let target = controller.building_probe_target.expect("building target");
                        assert!(
                            !controller.state.buildings.probe_requires_contact(target)
                                || controller.state.buildings.probe_contacts(target) > 0,
                            "building probe never contacted its actual physical target mesh"
                        );
                        let phase = std::env::var("GIANTS_MISSION_BUILDING_CAPTURE")
                            .unwrap_or_else(|_| "destroyed".into());
                        if phase == "unchanged" {
                            controller
                                .state
                                .buildings
                                .verify_no_shot(
                                    target,
                                    controller.state.mission_colliders(),
                                    &controller.state.projectile_objects,
                                )
                                .expect(
                                    "no-shot source collision owners changed after actual hits",
                                );
                            assert_eq!(controller.state.buildings.effects.births, 0);
                            println!(
                                "mission_building_no_shot_verified ticket={} object={target} hits={} player_projectile_shapes_unchanged=true source_retirement=false source_bursts=0",
                                controller.ticket,
                                controller.state.buildings.probe_no_shot_hits(target)
                            );
                        }
                        if phase == "settled" {
                            controller.state.buildings.verify_replacement_contact(
                                target, controller.state.mission_colliders(), &controller.state.projectile_objects,
                            ).expect("replacement did not receive its actual independent player contact");
                            assert_eq!(
                                controller.state.buildings.effects.active(),
                                0,
                                "building particles did not expire on the actual mission clock"
                            );
                        }
                        println!(
                            "mission_building_input_probe_finished ticket={} object={target} shots={} phase={phase} physical_admitted={} source_retirement={} births={} retired={} active={} supplied_input_only=true os_input=false",
                            controller.ticket,
                            pistol.fired,
                            controller.state.buildings.probe_requires_contact(target),
                            matches!(phase.as_str(), "destroyed" | "settled"),
                            controller.state.buildings.effects.births,
                            controller.state.buildings.effects.retired,
                            controller.state.buildings.effects.active()
                        );
                    } else if shop_fire_probe() {
                        let rpg = crate::mission_shops::probe_icon() == 3;
                        assert_eq!(pistol.definition.id, if rpg { 6 } else { 16 });
                        assert!(pistol.fired >= if rpg { 1 } else { 5 });
                    } else if Controller::vimp_contact_probe() {
                        assert_eq!(
                            pistol.fired, 0,
                            "contact probe must retain living collision owners"
                        );
                        let responses = controller.state.mission_npc_contact_responses();
                        assert!(
                            responses > 0,
                            "ordinary approach never contacted a Vimp collision model"
                        );
                        println!(
                            "mission_vimp_contact_input_probe_finished ticket={} responses={responses} supplied_controller=true forced_actor_pose=false os_input=false",
                            controller.ticket
                        );
                    } else if crate::frontend_scene::vimp_interaction_probe() {
                        if Controller::meat_probe() {
                            let (meat, chunks) = runtime
                                .meat_status(controller.ticket)
                                .expect("meat source state absent");
                            assert!(
                                chunks > 0 && meat > 0.,
                                "ordinary navigation did not collect source meat"
                            );
                            println!(
                                "mission_meat_input_probe_finished ticket={} carried={meat} chunks={chunks} supplied_controller=true forced_actor_pose=false os_input=false",
                                controller.ticket
                            );
                        }
                        assert!(
                            pistol.fired >= 5,
                            "Vimp input probe produced too few actual pistol shots"
                        );
                        println!(
                            "mission_vimp_input_probe_finished ticket={} supplied_controller=true forced_actor_pose=false os_input=false reactions={:?} player_contacts={}",
                            controller.ticket,
                            runtime.npc_reactions(controller.ticket),
                            controller.state.mission_npc_contact_responses()
                        );
                    } else {
                        assert_eq!(pistol.fired, expected, "held pistol cadence failed");
                    }
                    assert_eq!(pistol.fired, pistol.retired + pistol.shots.len() as u32);
                    println!(
                        "mission_player_fire_finished ticket={} shots={} retired={} active={} world_hits={} ground_hits={} initial_ammo_unchanged={} human_validation=false",
                        controller.ticket,
                        pistol.fired,
                        pistol.retired,
                        pistol.shots.len(),
                        pistol.world_hits,
                        pistol.ground_hits,
                        pistol.definition.id == 17
                    );
                } else {
                    assert!(
                        distance > 1.
                            && controller.animated
                            && controller.minimum_fuel < 99.
                            && controller.maximum_height > controller.initial[2] + 2.
                            && controller.weapon_changed,
                        "mission player replay did not exercise movement, animation, jet and attachment"
                    );
                }
                controller.replay_done = true;
                controller.remainder = 0.;
                println!(
                    "mission_player_motion_finished ticket={} passed=true steps={} distance={distance} animation_changed={} minimum_fuel={} weapon_attachment_changed={} campaign_ready=false human_validation=false",
                    controller.ticket,
                    controller.steps,
                    controller.animated,
                    controller.minimum_fuel,
                    controller.weapon_changed
                );
            }
        }
        controller.flight_audio_dt = if controller.owned_backend {
            owned_advanced_seconds
        } else {
            (controller.steps - flight_before) as f32 / 120.
        };
        controller
            .state
            .sample_pose()
            .expect("selected mission player skinning failed");
        let weapon_frame = if controller.state.alive()
            && controller.state.presented_weapon_icon == 3
        {
            match controller.state.rpg_nozzle_frame() {
                Ok(frame) => Some(frame),
                Err(error) => {
                    controller.weapon_effect_failed = true;
                    error!(
                        "mission_weapon_effect_refused ticket={} phase=current_frame error={error}",
                        controller.ticket
                    );
                    None
                }
            }
        } else {
            None
        };
        if let Err(error) = controller
            .state
            .buildings
            .effects
            .refresh_weapon_frames(weapon_frame)
        {
            controller.weapon_effect_failed = true;
            error!(
                "mission_weapon_effect_refused ticket={} phase=reference error={error}",
                controller.ticket
            );
        }
        let matrix = controller
            .state
            .render_weapon_matrix()
            .expect("selected mission weapon attachment failed");
        if let Some(matrix) = matrix {
            if let Some(initial) = controller.initial_weapon {
                controller.weapon_changed |= initial
                    .iter()
                    .zip(matrix)
                    .any(|(a, b)| (*a - b).abs() > 0.00001);
            } else {
                controller.initial_weapon = Some(matrix);
            }
        }
        let (camera, eye) = controller.state.camera();
        scene.validation_camera = Some(camera.clone());
        scene.camera_origin = Some(eye);
        scene.camera_source = "mission_player_live";
        environment.follow(controller.ticket, eye);
        crate::world_scene::apply_camera(&scene, &mut materials);
        let mut visible_arms = 0usize;
        let mut owned_body_parts = 0usize;
        for (handle, mut visibility, body, gun, arms) in &mut draws {
            if let Some(body) = body.filter(|p| p.ticket == controller.ticket) {
                if let Some(positions) = controller.state.expanded_draw_model(body.slot, body.part)
                    && let Some(mut mesh) = meshes.get_mut(&handle.0)
                {
                    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
                    owned_body_parts += 1;
                }
                *visibility = if controller.state.first_person_view()
                    || controller.state.body_draw_slot() != Some(body.slot)
                {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                };
            }
            if let Some(gun) = gun.filter(|p| p.ticket == controller.ticket) {
                if controller.state.weapon.class != prepared.prepared.weapon.class {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                let Some(matrix) = matrix else {
                    *visibility = Visibility::Hidden;
                    continue;
                };
                if let Some(positions) = controller.state.world_weapon_positions()
                    && let Some(mut mesh) = meshes.get_mut(&handle.0)
                {
                    let source = &controller.state.weapon.model.mesh;
                    let positions = if controller.state.first_person_view() {
                        source.positions.as_slice()
                    } else {
                        positions
                    };
                    let normals =
                        giants_game::body_pipeline::prepare_normals(source, positions, false)
                            .expect("owned pistol normals");
                    let ids = source.subobjects[gun.index]
                        .triangles
                        .iter()
                        .flatten()
                        .map(|id| usize::from(*id))
                        .collect::<Vec<_>>();
                    mesh.insert_attribute(
                        Mesh::ATTRIBUTE_POSITION,
                        ids.iter()
                            .map(|id| positions[usize::from(source.indices[*id])])
                            .collect::<Vec<_>>(),
                    );
                    mesh.insert_attribute(
                        Mesh::ATTRIBUTE_NORMAL,
                        ids.iter().map(|id| normals[*id]).collect::<Vec<_>>(),
                    );
                }
                let subjective = controller
                    .state
                    .first_person_view()
                    .then_some(controller.subjective.frame.as_ref())
                    .flatten();
                let matrix = subjective.map_or(matrix, |frame| frame.weapon_matrix);
                *visibility = if controller.state.alive()
                    && (!controller.state.first_person_view() || subjective.is_some())
                {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if let Some(mut buffer) = materials.buffers.get_mut(&gun.buffer) {
                    crate::gun_scene::source_parameters(
                        &controller.state.weapon.model.mesh.subobjects[gun.index].material,
                        Mat4::from_cols_array(&matrix).transpose(),
                        &camera,
                        &prepared.prepared.lights,
                        scene.asset.config.fog,
                        scene.no_fog,
                    )
                    .write_buffer(&mut buffer);
                }
            }
            if let Some(arms) = arms.filter(|p| p.ticket == controller.ticket) {
                let frame = controller
                    .state
                    .first_person_view()
                    .then_some(controller.subjective.frame.as_ref())
                    .flatten();
                *visibility = if frame.is_some() {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if let (Some(frame), Ok(resources)) = (frame, &prepared.prepared.subjective) {
                    let model = &resources.model.mesh;
                    let part = &model.subobjects[arms.part];
                    let ids = part
                        .triangles
                        .iter()
                        .flatten()
                        .map(|v| usize::from(*v))
                        .collect::<Vec<_>>();
                    let mut mesh_updated = false;
                    if let Some(mut mesh) = meshes.get_mut(&handle.0) {
                        mesh.insert_attribute(
                            Mesh::ATTRIBUTE_POSITION,
                            ids.iter()
                                .map(|id| frame.positions[usize::from(model.indices[*id])])
                                .collect::<Vec<_>>(),
                        );
                        mesh.insert_attribute(
                            Mesh::ATTRIBUTE_NORMAL,
                            ids.iter().map(|id| frame.normals[*id]).collect::<Vec<_>>(),
                        );
                        mesh_updated = true;
                    }
                    if let Some(mut buffer) = materials.buffers.get_mut(&arms.buffer) {
                        crate::gun_scene::source_parameters(
                            &part.material,
                            Mat4::from_cols_array(&frame.matrix).transpose(),
                            &camera,
                            &prepared.prepared.lights,
                            scene.asset.config.fog,
                            scene.no_fog,
                        )
                        .write_buffer(&mut buffer);
                        if mesh_updated {
                            visible_arms += 1;
                        }
                    }
                }
            }
        }
        if !controller.owned_backend
            && !controller.world_signals_failed
            && !controller.building_failed
            && controller.steps > 0
        {
            match runtime.advance_normal_building_effects(
                controller.ticket,
                &mut controller.state.buildings.effects,
            ) {
                Ok(events) => {
                    for event in events {
                        audio.local.write(crate::mission_audio::Request {
                            ticket: controller.ticket,
                            event,
                        });
                    }
                }
                Err(error) => {
                    controller.building_failed = true;
                    error!(
                        "mission_building_effect_refused ticket={} error={error}",
                        controller.ticket
                    );
                }
            }
        }
        if replay_running
            && crate::frontend_scene::building_interaction_probe()
            && std::env::var("GIANTS_MISSION_BUILDING_CAPTURE").as_deref() == Ok("settled")
            && controller.building_probe_terminal
            && !controller.building_failed
            && controller.finish_step == 120000
            && controller.state.buildings.effects.active() == 0
            && controller
                .building_probe_target
                .is_none_or(|old| controller.state.buildings.replacement_contact_ready(old))
        {
            // Observe the actual mission-clock consumer, not an assumed ratio
            // between supplied controller ticks and host elapsed time.
            controller.finish_step = controller.steps + 1;
        }
        if !controller.owned_backend
            && controller.steps > 0
            && !controller.owned_motion_failed
            && !controller.world_signals_failed
            && let Err(error) = runtime
                .advance_normal_mecc_hit_clock(controller.ticket, u64::from(controller.steps))
        {
            controller.world_signals_failed = true;
            error!(
                "mission_mecc_hit_clock_refused ticket={} error={error}",
                controller.ticket
            );
        }
        if !controller.owned_backend
            && controller.steps > 0
            && !controller.owned_motion_failed
            && !controller.world_signals_failed
            && !controller.npc_failed
        {
            let advanced = runtime
                .normal_landing_owner(controller.ticket)
                .ok_or("NPC controlled owner absent".to_owned())
                .and_then(|local| {
                    audio.owned.with_impact(
                        controller.ticket,
                        frontend.feedback_volume(),
                        controller.state.camera().0.view,
                        local,
                        |device| {
                            runtime.advance_normal_npcs_with_retirement(
                                controller.ticket,
                                controller.state.mission_environment_colliders(),
                                device,
                            )
                        },
                    )
                });
            match advanced {
                Ok(sounds) => {
                    for event in sounds {
                        audio.local.write(crate::mission_audio::Request {
                            ticket: controller.ticket,
                            event,
                        });
                    }
                }
                Err(error) => {
                    controller.npc_failed = true;
                    error!(
                        "mission_vimp_component_refused ticket={} error={error}",
                        controller.ticket
                    );
                }
            }
        }
        if !controller.owned_backend
            && controller.steps > 0
            && !controller.owned_motion_failed
            && !controller.world_signals_failed
            && !controller.ripper_failed
        {
            let advanced = runtime
                .normal_landing_owner(controller.ticket)
                .ok_or("Ripper controlled owner absent".to_owned())
                .and_then(|local| {
                    runtime.publish_normal_mecc_contact(
                        controller.ticket,
                        u64::from(controller.steps),
                        controller.state.normal_contact_sample()?,
                    )?;
                    runtime.publish_normal_projectile_scene(
                        controller.ticket,
                        u64::from(controller.steps),
                        controller.state.normal_projectile_registry(),
                    )?;
                    audio.owned.with_impact(
                        controller.ticket,
                        frontend.feedback_volume(),
                        controller.state.camera().0.view,
                        local,
                        |device| {
                            let view = controller.state.camera().0.view;
                            let ticket = controller.ticket;
                            let step = u64::from(controller.steps);
                            let mut building_hits = Vec::new();
                            let result = runtime.advance_normal_rippers_with_player(
                                ticket,
                                step,
                                controller.state.enemy_hit_frame()?,
                                &mut building_hits,
                                device,
                            );
                            // Deliver reached house damage/geometry/audio even
                            // if a later independent NPC continuation refuses.
                            for hit in building_hits {
                                controller.state.apply_building_hit(&hit)?;
                                audio.building.write(hit.update);
                                for event in hit.sounds {
                                    audio
                                        .local
                                        .write(crate::mission_audio::Request { ticket, event });
                                }
                            }
                            let sounds = result?;
                            runtime.retain_normal_ripper_sounds(ticket, sounds)?;
                            runtime.prepare_ripper_impact_geometry(view)?;
                            Ok(())
                        },
                    )
                });
            match advanced {
                Ok(()) => {
                    for event in runtime.take_normal_ripper_sounds(controller.ticket) {
                        audio.local.write(crate::mission_audio::Request {
                            ticket: controller.ticket,
                            event,
                        });
                    }
                }
                Err(error) => {
                    controller.ripper_failed = true;
                    // Preserve transport submissions preceding a late callback
                    // failure, without attempting that callback again.
                    for event in runtime.take_normal_ripper_sounds(controller.ticket) {
                        audio.local.write(crate::mission_audio::Request {
                            ticket: controller.ticket,
                            event,
                        });
                    }
                    error!(
                        "mission_ripper_component_refused ticket={} error={error}",
                        controller.ticket
                    );
                    assert!(
                        !ripper_probe::enabled(),
                        "Ripper supplied-input diagnostic reached a refused ordinary component: {error}"
                    );
                }
            }
        }
        if (controller.owned_replay || controller.descent_replay)
            && controller.replay_done
            && !controller.owned_draw_reported
        {
            assert_eq!(owned_body_parts, controller.state.body_draw_part_count());
            println!(
                "mission_owned_inspection_upload ticket={} steps={} body_parts={owned_body_parts} camera_eye_bits={:?} mesh_from_owned_pose=true anm_repeated=false ready=false",
                controller.ticket,
                controller.steps,
                eye.map(f32::to_bits)
            );
            controller.owned_draw_reported = true;
        }
        if controller.subjective_draw_visible != Some(visible_arms != 0) {
            println!(
                "mission_subjective_draw ticket={} visible_parts={visible_arms} mesh_and_parameters_updated=true weapon_source={} actor_backend_ready=false",
                controller.ticket,
                if visible_arms != 0 {
                    "subjective_corrected_reference"
                } else {
                    "world_body"
                }
            );
            controller.subjective_draw_visible = Some(visible_arms != 0);
        }
    }
}
