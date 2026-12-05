//! Acquired PC target-eligibility predicate. Prototype PS2
//! `kabuto_attack_or_eat` is an unknown navigation route, not an attribution.
//! This read-only decision neither produces a target nor performs an attack.

pub trait World<K> {
    fn flags(&self, actor: K) -> Result<u32, String>;
    fn parent(&self, actor: K) -> Result<Option<K>, String>;
    fn state(&self, actor: K) -> Result<u32, String>;
    fn category_mask(&self, actor: K) -> Result<u32, String>;
    fn mask(&self, owner: K, index: usize) -> Result<u32, String>;
}

/// Preserve the original early exits and low-byte request bits. Missing owned
/// fields refuse; they cannot be replaced with a successful empty target.
pub fn eligible<K: Copy + Eq>(
    owner: K,
    target: Option<K>,
    kind: u32,
    world: &impl World<K>,
) -> Result<bool, String> {
    let Some(target) = target.filter(|&target| target != owner) else {
        return Ok(false);
    };
    let flags = world.flags(target)?;
    if flags & 0x4000c000 != 0 {
        return Ok(false);
    }
    let parent = world
        .parent(target)?
        .map(|parent| world.state(parent).map(|state| (parent, state)))
        .transpose()?;
    if parent.is_some_and(|(_, state)| matches!(state, 1 | 76)) {
        return Ok(false);
    }
    let owner_parent = world.parent(owner)?;
    if owner_parent == Some(target) {
        return Ok(false);
    }
    let kind = kind as u8;
    let mut masks = [0; 3];
    for (index, mask) in masks.iter_mut().enumerate() {
        if kind & (1 << index) != 0 {
            *mask = world.mask(owner, index)?;
        }
    }
    let category_mask = if kind & 7 != 0 {
        world.category_mask(target)?
    } else {
        0
    };
    let state = if kind & 1 != 0 && parent.is_some() && masks[0] & category_mask != 0 {
        world.state(target)?
    } else {
        0
    }; // Unconsumed by the shared predicate on these other paths.
    let source = crate::kabuto_reference_query::Source {
        identity: owner,
        parent: owner_parent,
        masks,
    };
    let candidate = crate::kabuto_reference_query::Candidate {
        identity: target,
        state,
        flags,
        category_mask,
        parent,
        // Eligibility does not sample bounds. Only the separate real query may do so.
        lower: [0.; 3],
        upper: [0.; 3],
    };
    Ok(crate::kabuto_reference_query::eligible(
        &source,
        Some(&candidate),
        kind,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Missing;
    impl World<u32> for Missing {
        fn flags(&self, _: u32) -> Result<u32, String> {
            Err("missing header".into())
        }
        fn parent(&self, _: u32) -> Result<Option<u32>, String> {
            Err("missing parent".into())
        }
        fn state(&self, _: u32) -> Result<u32, String> {
            Err("missing state".into())
        }
        fn category_mask(&self, _: u32) -> Result<u32, String> {
            Err("missing category mask".into())
        }
        fn mask(&self, _: u32, _: usize) -> Result<u32, String> {
            Err("missing mask".into())
        }
    }
    #[test]
    fn absent_and_self_targets_exit_without_requesting_missing_fields() {
        assert!(!eligible(1, None, 7, &Missing).unwrap());
        assert!(!eligible(1, Some(1), 7, &Missing).unwrap());
        assert!(eligible(1, Some(2), 7, &Missing).is_err());
    }
    struct Sample {
        target: u32,
        flags: u32,
        parent_state: Option<u32>,
        owner_parent: bool,
        category_mask: u32,
        state: u32,
        masks: [u32; 3],
    }
    impl World<u32> for Sample {
        fn flags(&self, _: u32) -> Result<u32, String> {
            Ok(self.flags)
        }
        fn parent(&self, id: u32) -> Result<Option<u32>, String> {
            Ok(if id == 1 {
                self.owner_parent.then_some(2)
            } else {
                self.parent_state.map(|_| 3)
            })
        }
        fn state(&self, id: u32) -> Result<u32, String> {
            Ok(if id == 3 {
                self.parent_state.unwrap()
            } else {
                self.state
            })
        }
        fn category_mask(&self, _: u32) -> Result<u32, String> {
            Ok(self.category_mask)
        }
        fn mask(&self, _: u32, index: usize) -> Result<u32, String> {
            Ok(self.masks[index])
        }
    }
    #[test]
    fn parent_restriction_on_first_mask_does_not_suppress_other_requests() {
        let w = Sample {
            target: 2,
            flags: 0,
            parent_state: Some(2),
            owner_parent: false,
            category_mask: 3,
            state: 2,
            masks: [1, 2, 4],
        };
        assert!(!eligible(1, Some(w.target), 1, &w).unwrap());
        assert!(eligible(1, Some(w.target), 3, &w).unwrap());
        let w = Sample {
            parent_state: Some(76),
            ..w
        };
        assert!(!eligible(1, Some(w.target), 7, &w).unwrap());
    }
    #[test]
    #[ignore = "Requires private GIANTS_KABUTO_TARGET_STATUS_CONTROL, complete original-PC predicate observations; no live targeting proof"]
    fn installed_kabuto_target_status_matches_original() {
        let text = std::fs::read_to_string(
            std::env::var_os("GIANTS_KABUTO_TARGET_STATUS_CONTROL").unwrap(),
        )
        .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let v = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(v.len(), 11);
            let w = Sample {
                target: v[0],
                flags: v[1],
                parent_state: (v[2] != u32::MAX).then_some(v[2]),
                owner_parent: v[3] != 0,
                category_mask: v[4],
                state: v[6],
                masks: v[7..10].try_into().unwrap(),
            };
            assert_eq!(
                u32::from(eligible(1, (w.target != 0).then_some(w.target), v[5], &w).unwrap()),
                v[10]
            );
            count += 1;
        }
        assert!(count > 0);
    }
}
