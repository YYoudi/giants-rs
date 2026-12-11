//! Supplied-test relocation of the controlled Mecc. `GIANTS_TEST_TELEPORT`
//! lists `trigger:place` requests; each runs on the real mission ticket once
//! its trigger is met. Inventory, health, equipment and mission state are not
//! supplied: a bought weapon is still bought at the shop. A relocated run
//! validates the reached services, never the ordinary route it skipped. Without
//! the variable, the preview keeps the same relocations on three development
//! keys; they are not original controls and can skip mission conditions.
use bevy::input::keyboard::KeyCode;
use std::sync::atomic::{AtomicBool, Ordering};

/// Repeatable development keys of the preview: near the declared shop, near the
/// selected damageable building, back to the mission start.
const KEYS: &str = "keyF1:near:shop:60;keyF2:near:building:90;keyF3:start";

/// `step<N>` runs before controlled step N, `shop_closed` once the shop overlay
/// has closed after a granted purchase, `key<F1..F12>` on every press of that key.
/// F5 to F11 belong to the existing inspection, view and exit controls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Trigger {
    Step(u32),
    ShopClosed,
    /// Once the player has touched the selected building's physical mesh.
    BuildingContacted,
    Key(KeyCode),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Anchor {
    /// Declared mini-shop entry used by the shop input fixture.
    Shop,
    /// Damageable building selected by the building input fixture.
    Building,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Place {
    At([f32; 3]),
    /// The controlled Mecc's declared mission start.
    Start,
    /// Ground chosen by an earlier `near:building` relocation.
    Stand,
    /// Standable ground at `distance` from the anchor, on the side the player
    /// currently is, turning by 15 degrees until the terrain admits it.
    Near {
        anchor: Anchor,
        distance: f32,
    },
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Teleport {
    pub(crate) trigger: Trigger,
    pub(crate) place: Place,
}
static APPLIED: AtomicBool = AtomicBool::new(false);

/// Whether a relocation ran in this process; probe reports label it.
pub(crate) fn forced_pose() -> bool {
    APPLIED.load(Ordering::Relaxed)
}
/// Pending requests in list order, or the refusal of a malformed list.
pub(crate) fn pending() -> Result<Vec<Teleport>, String> {
    match std::env::var("GIANTS_TEST_TELEPORT") {
        Ok(specification) => parse(&specification),
        Err(_) => parse(KEYS),
    }
}
pub(crate) fn mark_applied() {
    APPLIED.store(true, Ordering::Relaxed);
}

fn key(name: &str) -> Result<KeyCode, String> {
    let Ok(number) = name
        .strip_prefix('F')
        .ok_or("unknown test teleport key")?
        .parse::<u8>()
    else {
        return Err(format!("unknown test teleport key `{name}`"));
    };
    if !(1..=12).contains(&number) {
        return Err(format!("unknown test teleport key `{name}`"));
    }
    Ok(match number {
        1 => KeyCode::F1,
        2 => KeyCode::F2,
        3 => KeyCode::F3,
        4 => KeyCode::F4,
        5 => KeyCode::F5,
        6 => KeyCode::F6,
        7 => KeyCode::F7,
        8 => KeyCode::F8,
        9 => KeyCode::F9,
        10 => KeyCode::F10,
        11 => KeyCode::F11,
        _ => KeyCode::F12,
    })
}

/// `trigger:place[;trigger:place]`; `place` is `x,y,z`, `near:<anchor>:<distance>`
/// or `start`.
pub(crate) fn parse(specification: &str) -> Result<Vec<Teleport>, String> {
    if specification.trim().is_empty() {
        return Err("test teleport list is empty".into());
    }
    specification
        .split(';')
        .filter(|entry| !entry.trim().is_empty())
        .map(|entry| {
            let (trigger, place) = entry
                .trim()
                .split_once(':')
                .ok_or("test teleport needs `trigger:place`")?;
            let trigger = trigger.trim();
            let trigger = if let Some(step) = trigger.strip_prefix("step") {
                Trigger::Step(
                    step.trim()
                        .parse()
                        .map_err(|_| "test teleport step is not a number")?,
                )
            } else if let Some(name) = trigger.strip_prefix("key") {
                Trigger::Key(key(name.trim())?)
            } else if trigger == "building_contacted" {
                Trigger::BuildingContacted
            } else if trigger == "shop_closed" {
                Trigger::ShopClosed
            } else {
                return Err(format!("unknown test teleport trigger `{trigger}`"));
            };
            let place = place.trim();
            let place = if place == "stand" {
                Place::Stand
            } else if place == "start" {
                Place::Start
            } else if let Some(near) = place.strip_prefix("near:") {
                let (anchor, distance) = near
                    .trim()
                    .split_once(':')
                    .ok_or("near place needs `near:<anchor>:<distance>`")?;
                let anchor = match anchor.trim() {
                    "shop" => Anchor::Shop,
                    "building" => Anchor::Building,
                    other => return Err(format!("unknown test teleport anchor `{other}`")),
                };
                let distance: f32 = distance
                    .trim()
                    .parse()
                    .map_err(|_| "test teleport distance is not a number")?;
                if !distance.is_finite() || !(1.0..=2000.0).contains(&distance) {
                    return Err("test teleport distance outside 1..=2000".into());
                }
                Place::Near { anchor, distance }
            } else {
                let mut values = place.split(',').map(|value| {
                    value
                        .trim()
                        .parse::<f32>()
                        .map_err(|_| "test teleport coordinate is not a number".to_string())
                });
                let position = [
                    values.next().unwrap_or(Err(String::new()))?,
                    values.next().unwrap_or(Err(String::new()))?,
                    values.next().unwrap_or(Err(String::new()))?,
                ];
                if values.next().is_some() {
                    return Err("test teleport place needs exactly `x,y,z`".into());
                }
                if !position.into_iter().all(f32::is_finite) {
                    return Err("test teleport place is not finite".into());
                }
                Place::At(position)
            };
            Ok(Teleport { trigger, place })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_list_keeps_order_and_refuses_malformed_requests() {
        let list = parse(
            "step0:near:shop:120; shop_closed: near:building: 90 ; step40:1.5,-2,30; keyF12:start",
        )
        .unwrap();
        assert_eq!(
            list,
            vec![
                Teleport {
                    trigger: Trigger::Step(0),
                    place: Place::Near {
                        anchor: Anchor::Shop,
                        distance: 120.
                    }
                },
                Teleport {
                    trigger: Trigger::ShopClosed,
                    place: Place::Near {
                        anchor: Anchor::Building,
                        distance: 90.
                    }
                },
                Teleport {
                    trigger: Trigger::Step(40),
                    place: Place::At([1.5, -2., 30.])
                },
                Teleport {
                    trigger: Trigger::Key(KeyCode::F12),
                    place: Place::Start
                }
            ]
        );
        for refused in [
            "",
            "step0",
            "step0:",
            "start:1,2,3",
            "stepx:1,2,3",
            "keyA:1,2,3",
            "key1:1,2,3",
            "keyF13:1,2,3",
            "step0:1,2",
            "step0:1,2,3,4",
            "step0:1,2,inf",
            "step0:near:shop",
            "step0:near:shop:x",
            "step0:near:shop:0",
            "step0:near:start:20",
        ] {
            assert!(parse(refused).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn preview_keys_are_three_distinct_repeatable_relocations() {
        let list = parse(KEYS).unwrap();
        assert_eq!(
            list.iter().map(|t| t.trigger).collect::<Vec<_>>(),
            vec![
                Trigger::Key(KeyCode::F1),
                Trigger::Key(KeyCode::F2),
                Trigger::Key(KeyCode::F3)
            ]
        );
        assert_eq!(list[2].place, Place::Start);
    }
}
