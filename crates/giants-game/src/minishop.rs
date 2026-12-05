//! Shared mini-shop stock records, separate from player inventory and purchase.
//! Prototype PS2 `minishop_use_icon` is an unknown attribution route to this PC
//! component. The acquired debug-PC body changes the first matching cooldown;
//! authority/network notification follows that store and is a separate consumer.
use crate::state_storage::Profile;

const BYTES: usize = 328;
pub const CAPACITY: usize = 20;

/// Acquired offline first-primary state. The generic header word copied from
/// source globals remains opaque; it is not interpreted as a price or health.
#[derive(Clone, Debug)]
pub struct Primary {
    pub global_word: u32,
    pub damage: f32,
}
/// Numeric first callback, with the actual acquired channel setter. Header14
/// is the first channel's clock: the trailing native store sets it to ONE
/// SECOND. It is not a new opacity/scale field. No GUI or common ANM callback is
/// acknowledged here. Prototype PS2 `minishop_process` attribution is unknown.
pub fn initialize_offline(
    channels: &mut crate::animation_channels::Channels,
    global_word: u32,
) -> Result<Primary, String> {
    crate::animation_channels::select_primary(
        channels,
        crate::animation_channels::Request {
            slot: 1,
            flags: 0x84,
            speed_source: 0,
            reference_speed: 0.,
            blend_seconds: 0.,
        },
        crate::animation_channels::Blending::Disabled,
    )
    .map_err(str::to_owned)?;
    channels[0][1] = 1f32.to_bits();
    Ok(Primary {
        global_word,
        damage: 0.,
    })
}

/// Later offline primary cooldown stores. The caller supplies the real shop's
/// object-local delta. Offline occupants are authoritative, so no remote timer
/// notification is acknowledged. Common animation/events are separate.
pub fn advance_offline(data: &mut [u8], seconds: f64) -> Result<(), String> {
    check(data, 102, Profile::Debug)?;
    let delta = seconds as f32;
    if !seconds.is_finite() || seconds < 0. || !delta.is_finite() {
        return Err("mini-shop primary requires finite nonnegative object-local time".into());
    }
    let mut next = data.to_vec();
    for customer in [Customer::Delphi, Customer::Mecc] {
        let base = customer.base();
        for index in 0..word(data, base) as usize {
            let at = base + 84 + index * 4;
            let old = f32::from_bits(word(data, at));
            if !old.is_finite() {
                return Err("mini-shop cooldown outside acquired finite profile".into());
            }
            if old > 0. {
                let value = (f64::from(old) - f64::from(delta)) as f32;
                next[at..at + 4].copy_from_slice(&value.to_bits().to_le_bytes());
            }
        }
    }
    data.copy_from_slice(&next);
    Ok(())
}

/// Acquired Mecc entry geometry, after the real shop reference0 anchor query.
/// Prototype PS2 `mecc_check_enter_minishop` remains an unknown naming route.
/// `contact_previous` is the same step's native first position-history sample,
/// not an arbitrary previous rendered position or the older history sample.
/// Authority, current actor state/health/context and GUI entry remain separate.
pub fn crossed_entry(
    position: [f32; 3],
    contact_previous: [f32; 3],
    anchor: [f32; 3],
) -> Result<bool, String> {
    if !position
        .into_iter()
        .chain(contact_previous)
        .chain(anchor)
        .all(f32::is_finite)
    {
        return Err("mini-shop entry requires finite current/history/anchor points".into());
    }
    let squared = |point: [f32; 3]| {
        let delta: [f64; 3] = std::array::from_fn(|i| f64::from(point[i]) - f64::from(anchor[i]));
        (delta[0] * delta[0] + delta[1] * delta[1]) + delta[2] * delta[2]
    };
    // The PC narrows the new distance before its inclusive comparison, but
    // compares the old distance wide. Preserve that boundary asymmetry.
    Ok((squared(position) as f32) <= 25. && squared(contact_previous) > 25.)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Customer {
    Mecc,
    Delphi,
}
impl Customer {
    fn base(self) -> usize {
        match self {
            Self::Mecc => 164,
            Self::Delphi => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub icon: i32,
    pub cooldown_bits: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stock {
    pub mecc: Vec<Slot>,
    pub delphi: Vec<Slot>,
}

fn word(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap())
}
fn check(data: &[u8], state: u8, profile: Profile) -> Result<(), String> {
    if state != 102 || profile != Profile::Debug || data.len() != BYTES {
        return Err("mini-shop stock requires its actual debug state102 payload".into());
    }
    for customer in [Customer::Mecc, Customer::Delphi] {
        if word(data, customer.base()) > CAPACITY as u32 {
            return Err("mini-shop count outside acquired twenty-slot capacity".into());
        }
    }
    Ok(())
}
impl Stock {
    pub fn read(data: &[u8], state: u8, profile: Profile) -> Result<Self, String> {
        check(data, state, profile)?;
        let slots = |customer: Customer| {
            let base = customer.base();
            (0..word(data, base) as usize)
                .map(|index| Slot {
                    icon: word(data, base + 4 + index * 4) as i32,
                    cooldown_bits: word(data, base + 84 + index * 4),
                })
                .collect()
        };
        Ok(Self {
            mecc: slots(Customer::Mecc),
            delphi: slots(Customer::Delphi),
        })
    }

    /// Acquired stock predicate. `displayed_weapons` are the actual three shop
    /// selection globals, not an invented projection of player ownership. The
    /// caller must bind the current customer and network-session predicate.
    /// This does not replace the separate player item/capacity admission.
    pub fn available(
        &self,
        customer: Customer,
        icon: i32,
        displayed_weapons: [i32; 3],
        networked: bool,
    ) -> Result<bool, String> {
        if networked
            || icon
                == match customer {
                    Customer::Mecc => 1,
                    Customer::Delphi => 44,
                }
            || displayed_weapons.contains(&icon)
        {
            return Ok(true);
        }
        let slots = match customer {
            Customer::Mecc => &self.mecc,
            Customer::Delphi => &self.delphi,
        };
        let Some(slot) = slots.iter().find(|slot| slot.icon == icon) else {
            return Ok(false);
        };
        let cooldown = f32::from_bits(slot.cooldown_bits);
        if !cooldown.is_finite() {
            return Err("mini-shop availability outside acquired finite timer profile".into());
        }
        Ok(cooldown <= 0.)
    }
}

/// Apply the acquired stock store after an icon-use notice. This does not grant
/// an item, consume ammunition, check purchase eligibility or acknowledge RPC.
/// The caller binds the actual shop owner/profile and source global cooldown.
pub fn apply_use_notice(
    data: &mut [u8],
    state: u8,
    profile: Profile,
    customer: Customer,
    icon: i32,
    cooldown: f32,
) -> Result<Option<usize>, String> {
    check(data, state, profile)?;
    if !cooldown.is_finite() {
        return Err("mini-shop cooldown outside acquired finite source profile".into());
    }
    let base = customer.base();
    for index in 0..word(data, base) as usize {
        if word(data, base + 4 + index * 4) as i32 == icon {
            let at = base + 84 + index * 4;
            data[at..at + 4].copy_from_slice(&cooldown.to_bits().to_le_bytes());
            return Ok(Some(index));
        }
    }
    Ok(None)
}
