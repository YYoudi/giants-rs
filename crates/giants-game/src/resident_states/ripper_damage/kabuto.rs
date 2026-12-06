//! Earned Kabuto contact to the common Ripper callback. Prototype PS2
//! kabuto_attack_or_eat/ripper_shot remain unknown navigation relationships.
//! No projectile, primary history or successful missing service is supplied.
use super::*;

impl Session {
    /// Earned unparented callback with actual blood/audio/death consumers.
    /// Cold-null source-owner, independent world score and unmarked finalizer
    /// are connected. Marked-objective/other-owner providers remain required.
    #[allow(clippy::too_many_arguments)]
    pub fn damage_ripper_from_kabuto_pending(
        &mut self,
        view: crate::kabuto_attack_pending::View,
        action: crate::kabuto_hit::Action<Id, [f32; 3]>,
        routing: crate::hit_routing::Context,
        context: state23_damage::Context,
        progress: &mut crate::mission_notice::Loaded,
        random: &mut Random,
        services: &mut impl RipperDeathServices,
    ) -> Result<state23_damage::Outcome, String> {
        let current = self
            .kabuto_pending_observation(view.owner)
            .ok_or("Kabuto damage requires its earned pending sample")?;
        let actor = self.get(view.owner).ok_or("Kabuto damage source absent")?;
        let g = actor
            .kabuto_group
            .as_ref()
            .ok_or("Kabuto damage source group absent")?;
        if !current.trigger
            || current.number != view.number
            || current.target != view.target
            || current.definition_index != view.definition_index
            || action.source != view.owner
            || action.target != view.target
            || action.kind != 4
            || !context.player_is_state1
            || routing.mode == 4
            || actor.class != 1
            || actor.seed.storage.state() != 1
            || actor.seed.storage.profile() != Profile::Debug
            || !actor.acquired_construction
            || g.cleaned_up()
            || g.geometry_transition_failure().is_some()
            || g.idle_continuation_entered != Some(view.number)
            || g.held_reference_completed != Some(view.number)
            || g.animation_commit_entered == Some(view.number)
            || g.primary_tail_entered == Some(view.number)
            || g.action_policy.hit_entered == Some(view.number)
            || self.kabuto_action_target(view.owner)? != Some(view.target)
        {
            return Err("Kabuto damage contact is stale, foreign or already consumed".into());
        }
        let p = actor
            .seed
            .storage
            .data()
            .ok_or("Kabuto damage payload absent")?;
        let f = |at| f32::from_le_bytes(p[at..at + 4].try_into().unwrap());
        let point = [f(0x60), f(0x64), f(0x68)];
        let definition = g
            .cold_animation_cache
            .as_ref()
            .and_then(|cache| cache.entries().get(current.definition_index))
            .ok_or("Kabuto damage source definition absent")?;
        let strength = crate::kabuto_attack_pending::strength(definition.definition.flags)?;
        let expected = f(match strength {
            crate::kabuto_attack_pending::Strength::Base => 0x1dc,
            crate::kabuto_attack_pending::Strength::Alternate => 0x1e0,
        });
        if action.amount.to_bits() != expected.to_bits()
            || action.point.map(|v| v.map(f32::to_bits)) != Some(point.map(f32::to_bits))
        {
            return Err(
                "Kabuto damage differs from its retained definition source strength/point".into(),
            );
        }
        self.check_ripper_damage_available(view.target)?;
        let initial = self.state23_snapshot(view.target)?;
        if initial.parent.is_some()
            || initial.flags & 0x8000 != 0
            || self.hit_route(view.target, action.kind, routing)?
                != (crate::hit_routing::Route::Dispatch {
                    target: view.target,
                    kind: 4,
                })
        {
            return Err(
                "Kabuto damage requires its actual live unforwarded Ripper recipient".into(),
            );
        }
        state23_damage::validate(&initial, action.amount, context)?;
        if initial.damage >= initial.limit {
            return Err("Kabuto damage requires a living current recipient".into());
        }
        if f64::from(initial.damage) + f64::from(action.amount) >= f64::from(initial.limit) {
            services.check(self, &initial)?;
        }
        // Consume once before any callback services. All completed callback
        // prefixes survive failure; neither the helper nor caller may retry.
        self.residents
            .get_mut(&view.owner.serial)
            .unwrap()
            .kabuto_group
            .as_mut()
            .unwrap()
            .action_policy
            .hit_entered = Some(view.number);
        let outcome = self.damage_state23(
            view.target,
            action.amount,
            Some(view.owner),
            context,
            random,
            services,
        )?;
        let current = self
            .kabuto_pending_observation(view.owner)
            .ok_or("Kabuto damage callback removed its source scope")?;
        if current.number != view.number
            || current.target != view.target
            || self
                .kabuto_group(view.owner)
                .unwrap()
                .action_policy
                .hit_entered
                != Some(view.number)
        {
            return Err("Kabuto damage callback ended outside its source scope".into());
        }
        let final_state = self.state23_snapshot(view.target)?;
        if final_state.damage >= final_state.limit || final_state.flags & 0x8000 != 0 {
            self.refresh_actor_environment_geometry(view.target)?;
            if !self.get(view.owner).unwrap().kabuto_hit_owner_cleared {
                return Err(
                    "Kabuto lethal wrapper requires its actual source-owner relation".into(),
                );
            }
            // Kind4 skips projectile-kind0 source cleanup. The world score is
            // independent from mission objectives; consume the actual actor's
            // current one-shot word only after its real score owner exists.
            let fields = self
                .residents
                .get_mut(&view.target.serial)
                .unwrap()
                .construction_fields
                .as_mut()
                .unwrap();
            if fields.object_flags & 0x400 != 0 {
                progress.credit_hit(fields.configuration[13]);
                fields.configuration[13] = 0;
            }
            println!(
                "mission_kabuto_ripper_callback_completed source={:?} target={:?} amount={} damage={} limit={} mode={} outcome={outcome:?} hit_score={} objective_counter={} phase=before_objective_finalizer",
                view.owner,
                view.target,
                action.amount,
                final_state.damage,
                final_state.limit,
                final_state.mode,
                progress.hit_score(),
                progress.counter
            );
        }
        let fields = self
            .get(view.target)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        // The acquired finalizer returns on the actual unmarked response word
        // before reading mission timers/notice storage. A marked target still
        // needs those real providers; never credit it via the hit score.
        if fields.response_flags & 15 == 2
            && (final_state.damage >= final_state.limit || final_state.flags & 0x8000 != 0)
        {
            return Err(
                "Kabuto marked-target objective finalizer requires its live context".into(),
            );
        }
        Ok(outcome)
    }
}
