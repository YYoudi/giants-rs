//! Guarded supplied-input GPU diagnostic. Ordinary Ripper admission, AI,
//! projectile simulation and rendering never depend on this flag.
use super::*;
/// Diagnostic world frame of a live dropped health item. The supplied pilot
/// requests it once; the offscreen capture owner saves it and play continues.
static HEALTH_FRAME: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);
static HEALTH_FRAME_REQUESTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub(crate) fn request_health_frame() -> bool {
    let mut slot = HEALTH_FRAME.lock().unwrap();
    if HEALTH_FRAME_REQUESTED.load(std::sync::atomic::Ordering::Relaxed) || slot.is_some() {
        return false;
    }
    HEALTH_FRAME_REQUESTED.store(true, std::sync::atomic::Ordering::Relaxed);
    match std::env::var_os("GIANTS_MISSION_RIPPER_HEALTH_FRAME") {
        Some(path) => {
            *slot = Some(path.into());
            true
        }
        None => false,
    }
}
pub(crate) fn take_health_frame() -> Option<std::path::PathBuf> {
    HEALTH_FRAME.lock().unwrap().take()
}
pub(crate) fn enabled() -> bool {
    std::env::var("GIANTS_MISSION_RIPPER_PROBE").as_deref() == Ok("1")
}
pub(crate) fn failure_probe() -> Option<String> {
    std::env::var("GIANTS_MISSION_RIPPER_FAILURE_PROBE").ok()
}
fn classic_melee_hit() -> bool {
    std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_MELEE_HIT").as_deref() == Ok("1")
}
fn flights() -> Result<u64, String> {
    std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_FLIGHTS").map_or(Ok(80), |s| {
        s.parse()
            .map_err(|_| "invalid Ripper capture revision".into())
    })
}
fn wait_failed_shot() -> bool {
    std::env::var("GIANTS_MISSION_RIPPER_WAIT_FAILED_SHOT").as_deref() == Ok("1")
}
// Reuse the mission lane's supplied-look geometry: the shot starts at the real
// muzzle and ends on the camera's current aim sphere. This changes test input
// only, never weapon/actor state or ordinary player aiming policy.
fn pistol_look_point(
    muzzle: Vec3,
    eye: Vec3,
    current_aim: Vec3,
    target: Vec3,
) -> Result<Vec3, String> {
    let direction = (target - muzzle)
        .try_normalize()
        .ok_or("pistol target coincides with muzzle or is not finite")?;
    let offset = muzzle - eye;
    let along = offset.dot(direction);
    let radius = current_aim.distance(eye);
    let discriminant = along * along + radius * radius - offset.length_squared();
    if !discriminant.is_finite() || discriminant < 0. {
        return Err("pistol aim sphere has no forward intersection".into());
    }
    Ok(muzzle + direction * (-along + discriminant.sqrt()))
}
fn check(
    replay: &str,
    world: &str,
    mission: Option<usize>,
    muted: bool,
    owned: bool,
    vimp: bool,
    flights: u64,
) -> Result<(), String> {
    if replay != "showcase-mecc"
        // Select the real Mecc controller family only. The ordinary source
        // MissionMenu/loader owns scenario bounds and player admission; this
        // diagnostic must not turn a missing start/backend into availability.
        || !matches!(world, "Story1" | "Story2" | "Story3" | "Story4" | "Story5")
        || mission.is_none()
        || !muted
        || owned
        || vimp
        || !(1..=120).contains(&flights)
    {
        return Err("Ripper input probe requires muted showcase-mecc / an explicit source Mecc mission, the normal controller, no competing NPC/objective probe and capture revision1..120; the ordinary loader must admit the actual scenario".into());
    }
    Ok(())
}
pub(crate) fn validate(app: &App) -> Result<(), String> {
    if std::env::var_os("GIANTS_MISSION_RIPPER_INSPECT_NAVIGATION").is_some()
        && (std::env::var("GIANTS_MISSION_RIPPER_INSPECT_NAVIGATION").as_deref() != Ok("1")
            || !enabled()
            || std::env::var("GIANTS_SHOWCASE_WORLD").as_deref() != Ok("Story2")
            || std::env::var("GIANTS_SHOWCASE_MISSION").as_deref() != Ok("2")
            || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_DEATH").as_deref() != Ok("1")
            || std::env::var_os("GIANTS_MISSION_RIPPER_CYCLES").is_some()
            || std::env::var_os("GIANTS_MISSION_RIPPER_CAPTURE_GRAB").is_some())
    {
        return Err("navigation inspection requires the exclusive ordinary RoadHome death pilot; its frame capture is not encounter acceptance".into());
    }
    if let Some(mode) = failure_probe()
        && (!enabled()
            || !matches!(mode.as_str(), "menu" | "retry-quit")
            || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_PLAYER_DEATH").as_deref() != Ok("1")
            || std::env::var_os("GIANTS_MISSION_RIPPER_CYCLES").is_some())
    {
        return Err("failure probe requires its exclusive actual player-death diagnostic and menu or retry-quit endpoint".into());
    }
    if std::env::var_os("GIANTS_MISSION_RIPPER_CAPTURE_MELEE_HIT").is_some()
        && (!classic_melee_hit()
            || !enabled()
            || target_class()? != Some(73)
            || [
                "GIANTS_MISSION_RIPPER_CAPTURE_GRAB",
                "GIANTS_MISSION_RIPPER_CAPTURE_DEATH",
                "GIANTS_MISSION_RIPPER_CAPTURE_DEATH_FX",
                "GIANTS_MISSION_RIPPER_CAPTURE_PISTOL",
                "GIANTS_MISSION_RIPPER_CAPTURE_PLAYER_DEATH",
                "GIANTS_MISSION_RIPPER_CAPTURE_CLASSIC_CLOSE",
                "GIANTS_MISSION_RIPPER_CYCLES",
            ]
            .iter()
            .any(|key| std::env::var_os(key).is_some()))
    {
        return Err("classic melee capture requires its exclusive class73 approach and actual controller hit, without supplied death or cycles".into());
    }
    if !enabled() {
        return Ok(());
    }
    target_class()?;
    target_action()?;
    if std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_DEATH_FX").as_deref() == Ok("1")
        && (std::env::var_os("GIANTS_MISSION_RIPPER_CYCLES").is_some()
            || std::env::var_os("GIANTS_MISSION_RIPPER_CAPTURE_GRAB").is_some())
    {
        return Err("death-FX capture requires its exclusive observed death endpoint".into());
    }

    if let Ok(mode) = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_GRAB")
        && (!matches!(mode.as_str(), "1" | "hold" | "held-combat" | "held-hit")
            || target_class()? != Some(230))
    {
        return Err(
            "grab capture requires actual class230 and hold, completed-throw, held-combat or held-hit endpoint".into(),
        );
    }
    if std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_GRAB").as_deref() == Ok("held-hit")
        && (std::env::var_os("GIANTS_MISSION_RIPPER_CAPTURE_DEATH").is_some()
            || std::env::var_os("GIANTS_MISSION_RIPPER_CYCLES").is_some())
    {
        return Err("held-hit capture requires its exclusive observed-hit endpoint, without death or cycles".into());
    }
    if std::env::var_os("GIANTS_MISSION_RIPPER_WAIT_FAILED_SHOT").is_some()
        && (!wait_failed_shot()
            || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_DEATH").as_deref() != Ok("1"))
    {
        return Err("failed-shot wait requires the explicit death diagnostic".into());
    }
    check(
        &std::env::var("GIANTS_MISSION_REPLAY").unwrap_or_default(),
        &std::env::var("GIANTS_SHOWCASE_WORLD").unwrap_or_default(),
        std::env::var("GIANTS_SHOWCASE_MISSION")
            .ok()
            .and_then(|s| s.parse().ok()),
        app.world()
            .contains_resource::<crate::cinematic_audio::MutedTransport>(),
        std::env::var_os("GIANTS_MISSION_MECC_BACKEND").is_some(),
        crate::frontend_scene::vimp_interaction_probe()
            || crate::frontend_scene::objective_interaction_probe(),
        flights()?,
    )
}
fn target_class() -> Result<Option<i32>, String> {
    match std::env::var("GIANTS_MISSION_RIPPER_TARGET_CLASS")
        .ok()
        .as_deref()
    {
        None => Ok(None),
        Some("73") => Ok(Some(73)),
        Some("230") => Ok(Some(230)),
        _ => Err("Ripper diagnostic target class must be an actual class73 or class230".into()),
    }
}
// Select an existing canonical declaration for observation, never assign its
// action. Other actors and every quarantine remain present in the ordinary run.
fn target_action() -> Result<Option<u32>, String> {
    std::env::var("GIANTS_MISSION_RIPPER_TARGET_ACTION")
        .ok()
        .map(|value| {
            value
                .parse()
                .map_err(|_| "invalid Ripper source action selector".into())
        })
        .transpose()
}
pub(super) struct Input {
    pub axes: Vec2,
    pub thrust: bool,
    pub boost: bool,
    pub fire: bool,
    pub capture: bool,
    pub flight_revision: u64,
    pub impact_step: Option<u64>,
}
pub(super) struct Defense {
    pub axes: Vec2,
    pub thrust: bool,
}
/// Solve supplied look commands from the actual muzzle and camera aim sphere.
/// This does not change ordinary aim, projectiles, collision or damage.
pub(super) fn pistol_look_target(
    state: &crate::mecc_dev_scene::State,
    target: [f32; 3],
) -> Result<[f32; 3], String> {
    let (muzzle, current_aim) = state.combat_pose().map_err(|e| e.to_string())?;
    let muzzle = Vec3::from(muzzle);
    let eye = Vec3::from(state.subjective_inputs().0.position);
    let direction = (Vec3::from(target) - muzzle)
        .try_normalize()
        .ok_or("pistol target coincides with muzzle")?;
    let offset = muzzle - eye;
    let along = offset.dot(direction);
    let radius = Vec3::from(current_aim).distance(eye);
    let discriminant = along * along + radius * radius - offset.length_squared();
    if !discriminant.is_finite() || discriminant < 0. {
        return Err("pistol aim sphere has no forward intersection".into());
    }
    Ok((muzzle + direction * (-along + discriminant.sqrt())).to_array())
}
/// Supplied look/fire/retreat/jet only; ordinary gameplay has no automatic defense.
pub(super) fn objective_defense(
    state: &mut crate::mecc_dev_scene::State,
    navigation: &mut Navigation,
    runtime: &mut Runtime,
    ticket: u64,
    step: u32,
) -> Result<Option<Defense>, String> {
    let position = state.mission_snapshot().0;
    let Some((owner, mut aim)) = runtime.mission_probe_threat(ticket, position)? else {
        navigation.defense_anchor = None;
        return Ok(None);
    };
    // Let the authored-return pilot leave a real support before turning toward
    // a threat; shooting through its roof is not a successful combat control.
    let support = state.mission_physical_snapshot().1;
    if state.carried_load().0
        && support != 0
        && state.mission_colliders().iter().any(|o| {
            o.fields.id == support
                && (0..2).all(|i| {
                    position[i] >= o.fields.bounds.min[i] && position[i] <= o.fields.bounds.max[i]
                })
        })
    {
        navigation.defense_anchor = None;
        return Ok(None);
    }
    if state.ripper_held_source().is_none() {
        aim[2] += 8.;
    }
    let distance = ((aim[0] - position[0]).hypot(aim[1] - position[1])).hypot(aim[2] - position[2]);
    // Keep progressing toward the objective outside the close encounter.
    // A distant actor behind cover must not monopolize this input pilot.
    if distance > 180. {
        navigation.defense_anchor = None;
        return Ok(None);
    }
    let anchor = *navigation.defense_anchor.get_or_insert(position);
    let mut waypoint = Vec2::new(anchor[0], anchor[1])
        + Vec2::X
            * if (step / 240).is_multiple_of(2) {
                24.
            } else {
                -24.
            };
    if distance < 80. {
        let away = Vec2::new(position[0] - aim[0], position[1] - aim[1]).normalize_or_zero() * 40.;
        waypoint += away;
    }
    let velocity = state.mission_physical_snapshot().3;
    // Feedback changes command levels only. It stops inherited airborne
    // momentum from turning a short sidestep into a cross-map retreat.
    let correction =
        waypoint - Vec2::new(position[0], position[1]) - Vec2::new(velocity[0], velocity[1]) * 0.5;
    let movement_yaw = correction.x.atan2(-correction.y);
    let movement_level = (correction.length() / 24.).min(1.);
    let fuel = state.mission_snapshot().1;
    if fuel <= 10. {
        navigation.defense_recharging = true;
    } else if fuel >= 90. {
        navigation.defense_recharging = false;
    }
    let height = position[2] - aim[2].max(anchor[2]);
    if distance >= 220. || height >= 60. {
        navigation.defense_hovering = false;
    } else if distance < 180. && height <= 20. {
        navigation.defense_hovering = true;
    }
    let thrust = navigation.defense_hovering && !navigation.defense_recharging;
    let aim = pistol_look_target(state, aim)?;
    let camera = state.subjective_inputs().0;
    let desired = (aim[0] - camera.position[0]).atan2(-(aim[1] - camera.position[1]));
    let horizontal = (aim[0] - camera.position[0]).hypot(aim[1] - camera.position[1]);
    let pitch = (camera.position[2] - aim[2]).atan2(horizontal.max(1.));
    state.mission_look(
        Vec2::new(
            (camera.angles[0].to_radians() - desired + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI,
            pitch + camera.angles[1].to_radians(),
        ),
        false,
    );
    if step.is_multiple_of(240) {
        println!(
            "mission_objective_defense_input ticket={ticket} step={step} target={owner:?} supplied_look_fire=true forced_pose={} wrote_damage=false",
            crate::mission_player::test_teleport::forced_pose()
        );
    }
    Ok(Some(Defense {
        axes: Vec2::from_array(super::route_probe::look_relative_axes(
            [0., movement_level],
            movement_yaw,
            desired,
        )),
        thrust,
    }))
}
/// Pilot input memory only. The ordinary controller still owns fuel, altitude,
/// physics and sound. Separate release/hold thresholds prevent a supplied RMB
/// command oscillating every frame at one numeric boundary.
#[derive(Default)]
pub(super) struct Navigation {
    defense_recharging: bool,
    defense_hovering: bool,
    defense_anchor: Option<[f32; 3]>,
    inspection_reported: bool,
    departure: Option<(u32, giants_game::volume_queries::Bounds)>,
    departure_finished: bool,
    route_departing: bool,
    grab_seen: bool,
    held_source: Option<giants_game::resident_states::Id>,
    throw_seen: Option<u32>,
    player_death_reported: bool,
    recharging: bool,
    climbing: bool,
    chase_actor: Option<giants_game::resident_states::Id>,
    chase_origin: Option<[f32; 3]>,
    chase_first_shot: Option<u32>,
    failed_shot_seen: Option<giants_game::resident_states::Id>,
    previous_target_mode: Option<u32>,
    retreat_completed: bool,
    route: Option<super::route_probe::Route>,
    route_actor: Option<giants_game::resident_states::Id>,
    approach_done: bool,
    escape: super::route_probe::Escape,
    close_origin: Option<[f32; 3]>,
    damage_seen_at: Option<u32>,
    lethal_continuation_reported: bool,
    death_fx_reported: bool,
}
impl Navigation {
    fn thrust(&mut self, distance: f32, relative_height: f32, fuel: f32) -> bool {
        if fuel <= 10. {
            self.recharging = true;
        } else if fuel >= 90. {
            self.recharging = false;
        }
        if distance <= 120. || relative_height >= 80. {
            self.climbing = false;
        } else if relative_height <= 40. {
            self.climbing = true;
        }
        self.climbing && !self.recharging
    }
}
pub(super) fn input(
    state: &mut crate::mecc_dev_scene::State,
    navigation: &mut Navigation,
    runtime: &mut Runtime,
    ticket: u64,
    step: u32,
    terrain: &giants_formats::gti::Terrain,
) -> Result<Input, String> {
    let position = state.mission_snapshot().0;
    let snapshot =
        runtime.ripper_input_snapshot(ticket, position, target_class()?, target_action()?)?;
    let inspect_navigation =
        std::env::var("GIANTS_MISSION_RIPPER_INSPECT_NAVIGATION").as_deref() == Ok("1");
    let melee_hit = classic_melee_hit();
    let grab_mode = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_GRAB").ok();
    let held_combat = grab_mode.as_deref() == Some("held-combat");
    let held_hit = grab_mode.as_deref() == Some("held-hit");
    let grab = matches!(
        grab_mode.as_deref(),
        Some("1" | "hold" | "held-combat" | "held-hit")
    );
    navigation.grab_seen |= snapshot.player_held;
    if let Some(source) = snapshot.held_source {
        navigation.held_source = Some(source);
    }
    if grab
        && navigation.grab_seen
        && snapshot.player_throw.is_some()
        && navigation.throw_seen.is_none()
    {
        navigation.throw_seen = Some(step);
        println!(
            "mission_ripper_throw_observed ticket={ticket} step={step} receipt={:?} actual_hold_seen=true supplied_player_commands=true forced_pose={}",
            snapshot.player_throw,
            crate::mission_player::test_teleport::forced_pose()
        );
    }
    let retreat = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_RETREAT").as_deref() == Ok("1");
    let close = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_CLASSIC_CLOSE").as_deref() == Ok("1");
    let player_death =
        std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_PLAYER_DEATH").as_deref() == Ok("1");
    let hit = grab
        || melee_hit
        || player_death
        || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_HIT").as_deref() == Ok("1");
    let pistol = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_PISTOL").as_deref() == Ok("1");
    let lethal_boundary =
        std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_LETHAL_BOUNDARY").as_deref() == Ok("1");
    let death_fx = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_DEATH_FX").as_deref() == Ok("1");
    let death =
        death_fx || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_DEATH").as_deref() == Ok("1");
    // Supplied pickup pilot: walk to the actual dropped item, no shot at it.
    let health = matches!(
        std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_HEALTH").as_deref(),
        Ok("1" | "glow")
    );
    // "glow" saves the frame while the dropped item is still alive and seen.
    let glow = std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_HEALTH").as_deref() == Ok("glow");
    let death = death || health;
    let pistol = pistol || lethal_boundary || death || held_combat || held_hit;
    let routed = retreat || close || hit || pistol;
    let chase =
        routed || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_CHASE").as_deref() == Ok("1");
    if chase && navigation.chase_actor != snapshot.target_actor {
        navigation.chase_actor = snapshot.target_actor;
        navigation.chase_origin = snapshot.target_position;
        navigation.chase_first_shot = None;
        navigation.failed_shot_seen = None;
        navigation.previous_target_mode = None;
        navigation.retreat_completed = false;
        navigation.close_origin = None;
    }
    if wait_failed_shot()
        && navigation.failed_shot_seen.is_none()
        && let Some(shot) = snapshot.failed_shot
    {
        navigation.failed_shot_seen = Some(shot);
        println!(
            "mission_ripper_failed_shot_observed ticket={ticket} target={:?} shot={shot:?} step={step} supplied_player_commands=true",
            snapshot.target_actor
        );
    }
    if close {
        if snapshot.target_mode == Some(41) {
            if navigation.close_origin.is_none() {
                navigation.close_origin = snapshot.target_position;
            }
        } else {
            navigation.close_origin = None;
        }
    }
    if retreat {
        if navigation.previous_target_mode == Some(43) && snapshot.target_mode == Some(31) {
            navigation.retreat_completed = true;
            println!(
                "mission_ripper_retreat_observed ticket={ticket} step={step} owner={:?} from_mode=43 to_mode=31 source=current_owned_actor forced_pose={}",
                snapshot.target_actor,
                crate::mission_player::test_teleport::forced_pose()
            );
        }
        navigation.previous_target_mode = snapshot.target_mode;
    }
    if chase
        && snapshot.projectile_source.is_some()
        && snapshot.projectile_source == snapshot.target_actor
    {
        navigation.chase_first_shot.get_or_insert(step);
    }
    let chase_moved = navigation
        .chase_origin
        .zip(snapshot.target_position)
        .is_some_and(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) >= 20.);
    let matching_injury = snapshot.mecc_damage.is_some_and(|d| d > 0.)
        && snapshot
            .mecc_remaining
            .zip(snapshot.mecc_limit)
            .is_some_and(|(remaining, limit)| {
                remaining > 0.
                    && remaining.round() < limit.round()
                    && remaining.to_bits() == state.remaining_health().to_bits()
            });
    if hit && matching_injury {
        if navigation.damage_seen_at.is_none() {
            navigation.damage_seen_at = Some(step);
            println!(
                "mission_ripper_injury_observed ticket={ticket} step={step} canonical_damage={:?} canonical_remaining={:?} controller_remaining={} actual_response_matched=true probe_wrote_damage=false os_input=false",
                snapshot.mecc_damage,
                snapshot.mecc_remaining,
                state.remaining_health()
            );
        }
    } else {
        navigation.damage_seen_at = None;
    }
    let mut input = Input {
        axes: Vec2::ZERO,
        thrust: false,
        boost: false,
        fire: false,
        // Read-only endpoints over ordinary consumers. No damage, impact or
        // availability is supplied by selecting a diagnostic capture target.
        capture: if inspect_navigation {
            step >= 2400 // Actual completed player steps, not an NPC success endpoint.
        } else if grab {
            if held_combat {
                navigation.held_source.is_some()
                    && !snapshot.player_held
                    && state.ripper_held_source().is_none()
                    && snapshot
                        .death
                        .is_some_and(|(id, _, marked, failed, retired)| {
                            Some(id) == navigation.held_source && marked && retired && !failed
                        })
                    && state.remaining_health() > 0.
            } else if held_hit {
                // Observation is written only after the real controller accepts
                // its canonical response while a real grab parent still exists.
                // It survives a later ordinary release; it creates no damage.
                state
                    .held_melee_observation()
                    .is_some_and(|(source, parent, at)| {
                        source.ticket() == ticket
                            && parent.ticket() == ticket
                            && u64::from(step) >= at
                    })
                    && matching_injury
            } else if grab_mode.as_deref() == Some("hold") {
                snapshot.player_held
            } else {
                navigation.throw_seen.is_some_and(|at| step >= at + 120)
                    && snapshot.mecc_damage.is_some_and(|v| v > 0.)
                    && snapshot
                        .mecc_remaining
                        .is_some_and(|v| v > 0. && v == state.remaining_health())
            }
        } else if melee_hit {
            // Validated controller health copy from the selected class73 body,
            // not damage from its class90 projectile or another nearby actor.
            state
                .classic_melee_observation()
                .is_some_and(|(source, at)| {
                    Some(source) == snapshot.target_actor && u64::from(step) >= at + 6
                })
                && matching_injury
        } else if player_death && failure_probe().is_some() {
            false // The real sourced failure menu, not a supplied flag, ends this control.
        } else if player_death {
            snapshot
                .player_death
                .is_some_and(|(_, at, complete)| complete && u64::from(step) >= at + 240)
                && snapshot.mecc_remaining == Some(0.)
                && state.remaining_health() == 0.
                && state.prepared_death_clip().is_some()
        } else if death_fx {
            // Actual pistol callback completion only. No supplied death/FX
            // acknowledgement; the saved frame still needs visual review.
            snapshot.death.is_some_and(|(_, at, _, failed, retired)| {
                !failed && !retired && u64::from(step) >= at + 6
            })
        } else if glow {
            snapshot.health_item.is_some_and(|(_, point)| {
                (point[0] - position[0]).hypot(point[1] - position[1]) < 7.
            })
        } else if health {
            // Linger so the queued cue and notice reach their consumers.
            snapshot
                .health_collected
                .is_some_and(|(_, at)| u64::from(step) >= at + 240)
        } else if death {
            snapshot
                .death
                .is_some_and(|(_, _, marked, failed, retired)| marked && retired && !failed)
        } else if lethal_boundary {
            snapshot
                .unsupported_lethal
                .is_some_and(|(_, _, at, completed)| {
                    completed.is_some_and(|completed| completed >= at + 240)
                })
                && snapshot.pistol_target_active
                && snapshot
                    .pistol_target_health
                    .is_some_and(|(damage, limit)| damage > 0. && damage < limit)
        } else if pistol {
            snapshot
                .pistol_hit
                .is_some_and(|(_, _, at)| u64::from(step) >= at + 30)
                && snapshot
                    .pistol_target_health
                    .is_some_and(|(damage, limit)| damage > 0. && damage < limit)
                && snapshot.pistol_target_active
                && snapshot.blood_quads > 0
        } else if close {
            snapshot.target_mode == Some(41)
                && snapshot.target_has_launch
                && navigation
                    .close_origin
                    .zip(snapshot.target_position)
                    .is_some_and(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) >= 20.)
        } else if retreat {
            navigation.retreat_completed
        } else if hit {
            // Hit navigation also chases; give its stricter endpoint priority.
            // Allow actual player/HUD publication after the late enemy callback.
            matching_injury
                && navigation
                    .damage_seen_at
                    .is_some_and(|at| step.saturating_sub(at) >= 240)
        } else if chase {
            chase_moved
                && snapshot.flight_revision >= flights()?
                && snapshot.projectile_source == snapshot.target_actor
        } else if std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_CONTINUATION").as_deref() == Ok("1")
        {
            snapshot
                .quarantine_step
                .is_some_and(|at| u64::from(step) >= at + 120)
                && snapshot.flight_revision >= flights()?
        } else if std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_IMPACT").as_deref() == Ok("1") {
            snapshot
                .impact
                .is_some_and(|(_, at)| u64::from(step) >= at + 16)
        } else {
            snapshot.flight_revision >= flights()?
        },
        flight_revision: snapshot.flight_revision,
        impact_step: snapshot.impact.map(|(_, at)| at),
    };
    if melee_hit && input.capture {
        println!(
            "mission_ripper_classic_melee_capture_requested ticket={ticket} step={step} observation={:?} canonical_damage={:?} controller_remaining={} supplied_input_only=true supplied_damage=false os_input=false",
            state.classic_melee_observation(),
            snapshot.mecc_damage,
            state.remaining_health()
        );
    }
    if death_fx && input.capture && !navigation.death_fx_reported {
        navigation.death_fx_reported = true;
        println!(
            "mission_ripper_death_fx_capture_requested ticket={ticket} step={step} death={:?} supplied_player_commands=true supplied_damage=false rendered_acknowledged=false os_input=false",
            snapshot.death
        );
    }
    if player_death && input.capture && !navigation.player_death_reported {
        navigation.player_death_reported = true;
        println!(
            "mission_ripper_player_death_observed ticket={ticket} step={step} receipt={:?} canonical_remaining={:?} controller_remaining={} clip={:?} supplied_player_commands=true supplied_damage=false os_input=false",
            snapshot.player_death,
            snapshot.mecc_remaining,
            state.remaining_health(),
            state.prepared_death_clip()
        );
    }
    if lethal_boundary && input.capture && !navigation.lethal_continuation_reported {
        navigation.lethal_continuation_reported = true;
        println!(
            "mission_ripper_unsupported_lethal_continued ticket={ticket} step={step} observation={:?} health={:?} active={} source=ordinary_completed_primary no_death_claim=true os_input=false",
            snapshot.unsupported_lethal,
            snapshot.pistol_target_health,
            snapshot.pistol_target_active
        );
    }
    if let Some(target) = snapshot.target {
        let target = if grab
            && matches!(snapshot.target_mode, Some(69 | 70))
            && (target[0] - position[0]).hypot(target[1] - position[1]) < 150.
        {
            snapshot.grab_point.unwrap_or(target)
        } else {
            target
        };
        let dx = target[0] - position[0];
        let dy = target[1] - position[1];
        let distance = dx.hypot(dy);
        input.fire = pistol
            && (!wait_failed_shot() || navigation.failed_shot_seen.is_some())
            && !(death && !health && snapshot.death.is_some())
            && if held_combat || held_hit {
                (held_combat && snapshot.player_held)
                    || (navigation.held_source.is_none()
                        && snapshot
                            .target_health
                            .is_some_and(|(damage, limit)| damage < limit * 0.5))
            } else if death {
                true
            } else if lethal_boundary {
                snapshot.unsupported_lethal.is_none()
            } else {
                snapshot.pistol_hit.is_none()
            }
            && distance < 180.;
        // A terrain-only chase from inside a support building can point into
        // its underside. The supplied player first follows the actual authored
        // return destination until outside that support's bounds. This changes
        // commands only, never the collider, carried actor or mission state.
        let mut departure_goal = None;
        if routed && state.carried_load().0 && !navigation.departure_finished {
            if navigation.departure.is_none() {
                let support = state.mission_physical_snapshot().1;
                navigation.departure = state
                    .mission_colliders()
                    .iter()
                    .find(|o| o.fields.id == support)
                    .map(|o| (support, o.fields.bounds));
            }
            if let Some((support, bounds)) = navigation.departure {
                if (0..2).any(|i| position[i] < bounds.min[i] || position[i] > bounds.max[i]) {
                    navigation.departure_finished = true;
                    navigation.route = None;
                    navigation.route_actor = None;
                    println!(
                        "mission_ripper_departure_observed ticket={ticket} step={step} support={support} position={position:?} outside_actual_bounds=true supplied_player_commands=true forced_pose={}",
                        crate::mission_player::test_teleport::forced_pose()
                    );
                } else {
                    departure_goal = Some(runtime.campaign_return_target(ticket).ok_or(
                        "carried-player departure pilot requires the actual authored return target",
                    )?);
                }
            }
        }
        input.fire &= departure_goal.is_none();
        let waypoint = if routed
            && (departure_goal.is_some() || !navigation.approach_done && distance > 250.)
        {
            if navigation.route_actor != snapshot.target_actor
                || navigation.route_departing != departure_goal.is_some()
            {
                navigation.route = match super::route_probe::Route::prepare(
                    terrain,
                    position,
                    departure_goal.unwrap_or(snapshot.target_position.unwrap_or(target)),
                    0.35,
                ) {
                    Ok(route) => Some(route),
                    // This is a supplied-input pilot, not a gameplay pathfinder.
                    // An absent sampled route can use the existing direct jet
                    // commands, still subject to ordinary fuel and collisions.
                    // Never move an actor or acknowledge navigation success.
                    Err(reason) if departure_goal.is_none() => {
                        println!(
                            "mission_ripper_input_route_unavailable ticket={ticket} step={step} reason={reason} direct_player_commands=true forced_pose={} navigation_acknowledged=false",
                            crate::mission_player::test_teleport::forced_pose()
                        );
                        None
                    }
                    Err(reason) => return Err(reason),
                };
                navigation.route_actor = snapshot.target_actor;
                navigation.route_departing = departure_goal.is_some();
            }
            navigation
                .route
                .as_mut()
                .and_then(|route| route.next(position))
        } else {
            navigation.approach_done |= routed;
            None
        };
        let camera = state.subjective_inputs().0;
        let aim = if held_combat && snapshot.player_held {
            snapshot.target.unwrap_or(target)
        } else if let Some(waypoint) = waypoint {
            waypoint
        } else if chase
            || std::env::var("GIANTS_MISSION_RIPPER_CAPTURE_CONTINUATION").as_deref() == Ok("1")
        {
            [target[0], target[1], target[2] + 8.]
        } else {
            snapshot
                .projectile
                .or(snapshot.impact.map(|(position, _)| position))
                .unwrap_or([target[0], target[1], target[2] + 8.])
        };
        let aim = if pistol && waypoint.is_none() {
            let (muzzle, current_aim) = state.combat_pose().map_err(|e| e.to_string())?;
            pistol_look_point(
                muzzle.into(),
                camera.position.into(),
                current_aim.into(),
                aim.into(),
            )?
            .to_array()
        } else {
            aim
        };
        let look_origin = if pistol { camera.position } else { position };
        let desired = (aim[0] - look_origin[0]).atan2(-(aim[1] - look_origin[1]));
        let horizontal = (aim[0] - camera.position[0]).hypot(aim[1] - camera.position[1]);
        let pitch = (camera.position[2] - aim[2]).atan2(horizontal.max(1.));
        state.mission_look(
            Vec2::new(
                (camera.angles[0].to_radians() - desired + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI,
                pitch + camera.angles[1].to_radians(),
            ),
            false,
        );
        if distance > 5. {
            input.axes = Vec2::Y;
        }
        // Supplied player retreat; never an NPC position or mode write.
        // Injury observation must actually approach contact. The earlier
        // pursuit capture deliberately stops the player at range; reusing
        // that hold prevents the normal source close attack from being tried.
        if chase
            && !hit
            && !pistol
            && let Some(first) = navigation.chase_first_shot
        {
            if step < first + 240 {
                input.axes = Vec2::NEG_Y;
            } else if distance < 200. {
                input.axes = Vec2::ZERO;
            }
        }
        if pistol
            && !grab
            && !inspect_navigation
            && waypoint.is_none()
            && departure_goal.is_none()
            && snapshot.death.is_none()
        {
            // Supplied LMB/look/backward commands in an actual encounter. Do not
            // walk into melee while waiting for the ordinary pistol cadence.
            if distance < 100. {
                input.axes = Vec2::NEG_Y;
            } else if distance < 150. {
                input.axes = Vec2::ZERO;
            }
        }
        let previous = (navigation.recharging, navigation.climbing);
        let fuel = state.mission_snapshot().1;
        // Input pilot only: use the actual local terrain clearance. A distant
        // low target cannot justify walking into the departure ridge forever.
        let clearance = position[2] - snapshot.floor_height;
        if let Some(waypoint) = waypoint {
            let (axes, thrust, boost) =
                navigation
                    .escape
                    .commands(position, waypoint, fuel, &mut navigation.recharging);
            input.axes = Vec2::from_array(axes);
            input.thrust = thrust;
            input.boost = boost;
        } else {
            input.thrust = navigation.thrust(distance, clearance, fuel);
            input.boost = input.thrust && step.is_multiple_of(360);
        }
        if melee_hit && waypoint.is_none() && distance < 200. {
            // Let the real controller land and walk into melee reach. No jet
            // avoidance, fire, NPC position, attack mode or health is supplied.
            input.thrust = false;
            input.boost = false;
        }
        if grab
            && distance < 150.
            && waypoint.is_none()
            && let (Some(point), Some(center), Some(vz)) = (
                snapshot.grab_point,
                snapshot.player_center,
                snapshot.player_vertical_speed,
            )
        {
            // Supplied RMB feedback from real reference/bounds/velocity only.
            // No actor position, mode, RNG, clock or health is overridden.
            // The held-hit approach must gain height before reaching the real
            // large-body contact shell; a late RMB at40 can remain outside it.
            input.thrust = distance < if held_hit { 150. } else { 40. }
                && matches!(snapshot.target_mode, Some(62..=69))
                && center[2] + vz * 0.2 < point[2] + 3.
                && fuel > 10.
                && !navigation.recharging;
            input.boost = false;
            if distance < 6. || snapshot.player_held {
                input.axes = Vec2::ZERO;
            }
            if !held_hit
                && matches!(snapshot.target_mode, Some(61..=67))
                && let Some(range) = snapshot.target_attack_range
            {
                let feet_distance = snapshot.target_position.map_or(distance, |p| {
                    Vec3::from_array(position).distance(Vec3::from_array(p))
                });
                if feet_distance < range * 0.7 {
                    input.axes = Vec2::NEG_Y;
                } else if feet_distance < range * 0.9 {
                    input.axes = Vec2::ZERO;
                }
            }
            if !held_hit && snapshot.target_mode == Some(68) {
                input.axes = Vec2::NEG_Y;
                input.thrust = !navigation.recharging;
            }
            if navigation.recharging && !snapshot.player_held {
                input.axes = Vec2::NEG_Y;
            }
        }
        if previous != (navigation.recharging, navigation.climbing) || step.is_multiple_of(240) {
            println!(
                "mission_ripper_supplied_jet ticket={ticket} step={step} fuel={fuel} relative_height={} terrain_clearance={clearance} held={} recharging={} climbing={} player={position:?} waypoint={waypoint:?} supplied_input_only=true os_input=false",
                position[2] - target[2],
                input.thrust,
                navigation.recharging,
                navigation.climbing
            );
        }
    }
    if death && let Some((id, at, marked, failed, retired)) = snapshot.death {
        input.axes = Vec2::NEG_Y;
        input.fire = false;
        if step.is_multiple_of(240) || marked || failed {
            println!(
                "mission_ripper_death_observed ticket={ticket} step={step} owner={id:?} lethal_step={at} corpse_marked={marked} actor_failed={failed} source=ordinary_partial_pistol supplied_player_commands=true forced_actor_pose=false core_retirement_completed={retired} full_death_fx_complete=false"
            );
        }
    }
    // Supplied pickup pilot: ordinary look/walk commands toward the actual
    // dropped item. No item, health, contact or collection state is supplied.
    if health && let Some((item, point)) = snapshot.health_item {
        // A living Ripper in reach keeps the ordinary combat pilot: the walk to
        // the item resumes once no close source blocks it.
        let threatened = snapshot
            .target_position
            .zip(snapshot.target_health)
            .is_some_and(|(source, (damage, limit))| {
                damage < limit && (source[0] - position[0]).hypot(source[1] - position[1]) < 90.
            });
        let camera = state.subjective_inputs().0;
        let desired = (point[0] - camera.position[0]).atan2(-(point[1] - camera.position[1]));
        let horizontal = (point[0] - camera.position[0]).hypot(point[1] - camera.position[1]);
        let pitch = (camera.position[2] - point[2]).atan2(horizontal.max(1.));
        state.mission_look(
            Vec2::new(
                (camera.angles[0].to_radians() - desired + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI,
                pitch + camera.angles[1].to_radians(),
            ),
            false,
        );
        let distance = (point[0] - position[0]).hypot(point[1] - position[1]);
        let fuel = state.mission_snapshot().1;
        let damage = snapshot.mecc_damage;
        if glow && distance < 9. && request_health_frame() {
            println!(
                "mission_ripper_health_frame_requested ticket={ticket} step={step} item={item:?} distance={distance} supplied_commands=true forced_pose={}",
                crate::mission_player::test_teleport::forced_pose()
            );
        }
        if threatened {
            if step.is_multiple_of(240) {
                println!(
                    "mission_ripper_health_approach_held ticket={ticket} step={step} item={item:?} distance={distance} close_living_source=true supplied_commands=true forced_pose={}",
                    crate::mission_player::test_teleport::forced_pose()
                );
            }
            return Ok(input);
        }
        input.fire = false;
        input.axes = if distance > 6. { Vec2::Y } else { Vec2::ZERO };
        input.thrust = distance > 200. && fuel > 30.;
        input.boost = false;
        if step.is_multiple_of(240) {
            println!(
                "mission_ripper_health_approach_input ticket={ticket} step={step} item={item:?} distance={distance} player_damage={damage:?} position={position:?} item_point={point:?} supplied_commands=true forced_pose={}",
                crate::mission_player::test_teleport::forced_pose()
            );
        }
    }
    if inspect_navigation && input.capture && !navigation.inspection_reported {
        navigation.inspection_reported = true;
        println!(
            "mission_ripper_navigation_inspected ticket={ticket} step={step} position={position:?} physical={:?} carried_load={:?} supplied_axes={:?} thrust={} boost={} encounter_acceptance=false forced_pose={} os_input=false",
            state.mission_physical_snapshot(),
            state.carried_load(),
            input.axes,
            input.thrust,
            input.boost,
            crate::mission_player::test_teleport::forced_pose()
        );
        let distance = |bounds: giants_game::volume_queries::Bounds| {
            (0..3)
                .map(|i| (position[i] - position[i].clamp(bounds.min[i], bounds.max[i])).powi(2))
                .sum::<f32>()
        };
        let mut colliders = state.mission_colliders().iter().collect::<Vec<_>>();
        colliders.sort_by(|a, b| distance(a.fields.bounds).total_cmp(&distance(b.fields.bounds)));
        for collider in colliders.into_iter().take(8) {
            println!(
                "mission_ripper_navigation_collider id={} parent={} object_flags={:#x} collision_flags={:#x} bounds={:?} triangles={} npc_owner={:?} actual_projection=true contact_claim=false",
                collider.fields.id,
                collider.fields.parent,
                collider.fields.object_flags,
                collider.fields.collision_flags,
                [collider.fields.bounds.min, collider.fields.bounds.max],
                collider.triangles.len(),
                state.mission_npc_hit_owner(collider.fields.id)
            );
        }
    }
    Ok(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supplied_pistol_look_preserves_actual_muzzle_ray_and_camera_sphere() {
        let eye = Vec3::new(0., 0., 15.);
        let muzzle = Vec3::new(8., -3., 10.);
        let aim = Vec3::new(0., -1000., 15.);
        for target in [Vec3::new(40., -80., 30.), Vec3::new(-25., -120., -5.)] {
            let point = pistol_look_point(muzzle, eye, aim, target).unwrap();
            assert!((point.distance(eye) - aim.distance(eye)).abs() < 0.001);
            let ray = (point - muzzle).normalize();
            assert!(ray.dot((target - muzzle).normalize()) > 0.99999);
        }
        assert!(pistol_look_point(muzzle, eye, aim, muzzle).is_err());
        assert!(pistol_look_point(muzzle, eye, Vec3::NAN, aim).is_err());
    }
    #[test]
    fn supplied_jet_releases_until_refuelled_and_holds_across_hover_boundary() {
        let mut navigation = Navigation::default();
        assert!(navigation.thrust(300., 30., 100.));
        for height in [59.9, 60.1, 59.9, 70.] {
            assert!(navigation.thrust(300., height, 50.));
        }
        assert!(!navigation.thrust(300., 80., 50.));
        assert!(!navigation.thrust(300., 60., 50.));
        assert!(navigation.thrust(300., 40., 50.));
        assert!(!navigation.thrust(300., 30., 10.));
        for fuel in [10.1, 20., 89.9] {
            assert!(!navigation.thrust(300., 30., fuel));
        }
        assert!(navigation.thrust(300., 30., 90.));
        assert!(!navigation.thrust(120., 30., 100.));
    }
    #[test]
    fn probe_refuses_other_transports_missions_and_controller_backends() {
        assert!(check("showcase-mecc", "Story2", Some(1), true, false, false, 80).is_ok());
        for mission in [0, 2, 3, 4] {
            assert!(
                check(
                    "showcase-mecc",
                    "Story2",
                    Some(mission),
                    true,
                    false,
                    false,
                    80
                )
                .is_ok()
            );
        }
        assert!(check("showcase-mecc", "Story2", Some(1), false, false, false, 80).is_err());
        assert!(check("showcase-mecc", "Story2", None, true, false, false, 80).is_err());
        for world in ["Story1", "Story3", "Story4", "Story5"] {
            assert!(check("showcase-mecc", world, Some(0), true, false, false, 80).is_ok());
        }
        for world in ["Rstory1", "Kstory1", "Unknown"] {
            assert!(check("showcase-mecc", world, Some(0), true, false, false, 80).is_err());
        }
        assert!(check("showcase-mecc", "Story2", Some(1), true, true, false, 80).is_err());
        assert!(check("showcase-mecc", "Story2", Some(1), true, false, true, 80).is_err());
        assert!(check("showcase-mecc", "Story2", Some(1), true, false, false, 121).is_err());
        assert!(check("showcase-mecc", "Story2", Some(1), true, false, false, 0).is_err());
    }
}
