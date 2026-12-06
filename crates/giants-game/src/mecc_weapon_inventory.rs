//! Debug-PC weapon slots and the ammunition-backed weapon grant component.
//! Prototype PS2 WeaponId* / item_get_ammo remain unknown attribution routes.
//! Shop stock/access, weapon-effect/zoom cleanup, networking, wield replacement and
//! the complete purchase transaction belong to their actual separate owners.
use giants_formats::weapons::Catalog;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slots {
    /// Dedicated base slot followed by three additional weapon slots.
    pub icons: [i32; 4],
    pub selected: usize,
}
fn word(data: &[u8], at: usize) -> Result<i32, String> {
    let bytes = data.get(at..at + 4).ok_or("weapon inventory truncated")?;
    Ok(i32::from_le_bytes(bytes.try_into().unwrap()))
}
impl Slots {
    pub fn read(state: u8, data: &[u8]) -> Result<Self, String> {
        if state != 2 {
            return Err("weapon slots require normal debug Mecc state".into());
        }
        let selected =
            usize::try_from(word(data, 0x64)?).map_err(|_| "negative selected weapon slot")?;
        if selected >= 4 {
            return Err("selected weapon outside four-slot inventory".into());
        }
        Ok(Self {
            icons: [
                word(data, 0x180)?,
                word(data, 0x184)?,
                word(data, 0x188)?,
                word(data, 0x18c)?,
            ],
            selected,
        })
    }
    pub fn owns(self, icon: i32) -> bool {
        self.icons.contains(&icon)
    }
    pub fn first_free(self) -> Option<usize> {
        (1..4).find(|&slot| self.icons[slot] < 0)
    }
}

fn ammo_icon(catalog: &Catalog, icon: i32) -> Result<i32, String> {
    let item = catalog
        .icons
        .get(&icon)
        .ok_or("weapon declaration absent")?;
    if item.shop.menu_type != Some(1) || !matches!(item.player_type, Some(1 | 2)) {
        return Err("weapon grant outside acquired Mecc admission family".into());
    }
    let ammo = item
        .shop
        .ammo_icon
        .ok_or("weapon ammunition link not declared")?;
    if !matches!(
        (icon, ammo),
        (3, 37) | (5, 38) | (6, 39) | (14, 40) | (15, 41) | (16, 42) | (7, 43)
    ) {
        return Err("weapon grant outside acquired ammunition-backed profiles".into());
    }
    Ok(ammo)
}

/// Player capacity/refill admission for the acquired ammunition-backed weapon
/// family. This is separate from the mini-shop's stock predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Admission {
    pub accepted: bool,
    /// An owned weapon becomes its ammunition icon only after refill admission.
    /// The transaction must use this output; it changes the source give amount.
    pub effective_icon: i32,
}
pub fn admission(
    state: u8,
    data: &[u8],
    icon: i32,
    catalog: &Catalog,
) -> Result<Admission, String> {
    let slots = Slots::read(state, data)?;
    let ammo = ammo_icon(catalog, icon)?;
    if !slots.owns(icon) {
        return Ok(Admission {
            accepted: slots.first_free().is_some(),
            effective_icon: icon,
        });
    }
    let maximum = catalog
        .icons
        .get(&ammo)
        .and_then(|i| i.shop.max_ammo)
        .ok_or("ammunition maximum not declared")?;
    // The native refill predicate compares the floating reserve directly;
    // the public integer availability getter would lose its fraction.
    let accepted = if ammo == 38 {
        let value = f32::from_bits(word(data, 0x15c)? as u32);
        if !value.is_finite() {
            return Err("floating ammunition outside acquired finite profile".into());
        }
        f64::from(value) < f64::from(maximum)
    } else {
        crate::mecc_ammunition::available(state, data, ammo)
            .map_err(str::to_owned)?
            .amount
            < maximum
    };
    Ok(Admission {
        accepted,
        effective_icon: if accepted { ammo } else { icon },
    })
}

/// Inventory writes of an offline weapon grant. The caller must actually
/// complete/check alternate-weapon cleanup and shop admission first.
/// No wield/network/audio operation is acknowledged here. Work is staged so a
/// missing declaration or invalid payload cannot leave a partial inventory.
pub fn grant_component(
    state: u8,
    data: &mut [u8],
    icon: i32,
    explicit_slot: Option<usize>,
    quantity: i32,
    catalog: &Catalog,
) -> Result<Slots, String> {
    let before = Slots::read(state, data)?;
    let ammo = ammo_icon(catalog, icon)?;
    let mut next = data.to_vec();
    let selected = if before.owns(icon) {
        (1..4)
            .find(|&slot| before.icons[slot] == icon)
            .unwrap_or(before.selected)
    } else {
        let slot = explicit_slot.unwrap_or_else(|| before.first_free().unwrap_or(before.selected));
        if slot >= 4 {
            return Err("explicit grant slot outside four-slot inventory".into());
        }
        next[0x180 + slot * 4..0x184 + slot * 4].copy_from_slice(&icon.to_le_bytes());
        let availability =
            crate::mecc_ammunition::available(state, &next, icon).map_err(str::to_owned)?;
        let crate::mecc_ammunition::Slot::Payload(offset) = availability.slot else {
            return Err("weapon ammunition has no acquired payload store".into());
        };
        next[offset..offset + 4].copy_from_slice(&0u32.to_le_bytes());
        slot
    };
    next[0x64..0x68].copy_from_slice(&(selected as u32).to_le_bytes());
    // Native recursion receives the weapon's give amount when the outer
    // quantity is negative, rather than the ammunition icon's give amount.
    let quantity = if quantity < 0 {
        catalog.icons[&icon]
            .shop
            .give_ammo
            .ok_or("weapon give amount not declared")?
    } else {
        quantity
    };
    crate::mecc_ammunition::add_declared(state, &mut next, ammo, quantity, catalog)
        .map_err(str::to_owned)?;
    let result = Slots::read(state, &next)?;
    data.copy_from_slice(&next);
    Ok(result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Backward,
    Forward,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cycle {
    pub slots: Slots,
    pub icon: i32,
    /// A different slot was selected, including an equal icon in another slot.
    pub moved: bool,
    /// Actual feedback request, not mixer/device acknowledgement.
    pub sound: Option<u32>,
}
/// Acquired normal-PC directional four-slot component. Only the next three
/// slots are visited; exactly -1 means empty. A lone current weapon neither
/// moves nor requests selection feedback. Cleanup/input/wield are separate.
/// Prototype PS2 `WeaponIdCycleToNext__FP6OBJECTi` is an unknown attribution
/// search route, not a source of PC offsets or signature assumptions.
#[doc(alias = "WeaponIdCycleToNext")]
pub fn cycle_component(state: u8, data: &mut [u8], direction: Direction) -> Result<Cycle, String> {
    let mut slots = Slots::read(state, data)?;
    for distance in 1..4 {
        let next = match direction {
            Direction::Forward => (slots.selected + distance) % 4,
            Direction::Backward => (slots.selected + 4 - distance) % 4,
        };
        let icon = slots.icons[next];
        if icon != -1 {
            data[0x64..0x68].copy_from_slice(&(next as u32).to_le_bytes());
            slots.selected = next;
            return Ok(Cycle {
                slots,
                icon,
                moved: true,
                sound: crate::mecc_audio::weapon_selection_request(icon),
            });
        }
    }
    Ok(Cycle {
        icon: slots.icons[slots.selected],
        slots,
        moved: false,
        sound: None,
    })
}
