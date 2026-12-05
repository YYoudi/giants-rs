//! Action1 primary prefix. The Session path owner consumes pose, secondary,
//! ANM, affine and the later perception phase separately in their real order.
use super::*;

#[derive(Clone, Copy)]
pub struct PathParameters {
    pub retry: [f32; 2],
    pub volley_max_delay: f32,
    pub volley_count: [i32; 2],
    pub ranged_range: f32,
}

impl PathParameters {
    pub fn from_globals(data: &giants_formats::global_data::GlobalData) -> Result<Self, String> {
        let scalar = |at| data.scalar(at).map_err(|e| e.to_string());
        Ok(Self {
            retry: [scalar(0xd0c)?, scalar(0xd10)?],
            volley_max_delay: scalar(0xd14)?,
            ranged_range: scalar(0xfc)?,
            volley_count: [
                *data
                    .words
                    .get(0xd18 / 4)
                    .ok_or("path count minimum absent")? as i32,
                *data
                    .words
                    .get(0xd1c / 4)
                    .ok_or("path count maximum absent")? as i32,
            ],
        })
    }
}
pub(crate) struct OwnedPathContext {
    pub parameters: PathParameters,
    pub saved_heading: f32,
    pub counter: i32,
    pub target_position: Option<[f32; 3]>,
    pub force_attack_clip: bool,
}
fn interval(random: &mut Random, bounds: [f32; 2]) -> f32 {
    (((f64::from(bounds[1]) - f64::from(bounds[0])) * f64::from(random.next_15())) / 32768.
        + f64::from(bounds[0])) as f32
}

impl<K: Copy + Ord, E: Copy> Machine<K, E> {
    pub(crate) fn advance_path_prefix(
        &mut self,
        input: FrameInput<'_, K>,
        context: &mut OwnedPathContext,
        random: &mut Random,
    ) -> Result<Outcome, String> {
        if self.failed.is_some()
            || self.completed
            || self.state.entry.action != 1
            || !matches!(self.state.entry.class, 73 | 230)
            || !matches!(self.state.entry.mode, 0 | 20..=22)
            || !context
                .parameters
                .retry
                .into_iter()
                .chain([
                    context.parameters.volley_max_delay,
                    context.saved_heading,
                    context.parameters.ranged_range,
                    self.state.timer,
                    self.state.steering.heading,
                ])
                .chain(context.target_position.into_iter().flatten())
                .all(f32::is_finite)
            || context.parameters.volley_count[0] < 0
            || context.parameters.volley_count[1] < context.parameters.volley_count[0]
            || i64::from(context.parameters.volley_count[1] - context.parameters.volley_count[0])
                + 1
                > 65535
        {
            return Err("path prefix requires its unconsumed acquired action1/mode0/20..22".into());
        }
        let Some(entry) = state23_entry::retained_prefix(self.state.entry, input.context)? else {
            self.completed = true;
            return Ok(Outcome::Skipped);
        };
        self.state.entry = entry;
        self.state.steering.flags = entry.flags;
        self.state.steering.commands[..4].copy_from_slice(&entry.packed.to_le_bytes());
        if entry.mode == 0 {
            self.state.entry.context = 100;
            self.state.timer = interval(random, context.parameters.retry);
            self.state.entry.mode = 20;
        }
        if entry.mode == 21 {
            let remaining = f64::from(self.state.timer) - input.context.delta;
            self.state.timer = remaining as f32;
            if remaining <= 0. {
                if self.state.retaliation.is_none() {
                    context.counter = 0;
                } else if self.state.primary[0] != 50 {
                    context.force_attack_clip = true;
                }
            }
            if context.counter < 1 {
                self.state.retaliation = None;
                self.state.timer = interval(random, context.parameters.retry);
                self.state.entry.mode = 22;
            }
        }
        if entry.mode == 22 {
            if self.state.timer <= 0. && self.state.retaliation.is_none() {
                self.state.timer = interval(random, context.parameters.retry);
                self.state.entry.mode = 20;
                self.state.steering.commands[0] = 0;
                self.state.steering.flags &= 0xfcffffff;
            } else {
                let heading = if self.state.timer > 0. {
                    context.saved_heading
                } else {
                    crate::actor_volume::heading(
                        self.state.entry.position,
                        context
                            .target_position
                            .ok_or("path aiming target position absent")?,
                    )
                };
                self.state.steering.commands[0] = 0;
                let error =
                    crate::ripper_steering::difference(heading, self.state.steering.heading) as f32;
                if error != 0. {
                    self.state.steering.commands[0] = crate::ripper_steering::command(
                        (f64::from(error) * f64::from(0.05f32)) as f32,
                        0.25,
                    );
                    self.state.steering.target_heading = heading;
                    self.state.steering.flags |= 0x01000000;
                }
                if error.abs() <= 3. {
                    if self.state.timer > 0. {
                        self.state.entry.mode = 20;
                    } else {
                        let [low, high] = context.parameters.volley_count;
                        context.counter =
                            ((random.next_15() as i32 * (high - low + 1)) >> 15) + low;
                        self.state.timer =
                            interval(random, [0., context.parameters.volley_max_delay]);
                        self.state.entry.mode = 21;
                    }
                    self.state.steering.commands[0] = 0;
                    self.state.steering.flags &= 0xfcffffff;
                }
            }
        }
        self.state.entry.flags = self.state.steering.flags;
        self.state.entry.packed =
            u32::from_le_bytes(self.state.steering.commands[..4].try_into().unwrap());
        self.completed = true;
        Ok(Outcome::CompletedPath)
    }
}

#[cfg(test)]
mod tests;
