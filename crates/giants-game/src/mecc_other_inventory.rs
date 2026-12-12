//! Three-slot item inventory of a normal debug Mecc, with the acquired pickup
//! admission and award stores of the explosive (menu section 2) and other
//! (section 5) icons. Prototype PS2 `inv_check_pickup`, `inv_award_item`,
//! `OtherInvIdGet` and `OtherInvSet` remain unknown attribution routes.
//! Using, throwing, effects, HUD and networking belong to their actual owners.
use giants_formats::weapons::Catalog;

/// Base of the three item slots of the debug Mecc payload.
pub const OFFSET: usize = 0x174;
fn word(data: &[u8], at: usize) -> Result<i32, String> {
    Ok(i32::from_le_bytes(
        data.get(at..at + 4)
            .ok_or("item inventory truncated")?
            .try_into()
            .unwrap(),
    ))
}
fn fields(catalog: &Catalog, icon: i32) -> Result<giants_formats::weapons::IconFields, String> {
    let item = catalog.icons.get(&icon).ok_or("item declaration absent")?;
    if !matches!(item.shop.menu_type, Some(2 | 5)) {
        return Err("item outside acquired explosive and other sections".into());
    }
    Ok(item.shop)
}

/// Counter the award store and the pickup admission use for a counted icon.
/// Uncounted icons (the health syringe) are present or absent only.
pub fn counter_offset(icon: i32) -> Option<usize> {
    match icon {
        8 => Some(0x150),
        9 => Some(0x154),
        64 => Some(0x158),
        _ => None,
    }
}
/// Counter a shop click or a throw reads before granting or using the icon.
/// It follows the award, pickup admission and use stores of the reference and
/// the prototype order. The reference ammunition getter differs for the
/// grenade and the mine (observed statically, unexplained); see the tests.
pub fn reserve_offset(icon: i32) -> Option<usize> {
    match icon {
        0 | 64 => Some(0x158),
        _ => counter_offset(icon),
    }
}

/// Awarded count of a counted icon, or None for an uncounted one.
pub fn counted(data: &[u8], icon: i32) -> Result<Option<i32>, String> {
    counter_offset(icon).map(|at| word(data, at)).transpose()
}

/// The three item slots; an empty slot reads -1.
pub fn slots(state: u8, data: &[u8]) -> Result<[i32; 3], String> {
    if state != 2 {
        return Err("item inventory requires normal debug Mecc state".into());
    }
    Ok([
        word(data, OFFSET)?,
        word(data, OFFSET + 4)?,
        word(data, OFFSET + 8)?,
    ])
}

/// Acquired pickup admission of one explosive or other icon.
pub fn pickup_admitted(
    state: u8,
    data: &[u8],
    icon: i32,
    catalog: &Catalog,
) -> Result<bool, String> {
    let shop = fields(catalog, icon)?;
    if state != 2 {
        return Err("item admission requires normal debug Mecc state".into());
    }
    let item = &catalog.icons[&icon];
    if !matches!(item.player_type, Some(1 | 2)) {
        return Ok(false);
    }
    let slots = slots(state, data)?;
    if let Some(at) = counter_offset(icon) {
        return Ok(if slots.contains(&icon) {
            let maximum = shop.max_ammo.ok_or("item maximum not declared")?;
            word(data, at)? < maximum
        } else {
            slots.iter().any(|&held| held < 0)
        });
    }
    // An uncounted item is admitted once, into a free slot.
    Ok(!slots.contains(&icon) && slots.iter().any(|&held| held < 0))
}

/// Acquired award store of one explosive or other icon into the player payload.
/// A negative quantity selects the declared give amount. With all three slots
/// taken by other items, the reference keeps the caller's slot index and the
/// slot write lands on the mortar ammunition word; that write is preserved.
pub fn award(
    state: u8,
    data: &mut [u8],
    icon: i32,
    quantity: i32,
    catalog: &Catalog,
) -> Result<(), String> {
    let shop = fields(catalog, icon)?;
    if state != 2 {
        return Err("item award requires normal debug Mecc state".into());
    }
    let quantity = if quantity < 0 {
        shop.give_ammo.ok_or("item give amount not declared")?
    } else {
        quantity
    };
    let mut staged = data.to_vec();
    let held = slots(state, data)?;
    let slot = held
        .iter()
        .position(|&held| held == icon)
        .or_else(|| held.iter().position(|&held| held < 0));
    let index = slot.map_or(-1isize, |slot| slot as isize);
    let at = (OFFSET as isize + 4 * index) as usize;
    staged[at..at + 4].copy_from_slice(&icon.to_le_bytes());
    if let Some(at) = counter_offset(icon) {
        let maximum = shop.max_ammo.ok_or("item maximum not declared")?;
        let sum = word(data, at)?.wrapping_add(quantity);
        let result = if sum > maximum { maximum } else { sum };
        staged[at..at + 4].copy_from_slice(&result.to_le_bytes());
    }
    data.copy_from_slice(&staged);
    Ok(())
}

/// Low animation flag byte of the payload; bit 8 marks a throw under way.
pub const FLAGS: usize = 0xd8;
pub const THROW_BIT: u8 = 8;
/// Icon of the throw under way, -1 when none.
pub const ITEM: usize = 0x128;
/// Throw wind-up timer, advanced by the local seconds of every step.
pub const WINDUP: usize = 0x194;

/// Start of a throw request for a held grenade or mine. `limit` is the
/// reference global the request compares the current wind-up timer against.
/// A missing item or a timer above the limit leaves everything unchanged
/// except that a missing item clears the selected icon.
pub fn request_throw(state: u8, data: &mut [u8], icon: i32, limit: f32) -> Result<bool, String> {
    if !matches!(icon, 8 | 9) {
        return Err("throw request outside acquired grenade and mine icons".into());
    }
    if state != 2 {
        return Err("throw request requires normal debug Mecc state".into());
    }
    if !limit.is_finite() {
        return Err("throw wind-up limit outside finite profile".into());
    }
    if !slots(state, data)?.contains(&icon) {
        let mut staged = data.to_vec();
        staged[ITEM..ITEM + 4].copy_from_slice(&(-1i32).to_le_bytes());
        data.copy_from_slice(&staged);
        return Ok(false);
    }
    if f32::from_bits(word(data, WINDUP)? as u32) > limit {
        return Ok(false);
    }
    let mut staged = data.to_vec();
    staged[ITEM..ITEM + 4].copy_from_slice(&icon.to_le_bytes());
    staged[WINDUP..WINDUP + 4].copy_from_slice(&0u32.to_le_bytes());
    staged[FLAGS] |= THROW_BIT;
    data.copy_from_slice(&staged);
    Ok(true)
}

/// Result of one step of the throw wind-up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Throw {
    /// No throw under way, or the wind-up has not reached its duration.
    None,
    /// The wind-up ended and the held count allows the throw. The caller owns
    /// the actual launch; on success it applies `consume` and clears the item.
    Ready { icon: i32, speed: f32 },
    /// The wind-up ended without a usable item or count.
    Refused,
}

/// Advance the wind-up timer by the local `seconds` and decide the throw.
/// `windup` is the reference global duration; `grenade` and `mine` are the
/// reference launch speeds of the two icons. Every value must be finite.
pub fn advance_throw(
    state: u8,
    data: &mut [u8],
    seconds: f32,
    windup: f32,
    grenade: f32,
    mine: f32,
) -> Result<Throw, String> {
    if state != 2 {
        return Err("throw step requires normal debug Mecc state".into());
    }
    if ![seconds, windup, grenade, mine]
        .into_iter()
        .all(f32::is_finite)
    {
        return Err("throw step outside finite profile".into());
    }
    let mut staged = data.to_vec();
    // Outside a throw under way the normal primary of the reference restores
    // the saved timer after its call, so an idle timer does not advance.
    let idle = data[FLAGS] & THROW_BIT == 0;
    let stored = f32::from_bits(word(data, WINDUP)? as u32);
    if !stored.is_finite() {
        return Err("throw wind-up timer outside finite profile".into());
    }
    let timer = if idle { stored } else { stored + seconds };
    if !idle {
        staged[WINDUP..WINDUP + 4].copy_from_slice(&timer.to_bits().to_le_bytes());
    }
    let decision = if idle || timer < windup {
        Throw::None
    } else {
        staged[FLAGS] &= !THROW_BIT;
        let icon = word(data, ITEM)?;
        let held = counter_offset(icon)
            .map(|at| word(data, at))
            .transpose()?
            .is_some_and(|count| count > 0);
        match (icon, held) {
            (8, true) => Throw::Ready {
                icon,
                speed: grenade,
            },
            (9, true) => Throw::Ready { icon, speed: mine },
            _ => Throw::Refused,
        }
    };
    data.copy_from_slice(&staged);
    Ok(decision)
}

/// End a decided throw after the actual launch succeeded.
pub fn finish_throw(state: u8, data: &mut [u8], icon: i32) -> Result<(), String> {
    if state != 2 {
        return Err("throw end requires normal debug Mecc state".into());
    }
    consume(state, data, icon)?;
    let mut staged = data.to_vec();
    staged[ITEM..ITEM + 4].copy_from_slice(&(-1i32).to_le_bytes());
    data.copy_from_slice(&staged);
    Ok(())
}

/// Acquired use store of one counted explosive or other icon: one unit less,
/// never below zero; the item leaves its slots when the count reaches zero.
pub fn consume(state: u8, data: &mut [u8], icon: i32) -> Result<(), String> {
    let at = counter_offset(icon).ok_or("use outside acquired counted items")?;
    if state != 2 {
        return Ok(());
    }
    let next = word(data, at)?.wrapping_sub(1);
    let next = if next > 0 { next } else { 0 };
    let mut staged = data.to_vec();
    staged[at..at + 4].copy_from_slice(&next.to_le_bytes());
    if next == 0 {
        for slot in 0..3 {
            let at = OFFSET + 4 * slot;
            if word(data, at)? == icon {
                staged[at..at + 4].copy_from_slice(&(-1i32).to_le_bytes());
            }
        }
    }
    data.copy_from_slice(&staged);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use giants_formats::weapons::{Catalog, Icon, IconFields};

    fn catalog() -> Catalog {
        let mut icons = std::collections::BTreeMap::new();
        // Declared values of the supplied catalog.
        for (id, menu, give, maximum) in [(0, 5, 1, 3), (8, 2, 5, 8), (9, 2, 5, 5), (64, 5, 3, 5)] {
            icons.insert(
                id,
                Icon {
                    id,
                    records: Vec::new(),
                    description: None,
                    projectile: -1,
                    weight: 0,
                    player_type: Some(2),
                    shop: IconFields {
                        menu_type: Some(menu),
                        give_ammo: Some(give),
                        max_ammo: Some(maximum),
                        ..Default::default()
                    },
                },
            );
        }
        Catalog {
            records: Vec::new(),
            commands_end: 0,
            projectiles: Default::default(),
            icons,
            unprojected_records: 0,
            ignored_records: 0,
            inactive_records: 0,
        }
    }
    fn put(data: &mut [u8], at: usize, value: i32) {
        data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    #[test]
    fn award_uses_an_existing_slot_then_a_free_one_and_clamps_the_counter() {
        let mut data = vec![0u8; 0x200];
        put(&mut data, OFFSET, -1);
        put(&mut data, OFFSET + 4, -1);
        put(&mut data, OFFSET + 8, -1);
        put(&mut data, 0x150, 6);
        award(2, &mut data, 8, -1, &catalog()).unwrap();
        assert_eq!(
            (slots(2, &data).unwrap(), word(&data, 0x150).unwrap()),
            ([8, -1, -1], 8)
        );
        award(2, &mut data, 64, -1, &catalog()).unwrap();
        assert_eq!(
            (slots(2, &data).unwrap(), word(&data, 0x158).unwrap()),
            ([8, 64, -1], 3)
        );
        award(2, &mut data, 0, -1, &catalog()).unwrap();
        assert_eq!(slots(2, &data).unwrap(), [8, 64, 0]);
    }
    #[test]
    fn award_with_full_slots_keeps_the_reference_slot_index_write() {
        let mut data = vec![0u8; 0x200];
        put(&mut data, 0x170, 2);
        award(2, &mut data, 8, -1, &catalog()).unwrap();
        assert_eq!(
            (word(&data, 0x170).unwrap(), word(&data, 0x150).unwrap()),
            (8, 5)
        );
    }
    #[test]
    fn award_refuses_sections_outside_explosive_and_other() {
        let mut data = vec![0u8; 0x200];
        assert!(award(2, &mut data, 20, -1, &catalog()).is_err());
    }
    #[test]
    fn pickup_admission_counts_held_items_and_free_slots() {
        let mut data = vec![0u8; 0x200];
        for at in [OFFSET, OFFSET + 4, OFFSET + 8] {
            put(&mut data, at, -1);
        }
        let c = catalog();
        assert!(pickup_admitted(2, &data, 8, &c).unwrap());
        assert!(pickup_admitted(2, &data, 0, &c).unwrap());
        put(&mut data, OFFSET, 8);
        put(&mut data, 0x150, 8);
        assert!(!pickup_admitted(2, &data, 8, &c).unwrap());
        put(&mut data, 0x150, 7);
        assert!(pickup_admitted(2, &data, 8, &c).unwrap());
        put(&mut data, OFFSET + 4, 64);
        put(&mut data, OFFSET + 8, 0);
        assert!(!pickup_admitted(2, &data, 0, &c).unwrap());
        assert!(!pickup_admitted(2, &data, 9, &c).unwrap());
    }
    #[test]
    fn reserve_follows_the_award_store_and_the_syringe_shares_the_flare_counter() {
        assert_eq!(reserve_offset(8), counter_offset(8));
        assert_eq!(reserve_offset(9), counter_offset(9));
        assert_eq!(reserve_offset(0), Some(0x158));
    }
    fn mecc() -> Vec<u8> {
        let mut data = vec![0u8; 0x200];
        for at in [OFFSET, OFFSET + 4, OFFSET + 8] {
            put(&mut data, at, -1);
        }
        put(&mut data, OFFSET, 8);
        put(&mut data, 0x150, 2);
        put(&mut data, WINDUP, 0f32.to_bits() as i32);
        put(&mut data, ITEM, -1);
        data
    }
    #[test]
    fn throw_request_needs_a_held_item_and_an_idle_enough_timer() {
        let (mut data, mut other) = (mecc(), mecc());
        assert!(!request_throw(2, &mut data, 9, 0.5).unwrap());
        assert_eq!((data[FLAGS], word(&data, ITEM).unwrap()), (0, -1));
        put(&mut other, WINDUP, 0.75f32.to_bits() as i32);
        assert!(!request_throw(2, &mut other, 8, 0.5).unwrap());
        assert_eq!(other[FLAGS] & THROW_BIT, 0);
        assert!(request_throw(2, &mut other, 8, 1.).unwrap());
        assert_eq!(
            (
                other[FLAGS] & THROW_BIT,
                word(&other, ITEM).unwrap(),
                word(&other, WINDUP).unwrap()
            ),
            (THROW_BIT, 8, 0)
        );
    }
    #[test]
    fn windup_ends_in_one_throw_that_consumes_the_item_and_empties_its_slots_at_zero() {
        let mut data = mecc();
        assert!(request_throw(2, &mut data, 8, 0.5).unwrap());
        let step = |data: &mut Vec<u8>| advance_throw(2, data, 0.05, 0.2, 20., 15.);
        assert_eq!(step(&mut data).unwrap(), Throw::None);
        assert_eq!(step(&mut data).unwrap(), Throw::None);
        assert_eq!(step(&mut data).unwrap(), Throw::None);
        assert_eq!(
            step(&mut data).unwrap(),
            Throw::Ready {
                icon: 8,
                speed: 20.
            }
        );
        assert_eq!(data[FLAGS] & THROW_BIT, 0);
        finish_throw(2, &mut data, 8).unwrap();
        assert_eq!(
            (word(&data, 0x150).unwrap(), word(&data, ITEM).unwrap()),
            (1, -1)
        );
        assert_eq!(slots(2, &data).unwrap(), [8, -1, -1]);
        finish_throw(2, &mut data, 8).unwrap();
        assert_eq!(
            (word(&data, 0x150).unwrap(), slots(2, &data).unwrap()),
            (0, [-1; 3])
        );
        // An idle timer does not advance and decides nothing.
        let idle_timer = word(&data, WINDUP).unwrap();
        assert_eq!(step(&mut data).unwrap(), Throw::None);
        assert_eq!(word(&data, WINDUP).unwrap(), idle_timer);
        put(&mut data, OFFSET + 4, 8);
        data[FLAGS] |= THROW_BIT;
        put(&mut data, ITEM, 8);
        assert_eq!(step(&mut data).unwrap(), Throw::Refused);
        assert_eq!(data[FLAGS] & THROW_BIT, 0);
    }
}
