//! Same acquired positive enemy-shot callback, with an actual external house
//! owner instead of a Session Resident. Prototype PS2 attribution is unknown.
use super::*;
use crate::{
    audio_parameters::Random,
    enemy_projectile::{
        DeclaredImpact, DeclaredImpactServices, FlightOutcome, ObjectContactOutcome,
        ObjectImpactReceipt, Phase,
    },
};
impl Session {
    pub fn complete_enemy_projectile_declared_contact(
        &mut self,
        id: Id,
        random: &mut Random,
        services: &mut impl DeclaredImpactServices,
    ) -> Result<ObjectContactOutcome, String> {
        let actor = self
            .get(id)
            .ok_or("declared-contact source absent or foreign")?;
        let meta = actor
            .enemy_projectile
            .as_ref()
            .ok_or("enemy constructor absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("shot fields absent")?;
        let Some(FlightOutcome::DeclaredContact { target, point, tag }) = meta.pending_flight
        else {
            return Err("declared reaction requires its actual pending contact".into());
        };
        let owner = meta
            .launch
            .as_ref()
            .and_then(|l| self.get(l.source))
            .ok_or("declared-contact Ripper owner absent")?;
        let owner_fields = owner
            .construction_fields
            .as_ref()
            .ok_or("Ripper fields absent")?;
        let amount = f32::from_bits(fields.configuration[12]);
        let source_class = actor.class;
        if !actor.acquired_construction
            || actor.seed.storage.profile() != Profile::Debug
            || !matches!(actor.class, 90 | 232)
            || actor.seed.storage.state() != 6
            || actor.seed.storage.data().is_none_or(|v| v.len() != 36)
            || meta.resource_class != actor.class
            || fields.class != actor.class
            || fields.configuration[20] != 6
            || meta.phase != Phase::Launched
            || meta.failure.is_some()
            || meta.ground_impact.is_some()
            || meta.object_impact.is_some()
            || meta.ground_flight_clock.is_some()
            || actor.attachment.is_some()
            || actor.presentation_parent.is_some()
            || fields.object_flags & 0xc000 != 0
            || !amount.is_finite()
            || amount <= 0.
            || !point.into_iter().all(f32::is_finite)
            || !owner.acquired_construction
            || owner.seed.storage.profile() != Profile::Debug
            || !matches!(owner.class, 73 | 230)
            || owner.seed.storage.state() != 23
            || owner_fields.class != owner.class
            || owner_fields.configuration[20] != 23
        {
            return Err("declared contact outside acquired positive unparented enemy shot".into());
        }
        let recipient = services.target(target)?;
        let target_profile = match recipient.fields.configuration[20] {
            61 => recipient.health.is_some(),
            0 => recipient.health.is_none(),
            _ => false,
        };
        if !target_profile || recipient.fields.object_flags & 0x400 != 0 {
            return Err(
                "declared contact requires an actual static house or state0 no-shot owner".into(),
            );
        }
        let immune = recipient.fields.configuration[15] & 0x4000000 != 0;
        let disabled = recipient.fields.configuration[14] & 0x4000000 != 0;
        let request = DeclaredImpact {
            source: id,
            target,
            point,
            tag,
            amount,
        };
        self.residents
            .get_mut(&id.serial)
            .unwrap()
            .enemy_projectile
            .as_mut()
            .unwrap()
            .phase = Phase::ObjectImpactServices;
        let result: Result<ObjectContactOutcome, String> = (|| {
            if services.world_suppressed(self)? || immune {
                return Ok(ObjectContactOutcome::Retained);
            }
            let outcome = if disabled {
                ObjectContactOutcome::Retained
            } else {
                services.hurt(self, request, random)?;
                let source = self
                    .residents
                    .get_mut(&id.serial)
                    .ok_or("house callback removed shot")?;
                if source.class != source_class
                    || source.seed.storage.state() != 6
                    || source
                        .enemy_projectile
                        .as_ref()
                        .is_none_or(|m| m.phase != Phase::ObjectImpactServices)
                {
                    return Err("house callback changed shot ownership".into());
                }
                source
                    .construction_fields
                    .as_mut()
                    .ok_or("shot fields removed")?
                    .object_flags |= 0x8000;
                ObjectContactOutcome::Marked
            };
            services.terminal(self, request)?;
            let source = self.get(id).ok_or("declared terminal removed shot")?;
            if source.class != source_class || source.seed.storage.state() != 6
                || source.attachment.is_some() || source.presentation_parent.is_some()
                || source.construction_fields.as_ref().is_none_or(|f| f.class != source_class
                    || f.configuration[20] != 6 || (outcome == ObjectContactOutcome::Marked && f.object_flags & 0x8000 == 0))
                || source.enemy_projectile.as_ref().is_none_or(|m| m.phase != Phase::ObjectImpactServices
                    || m.failure.is_some() || m.ground_impact.is_some() || m.object_impact.is_some()
                    || !matches!(m.pending_flight, Some(FlightOutcome::DeclaredContact {target: t,point: p,tag: k})
                        if t==target && p==point && k==tag)) {
                return Err("declared terminal changed actual contact ownership".into());
            }
            Ok(outcome)
        })();
        let meta = self
            .residents
            .get_mut(&id.serial)
            .and_then(|a| a.enemy_projectile.as_mut())
            .ok_or("declared shot removed after services")?;
        match &result {
            Ok(outcome) => {
                meta.pending_flight = None;
                if *outcome == ObjectContactOutcome::Marked {
                    meta.object_impact = Some(ObjectImpactReceipt::Declaration(request));
                    meta.phase = Phase::Retiring;
                } else {
                    meta.phase = Phase::Launched;
                }
            }
            Err(error) => {
                meta.phase = Phase::Failed;
                meta.failure = Some(error.clone());
            }
        }
        result
    }
}
