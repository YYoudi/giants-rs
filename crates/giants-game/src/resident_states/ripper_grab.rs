//! Owned contact selection for the ordinary class230 grab. Prototype PS2
//! `ripper_move` / `object_lock_logic` remain unknown attribution routes.
//! The caller must commit the returned control prefix even on a later failure.
//! Positive selection requires the real held-player controller before binding.
use super::*;
use crate::ripper_grab_query::{Candidate, Owner};
use crate::{audio_parameters::Random, ripper_primary_turn as primary};

type State = primary::State<Id, crate::attached_effect_context::Id>;
struct Bridge<'a, S> {
    session: &'a mut Session,
    source: Id,
    contact: Option<&'a crate::controlled_mecc_contacts::Snapshot>,
    services: &'a mut S,
    selected: Option<Id>,
}
impl<S: RipperHeldServices> primary::Services<Id, crate::attached_effect_context::Id>
    for Bridge<'_, S>
{
    fn grab_target(&mut self, state: &mut State) -> Result<Option<(Id, i32)>, String> {
        let contact = self
            .contact
            .ok_or("actual grab controller packet unavailable")?;
        let selection = self.session.select_ripper_grab(self.source, state, contact);
        state.entry.control = selection.control;
        self.selected = selection.target?;
        self.selected
            .map(|id| {
                self.session
                    .get(id)
                    .map(|a| (id, a.class))
                    .ok_or_else(|| "selected grab actor disappeared".into())
            })
            .transpose()
    }
    fn grab_bind(&mut self, state: &State, target: Id) -> Result<(), String> {
        if self.selected != Some(target) {
            return Err("held start differs from the actual selected contact".into());
        }
        let contact = self
            .contact
            .ok_or("held start actual contact packet absent")?;
        contact.validate_current(self.session, target, contact.step)?;
        contact.grab_child_reference()?;
        self.services
            .preflight_held_player(self.session, self.source, target, contact.step)?;
        let start = self
            .session
            .begin_ripper_held_player(self.source, target, state, contact)?;
        self.services.start_held_player(self.session, start)
    }
    fn throw_held(&mut self, state: &State, random: &mut Random) -> Result<(), String> {
        let Some(target) = self.session.ripper_held_target(self.source)? else {
            return Ok(());
        };
        self.services
            .throw_held_player(self.session, self.source, target, state, random)
    }
    fn grab_position_sound(&mut self, state: &State, random: &mut Random) -> Result<(), String> {
        self.services.grab_position_sound(state, random)
    }
    fn owner_sound(
        &mut self,
        state: &State,
        cue: u32,
        random: &mut Random,
    ) -> Result<crate::enemy_projectile::SoundOutcome, String> {
        self.services.owner_sound(state, cue, random)
    }
    fn remove_effect(
        &mut self,
        state: &State,
        effect: crate::attached_effect_context::Id,
        random: &mut Random,
    ) -> Result<(), String> {
        self.services.remove_effect(state, effect, random)
    }
}

pub struct GrabSelection {
    pub control: u32,
    pub target: Result<Option<Id>, String>,
}

impl Session {
    pub fn update_ripper_variant_throw(
        &mut self,
        id: Id,
        input: primary::FrameInput<'_, Id>,
        random: &mut Random,
        services: &mut impl RipperHeldServices,
    ) -> Result<primary::Outcome, String> {
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            services,
            |session, machine, input, random, services| {
                machine.advance_variant_throw(
                    input,
                    random,
                    &mut Bridge {
                        session,
                        source: id,
                        contact: None,
                        services,
                        selected: None,
                    },
                )
            },
        )
    }
    pub fn update_ripper_variant_grab(
        &mut self,
        id: Id,
        input: primary::FrameInput<'_, Id>,
        contact: Option<&crate::controlled_mecc_contacts::Snapshot>,
        random: &mut Random,
        services: &mut impl RipperHeldServices,
    ) -> Result<primary::Outcome, String> {
        self.update_ripper_owned_primary(
            id,
            input,
            random,
            services,
            |session, machine, input, random, services| {
                machine.advance_variant_grab(
                    input,
                    random,
                    &mut Bridge {
                        session,
                        source: id,
                        contact,
                        services,
                        selected: None,
                    },
                )
            },
        )
    }
    /// Resolve the required primary reference, then inspect the real list1 in
    /// order (including duplicate registrations). Pure rejection fields permit
    /// skipping an unrelated state without inventing its health or geometry.
    /// Every reachable Mecc geometry read needs its current controller packet.
    pub fn select_ripper_grab(
        &self,
        id: Id,
        state: &crate::ripper_primary_turn::State<Id, crate::attached_effect_context::Id>,
        contact: &crate::controlled_mecc_contacts::Snapshot,
    ) -> GrabSelection {
        let mut owner = Owner {
            affinity: state.entry.context,
            control: state.entry.control,
            retained_timer: Some(state.entry.retained_timer),
        };
        let target = (|| {
            let actor = self.ordinary_frame_actor(id)?;
            let fields = actor.construction_fields.as_ref().unwrap();
            if !actor.ripper_primary_running
                || actor.class != 230
                || state.entry.class != 230
                || state.entry.mode != 69
                || state.primary[0] != 51
                || !f32::from_bits(state.primary[1]).is_finite()
                || f32::from_bits(state.primary[1]) < 0.666_666_7
                || actor.channels.is_none_or(|c| c[0] != state.primary)
                || fields.position.map(f32::to_bits) != state.entry.position.map(f32::to_bits)
                || fields.dispatch_context != state.entry.context
            {
                return Err("grab selection requires its actual running primary gate".into());
            }
            // Required even for an empty list; origin is not a missing-point fallback.
            let point = self.current_primary_reference_point(id, 0)?;
            for candidate in self.list(1) {
                let a = self.get(candidate).ok_or("grab list actor absent")?;
                let f = a
                    .construction_fields
                    .as_ref()
                    .ok_or("grab list fields absent")?;
                let native_state = u32::from(a.seed.storage.state());
                if f.object_flags & 0x4000_c000 != 0
                    || f.dispatch_context == owner.affinity
                    || a.attachment.is_some()
                    || a.presentation_parent.is_some()
                    || f.configuration[14] & 0x20000 == 0
                    || !matches!(native_state, 2 | 3)
                    || a.class == 0
                {
                    continue;
                }
                if a.class != 2 || native_state != 2 {
                    return Err(
                        "grab candidate requires its actual state health/geometry consumer".into(),
                    );
                }
                let health = self.mecc_health(candidate)?;
                if health.damage >= health.limit {
                    continue;
                }
                contact.validate_current(self, candidate, contact.step)?;
                if let Some(selected) = crate::ripper_grab_query::select_after_reference(
                    &mut owner,
                    point,
                    8.,
                    &[Candidate {
                        id: candidate,
                        class: a.class,
                        state: native_state,
                        active: f.object_flags,
                        affinity: f.dispatch_context,
                        parent: None,
                        personality: f.configuration[14],
                        control: f.control_flags,
                        damage: health.damage,
                        limit: health.limit,
                        bounds: Some(contact.bounds),
                        radius: Some(contact.radius),
                    }],
                )? {
                    return Ok(Some(selected));
                }
            }
            Ok(None)
        })();
        GrabSelection {
            control: owner.control,
            target,
        }
    }
}
