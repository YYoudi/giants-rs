use super::*;
use crate::kabuto_step_impact::Metadata;
mod world;
impl Session {
    /// Actual eventless ANM entry for the acquired source classes. The real
    /// allocator is shared with the caller; zero dt still consumes force flags.
    pub(crate) fn advance_kabuto_step_impact_animation(
        &mut self,
        id: Id,
        seconds: f32,
        epoch: &mut crate::animation_epoch::Stamp,
    ) -> Result<(), String> {
        let actor = self
            .get(id)
            .ok_or("Kabuto impact ANM owner absent/foreign")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("Kabuto impact ANM fields absent")?;
        let specification = self
            .specification(id)
            .ok_or("Kabuto impact ANM specification absent")?
            .clone();
        let mut channels = actor.channels.ok_or("Kabuto impact ANM channels absent")?;
        if !matches!(actor.class, 671 | 672)
            || actor.seed.storage.state() != 63
            || actor.kabuto_step_impact.is_none()
            || fields.channels != channels
            || fields.object_flags & 0xc000 != 0
            || specification
                .metadata
                .events
                .iter()
                .any(|t| !t.events.is_empty())
            || !specification.corrections.is_empty()
            || channels
                .iter()
                .any(|c| c[0] != 254 && f32::from_bits(c[5]) != 0.)
        {
            return Err("Kabuto impact ANM outside acquired eventless unit-rate profile".into());
        }
        let mut durations = vec![None; 256];
        for (&slot, d) in &specification.animations {
            durations[slot as usize] = Some(d.template.duration);
        }
        let entered = seconds != 0. || channels.iter().any(|c| c[8] & 0x100 != 0);
        let tick = crate::animation_channels::advance(
            &mut channels,
            &durations,
            [],
            seconds,
            crate::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor.channels = Some(channels);
        actor.construction_fields.as_mut().unwrap().channels = channels;
        if entered {
            actor.mecc_animation_stamp = epoch.advance();
            self.specifications
                .get_mut(&id.serial)
                .unwrap()
                .0
                .update_current(&channels, actor.mecc_animation_stamp)?;
        }
        if tick.missing != 0 {
            return Err("Kabuto impact ANM descriptor unavailable".into());
        }
        Ok(())
    }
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
        let specification = self
            .specifications
            .get(&id.serial)
            .ok_or("impact specification missing")?
            .0
            .specification()
            .specification;
        actor.kabuto_step_world = Some(crate::kabuto_step_impact::WorldOwned::fresh(
            actor.construction_fields.as_ref().unwrap(),
            specification,
        )?);
        actor.kabuto_step_impact = Some(metadata);
        Ok(())
    }
    pub fn kabuto_step_impact(&self, id: Id) -> Option<&Metadata> {
        self.get(id)?.kabuto_step_impact.as_ref()
    }
}
