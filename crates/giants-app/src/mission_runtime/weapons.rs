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
                if !available || !matches!(selected, 1 | 3 | 5) {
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

impl Runtime {
    pub(crate) fn rpg_effect(
        &mut self,
        ticket: u64,
        state: &mut crate::mecc_dev_scene::State,
        code: Option<u32>,
        point: [f32; 3],
    ) -> Result<Vec<crate::mission_audio::Event>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("RPG effect ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some() || active.controlled_mecc_owner != Some(owner) {
            return Err("RPG FX requires its ordinary source owner".into());
        }
        let definition = state
            .mission_pistol
            .as_ref()
            .and_then(|p| p.declared_projectile(6))
            .ok_or("RPG declaration absent")?;
        let name = if let Some(code) = code {
            giants_game::projectile_effect_requests::message(
                definition,
                definition.flags,
                code,
                point,
            )
            .map_err(str::to_owned)?
            .map(|r| r.name)
        } else {
            definition.effects[3].as_deref()
        }
        .map(str::to_owned);
        let Some(name) = name else {
            return Ok(vec![]);
        };
        let frame = if code.is_none() {
            if active.resident_states.mecc_selected_weapon(owner)? != 3 {
                return Err("RPG muzzle effect without selected RPG".into());
            }
            Some(state.rpg_nozzle_frame()?)
        } else {
            None
        };
        let point = frame.map_or(point, |m| [m.values[3], m.values[7], m.values[11]]);
        let camera = state.subjective_inputs().0.position;
        state.buildings.weapon_effect(
            ticket,
            &name,
            point,
            frame,
            camera,
            &active.resident_states,
            &mut active.variant_random,
        )
    }
}

impl Runtime {
    /// Supplied directional edges use the canonical inventory. This bridge
    /// preserves forward-before-backward and actual source feedback requests;
    /// it does not acknowledge the whole native input/primary/wield phases.
    pub(crate) fn cycle_controlled_weapon(
        &mut self,
        ticket: u64,
        step: u64,
        requested: [bool; 2],
    ) -> Result<Vec<crate::mission_audio::Event>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("weapon command ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some()
            || active.controlled_mecc_owner != Some(owner)
            || active.payload.signals.weapon_failure.is_some()
            || active
                .payload
                .signals
                .weapon_command_step
                .is_some_and(|old| step <= old)
        {
            return Err("weapon commands require a fresh unfailed ordinary physical step".into());
        }
        active.resident_states.controlled_mecc_motion(owner, step)?;
        active.payload.signals.weapon_command_step = Some(step);
        let result: Result<Vec<crate::mission_audio::Event>, String> = (|| {
            use crate::mission_audio::Event;
            use giants_game::mecc_weapon_inventory::Direction;
            let mut events = Vec::new();
            // The original primary handles these two source bits independently.
            for (requested, direction) in requested
                .into_iter()
                .zip([Direction::Forward, Direction::Backward])
            {
                if !requested {
                    continue;
                }
                if let Some(cycle) = active.resident_states.cycle_mecc_weapon(owner, direction)? {
                    events.push(Event::StopActorSound {
                        owner,
                        sound: 0x5a5,
                    });
                    if let Some(sound) = cycle.sound {
                        events.push(Event::ActorSound {
                            owner,
                            sound,
                            kind: giants_game::actor_sound::Kind::Attachment,
                        });
                    }
                    println!(
                        "mission_weapon_cycle ticket={ticket} step={step} direction={direction:?} slot={} icon={} moved={} source_inventory=true native_primary_acknowledged=false",
                        cycle.slots.selected, cycle.icon, cycle.moved
                    );
                }
            }
            Ok(events)
        })();
        if let Err(error) = &result {
            active.payload.signals.weapon_failure = Some(error.clone());
        }
        result
    }
}
