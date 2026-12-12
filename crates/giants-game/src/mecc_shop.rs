//! Offline weapons-section item click over acquired stock and inventory kernels.
//! Prototype PS2 ShopMenuSlotCollision remains an unknown attribution route.
//! GUI/input, actual feedback playback, held-object replacement and cleanup
//! providers belong to the caller. A feedback cue is not proof of an item grant.
use crate::{
    mecc_ammunition,
    mecc_weapon_inventory::{self, Slots},
    minishop::{Customer, Stock},
};
use giants_formats::weapons::Catalog;

pub struct Click {
    pub sound: Option<u32>,
    pub granted: bool,
    pub effective_icon: i32,
}
fn word(data: &[u8], at: usize) -> Result<i32, String> {
    Ok(i32::from_le_bytes(
        data.get(at..at + 4)
            .ok_or("shop inventory truncated")?
            .try_into()
            .unwrap(),
    ))
}
fn ammo_link(catalog: &Catalog, icon: i32) -> Result<i32, String> {
    let item = catalog.icons.get(&icon).ok_or("shop item absent")?;
    item.shop
        .ammo_icon
        .ok_or_else(|| "shop weapon ammunition link undeclared".into())
}
/// One click of a declared shop icon, routed by its menu section. Only the
/// weapons, explosive and other sections are acquired; the others refuse.
pub fn click(
    data: &mut [u8],
    stock: &Stock,
    catalog: &Catalog,
    icon: i32,
    pressed: bool,
    displayed_weapons: [i32; 3],
) -> Result<Click, String> {
    match catalog
        .icons
        .get(&icon)
        .ok_or("shop item absent")?
        .shop
        .menu_type
    {
        Some(1) => weapon_click(data, stock, catalog, icon, pressed, displayed_weapons),
        Some(2 | 5) => item_click(data, stock, catalog, icon, pressed, displayed_weapons),
        _ => Err("click outside acquired shop sections".into()),
    }
}

/// Explosive (section 2) and other (section 5) item click over acquired stock
/// and item-inventory kernels. The pickup admission the reference computes
/// first cannot rewrite these icons and its result is not used for them. The
/// reference selects between this check-first path and a second one with two
/// session globals whose offline values are not acquired; the weapons section
/// uses the same choice. Use of a bought item is not acknowledged here.
pub fn item_click(
    data: &mut [u8],
    stock: &Stock,
    catalog: &Catalog,
    icon: i32,
    pressed: bool,
    displayed_weapons: [i32; 3],
) -> Result<Click, String> {
    use crate::mecc_other_inventory as other;
    let mut result = Click {
        sound: None,
        granted: false,
        effective_icon: icon,
    };
    if !stock.available(Customer::Mecc, icon, displayed_weapons, false)? || !pressed {
        return Ok(result);
    }
    let item = catalog.icons.get(&icon).ok_or("shop item absent")?;
    let menu = item.shop.menu_type;
    if !matches!(menu, Some(2 | 5)) {
        return Err("click outside acquired explosive and other sections".into());
    }
    let maximum = || item.shop.max_ammo.ok_or("item maximum undeclared");
    // Feedback of the other section searches the three item slots and the
    // base weapon slot of the payload.
    result.sound = Some(match menu {
        Some(5) => {
            let searched = [other::OFFSET, other::OFFSET + 4, other::OFFSET + 8, 0x180]
                .map(|at| word(data, at))
                .into_iter()
                .collect::<Result<Vec<_>, _>>()?;
            if !searched.contains(&icon) {
                if searched.contains(&(-1)) {
                    0x676
                } else {
                    0x675
                }
            } else if let Some(at) = other::counter_offset(icon) {
                if word(data, at)? >= maximum()? {
                    0x675
                } else {
                    0x676
                }
            } else {
                0x675
            }
        }
        _ => 0x675,
    });
    let reserve = other::reserve_offset(icon).ok_or("item reserve store absent")?;
    let give = item.shop.give_ammo.ok_or("item give amount undeclared")?;
    if word(data, reserve)? >= give {
        return Ok(result);
    }
    let mut staged = data.to_vec();
    staged[reserve..reserve + 4].copy_from_slice(&0u32.to_le_bytes());
    other::award(2, &mut staged, icon, -1, catalog)?;
    data.copy_from_slice(&staged);
    result.granted = true;
    Ok(result)
}
pub fn weapon_click(
    data: &mut [u8],
    stock: &Stock,
    catalog: &Catalog,
    icon: i32,
    pressed: bool,
    displayed_weapons: [i32; 3],
) -> Result<Click, String> {
    let slots = Slots::read(2, data)?;
    let mut result = Click {
        sound: None,
        granted: false,
        effective_icon: icon,
    };
    if !stock.available(Customer::Mecc, icon, displayed_weapons, false)? || !pressed {
        return Ok(result);
    }
    let item = catalog.icons.get(&icon).ok_or("shop item absent")?;
    if item.shop.menu_type != Some(1) {
        return Err("click outside acquired weapons section".into());
    }
    let ammo = ammo_link(catalog, icon)?;
    let maximum = catalog
        .icons
        .get(&ammo)
        .and_then(|i| i.shop.max_ammo)
        .ok_or("shop ammunition maximum undeclared")?;
    let availability = mecc_ammunition::available(2, data, ammo).map_err(str::to_owned)?;
    let has_weapon = slots.icons[1..].contains(&icon);
    let needs = if icon == 5 {
        let value = f32::from_bits(word(data, 0x15c)? as u32);
        if !value.is_finite() {
            return Err("shop floating reserve outside finite profile".into());
        }
        f64::from(value) < f64::from(maximum)
    } else {
        availability.amount < maximum
    };
    // The acquired UI emits feedback before capacity admission. A full new
    // loadout can therefore produce this cue without granting anything.
    result.sound = Some(if !has_weapon || needs { 0x676 } else { 0x675 });
    let admission = mecc_weapon_inventory::admission(2, data, icon, catalog)?;
    result.effective_icon = admission.effective_icon;
    if !admission.accepted {
        return Ok(result);
    }
    let effective = catalog
        .icons
        .get(&result.effective_icon)
        .ok_or("effective shop item absent")?;
    let give = effective
        .shop
        .give_ammo
        .ok_or("effective give amount undeclared")?;
    let reserve_icon = if effective.shop.menu_type == Some(1) {
        ammo_link(catalog, result.effective_icon)?
    } else {
        result.effective_icon
    };
    let reserve = mecc_ammunition::available(2, data, reserve_icon).map_err(str::to_owned)?;
    let mecc_ammunition::Slot::Payload(offset) = reserve.slot else {
        return Err("shop reserve store absent".into());
    };
    // Preserve the actual effective-icon test. After admission rewrites an
    // owned weapon to its ammo icon, this is NOT an unconditional float read.
    let amount = if result.effective_icon == 5 {
        reserve.amount
    } else {
        word(data, offset)?
    };
    if amount >= give {
        return Ok(result);
    }
    let mut staged = data.to_vec();
    staged[offset..offset + 4].copy_from_slice(&0u32.to_le_bytes());
    if effective.shop.menu_type == Some(1) {
        mecc_weapon_inventory::grant_component(
            2,
            &mut staged,
            result.effective_icon,
            None,
            give,
            catalog,
        )?;
    } else {
        mecc_ammunition::add_declared(2, &mut staged, result.effective_icon, give, catalog)
            .map_err(str::to_owned)?;
    }
    data.copy_from_slice(&staged);
    result.granted = true;
    Ok(result)
}

#[cfg(test)]
mod item_click_tests {
    use super::*;
    use giants_formats::weapons::{Catalog, Icon, IconFields};

    fn catalog() -> Catalog {
        let mut icons = std::collections::BTreeMap::new();
        // Declared values of the supplied catalog.
        for (id, menu, give, maximum) in [(0, 5, 1, 3), (8, 2, 5, 8), (64, 5, 3, 5)] {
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
    fn stock() -> Stock {
        Stock {
            mecc: [8, 0, 64]
                .map(|icon| crate::minishop::Slot {
                    icon,
                    cooldown_bits: 0,
                })
                .to_vec(),
            delphi: Vec::new(),
        }
    }
    fn player() -> Vec<u8> {
        let mut data = vec![0u8; 0x200];
        for at in [0x174, 0x178, 0x17c] {
            data[at..at + 4].copy_from_slice(&(-1i32).to_le_bytes());
        }
        // Base weapon slot, searched by the other-section feedback.
        data[0x180..0x184].copy_from_slice(&1i32.to_le_bytes());
        data
    }
    fn word(data: &[u8], at: usize) -> i32 {
        i32::from_le_bytes(data[at..at + 4].try_into().unwrap())
    }
    #[test]
    fn grenade_click_fills_an_item_slot_and_the_award_counter_and_refuses_at_the_give_amount() {
        let (mut data, c, s) = (player(), catalog(), stock());
        let click = item_click(&mut data, &s, &c, 8, true, [-1; 3]).unwrap();
        assert_eq!((click.granted, click.sound), (true, Some(0x675)));
        assert_eq!(
            (word(&data, 0x174), word(&data, 0x150), word(&data, 0x154)),
            (8, 5, 0)
        );
        // The reserve is the awarded counter: a second click at the give
        // amount is refused.
        let click = item_click(&mut data, &s, &c, 8, true, [-1; 3]).unwrap();
        assert_eq!((click.granted, click.sound), (false, Some(0x675)));
        assert_eq!((word(&data, 0x150), word(&data, 0x154)), (5, 0));
        put(&mut data, 0x150, 4);
        assert!(
            item_click(&mut data, &s, &c, 8, true, [-1; 3])
                .unwrap()
                .granted
        );
        assert_eq!(word(&data, 0x150), 5);
    }
    fn put(data: &mut [u8], at: usize, value: i32) {
        data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    #[test]
    fn flare_and_syringe_share_the_reserve_and_syringe_is_uncounted() {
        let (mut data, c, s) = (player(), catalog(), stock());
        let click = item_click(&mut data, &s, &c, 0, true, [-1; 3]).unwrap();
        assert_eq!((click.granted, click.sound), (true, Some(0x676)));
        assert_eq!((word(&data, 0x174), word(&data, 0x158)), (0, 0));
        let click = item_click(&mut data, &s, &c, 64, true, [-1; 3]).unwrap();
        assert_eq!((click.granted, click.sound), (true, Some(0x676)));
        assert_eq!((word(&data, 0x178), word(&data, 0x158)), (64, 3));
        assert!(
            !item_click(&mut data, &s, &c, 64, true, [-1; 3])
                .unwrap()
                .granted
        );
        // The reference getter returns the flare counter for the syringe too,
        // so a held flare count refuses it.
        assert!(
            !item_click(&mut data, &s, &c, 0, true, [-1; 3])
                .unwrap()
                .granted
        );
        put(&mut data, 0x158, 1);
        assert!(
            !item_click(&mut data, &s, &c, 0, true, [-1; 3])
                .unwrap()
                .granted
        );
        assert_eq!(word(&data, 0x158), 1);
    }
    #[test]
    fn item_click_needs_stock_and_a_press_and_refuses_other_sections() {
        let (mut data, mut c, _) = (player(), catalog(), stock());
        let before = data.clone();
        assert!(
            !item_click(
                &mut data,
                &Stock {
                    mecc: Vec::new(),
                    delphi: Vec::new()
                },
                &c,
                8,
                true,
                [-1; 3]
            )
            .unwrap()
            .granted
        );
        assert!(
            !item_click(&mut data, &stock(), &c, 8, false, [-1; 3])
                .unwrap()
                .granted
        );
        assert_eq!(data, before);
        c.icons.get_mut(&8).unwrap().shop.menu_type = Some(3);
        assert!(click(&mut data, &stock(), &c, 8, true, [-1; 3]).is_err());
        c.icons.get_mut(&8).unwrap().shop.menu_type = Some(1);
        assert!(click(&mut data, &stock(), &c, 8, true, [-1; 3]).is_err());
    }
}
