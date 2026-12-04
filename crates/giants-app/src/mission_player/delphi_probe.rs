//! Explicit supplied-command rendered shoreline control. No pose/contact,
//! readiness or animation results are injected; this is not OS input evidence.
use giants_game::player_input_channels::Commands;

pub(crate) fn enabled() -> bool {
    std::env::var("GIANTS_DELPHI_WATER_PROBE").as_deref() == Ok("1")
}
#[derive(bevy::prelude::Resource, Default)]
pub(crate) struct State {
    ticket: Option<u64>,
    steps: u32,
    wet_frames: u32,
    pub done: bool,
}
impl State {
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
            buttons: 0,
        }))
    }
    pub fn observe(&mut self, wet: bool) {
        self.steps += 1;
        if wet {
            self.wet_frames += 1;
        }
        let water_capture = std::env::var("GIANTS_DELPHI_WATER_CAPTURE").as_deref() == Ok("water");
        if water_capture && self.wet_frames == 32 || !water_capture && !wet && self.wet_frames >= 32
        {
            self.done = true;
            println!(
                "delphi_water_probe_finished ticket={} steps={} wet_frames={} in_water={wet} supplied_commands=true os_input=false gameplay_ready=false",
                self.ticket.unwrap(),
                self.steps,
                self.wet_frames
            );
        }
    }
}
