//! Ordinary bounded dead-Mecc failure continuation. Prototype PS2
//! `mission_fail__Fv` and `mission_init__FPc` are unknown navigation routes;
//! their signatures remain unassigned. PC/source owners remain
//! authoritative. This is not the complete native dead primary or retry body.
use super::*;

impl Runtime {
    /// Portable preview input guard over an actual completed death. This is
    /// not a native pause/quit reconstruction or an availability acknowledgment.
    pub(crate) fn awaiting_mecc_failure_menu(&self, ticket: u64) -> bool {
        if self.normal_failure_refused == Some(ticket) {
            return false;
        }
        self.active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .is_some_and(|a| {
                a.player_owner().ok().is_some_and(|owner| {
                    a.controlled_mecc_owner == Some(owner)
                        && a.resident_states
                            .controlled_mecc_death(owner)
                            .is_some_and(|(_, _, complete)| complete)
                })
            })
    }
    fn poll_failure_menu(
        &mut self,
        ticket: u64,
    ) -> Result<Option<giants_game::mission_selection::LoadRequest>, String> {
        let Some(active) = self.active.as_ref().filter(|a| a.ticket == ticket) else {
            return Ok(None);
        };
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some()
            || active.controlled_mecc_owner != Some(owner)
            || !active
                .resident_states
                .controlled_mecc_death(owner)
                .is_some_and(|(_, _, complete)| complete)
        {
            return Ok(None);
        }
        if active.resident_states.mecc_health(owner)?.alive() {
            return Err("failure continuation has a living death-callback owner".into());
        }
        self.bind_normal_combat_globals(ticket)?;
        let active = self.active.as_ref().unwrap();
        let campaign = active
            .campaign
            .as_ref()
            .ok_or("failure objective owner absent")?
            .as_ref()
            .map_err(Clone::clone)?;
        let (sample, clock) = active
            .payload
            .signals
            .current()
            .ok_or("failure requires the actual shared frame sample")?;
        if self.normal_failure_sample == Some((ticket, sample)) {
            return Ok(None);
        }
        let packet = &active.payload.packet;
        let record = packet
            .world
            .as_ref()
            .ok_or("failure source world absent")?
            .scenarios
            .get(campaign.program.scenario_index)
            .ok_or("failure source scenario absent")?;
        if packet.scenario_index != Some(campaign.program.scenario_index)
            || record.name != packet.request.mission_name
            || record.parameter as i32 != campaign.program.required
        {
            return Err("failure count differs from the declared scenario owner".into());
        }
        // The acquired constructor and post-loader prefix bind this source
        // parameter to the native required count. The existing acquired
        // objective producers own counter increments; transport.completed is
        // deliberately never used as a native completion field.
        self.normal_failure_sample = Some((ticket, sample));
        let outcome = self
            .normal_combat_globals
            .as_mut()
            .ok_or("failure process owner absent")?
            .request_failure(
                ticket,
                campaign.progress.counter as i32,
                campaign.program.required,
                clock.seconds,
            )?;
        Ok(
            (outcome == giants_game::mission_failure::Outcome::FailureMenuRequired)
                .then(|| packet.request.clone()),
        )
    }
}

pub(super) fn update(mut runtime: ResMut<Runtime>, mut scene: ResMut<Scene>) {
    let ticket = scene.flow.ticket;
    if scene.flow.phase != Phase::Gameplay || runtime.normal_failure_refused == Some(ticket) {
        return;
    }
    let result = (|| {
        if let Some(request) = runtime.poll_failure_menu(ticket)? {
            scene.present_failure_menu(ticket, &request)?;
            // This reset belongs to the actual sourced menu activation above,
            // never to an absent consumer, ordinary cancel or new Session.
            runtime
                .normal_combat_globals
                .as_mut()
                .ok_or("failure process lost")?
                .activate_failure_menu(ticket)?;
            println!(
                "mission_player_failure_menu ticket={ticket} source_counter=true shared_clock=true actual_menu_active=true"
            );
        }
        Ok::<_, String>(())
    })();
    if let Err(error) = result {
        runtime.normal_failure_refused = Some(ticket);
        error!("mission_player_failure_refused ticket={ticket} error={error}");
    }
}
