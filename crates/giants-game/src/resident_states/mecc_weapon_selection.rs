//! Bounded normal-PC cycle entry. Native held-marker/alternate-weapon cleanup
//! remains separate; an active unbound owner is refused before inventory writes.
//! Prototype PS2 mecc_next_weapon / mecc_prev_weapon are unknown search routes.
use super::*;
impl Session {
    pub fn cycle_mecc_weapon(
        &mut self,
        id: Id,
        direction: crate::mecc_weapon_inventory::Direction,
    ) -> Result<Option<crate::mecc_weapon_inventory::Cycle>, String> {
        let actor = self.get(id).ok_or("weapon cycle owner absent or foreign")?;
        if actor.class != 2
            || !actor.acquired_construction
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 2
        {
            return Err("weapon cycle requires its normal constructed debug Mecc".into());
        }
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("weapon cycle fields absent")?;
        if fields.control_flags & 0x20000 != 0 {
            return Ok(None);
        }
        let data = actor
            .seed
            .storage
            .data()
            .ok_or("weapon cycle payload absent")?;
        if data.len() != 524
            || fields.control_flags & 0x01000000 != 0
            || data[0x11c..0x120] != [0; 4]
        {
            return Err("weapon cycle requires actual held-marker/alternate-weapon cleanup".into());
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        crate::mecc_weapon_inventory::cycle_component(
            actor.seed.storage.state(),
            actor.seed.storage.data_mut().unwrap(),
            direction,
        )
        .map(Some)
    }
}
