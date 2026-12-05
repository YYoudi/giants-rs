//! Typed activation/reserve consumers for a working Delphi component frame.
//! Ordinary mission/full primary admission and the global audio pass stay separate.
//! Prototype PS2 `sound_setup_sequence` remains unknown navigation for the PC
//! sequence constructor; no prototype ABI or payload pointers are imported.
use super::*;
use crate::{delphi_movement_activation as activation, delphi_target_movement as movement};

#[derive(Clone, Debug, Default)]
pub struct View {
    pub active_target: Option<Id>,
    pub sequence: Option<crate::mecc_jet_owned::Id>,
    pub failure: Option<String>,
}
/// Mutable output of the actual physical/post phases, before item/secondary
/// publication. The owner keeps these writes on failure and quarantines replay.
pub(super) struct Frame<'a> {
    pub fields: &'a mut crate::actor_fields::Fields,
    pub payload: &'a mut [u8],
    pub physical: &'a mut crate::delphi_physical::View,
}
pub struct Services<'a> {
    pub sequences: &'a mut crate::mecc_jet_owned::Pool,
    pub backend: &'a mut dyn crate::audio_sequence::Backend<Handle = u32>,
    pub audio_key: u64,
    pub constants: movement::Constants,
    /// Actual world/peer/owner context. Offline guards never request transport.
    pub notification_context: &'a crate::world_authority::Context<'a>,
    /// Required transport after the acquired notification guard accepts.
    pub notify: &'a mut dyn FnMut(Option<Id>, [f32; 3], [f32; 3]) -> Result<(), String>,
}
pub struct Context<'a> {
    pub services: Services<'a>,
    pub display: &'a mut dyn FnMut(&Session, Id) -> Result<bool, String>,
}
pub struct Controlled<'a> {
    pub items: crate::delphi_items::Context<'a>,
    pub movement: Context<'a>,
    pub landing: Option<&'a mut dyn DelphiLandingServices>,
}
pub struct Swimming<'a> {
    pub targeted: Controlled<'a>,
    pub splash: &'a mut dyn crate::delphi_water::SplashWorld,
}
pub(super) struct Reserve<'a> {
    pub global_seconds: f32,
    pub areas: &'a [crate::object_time::SlowArea],
    pub recharge_inhibited: bool,
    pub splash: &'a mut dyn FnMut([f32; 3]) -> Result<(), String>,
}
fn word(body: &[u8], at: usize) -> u32 {
    crate::delphi_physical::word(body, at)
}
fn scalar(body: &[u8], at: usize) -> f32 {
    f32::from_bits(word(body, at))
}
fn put(body: &mut [u8], at: usize, value: u32) {
    body[at..at + 4].copy_from_slice(&value.to_le_bytes());
}
fn motion(frame: &Frame<'_>) -> movement::State {
    movement::State {
        cached_target: std::array::from_fn(|i| scalar(frame.payload, 0x10 + i * 4)),
        force: std::array::from_fn(|i| scalar(frame.payload, 0xd18 + i * 4)),
        velocity: frame.physical.velocity,
    }
}
fn store_motion(frame: &mut Frame<'_>, state: movement::State) {
    for i in 0..3 {
        put(
            frame.payload,
            0x10 + i * 4,
            state.cached_target[i].to_bits(),
        );
        put(frame.payload, 0xd18 + i * 4, state.force[i].to_bits());
    }
    frame.physical.velocity = state.velocity;
}
fn position(session: &Session, target: Id) -> Result<[f32; 3], String> {
    Ok(session
        .get(target)
        .and_then(|a| a.construction_fields.as_ref())
        .ok_or("Delphi movement target absent, foreign or without current fields")?
        .position)
}
struct World<'s, 'a, 'b> {
    session: &'s mut Session,
    owner: Id,
    owner_position: [f32; 3],
    services: &'a mut Services<'b>,
}
impl activation::World<Id, crate::mecc_jet_owned::Id> for World<'_, '_, '_> {
    fn create_sequence(
        &mut self,
        definition: crate::mecc_audio::Sequence,
    ) -> Result<Option<crate::mecc_jet_owned::Id>, String> {
        self.services
            .sequences
            .create(
                self.owner,
                self.services.audio_key,
                definition,
                self.services.backend,
            )
            .map(Some)
    }
    fn target_position(&mut self, target: Id) -> Result<[f32; 3], String> {
        if target == self.owner {
            Ok(self.owner_position)
        } else {
            position(self.session, target)
        }
    }
    fn notify(
        &mut self,
        target: Option<Id>,
        fallback: [f32; 3],
        point: [f32; 3],
    ) -> Result<(), String> {
        if self
            .services
            .notification_context
            .eligible()
            .map_err(str::to_owned)?
        {
            (self.services.notify)(target, fallback, point)?;
        }
        Ok(())
    }
    fn reveal_held(&mut self) -> Result<(), String> {
        if let Some(held) = self
            .session
            .wield_list()?
            .into_iter()
            .find(|h| h.flags & 0x8000 == 0 && h.parent == Some(self.owner) && h.reference == 1)
        {
            self.session
                .residents
                .get_mut(&held.id.serial)
                .and_then(|a| a.construction_fields.as_mut())
                .ok_or("Delphi movement held fields absent")?
                .object_flags &= !0x40000000;
        }
        Ok(())
    }
    fn stop_sound(&mut self, sound: u32) -> Result<(), String> {
        self.services
            .backend
            .stop_sound(sound, self.services.audio_key)
    }
}
struct ReserveWorld<'s, 'a, 'b, 'f, 'r> {
    session: &'s Session,
    owner: Id,
    owned: &'a mut View,
    frame: &'a mut Frame<'f>,
    services: &'a mut Services<'b>,
    tick: Reserve<'r>,
    parameters: movement::Parameters,
}
impl crate::delphi_reserve::Services for ReserveWorld<'_, '_, '_, '_, '_> {
    fn retire(&mut self, present: &mut bool) -> Result<(), String> {
        if *present != self.owned.sequence.is_some() {
            return Err("Delphi reserve sequence presence differs from its owned handle".into());
        }
        if let Some(sequence) = self.owned.sequence {
            self.services
                .sequences
                .interrupt(sequence, self.owner, self.services.backend)?;
            self.owned.sequence = None;
        }
        *present = false;
        Ok(())
    }
    fn splash(&mut self, point: [f32; 3]) -> Result<(), String> {
        (self.tick.splash)(point)
    }
    fn movement(&mut self) -> Result<(), String> {
        let target = self
            .owned
            .active_target
            .ok_or("Delphi reserve linked target absent")?;
        let mut state = motion(self.frame);
        let result = movement::advance(
            &mut state,
            movement::Input {
                position: self.frame.fields.position,
                fallback: std::array::from_fn(|i| scalar(self.frame.payload, 0x1c + i * 4)),
                linked_position: Some(if target == self.owner {
                    self.frame.fields.position
                } else {
                    position(self.session, target)?
                }),
                gravity_mass: scalar(self.frame.payload, 0xd04),
                mass: scalar(self.frame.payload, 0xd08),
            },
            self.parameters,
        );
        store_motion(self.frame, state);
        result.map(|_| ())
    }
}
impl crate::delphi_reserve::World for ReserveWorld<'_, '_, '_, '_, '_> {
    fn seconds(&mut self) -> Result<f64, String> {
        Ok(crate::object_time::seconds(
            self.tick.global_seconds,
            Some(crate::object_time::Sample {
                owner: self.frame.fields.dispatch_context,
                position: self.frame.fields.position,
            }),
            None,
            self.tick.areas,
        ))
    }
}
impl Session {
    pub fn delphi_movement(&self, owner: Id) -> Option<&View> {
        self.get(owner)?.delphi_movement.as_ref()
    }
    pub(super) fn check_delphi_movement_resources(
        &self,
        owner: Id,
        services: &Services<'_>,
    ) -> Result<(), String> {
        let actor = self
            .get(owner)
            .ok_or("Delphi movement owner absent or foreign")?;
        if let Some(owned) = &actor.delphi_movement {
            if owned.failure.is_some() {
                return Err("Delphi movement is quarantined".into());
            }
            if let Some(target) = owned.active_target {
                position(self, target)?;
            }
            if let Some(sequence) = owned.sequence {
                services.sequences.require(sequence, owner)?;
            }
        } else if actor
            .construction_fields
            .as_ref()
            .is_some_and(|f| f.control_flags & 0x100 != 0)
        {
            return Err("Delphi active movement has no owned activation".into());
        }
        Ok(())
    }
    fn movement_entry(
        &self,
        owner: Id,
        frame: &Frame<'_>,
        services: &Services<'_>,
    ) -> Result<View, String> {
        let actor = self
            .get(owner)
            .ok_or("Delphi movement owner absent or foreign")?;
        let cycle = actor
            .delphi_physical
            .as_ref()
            .ok_or("Delphi movement physical owner absent")?;
        let target = actor
            .delphi_local_target
            .as_ref()
            .ok_or("Delphi movement target phase absent")?;
        if !actor.acquired_construction
            || actor.class != 3
            || actor.seed.storage.state() != 3
            || actor.seed.storage.profile() != Profile::Debug
            || actor.attachment.is_some()
            || actor.presentation_parent.is_some()
            || cycle.view.failure.is_some()
            || frame.physical.failure.is_some()
            || cycle.view.number.checked_add(1) != Some(frame.physical.number)
            || target.number != frame.physical.number
            || target.phase != DelphiLocalTargetPhase::Consumed
            || target.failure.is_some()
            || frame.payload.len() != 4096
            || frame.fields.class != 3
        {
            return Err(
                "Delphi movement requires its working physical and prepared target frame".into(),
            );
        }
        if [8, 0xc, 0xfec]
            .into_iter()
            .any(|at| word(frame.payload, at) != 0)
            || word(frame.payload, 0xf40) != target.state.movement_ready
        {
            return Err(
                "Delphi movement requires typed target/sequence slots and owned readiness".into(),
            );
        }
        if frame.fields.control_flags & 0x100 != 0 && actor.delphi_movement.is_none() {
            return Err("Delphi active movement has no owned activation".into());
        }
        let owned = actor.delphi_movement.clone().unwrap_or_default();
        if owned.failure.is_some() {
            return Err("Delphi movement is quarantined".into());
        }
        if let Some(target) = owned.active_target {
            position(self, target)?;
        }
        if let Some(sequence) = owned.sequence {
            services.sequences.require(sequence, owner)?;
        }
        Ok(owned)
    }
    /// Apply the acquired item action to a working same-owner frame. This does
    /// not admit the next physical step or schedule the shared sequence update.
    /// Prefix writes, held mutations and pending sequences survive a late error.
    pub(super) fn apply_delphi_movement_activation(
        &mut self,
        owner: Id,
        mut frame: Frame<'_>,
        globals: &giants_formats::global_data::GlobalData,
        services: &mut Services<'_>,
    ) -> Result<(), String> {
        let mut owned = self.movement_entry(owner, &frame, services)?;
        let pending = self
            .get(owner)
            .unwrap()
            .delphi_local_target
            .as_ref()
            .unwrap()
            .state
            .pending;
        let mut state = activation::State {
            ready: word(frame.payload, 0xf40) != 0,
            pending_target: pending,
            active_target: owned.active_target,
            sequence: owned.sequence,
            controls: frame.fields.control_flags,
            internal: word(frame.payload, 0),
            gravity_mass: scalar(frame.payload, 0xd04),
            mass: scalar(frame.payload, 0xd08),
            movement_seconds: scalar(frame.payload, 0x4c),
            reset_word: scalar(frame.payload, 0xf1c),
            second_context_present: word(frame.payload, 0xf24) != 0,
            suppress_held_reveal: word(frame.payload, 0xe2c) != 0,
            position: frame.fields.position,
            fallback: std::array::from_fn(|i| scalar(frame.payload, 0x1c + i * 4)),
            movement: motion(&frame),
        };
        let get = |at| globals.scalar(at).map_err(|e| e.to_string());
        let result = activation::advance(
            &mut state,
            activation::Parameters {
                gravity_mass: get(0xfe4)?,
                mass: get(0xfe8)?,
                reset_word: get(0x828)?,
                movement: movement::Parameters::from_globals(globals, services.constants)?,
                sequence: crate::mecc_audio::Sequence {
                    start: 0x33e,
                    continuous: 0x33d,
                    release: 0x33c,
                    flags: 3,
                },
            },
            &mut World {
                session: self,
                owner,
                owner_position: frame.fields.position,
                services,
            },
        );
        frame.fields.control_flags = state.controls;
        for (at, value) in [
            (0xd04, state.gravity_mass),
            (0xd08, state.mass),
            (0x4c, state.movement_seconds),
            (0xf1c, state.reset_word),
        ] {
            put(frame.payload, at, value.to_bits());
        }
        put(frame.payload, 0, state.internal);
        if !state.second_context_present {
            put(frame.payload, 0xf24, 0);
        }
        store_motion(&mut frame, state.movement);
        owned.active_target = state.active_target;
        owned.sequence = state.sequence;
        owned.failure = result.as_ref().err().cloned();
        self.residents
            .get_mut(&owner.serial)
            .unwrap()
            .delphi_movement = Some(owned);
        result
    }
    /// Apply reserve after a completed physical/post frame, using the actual
    /// retained target and sequence. Retirement interrupts the shared playback;
    /// linked movement writes velocity/force/cache before its next clock query.
    /// No sequence pass, splash acknowledgment or next physical step is implied.
    pub(super) fn apply_delphi_movement_reserve(
        &mut self,
        owner: Id,
        mut frame: Frame<'_>,
        globals: &giants_formats::global_data::GlobalData,
        services: &mut Services<'_>,
        tick: Reserve<'_>,
    ) -> Result<(), String> {
        let mut owned = self.movement_entry(owner, &frame, services)?;
        let mut state = crate::delphi_reserve::State {
            reserve: scalar(frame.payload, 0x28),
            delay: scalar(frame.payload, 0x2c),
            movement_seconds: scalar(frame.payload, 0x4c),
            controls: frame.fields.control_flags,
            internal: word(frame.payload, 0),
            gravity_mass: scalar(frame.payload, 0xd04),
            mass: scalar(frame.payload, 0xd08),
            context_present: owned.sequence.is_some(),
        };
        let input = crate::delphi_reserve::Input {
            physics_flags: word(frame.payload, 0xd00),
            hit: frame.physical.hit != 0,
            damage: frame.physical.accumulated_damage,
            limit: f32::from_bits(frame.fields.configuration[12]),
            linked_actor_present: owned.active_target.is_some(),
            recharge_inhibited: tick.recharge_inhibited,
            position: frame.fields.position,
        };
        let parameters = movement::Parameters::from_globals(globals, services.constants)?;
        let result = crate::delphi_reserve::advance(
            &mut state,
            input,
            crate::delphi_reserve::Parameters::from_globals(globals)?,
            &mut ReserveWorld {
                session: self,
                owner,
                owned: &mut owned,
                frame: &mut frame,
                services,
                tick,
                parameters,
            },
        );
        frame.fields.control_flags = state.controls;
        for (at, value) in [
            (0x28, state.reserve),
            (0x2c, state.delay),
            (0x4c, state.movement_seconds),
            (0xd04, state.gravity_mass),
            (0xd08, state.mass),
        ] {
            put(frame.payload, at, value.to_bits());
        }
        put(frame.payload, 0, state.internal);
        owned.failure = result.as_ref().err().cloned();
        self.residents
            .get_mut(&owner.serial)
            .unwrap()
            .delphi_movement = Some(owned);
        result
    }
}
