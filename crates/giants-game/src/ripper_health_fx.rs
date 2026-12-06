//! Acquired health guide and persistent paired-glow constructor stages.
//! Prototype PS2 fx_logic/fx_processOpCodes remain unknown name routes. Staging
//! is not Session admission, emission availability, callbacks or GPU delivery.
use crate::{
    attached_effect_context::{Context, Id},
    effect_actor::{Initial, Template},
    effect_scene::{EmissionConfiguration, Service, ServiceKind},
    scene_resources::SceneResources,
};

pub struct Root<K> {
    pub(crate) template: Template,
    pub initial: Initial<K>,
    pub emissions: [EmissionConfiguration; 3],
}
pub struct Glow<K> {
    pub(crate) template: Template,
    pub initial: Initial<K>,
}

#[derive(Debug)]
struct Emission {
    configuration: EmissionConfiguration,
    channel: crate::effect_reference_emission::Channel,
}
/// Actual source registration state. It has no independent clock/RNG and does
/// not acknowledge reference resolution, context construction or rendering.
#[derive(Debug)]
pub struct Bank {
    entries: [Emission; 3],
    failure: Option<String>,
}
impl Bank {
    pub(crate) fn new(configurations: [EmissionConfiguration; 3]) -> Result<Self, String> {
        let entries = configurations
            .into_iter()
            .map(|configuration| {
                Ok(Emission {
                    channel: crate::effect_reference_emission::Channel::new(&configuration)?,
                    configuration,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Self {
            entries: entries
                .try_into()
                .map_err(|_| "health registration count")?,
            failure: None,
        })
    }
    pub fn remaining(&self) -> [f32; 3] {
        self.entries.each_ref().map(|entry| entry.channel.remaining)
    }
    pub fn emit(
        &mut self,
        seconds: f32,
        random: &mut crate::audio_parameters::Random,
        mut consume: impl FnMut(
            usize,
            &EmissionConfiguration,
            crate::effect_reference_emission::Selected,
            &mut crate::audio_parameters::Random,
        ) -> Result<(), String>,
    ) -> Result<(), String> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        for (index, entry) in self.entries.iter_mut().enumerate() {
            let result = entry
                .channel
                .emit_with(seconds, random, |selected, random| {
                    consume(index, &entry.configuration, selected, random)
                });
            if let Err(error) = result {
                let error = format!("health reference channel {index}: {error:?}");
                self.failure = Some(error.clone());
                return Err(error);
            }
        }
        Ok(())
    }
}
fn scalar(record: &giants_formats::effect_program::Record) -> Result<f32, String> {
    let bytes: [u8; 4] = record
        .bytes
        .get(1..5)
        .ok_or("health FX size absent")?
        .try_into()
        .unwrap();
    let value = f32::from_le_bytes(bytes);
    if record.opcode != 0x1b || record.bytes.len() != 5 || !value.is_finite() || value <= 0. {
        return Err("health FX size outside acquired fixed profile".into());
    }
    Ok(value)
}
impl<K: Copy> Root<K> {
    /// Move the constructor's real registration descriptors into their sole
    /// channel owner. This grants no Session/callback availability by itself.
    pub fn into_parts(self) -> Result<(Initial<K>, Bank), String> {
        Ok((self.initial, Bank::new(self.emissions)?))
    }
    pub fn attached(
        resources: &SceneResources,
        origin: Id,
        context: &Context<K>,
    ) -> Result<Self, String> {
        crate::timed_effect_object::source_scope(resources, context)?;
        let program = context.program.as_ref().map_err(Clone::clone)?;
        let ops = program.records.iter().map(|r| r.opcode).collect::<Vec<_>>();
        if context.flags() != 4 || !crate::effect_initialization::health_attachment(&ops) {
            return Err("health guide requires its complete source mode4 frame".into());
        }
        let first = &program.records[0].bytes;
        let class = i32::from_le_bytes(
            first
                .get(5..9)
                .ok_or("health guide class absent")?
                .try_into()
                .unwrap(),
        );
        let template = Template::load(resources, class)?;
        let mut initial = template.attached(origin, context)?;
        let start = if program.records[2].opcode == 0x1b {
            let size = scalar(&program.records[2])?;
            initial.size([size; 2], false)?;
            3
        } else {
            2
        };
        let mut configurations = Vec::new();
        for record in &program.records[start..start + 3] {
            let configuration = Service {
                kind: ServiceKind::Source56,
                record: record.clone(),
                random_sample: None,
            }
            .emission_configuration()?;
            crate::effect_reference_emission::Channel::new(&configuration)?;
            configurations.push(configuration);
        }
        initial.fields.control_flags |= 0x2000;
        Ok(Self {
            template,
            initial,
            emissions: configurations
                .try_into()
                .map_err(|_| "health guide channel count")?,
        })
    }
}
impl<K: Copy> Glow<K> {
    pub fn paired(
        resources: &SceneResources,
        origin: Id,
        context: &Context<K>,
    ) -> Result<Self, String> {
        crate::timed_effect_object::source_scope(resources, context)?;
        let program = context.program.as_ref().map_err(Clone::clone)?;
        if program.records.iter().map(|r| r.opcode).collect::<Vec<_>>() != [3, 6, 0x1b, 7, 2] {
            return Err("health glow requires its complete fixed-size paired frame".into());
        }
        let class = i32::from_le_bytes(
            program.records[0]
                .bytes
                .get(1..5)
                .ok_or("health glow class absent")?
                .try_into()
                .unwrap(),
        );
        let template = Template::load(resources, class)?;
        let mut initial = template.paired_positioned(origin, context)?;
        let size = scalar(&program.records[2])?;
        initial.size([size; 2], false)?;
        Ok(Self { template, initial })
    }
}

pub(crate) fn configured<K>(
    initial: Initial<K>,
    source: std::sync::Arc<giants_formats::effect_image::Image>,
    bank: Option<Bank>,
) -> Result<crate::effect_actor::Configured<K>, String> {
    let visual = crate::effect_visual::Visual::untimed(initial.fields.scale)?;
    Ok(crate::effect_actor::Configured {
        initial,
        visual,
        fade: [0.; 4],
        transparency: 0.,
        retirement: None,
        ground: None,
        source,
        render: Default::default(),
        hidden: false,
        immediate: None,
        forward_only: false,
        particle_contact: false,
        mixed_draw: true,
        vertical_particle: false,
        angular_velocity: None,
        fixed_emission: None,
        reference_emission: bank,
    })
}

pub mod cohort;
#[cfg(test)]
mod tests;
