//! Following caller policy after the held-reference handoff. This acquired
//! policy has no current, held or secondary reference. The Session consumes an
//! ordinary pending sample/hit before joining here on animation wrap. Special
//! clips and random idle variations retain their separate required consumers.
//! Prototype PS2 parent-name candidates remain unknown attributions.
use crate::kabuto_action_select::{Next, Scratch};
mod variation;
pub(crate) use variation::advance as variation;
pub use variation::{Request, Response, Services};

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub previous_slot: u32,
    pub previous_definition: i32,
    pub earlier_behavior: u32,
    pub wrapped: bool,
    /// Current primary channel flags, not the independent actor control word.
    pub channel_flags: u32,
    pub activity: u32,
    pub delay: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Selection(Next),
    /// The caller enters the commit directly, before clearing reference speed.
    Commit,
    RequiredRandomIdle,
}

pub fn advance(
    s: &mut Scratch,
    i: Input,
    definition: impl Fn(u32) -> Result<(u32, u32), String>,
) -> Result<Exit, String> {
    if !i.delay.is_finite() {
        return Err("Kabuto idle delay outside finite profile".into());
    }
    if matches!(i.previous_slot, 189..=191 | 95 | 96 | 99 | 122 | 135 | 136) {
        return Err("Kabuto special reference animation continuation not acquired".into());
    }
    let check = Exit::Selection(Next::CheckSelection);
    let choose = Exit::Selection(Next::ChooseSelection);
    if i.previous_definition >= 0 {
        let flags = definition(i.previous_definition as u32)?.1;
        if flags & 0x801 != 0 {
            if !i.wrapped {
                return Ok(check);
            }
            s.definition = i.previous_definition as u32 + 9;
            s.slot = definition(s.definition)?.0;
            return Ok(check);
        }
        if flags & 4 != 0 {
            if !i.wrapped {
                return Ok(check);
            }
        } else if !i.wrapped && i.channel_flags & 1 == 0 {
            return Ok(check);
        }
    } else if !i.wrapped && i.channel_flags & 1 == 0 {
        return Ok(check);
    }
    if i.activity & 4 != 0 {
        s.behavior = 5;
        s.speed_source = 3;
        s.flags = 0x21;
        s.slot = if i.delay == 0. { 38 } else { 107 };
        return Ok(choose);
    }
    s.behavior = 1;
    if i.delay != 0. {
        match i.previous_slot {
            1 => {
                s.slot = 102;
                return Ok(Exit::Commit);
            }
            102 => {
                if !i.wrapped {
                    return Ok(check);
                }
                s.slot = 104;
                s.flags = 0x21;
                return Ok(Exit::Commit);
            }
            104 => {
                return Ok(if i.wrapped {
                    Exit::RequiredRandomIdle
                } else {
                    check
                });
            }
            180 if !i.wrapped => return Ok(check),
            _ => s.slot = 104,
        }
    } else {
        match i.previous_slot {
            104 => {
                if !i.wrapped {
                    return Ok(check);
                }
                s.slot = 103;
                return Ok(Exit::Commit);
            }
            1 | 152 | 178 => {
                return Ok(if i.wrapped {
                    Exit::RequiredRandomIdle
                } else {
                    check
                });
            }
            151 | 177 => {
                if !i.wrapped {
                    return Ok(check);
                }
                s.flags = 0x21;
                s.slot = if s.packet_word != 0 {
                    1
                } else if i.previous_slot == 151 {
                    152
                } else {
                    178
                };
                return Ok(Exit::Commit);
            }
            179 => {
                if !i.wrapped {
                    return Ok(check);
                }
                s.slot = 178;
                s.flags = 0x21;
                return Ok(Exit::Commit);
            }
            103 if !i.wrapped => return Ok(check),
            _ => {
                if i.earlier_behavior == 2 && !i.wrapped {
                    return Ok(check);
                }
                s.slot = 1;
            }
        }
    }
    s.flags = 0x21;
    Ok(choose)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires private original-PC caller controls and external definitions; no complete primary or gameplay proof"]
    fn installed_kabuto_idle_continuation_matches_original() {
        check_original("GIANTS_KABUTO_IDLE_CONTROL", 1024);
    }
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_WRAPPED_IDLE_CONTROL and external definitions; wrapped caller with supplied sampler/hit boundaries, no whole parent or gameplay proof"]
    fn installed_wrapped_normal_contact_joins_original_idle_policy() {
        check_original("GIANTS_KABUTO_WRAPPED_IDLE_CONTROL", 208);
    }
    fn check_original(variable: &str, expected_count: usize) {
        let path = std::env::var_os(variable).unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
        );
        let definitions = crate::kabuto_animation_cache::Definitions::read(
            &std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_EXECUTABLE").unwrap()),
        )
        .unwrap();
        let mut count = 0;
        for (number, line) in lines.enumerate() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            assert_eq!(w.len(), 28);
            let mut s = Scratch {
                packet_word: w[7],
                slot: w[8],
                retained_time: w[9],
                flags: w[10],
                clear_flags: w[11],
                behavior: w[12],
                definition: w[13],
                blend_seconds: f32::from_bits(w[14]),
                reference_speed: f32::from_bits(w[15]),
                speed_source: w[16] as i32,
            };
            let exit = advance(
                &mut s,
                Input {
                    previous_slot: w[0],
                    previous_definition: w[1] as i32,
                    wrapped: w[2] != 0,
                    channel_flags: w[3],
                    activity: w[4],
                    delay: f32::from_bits(w[5]),
                    earlier_behavior: w[6],
                },
                |index| {
                    let d = definitions
                        .entries()
                        .get(index as usize)
                        .ok_or("definition absent")?;
                    Ok((u32::from(d.animation), d.flags))
                },
            )
            .unwrap();
            let expected = match w[17] {
                0 => Exit::Selection(Next::CheckSelection),
                1 => Exit::Selection(Next::ChooseSelection),
                2 => Exit::Commit,
                3 => Exit::RequiredRandomIdle,
                other => panic!("unknown native exit {other}"),
            };
            assert_eq!(exit, expected, "case {number}");
            let words = [
                s.packet_word,
                s.slot,
                s.retained_time,
                s.flags,
                s.clear_flags,
                s.behavior,
                s.definition,
                s.blend_seconds.to_bits(),
                s.reference_speed.to_bits(),
                s.speed_source as u32,
            ];
            assert_eq!(words.as_slice(), &w[18..], "case {number}");
            count += 1;
        }
        assert_eq!(count, expected_count);
    }
}
