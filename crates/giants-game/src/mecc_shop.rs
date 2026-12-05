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
