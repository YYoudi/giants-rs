//! Actual pre-physical candidate fields and health/context owners. Prototype PS2
//! attribution remains unknown; these adapters do not admit an App target phase.
use super::*;
use crate::delphi_target_readiness as readiness;

impl Session {
    pub(super) fn delphi_readiness_header(&self, id: Id) -> Result<readiness::Header, String> {
        let actor = self.get(id).ok_or("Delphi candidate absent or foreign")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("Delphi candidate fields absent")?;
        let state = u32::from(actor.seed.storage.state());
        if !actor.acquired_construction
            || actor.seed.storage.profile() != Profile::Debug
            || actor.ripper_primary_running
            || fields.class != actor.class
            || fields.configuration[20] != state
        {
            return Err("Delphi candidate header is unacquired or uncommitted".into());
        }
        Ok(readiness::Header {
            state,
            class: actor.class as u32,
            flags: fields.object_flags,
            personality: fields.configuration[14],
            exclusion: ((fields.configuration[25] >> 8) & 0xff) as u8,
            position: fields.position,
        })
    }
    /// No attached component owns this resident's frame or damage state.
    pub(super) fn cold_declared_resident(&self, id: Id) -> bool {
        self.get(id).is_some_and(|actor| {
            actor.state23_combat.is_none()
                && actor.ripper_primary.is_none()
                && actor.ordinary_motion.is_none()
                && actor.finalization.is_none()
                && actor.barracks.is_none()
                && actor.vimp.is_none()
                && actor.ripper_held.is_none()
        })
    }
    /// Read a live acquired header damage owner. Missing health never becomes
    /// zero; the eligibility caller invokes this only on the ordinary branch.
    fn delphi_readiness_health(&self, id: Id) -> Result<[f32; 2], String> {
        let actor = self.get(id).ok_or("Delphi health actor absent")?;
        let damage = match (actor.class, actor.seed.storage.state()) {
            (1, 1) if actor.kabuto_player_fields => {
                actor.mecc_damage.ok_or("Kabuto damage absent")?
            }
            (3, 3) => {
                let frame = self
                    .delphi_physical(id)
                    .ok_or("Delphi damage owner absent")?;
                if frame.failure.is_some() {
                    return Err("Delphi damage owner quarantined".into());
                }
                frame.accumulated_damage
            }
            (_, 98) if actor.barracks.is_some() => self.barracks_state(id)?.damage,
            (73 | 230, 23) if actor.state23_combat.is_none() => self.state23_snapshot(id)?.damage,
            // An actor that no component drives still carries the
            // constructor's cleared header, so its damage word is zero.
            _ if self.cold_declared_resident(id) => 0.,
            (class, state) => self.radial_actor(id)?.health.ok_or_else(|| {
                format!("Delphi candidate health owner unacquired (class {class}, state {state})")
            })?[0],
        };
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("Delphi health fields absent")?;
        Ok([damage, f32::from_bits(fields.configuration[12])])
    }
    /// The enclosing world must supply its actual current selected player.
    /// Selection/context/facing are resolved only when the native branch reaches
    /// them; an earlier rejection does not require the owner affine or selector.
    pub fn delphi_prephysical_target_eligible(
        &self,
        owner: Id,
        number: u64,
        candidate: Id,
        selected_player: impl FnOnce() -> Result<Option<Id>, String>,
    ) -> Result<bool, String> {
        self.check_delphi_prephysical_owner(owner, number)?;
        let header = self.delphi_readiness_header(candidate)?;
        readiness::eligible_with(
            header,
            || self.delphi_readiness_health(candidate),
            || {
                let selected =
                    selected_player()?.ok_or("Delphi eligibility selected player absent")?;
                Ok(self.mecc_target_header(candidate)?.context
                    == self.mecc_target_header(selected)?.context)
            },
            |position| {
                let (_, column) = self.delphi_prephysical_target_basis(owner, number)?;
                let fields = self
                    .get(owner)
                    .and_then(|a| a.construction_fields.as_ref())
                    .ok_or("Delphi eligibility owner fields absent")?;
                crate::delphi_target_predicate::in_front(position, fields.position, column)
            },
        )
    }
    pub fn delphi_prephysical_physics_blocks_action(
        &self,
        owner: Id,
        number: u64,
    ) -> Result<bool, String> {
        let actor = self.check_delphi_prephysical_owner(owner, number)?;
        let body = actor
            .seed
            .storage
            .data()
            .ok_or("Delphi physics payload absent")?;
        Ok(crate::delphi_physical::word(body, 0xd00) & 0x40 != 0)
    }
    pub fn delphi_prephysical_busy(&self, owner: Id, number: u64) -> Result<bool, String> {
        let actor = self.check_delphi_prephysical_owner(owner, number)?;
        let body = actor
            .seed
            .storage
            .data()
            .ok_or("Delphi animation payload absent")?;
        Ok(crate::delphi_pending_target::mode_skips_range_check(
            crate::delphi_physical::word(body, 0x5c) as i32,
        ))
    }
}
