use super::*;
use crate::{kabuto_action_policy as policy, kabuto_action_select as select};
impl Session {
    pub(crate) fn captured_kabuto_action_policy(
        &self,
        owner: Id,
        resources: &Resources,
        number: u64,
    ) -> Result<policy::View, String> {
        self.captured_kabuto_action_charge(owner, resources, number)?;
        let p = &self.kabuto_group(owner).unwrap().action_policy;
        if p.running || p.completed != Some(number) {
            return Err("Kabuto action policy is not completed on this owner/frame".into());
        }
        p.view
            .ok_or_else(|| "Kabuto action policy view absent".into())
    }
    pub(crate) fn advance_kabuto_action_policy(
        &mut self,
        owner: Id,
        resources: &Resources,
        globals: &giants_formats::global_data::GlobalData,
        number: u64,
        world: &mut impl policy::Services,
    ) -> Result<policy::View, String> {
        let charge = self.captured_kabuto_action_charge(owner, resources, number)?;
        let g = self.kabuto_group(owner).unwrap();
        if g.action_policy.entered == Some(number)
            || g.action_select_entered == Some(number)
            || g.action_gate_completed == Some(number)
            || g.held_reference_entered == Some(number)
            || g.animation_commit_entered == Some(number)
            || g.primary_tail_entered == Some(number)
        {
            return Err("Kabuto action policy requires unconsumed ordered caller work".into());
        }
        let decision = g
            .resource_phase_view
            .and_then(|v| v.resources)
            .ok_or("Kabuto action policy retained decision absent")?;
        let input = match charge.next {
            crate::kabuto_action_charge::Next::CheckSelection => None,
            next => Some(policy::Input {
                entry: match next {
                    crate::kabuto_action_charge::Next::FlaggedPolicy => {
                        policy::Entry::FlaggedPolicy
                    }
                    crate::kabuto_action_charge::Next::AnimationPolicy => {
                        policy::Entry::AnimationPolicy
                    }
                    _ => unreachable!(),
                },
                entry_flags: charge.entry_flags,
                previous_clip: decision.slot,
                previous_definition: decision.previous_selection as i32,
                wrapped: decision.wrapped,
            }),
        };
        let mut caller = charge.caller;
        let p = &mut self
            .residents
            .get_mut(&owner.serial)
            .unwrap()
            .kabuto_group
            .as_mut()
            .unwrap()
            .action_policy;
        p.entered = Some(number);
        p.running = true;
        p.range = None;
        p.pending = None;
        p.caller = Some(caller);
        let result = match input {
            Some(input) => policy::advance(
                &mut caller,
                input,
                &mut Adapter {
                    session: self,
                    owner,
                    resources,
                    globals,
                    number,
                    world,
                },
            ),
            None => Ok(policy::Next::Selection(select::Next::CheckSelection)),
        }
        .and_then(|next| {
            if let policy::Next::Required(required) = next {
                Err(format!(
                    "Kabuto action policy requires acquired {required:?} continuation"
                ))
            } else {
                Ok(policy::View {
                    owner,
                    number,
                    input,
                    caller,
                    next,
                })
            }
        });
        if let Some(g) = self
            .residents
            .get_mut(&owner.serial)
            .and_then(|a| a.kabuto_group.as_mut())
            .filter(|g| {
                g.owner == owner
                    && g.action_policy.entered == Some(number)
                    && Arc::ptr_eq(&g.declared_class, &resources.specification)
            })
        {
            g.action_policy.running = false;
            g.action_policy.caller = Some(caller);
            match &result {
                Ok(view) => {
                    g.action_policy.completed = Some(number);
                    g.action_policy.view = Some(*view);
                }
                Err(error) => {
                    g.geometry_transition_failure
                        .get_or_insert_with(|| error.clone());
                }
            }
        }
        result?;
        self.captured_kabuto_action_policy(owner, resources, number)
    }
    pub(crate) fn select_kabuto_admitted_actions(
        &mut self,
        owner: Id,
        resources: &Resources,
        number: u64,
        world: &mut impl select::Services,
    ) -> Result<select::Next, String> {
        let view = self.captured_kabuto_action_policy(owner, resources, number)?;
        if view.next != policy::Next::Locomotion {
            return Err("Kabuto action policy requires its directed selection consumer".into());
        }
        let mut caller = view.caller;
        self.select_kabuto_actions(owner, resources, number, &mut caller, world)
    }
    pub(crate) fn resolve_kabuto_action_policy(
        &mut self,
        owner: Id,
        resources: &Resources,
        number: u64,
    ) -> Result<select::Continuation, String> {
        let view = self.captured_kabuto_action_policy(owner, resources, number)?;
        let policy::Next::Selection(next) = view.next else {
            return Err("Kabuto policy requires locomotion selection before its gate".into());
        };
        let g = self.kabuto_group(owner).unwrap();
        if g.action_select_entered == Some(number)
            || g.action_gate_completed == Some(number)
            || g.animation_commit_entered == Some(number)
            || g.primary_tail_entered == Some(number)
        {
            return Err("Kabuto directed selection gate already consumed or out of order".into());
        }
        let earlier_slot = g
            .resource_phase_view
            .and_then(|v| v.resources)
            .ok_or("Kabuto policy resource slot absent")?
            .slot;
        let mut caller = view.caller;
        let result = select::resolve(&mut caller, next, earlier_slot);
        let g = self
            .residents
            .get_mut(&owner.serial)
            .unwrap()
            .kabuto_group
            .as_mut()
            .unwrap();
        g.action_select_scratch = Some(caller);
        g.action_gate_completed = Some(number);
        g.action_gate_next = Some(result);
        // No action_select_completed store: the native directed route skipped it.
        Ok(result)
    }
}
struct Adapter<'a, W> {
    session: &'a mut Session,
    owner: Id,
    resources: &'a Resources,
    globals: &'a giants_formats::global_data::GlobalData,
    number: u64,
    world: &'a mut W,
}
impl<W: policy::Services> Adapter<'_, W> {
    fn check(&self) -> Result<(), String> {
        self.session
            .check_kabuto_reference_owner(self.owner, self.resources, self.number)?;
        let g = self.session.kabuto_group(self.owner).unwrap();
        if !g.action_policy.running
            || g.action_policy.entered != Some(self.number)
            || g.charge.completed != Some(self.number)
            || g.physics.is_none()
        {
            return Err("Kabuto action policy owner/phase changed during a provider".into());
        }
        Ok(())
    }
    fn word(&self, at: usize) -> Result<u32, String> {
        self.check()?;
        let p = self
            .session
            .get(self.owner)
            .unwrap()
            .seed
            .storage
            .data()
            .unwrap();
        Ok(u32::from_le_bytes(p[at..at + 4].try_into().unwrap()))
    }
}
impl<W: policy::Services> policy::World for Adapter<'_, W> {
    fn flagged_action(
        &mut self,
        bit: u32,
        input: policy::Input,
        scratch: &mut select::Scratch,
    ) -> Result<Option<policy::Next>, String> {
        self.check()?;
        let required = policy::Next::Required(if bit == 8 {
            policy::Required::Flag8
        } else {
            policy::Required::Flag2
        });
        self.session
            .residents
            .get_mut(&self.owner.serial)
            .unwrap()
            .seed
            .storage
            .data_mut()
            .unwrap()[4..8]
            .copy_from_slice(&10f32.to_le_bytes());
        // Nonzero relationship words need their distinct acquired consumers.
        // Do not reinterpret a native pointer word as an owned identity.
        if self.word(0xc)? != 0
            || self
                .session
                .kabuto_reference_state(self.owner)?
                .reference
                .is_some()
            || (bit == 2 && self.word(8)? != 0)
        {
            return Ok(Some(required));
        }
        let mask = if bit == 8 { 0x14f0 } else { 0x80f };
        if input.previous_definition >= 0 {
            let cache = self
                .session
                .kabuto_group(self.owner)
                .unwrap()
                .cold_animation_cache
                .as_ref()
                .ok_or("Kabuto flagged policy cold definitions absent")?;
            if !Arc::ptr_eq(cache.specification(), &self.resources.specification) {
                return Err("Kabuto flagged policy definition owner differs".into());
            }
            let definition = &cache
                .entries()
                .get(input.previous_definition as usize)
                .ok_or("Kabuto flagged policy definition absent")?
                .definition;
            if definition.flags & mask != 0 {
                return Ok(None);
            }
        }
        // The acquired flagged caller consumes the raw query identity. Its
        // separate visual acceptance filter must not suppress attack eligibility.
        let target = self.session.kabuto_query_target_state(self.owner)?.raw;
        let eligible =
            self.session
                .kabuto_target_status(self.owner, target, if bit == 8 { 2 } else { 1 })?;
        self.check()?;
        if eligible && bit == 8 {
            let signal = f32::from_bits(self.word(0x130)?);
            let flags = self.word(0)?;
            // This distinct relationship still has no nonempty typed producer.
            if signal <= 0. && flags & 0x40 != 0 && self.word(8)? != 0 {
                return Ok(Some(required));
            }
            let mask = crate::kabuto_attack_range::flag8_mask(signal, flags, false, || {
                self.world.attack_random(self.session, self.owner)
            })?;
            self.check()?;
            let world = &mut self.world;
            let selection = self.session.select_kabuto_attack_range(
                self.owner,
                self.resources,
                self.number,
                mask,
                |session, target| world.attack_bounds(session, target),
            )?;
            self.check()?;
            self.session
                .residents
                .get_mut(&self.owner.serial)
                .unwrap()
                .kabuto_group
                .as_mut()
                .unwrap()
                .action_policy
                .range = Some(policy::RangeView {
                owner: self.owner,
                number: self.number,
                target: target.unwrap(),
                mask,
                selection,
                decision: None,
            });
            let Some(selection) = selection else {
                // The native unmatched selector leaves its score uninitialized.
                return Ok(Some(policy::Next::Required(
                    policy::Required::Flag8RangeDecision,
                )));
            };
            let limit = f32::from_bits(self.word(0x198)?);
            let dimensions = self
                .world
                .attack_local_bounds(self.session, target.unwrap())?;
            self.check()?;
            let decision = crate::kabuto_attack_range::flag8_decision(
                dimensions,
                limit,
                selection.squared_distance,
                i32::try_from(selection.index)
                    .map_err(|_| "Kabuto attack index outside acquired profile")?,
                mask,
                self.word(0)?,
            )?;
            self.session
                .residents
                .get_mut(&self.owner.serial)
                .unwrap()
                .kabuto_group
                .as_mut()
                .unwrap()
                .action_policy
                .range
                .as_mut()
                .unwrap()
                .decision = Some(decision);
            if decision.flags != self.word(0)? {
                self.set_flags(decision.flags)?;
            }
            let Some(maximum) = decision.maximum_squared else {
                return Ok(None);
            };
            let slot = self
                .session
                .kabuto_group(self.owner)
                .unwrap()
                .cold_animation_cache
                .as_ref()
                .unwrap()
                .entries()
                .get(selection.index)
                .ok_or("Kabuto selected attack row absent")?
                .definition
                .animation;
            let actor = self.session.residents.get_mut(&self.owner.serial).unwrap();
            let payload = actor.seed.storage.data_mut().unwrap();
            payload[0x7c..0x80].copy_from_slice(&maximum.to_le_bytes());
            payload[0x5c..0x60].copy_from_slice(&0u32.to_le_bytes());
            actor.kabuto_group.as_mut().unwrap().charge.target = target;
            payload[0x78..0x7c].copy_from_slice(&(-1f32).to_le_bytes());
            scratch.definition = selection.index as u32;
            scratch.behavior = 6;
            scratch.slot = u32::from(slot);
            return Ok(Some(policy::Next::Selection(select::Next::CheckSelection)));
        }
        // Other positive action families still require their acquired consumers.
        Ok(eligible.then_some(required))
    }
    fn position(&self) -> Result<[f32; 3], String> {
        self.check()?;
        Ok(self
            .session
            .get(self.owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position)
    }
    fn movement_controls(&self) -> Result<[i8; 2], String> {
        self.check()?;
        let commands = self
            .session
            .kabuto_group(self.owner)
            .unwrap()
            .motion
            .commands;
        Ok([commands[2] as i8, commands[3] as i8])
    }
    fn recovery_impact(&mut self, position: [f32; 3], amount: f32) -> Result<(), String> {
        self.check()?;
        let result = self
            .world
            .recovery_impact(self.session, self.owner, position, amount);
        self.check()?;
        result
    }
    fn notify_recovery(&mut self, packet: &mut u32) -> Result<(), String> {
        self.check()?;
        let result = self.world.notify_recovery(self.session, self.owner, packet);
        self.check()?;
        result
    }
    fn flags(&self) -> Result<u32, String> {
        self.word(0)
    }
    fn set_flags(&mut self, flags: u32) -> Result<(), String> {
        self.check()?;
        let a = self.session.residents.get_mut(&self.owner.serial).unwrap();
        let p = a.seed.storage.data_mut().unwrap();
        p[..4].copy_from_slice(&flags.to_le_bytes());
        a.kabuto_group.as_mut().unwrap().physics =
            Some(crate::kabuto_physics::Physics::from_owned_payload(p));
        Ok(())
    }
    fn scalar(&self, f: policy::Scalar) -> Result<f32, String> {
        self.check()?;
        let a = self.session.get(self.owner).unwrap();
        let g = a.kabuto_group.as_ref().unwrap();
        match f {
            policy::Scalar::VerticalVelocity => Ok(g.motion.velocity[2]),
            policy::Scalar::PreviousVerticalVelocity => Ok(g.motion.previous_velocity[2]),
            policy::Scalar::ImpactFactor => self.word(0x1d0).map(f32::from_bits),
            policy::Scalar::LandingThresholdA => {
                self.globals.scalar(0x6f0).map_err(|e| e.to_string())
            }
            policy::Scalar::LandingThresholdB => {
                self.globals.scalar(0x6f4).map_err(|e| e.to_string())
            }
            policy::Scalar::Height => Ok(a.construction_fields.as_ref().unwrap().position[2]),
            policy::Scalar::Floor => Ok(g.contact.floor),
            policy::Scalar::VelocityThreshold => {
                self.globals.scalar(0x6ec).map_err(|e| e.to_string())
            }
            policy::Scalar::LowerVelocityThreshold => {
                self.globals.scalar(0x6e8).map_err(|e| e.to_string())
            }
            policy::Scalar::SignalA => self.word(0x318).map(f32::from_bits),
            policy::Scalar::SignalB => self.word(0x31c).map(f32::from_bits),
        }
    }
    fn physics_flags(&self) -> Result<u32, String> {
        self.word(0xe4)
    }
    fn buttons(&self) -> Result<u32, String> {
        self.check()?;
        Ok(u32::from_le_bytes(
            self.session
                .kabuto_group(self.owner)
                .unwrap()
                .motion
                .commands[4..8]
                .try_into()
                .unwrap(),
        ))
    }
    fn checkpoint(&mut self, caller: select::Scratch) -> Result<(), String> {
        self.check()?;
        self.session
            .residents
            .get_mut(&self.owner.serial)
            .unwrap()
            .kabuto_group
            .as_mut()
            .unwrap()
            .action_policy
            .caller = Some(caller);
        Ok(())
    }
    fn sound(&mut self, kind: select::Sound, id: u32) -> Result<(), String> {
        self.check()?;
        let result = self.world.sound(self.session, self.owner, kind, id);
        result.and(self.check())
    }
    fn notifications(&mut self) -> Result<bool, String> {
        self.check()?;
        let n = self.world.network(self.session, self.owner)?;
        if n.owner_word
            != self
                .session
                .get(self.owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .dispatch_context
        {
            return Err("Kabuto action policy notification owner word differs".into());
        }
        n.eligible()
    }
    fn notify(
        &mut self,
        kind: select::Sound,
        alias: select::PacketWord,
        packet: &mut u32,
    ) -> Result<(), String> {
        self.check()?;
        let result = self
            .world
            .notify(self.session, self.owner, kind, alias, packet);
        result.and(self.check())
    }
}
