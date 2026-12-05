use super::*;
use crate::kabuto_step_impact::Metadata;
impl Session {
    pub(crate) fn construct_kabuto_step_impact(
        &mut self,
        input: Construction<'_>,
    ) -> Result<Id, String> {
        if !matches!(input.class, 671 | 672)
            || input.seed.storage.profile() != Profile::Debug
            || input.seed.storage.state() != 63
            || input.seed.storage.data().is_some()
            || !input.seed.diagnostics.is_empty()
            || !input.bindings.is_empty()
            || input.fields.object_flags != input.flags.active
            || input.fields.configuration[14] != input.flags.personality
        {
            return Err(
                "Kabuto contact impact requires acquired stateless class671/672 constructor".into(),
            );
        }
        self.construct_prechecked(input, &[], None)
    }
    pub(crate) fn place_kabuto_step_impact(
        &mut self,
        id: Id,
        position: [f32; 3],
        scale: f32,
        angles: Option<[f32; 3]>,
    ) -> Result<(), String> {
        let actor = self
            .residents
            .get_mut(&id.serial)
            .filter(|a| {
                id.ticket == self.ticket
                    && matches!(a.class, 671 | 672)
                    && a.seed.storage.state() == 63
                    && a.acquired_construction
            })
            .ok_or("Kabuto impact birth owner absent/foreign")?;
        let fields = actor
            .construction_fields
            .as_mut()
            .ok_or("Kabuto impact fields absent")?;
        fields.position = position;
        fields.advance_position_history();
        fields.scale = scale;
        if let Some(angles) = angles {
            fields.angles = angles;
        }
        Ok(())
    }
    pub(crate) fn bind_kabuto_step_impact(
        &mut self,
        id: Id,
        metadata: Metadata,
    ) -> Result<(), String> {
        if let Metadata::Child { parent, .. } = &metadata {
            let p = self
                .get(*parent)
                .ok_or("Kabuto impact parent absent/foreign")?;
            if p.class != 672 || !matches!(p.kabuto_step_impact, Some(Metadata::Center(_))) {
                return Err("Kabuto impact requires its acquired center".into());
            }
        }
        let actor = self
            .residents
            .get_mut(&id.serial)
            .filter(|a| id.ticket == self.ticket && a.kabuto_step_impact.is_none())
            .ok_or("Kabuto impact metadata absent/foreign/already bound")?;
        if !matches!(
            (actor.class, &metadata),
            (672, Metadata::Center(_)) | (671, Metadata::Child { .. })
        ) {
            return Err("Kabuto impact metadata class mismatch".into());
        }
        if let Metadata::Center(state) = &metadata {
            actor
                .construction_fields
                .as_mut()
                .unwrap()
                .shadow_reciprocal = state.age;
        }
        actor.kabuto_step_impact = Some(metadata);
        Ok(())
    }
    pub fn kabuto_step_impact(&self, id: Id) -> Option<&Metadata> {
        self.get(id)?.kabuto_step_impact.as_ref()
    }
}
