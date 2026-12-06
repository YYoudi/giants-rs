//! Reached offline idle caller. Prototype PS2 kabuto_move is an unknown route.
//! Random state, actual terrain and sound remain owned by the caller.
use super::{Exit, Next, Scratch};
#[derive(Clone, Copy, Debug)]
pub enum Request {
    Random(u32),
    Sound(u32),
    SessionMode,
    Ground([f32; 3]),
    TargetBounds(crate::resident_states::Id),
}
#[derive(Clone, Copy, Debug)]
pub enum Response {
    Random(u32),
    Done,
    SessionMode(u32),
    Height(f32),
    Bounds([f32; 6]),
}
pub type Services<'a> = dyn FnMut(
        &crate::resident_states::Session,
        crate::resident_states::Id,
        Request,
    ) -> Result<Response, String>
    + 'a;

fn random(
    upper: u32,
    service: &mut impl FnMut(Request) -> Result<Response, String>,
) -> Result<u32, String> {
    match service(Request::Random(upper))? {
        Response::Random(value) if value < upper => Ok(value),
        _ => Err("Kabuto idle random response outside requested range".into()),
    }
}
fn sound(
    cue: u32,
    service: &mut impl FnMut(Request) -> Result<Response, String>,
) -> Result<(), String> {
    if !matches!(service(Request::Sound(cue))?, Response::Done) {
        return Err("Kabuto idle sound acknowledgement missing".into());
    }
    match service(Request::SessionMode)? {
        Response::SessionMode(0) => Ok(()),
        _ => Err("Kabuto idle online sound transport requires its actual owner".into()),
    }
}
fn ground(
    point: [f32; 3],
    service: &mut impl FnMut(Request) -> Result<Response, String>,
) -> Result<f32, String> {
    match service(Request::Ground(point))? {
        Response::Height(height) if height.is_finite() => Ok(height),
        _ => Err("Kabuto idle ground height absent or nonfinite".into()),
    }
}
pub(crate) fn advance(
    s: &mut Scratch,
    slot: u32,
    position: [f32; 3],
    forward: [f32; 3],
    mut service: impl FnMut(Request) -> Result<Response, String>,
) -> Result<Exit, String> {
    let check = Exit::Selection(Next::CheckSelection);
    match slot {
        104 => {
            if random(100, &mut service)? <= 50 {
                return Ok(check);
            }
            s.slot = 180;
        }
        152 => {
            if random(100, &mut service)? <= 50 {
                return Ok(check);
            }
            s.slot = 151;
            s.flags = 0x30;
        }
        178 => {
            if random(100, &mut service)? > 75 {
                s.slot = 179;
                sound(1137, &mut service)?;
            } else {
                if random(100, &mut service)? <= 25 {
                    return Ok(check);
                }
                s.slot = 177;
                s.flags = 0x30;
            }
        }
        1 => {
            if random(100, &mut service)? > 50 {
                s.behavior = 2;
                let choice = random(5, &mut service)?;
                let (slot, cue) = [
                    (0, 1030),
                    (173, 1136),
                    (174, 1136),
                    (175, 1144),
                    (176, 1161),
                ][choice as usize];
                sound(cue, &mut service)?;
                s.slot = slot;
            } else if random(100, &mut service)? > 25 {
                if !position.into_iter().chain(forward).all(f32::is_finite) {
                    return Err(
                        "Kabuto idle terrain requires actual finite prefix direction/position"
                            .into(),
                    );
                }
                let step = forward.map(|v| (f64::from(v) * 10.) as f32);
                let mut point = position;
                let initial = ground(point, &mut service)?;
                s.packet_word = initial.to_bits();
                s.retained_time = 0;
                for _ in 0..10 {
                    point =
                        std::array::from_fn(|i| (f64::from(point[i]) + f64::from(step[i])) as f32);
                    let height = ground(point, &mut service)?;
                    let sum = ((f64::from(height) - f64::from(initial)) * 10.
                        + f64::from(f32::from_bits(s.retained_time)))
                        as f32;
                    s.retained_time = sum.to_bits();
                }
                if f64::from(f32::from_bits(s.retained_time)) * f64::from(0.01f32) >= -40. {
                    return Ok(check);
                }
                s.blend_seconds = 0.5;
                s.slot = 151;
            } else {
                if random(100, &mut service)? <= 90 {
                    return Ok(check);
                }
                s.slot = 177;
            }
        }
        _ => return Err("Kabuto idle variation outside retained caller route".into()),
    }
    Ok(Exit::Commit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires private original-PC following-caller fixture; random/ground/sound/offline endpoints supplied, no whole-primary or device proof"]
    fn source_kabuto_random_idle_matches_original_caller_and_service_order() {
        use std::collections::VecDeque;
        let text = std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_RANDOM_IDLE").unwrap())
            .unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
        );
        let words = |line: &str| {
            line.split_whitespace()
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect::<Vec<_>>()
        };
        let counted = |line: &str| {
            let w = words(line);
            assert_eq!(w[0] as usize, w.len() - 1);
            w[1..].to_vec()
        };
        let mut count = 0;
        while let Some(line) = lines.next() {
            let w = words(line);
            assert_eq!(w.len(), 18);
            let mut answers: VecDeque<_> = counted(lines.next().unwrap()).into();
            let mut heights: VecDeque<_> = counted(lines.next().unwrap()).into();
            let expected = counted(lines.next().unwrap());
            let sounds = counted(lines.next().unwrap());
            let points = counted(lines.next().unwrap());
            let trace = counted(lines.next().unwrap());
            let mut actual_sounds = vec![];
            let mut actual_points = vec![];
            let mut actual_trace = vec![];
            let mut s = Scratch {
                packet_word: w[8],
                slot: w[9],
                retained_time: w[10],
                flags: w[11],
                clear_flags: w[12],
                behavior: w[13],
                definition: w[14],
                blend_seconds: f32::from_bits(w[15]),
                reference_speed: f32::from_bits(w[16]),
                speed_source: w[17] as i32,
            };
            let exit = advance(
                &mut s,
                w[0],
                std::array::from_fn(|i| f32::from_bits(w[i + 2])),
                std::array::from_fn(|i| f32::from_bits(w[i + 5])),
                |request| {
                    Ok(match request {
                        Request::TargetBounds(_) => {
                            panic!("idle variation must not sample an attack target")
                        }
                        Request::Random(upper) => {
                            let a = answers.pop_front().unwrap();
                            actual_trace.extend([1, upper, a]);
                            Response::Random(a)
                        }
                        Request::Sound(cue) => {
                            actual_trace.extend([2, cue, 0]);
                            actual_sounds.push(cue);
                            Response::Done
                        }
                        Request::SessionMode => {
                            actual_trace.extend([3, 0, 0]);
                            Response::SessionMode(0)
                        }
                        Request::Ground(p) => {
                            let h = heights.pop_front().unwrap();
                            actual_points.extend(p.map(f32::to_bits));
                            actual_trace.extend([4, h, 0]);
                            Response::Height(f32::from_bits(h))
                        }
                    })
                },
            )
            .unwrap();
            let code = match exit {
                Exit::Selection(Next::CheckSelection) => 0,
                Exit::Selection(Next::ChooseSelection) => 1,
                Exit::Commit => 2,
                _ => panic!("recursive variation"),
            };
            assert_eq!(
                expected,
                [
                    code,
                    s.packet_word,
                    s.slot,
                    s.retained_time,
                    s.flags,
                    s.clear_flags,
                    s.behavior,
                    s.definition,
                    s.blend_seconds.to_bits(),
                    s.reference_speed.to_bits(),
                    s.speed_source as u32
                ],
                "case {count}"
            );
            assert!(answers.is_empty() && heights.is_empty());
            assert_eq!(actual_sounds, sounds, "sounds {count}");
            assert_eq!(actual_points, points, "terrain points {count}");
            assert_eq!(actual_trace, trace, "service order {count}");
            count += 1;
        }
        assert_eq!(count, 16);
    }
}
