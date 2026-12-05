//! Shared mini-shop stock records, separate from player inventory and purchase.
//! Prototype PS2 `minishop_use_icon` is an unknown attribution route to this PC
//! component. The acquired debug-PC body changes the first matching cooldown;
//! authority/network notification follows that store and is a separate consumer.
use crate::state_storage::Profile;

const BYTES: usize = 328;
pub const CAPACITY: usize = 20;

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
