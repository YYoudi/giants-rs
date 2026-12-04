//! Bounded offline cold-controller death callback. Prototype PS2
//! `mecc_death_logic__FP6OBJECT` is an unknown navigation relationship.
//! Hot relationships, network ownership and large pointed impacts remain
//! required continuations, rather than successful default consumers.
use super::*;
#[cfg(test)]
mod tests;

#[derive(Debug)]
pub(super) struct Attempt {
    // Historical attribution after the immediate controller response, not a
    // live incoming actor reference or permission to replay the source callback.
    source: Id,
    step: u64,
    complete: bool,
    failure_ready: bool,
}

impl Session {
    pub(crate) fn controlled_mecc_death_failure_pending(&self, target: Id, step: u64) -> bool {
        self.get(target)
            .and_then(|a| a.mecc_death.as_ref())
            .is_some_and(|a| a.step == step && a.failure_ready && !a.complete)
    }
    pub fn controlled_mecc_death(&self, target: Id) -> Option<(Id, u64, bool)> {
        let death = self.get(target)?.mecc_death.as_ref()?;
        Some((death.source, death.step, death.complete))
    }

    pub(super) fn preflight_controlled_mecc_death(
        &self,
        target: Id,
        step: u64,
        kind: u32,
        amount: f32,
        point: Option<[f32; 3]>,
    ) -> Result<(), String> {
        self.controlled_mecc_motion(target, step)?;
        self.mecc_health(target)?;
        let actor = self.get(target).ok_or("death target absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("death fields absent")?;
        let data = actor.seed.storage.data().ok_or("death payload absent")?;
        let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
        if actor.class != 2
            || actor.seed.storage.profile() != Profile::Debug
            || actor.mecc_physics_present
            || !actor.mecc_hit_relations_cleared
            || actor
                .mecc_special
                .is_none_or(|s| !s.controlled || !s.player_fields)
            || actor.mecc_death.is_some()
            || !matches!(kind, 0 | 2 | 3)
            || !amount.is_finite()
            || amount < 0.
        {
            return Err("death requires its fresh owned offline cold Mecc callback".into());
        }
        if fields.control_flags & 0x20 != 0
            || actor.mecc_jet.is_some()
            || actor.wield_binding.is_some()
            || actor.mecc_damage_smoke.binding.is_some()
            || word(0xdc) != 0
            || word(0x11c) != 0
            || word(0x190) != u32::MAX
        {
            return Err("Mecc death requires active-mode, direct-audio, linked-effect or selected-child consumers".into());
        }
        if fields.object_flags & 0x80000 != 0 && point.is_some() && amount >= 80. {
            return Err("Mecc death requires its pointed large-impact direction consumer".into());
        }
        Ok(())
    }

    pub(super) fn complete_controlled_mecc_death(
        &mut self,
        target: Id,
        source: Id,
        step: u64,
        delay: f32,
        random: &mut crate::audio_parameters::Random,
        services: &mut impl mecc_enemy_hit::Services,
    ) -> Result<(), String> {
        let health = self.mecc_health(target)?;
        if self.get(target).unwrap().mecc_death.is_some()
            || health.alive()
            || !health.damage.is_finite()
            || !delay.is_finite()
        {
            return Err(
                "death callback requires its committed uncapped lethal health and source delay"
                    .into(),
            );
        }
        self.residents.get_mut(&target.serial).unwrap().mecc_death = Some(Attempt {
            source,
            step,
            complete: false,
            failure_ready: false,
        });
        services.stop_voice(self, target, 0x5a5)?;
        {
            let data = self
                .residents
                .get_mut(&target.serial)
                .unwrap()
                .seed
                .storage
                .data_mut()
                .unwrap();
            for at in [0x1d8, 0x124, 0x120, 0x118] {
                data[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
            }
            data[0x114..0x118].copy_from_slice(&delay.to_le_bytes());
        }
        self.residents
            .get_mut(&target.serial)
            .unwrap()
            .mecc_death
            .as_mut()
            .unwrap()
            .failure_ready = true;
        services.death_failure(self, target, step)?;
        services.voice(self, target, 0x5e2)?;
        let choice = (random.next_15() * 100) >> 15;
        services.voice(self, target, 0x697 + choice / 20)?;
        for cue in 0x693..=0x696 {
            services.stop_voice(self, target, cue)?;
        }
        let actor = self.residents.get_mut(&target.serial).unwrap();
        let at = if crate::mecc_death::fragmented_damage(health.damage, health.limit)? {
            0x10c
        } else {
            0x108
        };
        actor.seed.storage.data_mut().unwrap()[at..at + 4].copy_from_slice(&1u32.to_le_bytes());
        // The acquired cold selector is -1: both original child lookups return
        // absent. A selected/hot child was refused before any callback work.
        actor.construction_fields.as_mut().unwrap().control_flags &= !0x40040;
        actor.mecc_death.as_mut().unwrap().complete = true;
        Ok(())
    }
}
