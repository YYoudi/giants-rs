//! Explicit supplied-command rendered shoreline control. No pose/contact,
//! readiness or animation results are injected; this is not OS input evidence.
use giants_game::player_input_channels::Commands;

pub(crate) fn enabled() -> bool {
    std::env::var("GIANTS_DELPHI_WATER_PROBE").as_deref() == Ok("1")
}
pub(crate) fn landing_capture() -> bool {
    matches!(
        std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref(),
        Ok("ground-landing" | "ground-landing-visible" | "ground-slide" | "ground-slide-visible")
    )
}
pub(crate) fn slide_capture() -> bool {
    matches!(
        std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref(),
        Ok("ground-slide" | "ground-slide-visible")
    )
}
pub(crate) fn fast_water() -> bool {
    matches!(
        std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref(),
        Ok("splash"
            | "splash-shore"
            | "water-jump"
            | "swim-boost"
            | "swim-boost-release"
            | "swim-boost-shore"
            | "ground-landing"
            | "ground-landing-visible"
            | "ground-slide"
            | "ground-slide-visible")
    )
}
fn boost_capture() -> bool {
    matches!(
        std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref(),
        Ok("swim-boost"
            | "swim-boost-release"
            | "swim-boost-shore"
            | "ground-landing"
            | "ground-landing-visible"
            | "ground-slide"
            | "ground-slide-visible")
    )
}
pub(crate) fn shore_capture() -> bool {
    std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("swim-boost-shore")
        || landing_capture()
}
fn landing_turn_steps() -> Result<u32, String> {
    match std::env::var("GIANTS_DELPHI_LANDING_TURN_STEPS") {
        Ok(raw) => raw
            .parse::<u32>()
            .ok()
            .filter(|steps| *steps <= 120)
            .ok_or_else(|| "Delphi landing turn requires 0..=120 supplied command steps".into()),
        Err(std::env::VarError::NotPresent) => Ok(32),
        Err(_) => Err("Delphi landing turn selection is not Unicode".into()),
    }
}
fn landing_hold_steps() -> Result<u32, String> {
    match std::env::var("GIANTS_DELPHI_LANDING_HOLD_STEPS") {
        Ok(raw) => raw
            .parse::<u32>()
            .ok()
            .filter(|steps| *steps <= 60)
            .ok_or_else(|| "Delphi landing hold requires 0..=60 supplied command steps".into()),
        Err(std::env::VarError::NotPresent) => Ok(if slide_capture() { 4 } else { 45 }),
        Err(_) => Err("Delphi landing hold selection is not Unicode".into()),
    }
}
#[derive(bevy::prelude::Resource, Default)]
pub(crate) struct State {
    ticket: Option<u64>,
    steps: u32,
    wet_frames: u32,
    splash_frames: u32,
    boost_started: bool,
    boost_steps: u32,
    boost_frames: u32,
    shore_dry_frames: u32,
    jump_requested: bool,
    jump_dry_frames: u32,
    reentry_frames: u32,
    ground_jump: bool,
    ground_approach: u32,
    ground_turn: u32,
    ground_steps: u32,
    ground_air: u32,
    ground_animation: u32,
    ground_visible: u32,
    ground_settled: u32,
    ground_look_steps: u32,
    reported_draws: Vec<(giants_game::resident_states::Id, u32)>,
    pub done: bool,
}
impl State {
    pub fn report_slide_draw(
        &mut self,
        id: giants_game::resident_states::Id,
        class: i32,
        frame: &giants_game::smoke_particle_draw::Frame,
        eye: Option<[f32; 3]>,
    ) {
        let count = if let Some((_, count)) = self
            .reported_draws
            .iter_mut()
            .find(|(actor, _)| *actor == id)
        {
            *count += 1;
            *count
        } else {
            self.reported_draws.push((id, 0));
            0
        };
        if !count.is_multiple_of(16) {
            return;
        }
        let mut bounds = [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]];
        for vertex in &frame.positions {
            for axis in 0..3 {
                bounds[0][axis] = bounds[0][axis].min(vertex[axis]);
                bounds[1][axis] = bounds[1][axis].max(vertex[axis]);
            }
        }
        println!(
            "delphi_slide_draw_observed actor={id:?} sample={count} class={class} position={:?} matrix={:?} local_bounds={bounds:?} profiles={:?} eye={eye:?} submitted_geometry_only=true",
            frame.position, frame.matrix, frame.profiles
        );
    }
    pub fn commands(&mut self, ticket: u64) -> Result<Option<Commands>, String> {
        if self.ticket != Some(ticket) {
            *self = Self {
                ticket: Some(ticket),
                ..Default::default()
            };
        }
        if self.done {
            return Ok(None);
        }
        if self.steps >= 992 {
            return Err("Delphi supplied shoreline route did not finish".into());
        }
        if landing_capture() && self.shore_dry_frames >= 32 {
            if std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("ground-slide-visible")
                && self.ground_animation > 0
            {
                if self.ground_look_steps == 0 {
                    println!(
                        "delphi_slide_look_requested ticket={ticket} supplied_rotation=true camera_pose_injected=false"
                    );
                }
                self.ground_look_steps += 1;
                return Ok(Some(Commands {
                    axes: [if self.ground_look_steps <= 5 { 127 } else { 0 }, 0, 0, 0],
                    buttons: 0,
                }));
            }
            // Earn the higher shore and subsequent downhill jump through the
            // normal controller; never change pose, terrain or impact limits.
            if self.ground_approach < 32 {
                self.ground_approach += 1;
                return Ok(Some(Commands {
                    axes: [0, 0, -32, 0],
                    buttons: 0,
                }));
            }
            if self.ground_turn < landing_turn_steps()? {
                self.ground_turn += 1;
                return Ok(Some(Commands {
                    axes: [0, 0, 32, 0],
                    buttons: 0,
                }));
            }
            let first = !self.ground_jump;
            self.ground_jump = true;
            if first {
                println!(
                    "delphi_ground_jump_requested ticket={ticket} step={} actual_prior_dry={} supplied_command=true os_input=false",
                    self.steps, self.shore_dry_frames
                );
            }
            return Ok(Some(Commands {
                axes: [0, 0, if self.ground_steps < 72 { 32 } else { 0 }, 0],
                buttons: if self.ground_steps < landing_hold_steps()? {
                    0x200
                } else {
                    0
                },
            }));
        }
        if boost_capture() && self.wet_frames >= 32 {
            self.boost_started = true;
            return Ok(Some(Commands {
                axes: [0, 0, if landing_capture() { -32 } else { 32 }, 0],
                buttons: if shore_capture() || self.boost_steps < 48 {
                    0x2000000
                } else {
                    0
                },
            }));
        }
        if std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("water-jump")
            && self.wet_frames >= 32
        {
            let buttons = if self.jump_requested { 0 } else { 0x200 };
            if !self.jump_requested {
                println!(
                    "delphi_water_jump_requested ticket={} steps={} actual_prior_wet_frames={} supplied_command=true os_input=false",
                    ticket, self.steps, self.wet_frames
                );
            }
            self.jump_requested = true;
            return Ok(Some(Commands {
                axes: [0; 4],
                buttons,
            }));
        }
        Ok(Some(Commands {
            axes: [
                0,
                0,
                if self.steps < 32 || self.steps >= 352 {
                    32
                } else {
                    -32
                },
                0,
            ],
            buttons: if fast_water() && self.steps == 232 {
                0x200
            } else {
                0
            },
        }))
    }
    pub fn observe(&mut self, wet: bool, splash: bool, boost: bool, mode: i32, held_visible: bool) {
        self.steps += 1;
        if wet {
            self.wet_frames += 1;
        }
        if splash {
            self.splash_frames += 1;
        }
        if self.ground_jump {
            self.ground_steps += 1;
            self.ground_air += u32::from(matches!(mode, 21 | 25 | 28 | 29));
            self.ground_animation += u32::from(if slide_capture() {
                mode == 77
            } else {
                matches!(mode, 30 | 32..=34)
            });
            self.ground_settled = if !wet && matches!(mode, 0..=5 | 8 | 35)
                || slide_capture() && wet && matches!(mode, 37 | 38)
            {
                self.ground_settled + 1
            } else {
                0
            };
            if self.ground_steps.is_multiple_of(32) {
                println!(
                    "delphi_ground_landing_observed step={} mode={mode} wet={wet} air_frames={} landing_frames={} settled={}",
                    self.steps, self.ground_air, self.ground_animation, self.ground_settled
                );
            }
            return;
        }
        if self.boost_started {
            self.boost_steps += 1;
            if boost {
                self.boost_frames += 1;
            }
            if shore_capture() {
                self.shore_dry_frames = if wet { 0 } else { self.shore_dry_frames + 1 };
                if self.shore_dry_frames >= 32
                    && !boost
                    && held_visible
                    && matches!(mode, 0..=5 | 8 | 35)
                    && self.boost_frames > 0
                {
                    if landing_capture() {
                        return;
                    }
                    self.done = true;
                    println!(
                        "delphi_boost_shore_finished ticket={} steps={} actual_boost_frames={} consecutive_dry_frames={} active={boost} mode={mode} held_visible={held_visible} supplied_boost_held=true os_input=false",
                        self.ticket.unwrap(),
                        self.steps,
                        self.boost_frames,
                        self.shore_dry_frames
                    );
                }
                return;
            }
            let release =
                std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("swim-boost-release");
            if !release && self.boost_steps >= 48 && boost && mode == 40
                || release
                    && self.boost_steps >= 49
                    && !boost
                    && mode == 37
                    && self.boost_frames > 0
            {
                self.done = true;
                println!(
                    "delphi_swim_boost_finished ticket={} steps={} boost_steps={} actual_boost_frames={} active={boost} mode={mode} release={release} supplied_commands=true os_input=false",
                    self.ticket.unwrap(),
                    self.steps,
                    self.boost_steps,
                    self.boost_frames
                );
            }
            return;
        }
        if self.jump_requested {
            if wet && self.jump_dry_frames > 0 {
                self.reentry_frames += 1;
            } else if !wet {
                self.jump_dry_frames += 1;
            }
            if self.reentry_frames >= 12 && splash {
                self.done = true;
                println!(
                    "delphi_water_jump_finished ticket={} steps={} dry_frames={} reentry_frames={} actual_splash_draw=true supplied_commands=true os_input=false",
                    self.ticket.unwrap(),
                    self.steps,
                    self.jump_dry_frames,
                    self.reentry_frames
                );
                return;
            }
            return;
        }
        let splash_capture =
            std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("splash");
        let water_capture = std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("water");
        if splash_capture && self.splash_frames == 10
            || water_capture && self.wet_frames == 32
            || !splash_capture && !water_capture && !wet && self.wet_frames >= 32
        {
            self.done = true;
            println!(
                "delphi_water_probe_finished ticket={} steps={} wet_frames={} splash_frames={} in_water={wet} supplied_commands=true os_input=false gameplay_ready=false",
                self.ticket.unwrap(),
                self.steps,
                self.wet_frames,
                self.splash_frames
            );
        }
    }
    pub fn observe_landing(&mut self, visible: bool, has_work: bool) {
        if !self.ground_jump {
            return;
        }
        // The visible slide inspection turns using the real control channel,
        // then waits for deceleration before counting its submitted draws.
        self.ground_visible += u32::from(
            visible
                && (!slide_capture()
                    || std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref()
                        != Ok("ground-slide-visible")
                    || self.ground_look_steps >= 22),
        );
        let phase = if slide_capture() { "slide" } else { "landing" };
        if matches!(
            std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref(),
            Ok("ground-landing-visible" | "ground-slide-visible")
        ) && self.ground_air > 0
            && self.ground_animation > 0
            && self.ground_visible >= 12
        {
            self.done = true;
            if slide_capture() {
                println!(
                    "delphi_ground_slide_capture_ready ticket={} steps={} submitted_frames={} pixels_verified=false supplied_commands=true os_input=false",
                    self.ticket.unwrap(),
                    self.steps,
                    self.ground_visible
                );
            } else {
                println!(
                    "delphi_ground_{phase}_visible ticket={} steps={} visible_frames={} supplied_commands=true os_input=false",
                    self.ticket.unwrap(),
                    self.steps,
                    self.ground_visible
                );
            }
            return;
        }
        if self.ground_air > 0
            && self.ground_animation > 0
            && self.ground_visible > 0
            && self.ground_settled >= 16
            && !has_work
        {
            self.done = true;
            println!(
                "delphi_ground_{phase}_finished ticket={} steps={} air_frames={} landing_animation_frames={} visible_frames={} world_retired=true supplied_commands=true os_input=false",
                self.ticket.unwrap(),
                self.steps,
                self.ground_air,
                self.ground_animation,
                self.ground_visible
            );
        }
    }
}
