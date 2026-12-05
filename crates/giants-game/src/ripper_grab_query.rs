//! Acquired PC grab-candidate selection after the required reference-point call,
//! and held-target lookup. Prototype PS2 `ripper_move` / `object_lock_logic`
//! are attribution-unknown navigation routes, not assigned signatures or layouts.
//! PC debug-1.1 helpers 0x004dbef0 / 0x004dc0c0 remain distinct contracts.
//! A supplied ordered cohort is not a native player census or runtime readiness.
use crate::volume_queries::Bounds;

#[derive(Clone, Copy, Debug)]
pub struct Owner {
    pub affinity: u32,
    pub control: u32,
    /// Actual independent retained timer; needed only by the Mecc special gate.
    pub retained_timer: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Candidate<K> {
    pub id: K,
    pub class: i32,
    pub state: u32,
    pub active: u32,
    pub affinity: u32,
    pub parent: Option<K>,
    pub personality: u32,
    pub control: u32,
    pub damage: f32,
    pub limit: f32,
    /// Current acquired world bounds/radius. Absence is an unavailable producer,
    /// not an empty contact; skipped branches do not require these values.
    pub bounds: Option<Bounds>,
    pub radius: Option<f32>,
}

fn live<K>(actor: &Candidate<K>) -> bool {
    actor.active & 0x4000_c000 == 0 && actor.damage < actor.limit
}

/// The caller must actually resolve the requested source reference point before
/// invoking this block, even for an empty list. Preserve source list order and
/// duplicates. This does not resolve a bone, construct a cohort or acquire a hold.
/// Owner control writes remain committed on no match or a later missing field.
pub fn select_after_reference<K: Copy>(
    owner: &mut Owner,
    point: [f32; 3],
    range: f32,
    candidates: &[Candidate<K>],
) -> Result<Option<K>, &'static str> {
    for candidate in candidates {
        if !live(candidate)
            || candidate.affinity == owner.affinity
            || candidate.parent.is_some()
            || candidate.personality & 0x20000 == 0
            || !matches!(candidate.state, 2 | 3)
            || candidate.class == 0
        {
            continue;
        }
        if candidate.state == 2
            && candidate.control & 0x0200_0000 != 0
            && owner
                .retained_timer
                .ok_or("grab query retained timer producer absent")?
                < 4.
        {
            continue;
        }
        if candidate.state == 3 {
            if candidate.control & 8 != 0 {
                if owner.control & 0x10 == 0 {
                    owner.control |= 0x10;
                    continue;
                }
            } else {
                owner.control &= !0x10;
            }
        }
        let bounds = candidate
            .bounds
            .ok_or("grab query current bounds producer absent")?;
        // The PC stores each averaged coordinate to float before the distance
        // helper, but keeps squared distance and summed radius wide afterwards.
        let center = std::array::from_fn::<_, 3, _>(|i| {
            ((f64::from(bounds.min[i]) + f64::from(bounds.max[i])) * 0.5) as f32
        });
        let delta = std::array::from_fn::<_, 3, _>(|i| f64::from(center[i]) - f64::from(point[i]));
        let distance = (delta[0] * delta[0] + delta[1] * delta[1]) + delta[2] * delta[2];
        let radius = f64::from(range)
            + f64::from(
                candidate
                    .radius
                    .ok_or("grab query radius producer absent")?,
            );
        if distance < radius * radius {
            return Ok(Some(candidate.id));
        }
    }
    Ok(None)
}

/// Separate native lookup: only live flags/health and the actual parent identity
/// qualify the first matching node. Grab eligibility and geometry do not apply.
pub fn held_target<K: Copy + Eq>(owner: K, candidates: &[Candidate<K>]) -> Option<K> {
    candidates
        .iter()
        .find(|c| live(c) && c.parent == Some(owner))
        .map(|c| c.id)
}

#[cfg(test)]
mod tests;
