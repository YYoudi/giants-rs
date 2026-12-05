use super::{Id, Resident, Session};
use crate::kabuto_target_status::{self as status, World};

impl Session {
    /// Actual current header/typed-parent decision. This neither selects a
    /// target nor acknowledges an action, animation or complete native frame.
    pub fn kabuto_target_status(
        &self,
        owner: Id,
        target: Option<Id>,
        kind: u32,
    ) -> Result<bool, String> {
        let actor = self
            .get(owner)
            .ok_or("Kabuto target-status owner absent or foreign")?;
        if actor.class != 1
            || actor.seed.storage.state() != 1
            || self.kabuto_group(owner).is_none_or(|g| g.cleaned_up())
        {
            return Err("Kabuto target-status requires its actual owned group".into());
        }
        status::eligible(owner, target, kind, &Current(self))
    }
}
struct Current<'a>(&'a Session);
impl Current<'_> {
    fn actor(&self, id: Id) -> Result<&Resident, String> {
        self.0
            .get(id)
            .ok_or_else(|| "Kabuto status actor absent or foreign".into())
    }
    fn fields(&self, id: Id) -> Result<&crate::actor_fields::Fields, String> {
        self.actor(id)?
            .construction_fields
            .as_ref()
            .ok_or_else(|| "Kabuto status header absent".into())
    }
}
impl World<Id> for Current<'_> {
    fn flags(&self, id: Id) -> Result<u32, String> {
        Ok(self.fields(id)?.object_flags)
    }
    fn parent(&self, id: Id) -> Result<Option<Id>, String> {
        // The acquired actor relationship is distinct from presentation-only metadata.
        Ok(self.actor(id)?.attachment.map(|binding| binding.parent))
    }
    fn state(&self, id: Id) -> Result<u32, String> {
        Ok(u32::from(self.actor(id)?.seed.storage.state()))
    }
    fn category_mask(&self, id: Id) -> Result<u32, String> {
        Ok(self.fields(id)?.configuration[16])
    }
    fn mask(&self, id: Id, index: usize) -> Result<u32, String> {
        if index >= 3 {
            return Err("Kabuto target-status mask index outside acquired profile".into());
        }
        let p = self
            .actor(id)?
            .seed
            .storage
            .data()
            .ok_or("Kabuto status payload absent")?;
        let at = 0x334 + index * 4;
        let word = p.get(at..at + 4).ok_or("Kabuto status mask absent")?;
        Ok(u32::from_le_bytes(word.try_into().unwrap()))
    }
}
