//! Acquired item eligibility and the effect-free availability branches.
//! Prototype PS2 attribution remains unknown. Special item queries still need
//! their actual world services; an unsupported branch never reports success.

fn word(payload: &[u8], offset: i64) -> Result<u32, String> {
    let offset = usize::try_from(offset).map_err(|_| "Delphi item read before storage")?;
    let end = offset.checked_add(4).ok_or("Delphi item read overflow")?;
    Ok(u32::from_le_bytes(
        payload
            .get(offset..end)
            .ok_or("Delphi item read beyond storage")?
            .try_into()
            .unwrap(),
    ))
}
fn slot(selected: i32) -> i64 {
    0xd3c + i64::from(selected) * 12
}

/// Keep the acquired signed indexing, including adjacent words for selection
/// -1. The actual shared override is read only after the physics/kind/selection
/// gates. No default override, inventory or resource quantity is inferred.
pub fn eligible(
    payload: &[u8],
    physics_flags: u32,
    selected: i32,
    read_override: impl FnOnce() -> Result<u32, String>,
) -> Result<bool, String> {
    if physics_flags & 0x40 != 0 {
        return Ok(false);
    }
    let base = slot(selected);
    if (word(payload, base)? as i32) < 0 || word(payload, 0xdb0)? as i32 != selected {
        return Ok(false);
    }
    if read_override()? != 0 {
        return Ok(true);
    }
    let quantity = f32::from_bits(word(payload, base + 8)?);
    let required = f32::from_bits(word(payload, base + 4)?);
    // The acquired comparison rejects unordered values. This models its
    // boolean result, not x87 exception/status-word equivalence.
    Ok(quantity >= required)
}

/// Actual default rejection and the effect-free context guard. Other kinds
/// require their real query/target/effect services before entering their bodies.
/// These admitted branches leave the caller's item-target relationship intact.
pub fn availability(payload: &[u8], selected: i32) -> Result<u32, String> {
    match word(payload, slot(selected))? as i32 {
        0x17 => Ok(u32::from(word(payload, 0xe2c)? == 0)),
        0x15 | 0x16 | 0x18 | 0x19 | 0x1b..=0x1f | 0x21 | 0x49 => {
            Err("Delphi selected item requires its unprepared world query".into())
        }
        _ => Ok(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eligibility_keeps_lazy_override_signed_slot_and_required_service_barriers() {
        assert!(!eligible(&[], 0x40, i32::MIN, || panic!("unused override")).unwrap());
        let mut payload = vec![0; 4096];
        payload[0xdb0..0xdb4].copy_from_slice(&(-1_i32).to_le_bytes());
        payload[0xd30..0xd34].copy_from_slice(&0x17_u32.to_le_bytes());
        payload[0xd34..0xd38].copy_from_slice(&1_f32.to_le_bytes());
        payload[0xd38..0xd3c].copy_from_slice(&0.5_f32.to_le_bytes());
        assert!(!eligible(&payload, 0, -1, || Ok(0)).unwrap());
        assert!(eligible(&payload, 0, -1, || Ok(1)).unwrap());
        assert!(eligible(&payload, 0, -1, || Err("override unavailable".into())).is_err());
        assert_eq!(availability(&payload, -1).unwrap(), 1);
        payload[0xe2c..0xe30].copy_from_slice(&1_u32.to_le_bytes());
        assert_eq!(availability(&payload, -1).unwrap(), 0);
        payload[0xd30..0xd34].copy_from_slice(&0x15_u32.to_le_bytes());
        assert!(availability(&payload, -1).is_err());
        payload[0xd30..0xd34].copy_from_slice(&(-1_i32).to_le_bytes());
        assert!(!eligible(&payload, 0, -1, || panic!("negative kind")).unwrap());
        assert_eq!(availability(&payload, -1).unwrap(), 0);
        assert!(eligible(&payload, 0, i32::MAX, || Ok(0)).is_err());
    }
}
