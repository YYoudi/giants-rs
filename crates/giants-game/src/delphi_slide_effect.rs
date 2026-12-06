//! Acquired retained slide-emitter construction before Session/world admission.
//! Prototype PS2 `reaper_walkrun_go` and `fx_processOpCodes` are unknown search
//! routes. A staged actor, emitter bank or selected cue is not active playback.
use crate::{
    attached_effect_context::{Context, Id},
    audio_parameters::Random,
    effect_actor::{Initial, Template},
    mecc_smoke_effect::Emission,
    scene_resources::SceneResources,
};

pub fn cue_range(resources: &SceneResources) -> Result<Option<[u32; 2]>, String> {
    let Some(image) = resources.classes.models.effects.last().map(|e| &e.image) else {
        return Ok(None);
    };
    let Some((_, entry)) = image.find("FX_reaper_slide") else {
        return Ok(None);
    };
    let p = image.program(entry.offset).map_err(|e| e.to_string())?;
    if p.records.iter().map(|r| r.opcode).collect::<Vec<_>>()
        != [
            0x24, 6, 0x1b, 0x17, 0x21, 0x28, 0x28, 0x83, 0x49, 7, 0x4a, 2,
        ]
    {
        return Err("slide cue lookup requires the acquired complete frame".into());
    }
    let range =
        [1, 5].map(|at| u32::from_le_bytes(p.records[7].bytes[at..at + 4].try_into().unwrap()));
    if range[0] > range[1] || range[1] > i32::MAX as u32 {
        return Err("slide cue lookup requires an ordered signed range".into());
    }
    Ok(Some(range))
}

pub struct Staged<K> {
    pub(crate) template: Template,
    pub initial: Initial<K>,
    pub emissions: Vec<Emission>,
    pub resume_cursor: usize,
    cue_range: [u32; 2],
}

#[cfg(test)]
#[path = "delphi_slide_effect_tests.rs"]
mod tests;
impl<K: Copy> Staged<K> {
    pub(crate) fn into_retained(mut self) -> crate::mecc_smoke_effect::Staged<K> {
        crate::mecc_smoke_effect::Staged {
            template: self.template,
            initial: self.initial,
            emission: self.emissions.remove(0),
            additional_emissions: self.emissions,
            retained_flags: 0x60004,
            retained_phase: 4,
            resume_cursor: self.resume_cursor,
        }
    }
    pub(crate) fn cue_range(&self) -> [u32; 2] {
        self.cue_range
    }
    /// Execute the active constructor operands only. The caller must retain
    /// this actor before cue submission, then complete context registration.
    /// The null-object preparation has its own preceding interval draws.
    pub fn attached(
        resources: &SceneResources,
        origin: Id,
        context: &Context<K>,
        random: &mut Random,
    ) -> Result<Self, String> {
        if context.flags() != 0x20004 || context.recipient().is_none() {
            return Err("slide emitter requires its extended attached context".into());
        }
        let source = context.source_image();
        if !resources
            .classes
            .models
            .effects
            .last()
            .is_some_and(|active| active.image.same_image(&source))
        {
            return Err("slide emitter source differs from active resources".into());
        }
        let program = context.program.as_ref().map_err(Clone::clone)?;
        if program.records.iter().map(|r| r.opcode).collect::<Vec<_>>()
            != [
                0x24, 6, 0x1b, 0x17, 0x21, 0x28, 0x28, 0x83, 0x49, 7, 0x4a, 2,
            ]
        {
            return Err("slide emitter outside acquired retained body".into());
        }
        let word = |record: usize, at: usize| -> Result<u32, String> {
            let bytes = program.records[record]
                .bytes
                .get(at..at + 4)
                .ok_or("slide emitter operand truncated")?;
            Ok(u32::from_le_bytes(bytes.try_into().unwrap()))
        };
        let size = f32::from_bits(word(2, 1)?);
        let height = f32::from_bits(word(3, 1)?);
        let cue_range = [word(7, 1)?, word(7, 5)?];
        if !height.is_finite() || cue_range[0] > cue_range[1] || cue_range[1] > i32::MAX as u32 {
            return Err("slide emitter height or cue range invalid".into());
        }
        let template = Template::load(resources, word(0, 5)? as i32)?;
        let mut initial = template.smoke_attached(origin, context)?;
        initial.size([size; 2], false)?;
        initial.fields.position[2] =
            (f64::from(initial.fields.position[2]) + f64::from(height)) as f32;
        if !initial.fields.position[2].is_finite() {
            return Err("slide emitter initial height overflow".into());
        }
        initial.render_flags |= 0x10000;
        initial.fields.object_flags |= 0x40000000;
        initial.fields.control_flags |= 0x2000;
        let mut staged = *random;
        let mut emissions = vec![];
        for record in &program.records[5..7] {
            emissions.push(Emission::prepare(
                source.clone(),
                record.clone(),
                &mut staged,
            )?);
        }
        *random = staged;
        Ok(Self {
            template,
            initial,
            emissions,
            resume_cursor: program.records[11].offset,
            cue_range,
        })
    }
    /// Native inclusive selection consumes a draw even for an equal-endpoint
    /// range. The returned cue still requires an actual actor/audio consumer.
    pub fn select_cue(&self, random: &mut Random) -> u32 {
        self.cue_range[0]
            + ((u64::from(random.next_15()) * u64::from(self.cue_range[1] - self.cue_range[0] + 1))
                >> 15) as u32
    }
    /// Initial owned bank, normalized to source offsets rather than pointers.
    /// Clock callbacks and actual current guides remain separate consumers.
    pub fn initial_bank(&self) -> Vec<u32> {
        let mut words = vec![0; 0x4dc / 4];
        for (index, emission) in self.emissions.iter().enumerate() {
            let single = emission.initial_words(self.initial.fields.position);
            for at in [0, 0x28, 0x78, 0xa0, 0xc8, 0xf0, 0x168] {
                words[at / 4 + index] = single[at / 4];
            }
            words[0x43c / 4 + index * 3..0x448 / 4 + index * 3]
                .copy_from_slice(&single[0x43c / 4..0x448 / 4]);
        }
        words[0x190 / 4] = self.emissions.len() as u32;
        words
    }
}
