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
/// Counter the reference ammunition getter returns for these icons. Observed
/// statically on the exact PC reference: it differs from the award store for
/// the grenade and the mine, and the health syringe shares the flare counter.
/// Unexplained; the prototype getter order agrees with its own award store.
pub fn reserve_offset(icon: i32) -> Option<usize> {
    match icon {
        8 => Some(0x154),
        9 => Some(0x150),
        0 | 64 => Some(0x158),
        _ => None,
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
    fn reserve_counter_of_the_reference_getter_differs_from_the_award_store() {
        assert_eq!(reserve_offset(8), Some(0x154));
        assert_eq!(counter_offset(8), Some(0x150));
        assert_eq!(reserve_offset(0), reserve_offset(64));
    }
}
