//! Actual pending-contact effects and acquired common Ripper hit-wrapper route.
//! Prototype PS2 kabuto_attack_or_eat remains an unknown attribution. Descriptor
//! lookup in this PC profile is not an audible positional sound operation.
use super::{Id, Policy, Session};
use giants_game::{kabuto_attack_pending::View, kabuto_hit as hit};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Point {
    Hit,
    Origin,
}
struct Current<'a, 'b, 'c> {
    policy: &'a mut Policy<'b, 'c>,
    session: &'a mut Session,
    view: View,
}
impl Current<'_, '_, '_> {
    fn validate(&self) -> Result<(), String> {
        self.policy.services.check(self.session, self.view.owner)?;
        let current = self
            .session
            .kabuto_pending_observation(self.view.owner)
            .ok_or("Kabuto hit current sample absent")?;
        if !current.trigger
            || current.number != self.view.number
            || current.target != self.view.target
            || current.definition_index != self.view.definition_index
            || self.session.kabuto_action_target(self.view.owner)? != Some(current.target)
            || self.session.get(current.target).is_none()
        {
            return Err("Kabuto hit sample is stale, foreign or already consumed".into());
        }
        Ok(())
    }
    fn scalar(&self, actor: Id, at: usize) -> Result<f32, String> {
        self.validate()?;
        let payload = self
            .session
            .get(actor)
            .and_then(|a| a.seed.storage.data())
            .ok_or("Kabuto hit scalar owner absent")?;
        let bytes = payload
            .get(at..at + 4)
            .ok_or("Kabuto hit scalar outside owned payload")?;
        Ok(f32::from_le_bytes(bytes.try_into().unwrap()))
    }
}
impl hit::World<Id, Point> for Current<'_, '_, '_> {
    fn state(&mut self, actor: Id) -> Result<u32, String> {
        self.validate()?;
        Ok(u32::from(
            self.session
                .get(actor)
                .ok_or("Kabuto hit actor retired")?
                .seed
                .storage
                .state(),
        ))
    }
    fn parent(&mut self, _: Id) -> Result<Option<Id>, String> {
        Err("Kabuto parent-qualified hit source not connected".into())
    }
    fn class(&mut self, actor: Id) -> Result<i32, String> {
        self.validate()?;
        Ok(self
            .session
            .get(actor)
            .ok_or("Kabuto hit target retired")?
            .class)
    }
    fn size(&mut self, actor: Id) -> Result<f32, String> {
        self.scalar(actor, 0x15c)
    }
    fn notice(&mut self, _: hit::Notice) -> Result<(), String> {
        Err("Kabuto size/protected-target notice consumer not connected".into())
    }
    fn notification_eligible(&mut self, actor: Id) -> Result<bool, String> {
        giants_game::kabuto_animation_commit::World::network(
            self.policy.services,
            self.session,
            actor,
        )?
        .eligible()
        .map_err(str::to_owned)
    }
    fn notify(&mut self, _: Id, _: hit::Input<Id, Point>) -> Result<(), String> {
        Err("Kabuto offline hit attempted network transport".into())
    }
    fn impact_factor(&mut self, actor: Id) -> Result<f32, String> {
        self.scalar(actor, 0x1d0)
    }
    fn point(&mut self, point: Point) -> Result<[f32; 3], String> {
        self.validate()?;
        match point {
            Point::Hit => Ok([
                self.scalar(self.view.owner, 0x60)?,
                self.scalar(self.view.owner, 0x64)?,
                self.scalar(self.view.owner, 0x68)?,
            ]),
            Point::Origin => self
                .session
                .get(self.view.owner)
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.position)
                .ok_or("Kabuto hit origin absent".into()),
        }
    }
    fn jitter(&mut self) -> Result<f64, String> {
        self.validate()?;
        // The acquired fixed interval has exactly representable results. Keep
        // its wide return until the caller's coordinate addition and f32 spill.
        Ok((f64::from(self.policy.random.next_15()) * 20.) * f64::from(1f32 / 32768.) - 10.)
    }
    fn impact(&mut self, point: [f32; 3], factor: f32) -> Result<(), String> {
        self.validate()?;
        giants_game::kabuto_action_policy::Services::recovery_impact(
            self.policy,
            self.session,
            self.view.owner,
            point,
            factor,
        )
    }
    fn material_lookup(&mut self, target: Id, _: Point) -> Result<(), String> {
        self.validate()?;
        let fields = self
            .session
            .get(target)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("Kabuto hit material owner absent")?;
        let material = (fields.configuration[25] >> 8) as u8;
        if matches!(material, 1..=4) {
            // All four acquired table entries are nonnegative. The downstream
            // pure descriptor lookup's result is discarded, with no playback,
            // point/scalar use, callback or additional RNG in this PC profile.
            for _ in 0..6 {
                self.policy.random.next_15();
            }
        }
        Ok(())
    }
    fn authoritative(&mut self, actor: Id) -> Result<bool, String> {
        self.validate()?;
        if actor != self.view.owner {
            return Err("Kabuto hit authority source changed".into());
        }
        // This driver is the actual offline runtime; no multiplayer connection
        // is supplied or inferred from the source actor's existence.
        Ok(true)
    }
    fn action(&mut self, action: hit::Action<Id, Point>) -> Result<(), String> {
        self.validate()?;
        if action.source != self.view.owner
            || action.target != self.view.target
            || action.point != Some(Point::Hit)
        {
            return Err("Kabuto hit request differs from its earned current contact".into());
        }
        let context = *self.policy.hit_context.as_ref().map_err(Clone::clone)?;
        match self
            .session
            .hit_route(action.target, action.kind, context)?
        {
            giants_game::hit_routing::Route::Suppressed => Ok(()),
            giants_game::hit_routing::Route::Dispatch { target, kind }
                if target == action.target
                    && kind == 4
                    && self.session.get(target).is_some_and(|a| {
                        matches!(a.class, 73 | 230) && a.seed.storage.state() == 23
                    }) =>
            {
                let point = action.point.map(|p| self.point(p)).transpose()?;
                (self.policy.services.receiver)(
                    self.session,
                    self.view,
                    hit::Action {
                        kind: action.kind,
                        amount: action.amount,
                        target: action.target,
                        source: action.source,
                        point,
                    },
                    context,
                    self.policy.random,
                )
            }
            _ => Err("Kabuto hit requires its remaining forwarded or recipient services".into()),
        }
    }
}
pub(super) fn pending(
    policy: &mut Policy<'_, '_>,
    session: &mut Session,
    view: View,
) -> Result<(), String> {
    let mut world = Current {
        policy,
        session,
        view,
    };
    world.validate()?;
    let entry = world
        .session
        .kabuto_group(view.owner)
        .and_then(|g| g.cold_animation_cache.as_ref())
        .and_then(|cache| cache.entries().get(view.definition_index))
        .ok_or("Kabuto hit source definition absent")?;
    let strength = giants_game::kabuto_attack_pending::strength(entry.definition.flags)?;
    let input = hit::Input {
        source: view.owner,
        target: Some(view.target),
        point: Some(Point::Hit),
        origin: Point::Origin,
        amount: world.scalar(
            view.owner,
            match strength {
                giants_game::kabuto_attack_pending::Strength::Base => 0x1dc,
                giants_game::kabuto_attack_pending::Strength::Alternate => 0x1e0,
            },
        )?,
        flags: 0,
    };
    hit::apply(input, &mut world)?;
    Ok(())
}
