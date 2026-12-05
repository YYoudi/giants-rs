//! Actual inventory/clock/RNG boundary for the ordinary partial weapon transport.
//! This does not acknowledge the canonical primary or projectile world phases.
use super::Runtime;
use giants_game::{audio_parameters::Random, mecc_pistol::Frame, object_time};

impl Runtime {
    pub(crate) fn step_controlled_weapon(
        &mut self,
        ticket: u64,
        step: u64,
        global_delta: f32,
        operation: impl FnOnce(i32, bool, &mut Random) -> Result<Frame, String>,
    ) -> Result<Frame, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("weapon ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some()
            || active.controlled_mecc_owner != Some(owner)
            || !global_delta.is_finite()
            || global_delta <= 0.
            || active.payload.signals.weapon_failure.is_some()
            || active
                .payload
                .signals
                .weapon_step
                .is_some_and(|previous| step <= previous)
        {
            return Err("weapon requires a fresh unfailed ordinary physical step".into());
        }
        active.resident_states.controlled_mecc_motion(owner, step)?;
        let selected = active.resident_states.mecc_selected_weapon(owner)?;
        let available = active
            .resident_states
            .mecc_ammunition(owner, selected)?
            .amount
            > 0;
        let fields = active
            .resident_states
            .get(owner)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("weapon source fields absent")?;
        let areas = active.payload.signals.areas.snapshot(|id| {
            active
                .resident_states
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.dispatch_context)
                .ok_or_else(|| "weapon slow-area owner absent".into())
        })?;
        let seconds = object_time::seconds(
            global_delta,
            Some(object_time::Sample {
                owner: fields.dispatch_context,
                position: fields.position,
            }),
            None,
            &areas,
        );
        // Consume this invocation before the fallible emitter: an effect or
        // emission failure must never replay RNG, contacts or inventory stores.
        active.payload.signals.weapon_step = Some(step);
        let result: Result<Frame, String> = (|| {
            let frame = operation(selected, available, &mut active.variant_random)?;
            if frame.fired {
                if !available || !matches!(selected, 1 | 5) {
                    return Err("partial weapon emitted outside admitted inventory profile".into());
                }
                active
                    .resident_states
                    .consume_mecc_selected_weapon(owner, seconds)?;
            }
            Ok(frame)
        })();
        if let Err(error) = &result {
            active.payload.signals.weapon_failure = Some(error.clone());
        }
        result
    }
}
