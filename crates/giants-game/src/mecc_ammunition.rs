//! Native inventory readers over explicit state/payload. Availability is not
//! a shot admission decision. Pickup, depletion of other weapons and mission
//! scheduling remain separate services.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Non-normal state returns without writing the caller's output pointer.
    Unchanged,
    Null,
    Payload(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Availability {
    pub amount: i32,
    pub slot: Slot,
}
fn word(payload: &[u8], at: usize) -> Result<u32, &'static str> {
    let bytes = payload
        .get(at..at + 4)
        .ok_or("inventory payload truncated")?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()))
}
pub fn selected(state: u8, payload: &[u8]) -> Result<i32, &'static str> {
    if state != 2 {
        return Ok(0);
    }
    let slot = word(payload, 0x64)? as usize;
    if slot >= 4 {
        return Err("weapon selection outside four owned inventory slots");
    }
    Ok(word(payload, 0x180 + slot * 4)? as i32)
}
pub fn available(state: u8, payload: &[u8], icon: i32) -> Result<Availability, &'static str> {
    if state != 2 {
        return Ok(Availability {
            amount: 0,
            slot: Slot::Unchanged,
        });
    }
    let offset = match icon {
        3 | 37 => Some(0x14c),
        5 | 38 => Some(0x15c),
        6 | 39 => Some(0x160),
        7 | 43 => Some(0x170),
        8 => Some(0x150),
        9 => Some(0x154),
        14 | 40 => Some(0x164),
        15 | 41 => Some(0x168),
        16 | 42 => Some(0x16c),
        64 => Some(0x158),
        _ => None,
    };
    let Some(offset) = offset else {
        return Ok(Availability {
            amount: if icon == 19 { 999 } else { 1 },
            slot: Slot::Null,
        });
    };
    let raw = word(payload, offset)?;
    let amount = if offset == 0x15c {
        // Native helper truncates to a signed 64-bit integer, then this
        // getter consumes its low word. Invalid conversion yields the 64-bit
        // indefinite value, whose low word is zero.
        let value = f64::from(f32::from_bits(raw)).trunc();
        let limit = 9223372036854775808.;
        if value.is_finite() && (-limit..limit).contains(&value) {
            value as i64 as i32
        } else {
            0
        }
    } else {
        raw as i32
    };
    Ok(Availability {
        amount,
        slot: Slot::Payload(offset),
    })
}

/// Actual base-pistol use is a no-op. Never extend it to other icon IDs.
pub fn consume_base_pistol(icon: i32) -> Result<(), &'static str> {
    if icon == 1 {
        Ok(())
    } else {
        Err("other weapon depletion requires its actual producer")
    }
}

/// Acquired ammunition-only stores from the debug PC item-grant helper.
/// Prototype PS2 `item_get_ammo` is a navigation candidate; its attribution is
/// unknown. This component grants no weapon, slot, effect or pickup notice.
/// Negative quantity selects the explicit source give amount. Missing source
/// metadata and other item families remain errors rather than guessed defaults.
pub fn add_declared(
    state: u8,
    payload: &mut [u8],
    icon: i32,
    quantity: i32,
    catalog: &giants_formats::weapons::Catalog,
) -> Result<(), &'static str> {
    if state != 2 {
        return Err("ammunition grant requires normal debug Mecc state");
    }
    let offset = match icon {
        37 => 0x14c,
        38 => 0x15c,
        39 => 0x160,
        40 => 0x164,
        41 => 0x168,
        42 => 0x16c,
        43 => 0x170,
        _ => return Err("item grant outside acquired ammunition-only family"),
    };
    let fields = catalog
        .icons
        .get(&icon)
        .ok_or("ammunition icon absent")?
        .shop;
    let maximum = fields.max_ammo.ok_or("ammunition maximum not declared")?;
    let quantity = if quantity < 0 {
        fields
            .give_ammo
            .ok_or("ammunition give amount not declared")?
    } else {
        quantity
    };
    let previous = word(payload, offset)?;
    let result = if icon == 38 {
        let previous = f32::from_bits(previous);
        if !previous.is_finite() {
            return Err("floating ammunition outside acquired finite profile");
        }
        // Native signed-integer load and extended addition precede its f32
        // store; do not round the supplied integer to f32 before the addition.
        let sum = (f64::from(previous) + f64::from(quantity)) as f32;
        if f64::from(sum) > f64::from(maximum) {
            (maximum as f32).to_bits()
        } else {
            sum.to_bits()
        }
    } else {
        (previous as i32).wrapping_add(quantity).min(maximum) as u32
    };
    payload[offset..offset + 4].copy_from_slice(&result.to_le_bytes());
    Ok(())
}
