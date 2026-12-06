//! Core release of a collected or expired health item after its composing
//! owner retired the attached guide and children. Literal `object_destroy`
//! stays an unknown prototype search route to the acquired common cleanup.
use super::*;

/// Read-only preflight of a marked item whose attachment owners are gone.
pub fn check_dead_health_item_retirement(
    session: &Session,
    id: Id,
    body: &Arc<crate::specification::Prepared>,
) -> Result<Counts, String> {
    let actor = session
        .get(id)
        .ok_or("health item retirement owner absent or foreign")?;
    let owned = actor
        .ripper_health_drop
        .as_ref()
        .ok_or("health item retirement birth absent")?;
    let fields = actor
        .construction_fields
        .as_ref()
        .ok_or("health item retirement fields absent")?;
    let attachments = session.has_timed_attached_children(id);
    let links = session.links.memberships(id.serial);
    if actor.class != 785
        || actor.seed.storage.state() != 37
        || fields.configuration[20] != 37
        || !owned.initialized
        || owned.failed
        || owned.retirement_failure
        || owned.primary_phase != crate::ripper_health_drop::PrimaryPhase::Idle
        || fields.object_flags & 0x8000 == 0
        || actor.presentation_parent.is_some()
        || actor.attachment.is_some()
        || actor.finalization.is_some()
        || attachments
        || links.len() != 1
        || links[0].1 != 0
        || !session
            .specification(id)
            .is_some_and(|s| Arc::ptr_eq(s, body))
    {
        return Err(
            "health item retirement requires its marked idle body without attached owners".into(),
        );
    }
    Ok(Counts {
        residents: 1,
        payload_bytes: 24,
        registrations: 1,
    })
}

/// Release real external owners, revalidate the exact attempt, then drop the
/// source data/specification ownership and unlink the common list. A failed
/// external release is not replayed.
pub fn cleanup_dead_health_item(
    session: &mut Session,
    id: Id,
    body: &Arc<crate::specification::Prepared>,
    services: &mut impl crate::actor_retirement::Services,
) -> Result<Counts, String> {
    let expected = check_dead_health_item_retirement(session, id, body)?;
    let attempt = {
        let owned = session
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .ripper_health_drop
            .as_mut()
            .unwrap();
        owned.retirement_attempt = owned.retirement_attempt.wrapping_add(1);
        owned.retirement_attempt
    };
    let result: Result<Counts, String> = (|| {
        services.release(session, id)?;
        let current = session
            .get(id)
            .ok_or("health item removed during external release")?
            .ripper_health_drop
            .map(|owned| owned.retirement_attempt);
        if current != Some(attempt) {
            return Err("health item retirement ownership changed during external release".into());
        }
        let after = check_dead_health_item_retirement(session, id, body)?;
        if after != expected {
            return Err("health item retirement ownership changed during external release".into());
        }
        session.residents.remove(&id.serial).unwrap();
        session.specifications.remove(&id.serial).unwrap();
        session.state_resources.remove(&id.serial).unwrap();
        assert_eq!(
            session.links.remove_object(id.serial),
            expected.registrations
        );
        Ok(expected)
    })();
    if result.is_err()
        && let Some(owned) = session
            .residents
            .get_mut(&id.serial)
            .and_then(|actor| actor.ripper_health_drop.as_mut())
    {
        owned.retirement_failure = true;
    }
    result
}
