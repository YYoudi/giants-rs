//! Source action2's stationary mode85 primary, not ordinary pursuit.
//! Prototype PS2 `ripper_move` remains an unknown PC correspondence.
//! Animation mode86, firing, motion and canonical scheduling remain separate.
use crate::{
    audio_parameters::Random,
    ripper_perception::{Frame, Query},
    state23_entry::{self, Context, State as Entry},
};

#[derive(Clone, Debug)]
pub struct State<K> {
    pub entry: Entry,
    pub heading: f32,
    pub timer: f32,
    pub target: Option<K>,
}
#[derive(Clone, Copy)]
pub struct Parameters {
    pub range: f32,
    pub retry: [f32; 2],
    /// Actual object-time sample after dispatch-context ownership is resolved.
    pub seconds: f64,
}

/// Initial action2 entry has no ordinary wake cue or saved-speed write.
/// This stops before the initial callback's common perception/class tail.
pub fn initialize(entry: Entry, context: Context) -> Result<Option<Entry>, &'static str> {
    if !matches!(entry.class, 73 | 230) || entry.mode != 0 || entry.action != 2 {
        return Err("guard initialization requires acquired action2/mode0");
    }
    Ok(
        state23_entry::ordinary_prefix(entry, context)?.map(|mut state| {
            state.context = 100;
            state.mode = 85;
            state.active_limit = 0.;
            state
        }),
    )
}

fn interval(random: &mut Random, bounds: [f32; 2]) -> f32 {
    let span = (f64::from(bounds[1]) - f64::from(bounds[0])) as f32;
    (f64::from(random.next_15()) * f64::from(span) / 32768. + f64::from(bounds[0])) as f32
}

/// A successful result consumes only this acquired primary. It neither moves
/// the actor nor acknowledges a secondary, projectile, body or world callback.
/// The real player controls facing even when another eligible actor is selected.
pub fn advance<K: Copy + Ord>(
    original: State<K>,
    context: Context,
    parameters: Parameters,
    frame: &Frame<'_, K>,
    random: &mut Random,
) -> Result<Option<State<K>>, &'static str> {
    if !matches!(original.entry.class, 73 | 230)
        || original.entry.action != 2
        || original.entry.mode != 85
    {
        return Err("guard primary requires acquired action2/mode85");
    }
    let Some(entry) = state23_entry::ordinary_prefix(original.entry, context)? else {
        return Ok(None);
    };
    if ![
        original.heading,
        original.timer,
        parameters.range,
        parameters.retry[0],
        parameters.retry[1],
    ]
    .into_iter()
    .all(f32::is_finite)
        || !(parameters.retry[1] - parameters.retry[0]).is_finite()
        || !parameters.seconds.is_finite()
    {
        return Err("guard current parameters outside finite profile");
    }
    let player = context
        .player
        .ok_or("guard facing requires its actual current player")?;
    let mut state = State { entry, ..original };
    let target = state.target.map(|id| frame.candidate(id)).transpose()?;
    let (lost, control) = crate::ripper_pursuit::target_control(
        target,
        state.entry.retained_timer,
        state.entry.control,
    )?;
    state.entry.control = control;
    if lost {
        state.target = None;
    }
    let remaining = f64::from(state.timer) - parameters.seconds;
    state.timer = remaining as f32;
    if state.target.is_none() {
        // Native search is strictly after expiry; exact zero does not search.
        if remaining < 0. {
            state.target = frame.select(Query {
                position: state.entry.position,
                retained_timer: state.entry.retained_timer,
                range: parameters.range,
                previous: None,
            })?;
            state.timer = interval(
                random,
                if state.target.is_some() {
                    parameters.retry
                } else {
                    [0.5, 1.5]
                },
            );
        }
    } else if let Some(target) = target {
        if !target.position[..2].iter().all(|v| v.is_finite()) {
            return Err("guard retained target position outside finite profile");
        }
        let dx = f64::from(target.position[0]) - f64::from(state.entry.position[0]);
        let dy = f64::from(target.position[1]) - f64::from(state.entry.position[1]);
        let distance = dx * dx + dy * dy;
        if f64::from(parameters.range) * f64::from(parameters.range) < distance {
            state.target = None;
        }
    }
    state.heading = crate::actor_volume::heading(state.entry.position, player.position);
    Ok(Some(state))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_preserves_authored_action_and_saved_parameter() {
        let entry = Entry {
            class: 73,
            context: 7,
            mode: 0,
            action: 2,
            flags: 0x03000020,
            control: 0,
            packed: 0x12345678,
            position: [0.; 3],
            parameter: 45.,
            active_limit: 99.,
            saved_parameter: 12.,
            retained_timer: 0.,
            target: None,
        };
        let context = Context {
            paused: false,
            native_mode: 0,
            parent_state: None,
            player: None,
            delta: 0.,
        };
        let initialized = initialize(entry, context).unwrap().unwrap();
        assert_eq!(
            (initialized.action, initialized.mode, initialized.context),
            (2, 85, 100)
        );
        assert_eq!(
            (
                initialized.parameter,
                initialized.saved_parameter,
                initialized.active_limit
            ),
            (45., 12., 0.)
        );
        assert_eq!((initialized.flags, initialized.packed), (0x20, 0x12005600));
        assert!(
            initialize(
                entry,
                Context {
                    paused: true,
                    ..context
                }
            )
            .unwrap()
            .is_none()
        );
        assert!(initialize(Entry { action: 0, ..entry }, context).is_err());
        assert!(!state23_entry::ordinary_action(2));
    }

    #[test]
    #[ignore = "requires private GIANTS_RIPPER_GUARD_CONTROLS; original mode85 callback with supplied actors/list/clock/TLS, no live AI/GPU acceptance"]
    fn native_guard_primary_keeps_target_clock_heading_and_rng() {
        use crate::ripper_perception::Candidate;
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_GUARD_CONTROLS").unwrap())
                .unwrap();
        let mut count = 0;
        for line in text.lines().filter(|l| !l.is_empty()) {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            assert_eq!(w.len(), 36);
            let f = |i: usize| f32::from_bits(w[i]);
            let original = State {
                entry: Entry {
                    class: w[0] as i32,
                    context: 100,
                    mode: w[1],
                    action: 2,
                    flags: w[2],
                    control: w[3],
                    packed: w[4],
                    position: [0.; 3],
                    parameter: 0.,
                    active_limit: 0.,
                    saved_parameter: 0.,
                    retained_timer: f(7),
                    target: None,
                },
                heading: f(5),
                timer: f(6),
                target: (w[12] != 0).then_some(16u32),
            };
            let candidates = [Candidate {
                id: 16,
                class: 2,
                state: w[13],
                active: w[14],
                personality: 1,
                control: w[15],
                position: [f(18), f(19), f(20)],
                damage: f(16),
                limit: f(17),
                parent_present: false,
            }];
            let order = if w[25] != 0 { vec![16] } else { vec![] };
            let frame = Frame::new(&candidates, &order).unwrap();
            let context = Context {
                paused: false,
                native_mode: 0,
                parent_state: None,
                player: Some(state23_entry::Player {
                    state: 2,
                    control: 0,
                    position: [f(9), f(10), f(11)],
                    motion: Some([0.; 2]),
                }),
                delta: f(8) as f64,
            };
            let parameters = Parameters {
                range: f(21),
                retry: [f(22), f(23)],
                seconds: f(8) as f64,
            };
            let mut random = Random(w[24]);
            let next = advance(original, context, parameters, &frame, &mut random)
                .unwrap()
                .unwrap();
            assert_eq!(
                [
                    next.entry.mode,
                    next.entry.context,
                    next.entry.flags,
                    next.entry.control,
                    next.entry.packed,
                    next.timer.to_bits(),
                    next.heading.to_bits(),
                    u32::from(next.target.is_some()),
                    next.entry.retained_timer.to_bits(),
                    random.0
                ],
                w[26..],
                "case {count}"
            );
            count += 1;
        }
        assert_eq!(count, 32);
    }
}
