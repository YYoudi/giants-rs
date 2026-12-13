//! Request transport of the dash sound sequence. Every device operation
//! becomes an ordered request to the common ticket-owned actor audio service,
//! the transport of the owner's other cues; that service owns voice creation,
//! gain and acknowledgement. Durations are the catalog cues' real sample counts.
use super::*;
use giants_game::audio_sequence::{Backend, Route};

/// Cues of the acquired sequence with their actual catalog durations.
pub(super) struct Catalog {
    pub seconds: std::collections::BTreeMap<u32, f32>,
}
impl Catalog {
    /// Resolve the actual cues once for the active mission. An absent cue
    /// refuses here rather than becoming a silent acknowledged sequence.
    pub fn prepare(active: &mut Active) -> Result<Self, String> {
        let resources = active.payload.plan.resources();
        if active.audio_registry.is_none() {
            active.audio_registry = Some(giants_game::gameplay_sound_bank::Registry::prepare(
                &resources.classes.visits,
                false,
            )?);
        }
        let (language, _) = giants_game::gameplay_sound_bank::voice_language(
            &resources.archives,
            &resources.language,
        )?;
        let registry = active.audio_registry.as_ref().unwrap();
        let mut seconds = std::collections::BTreeMap::new();
        for cue in super::target::DASH_CUES {
            let sound = registry
                .resolve(&resources.archives, &language, cue)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!("Delphi dash cue {cue:#x} is absent from the supplied catalog")
                })?;
            let channels = usize::from(sound.pcm.channels);
            if channels == 0 || sound.pcm.samples.is_empty() || sound.pcm.sample_rate == 0 {
                return Err(format!(
                    "Delphi dash cue {cue:#x} has no playable frames in the supplied catalog"
                ));
            }
            seconds.insert(
                cue,
                (sound.pcm.samples.len() / channels) as f32 / sound.pcm.sample_rate as f32,
            );
        }
        Ok(Self { seconds })
    }
}
/// Requested voices of the owner's sequence: transport handle to catalog cue.
#[derive(Default)]
pub(super) struct Voices {
    next: u32,
    cues: std::collections::BTreeMap<u32, u32>,
}
/// One pass's ordered request transport over the retained voices.
pub(super) struct Transport<'a> {
    ticket: u64,
    owner: ActorId,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
    seconds: &'a std::collections::BTreeMap<u32, f32>,
    voices: &'a mut Voices,
}
impl<'a> Transport<'a> {
    pub fn new(
        ticket: u64,
        owner: ActorId,
        sounds: &'a mut Vec<crate::mission_audio::Event>,
        seconds: &'a std::collections::BTreeMap<u32, f32>,
        voices: &'a mut Voices,
    ) -> Self {
        Self {
            ticket,
            owner,
            sounds,
            seconds,
            voices,
        }
    }
    fn root(&self, key: u64) -> Result<(), String> {
        if key != self.ticket {
            return Err("Delphi dash sequence root differs from the active mission".into());
        }
        Ok(())
    }
    fn send(&mut self, event: crate::mission_audio::Event) {
        self.sounds.push(event);
    }
}
impl Backend for Transport<'_> {
    type Handle = u32;
    fn stop_sound(&mut self, sound: u32, key: u64) -> Result<(), String> {
        self.root(key)?;
        self.send(crate::mission_audio::Event::StopActorSound {
            owner: self.owner,
            sound,
        });
        Ok(())
    }
    fn play(&mut self, sound: u32, key: u64, route: Route) -> Result<u32, String> {
        if route != Route::Local {
            return Err("Delphi dash sequence requires its local route".into());
        }
        self.root(key)?;
        if !self.seconds.contains_key(&sound) {
            return Err("Delphi dash cue is absent from the prepared sequence".into());
        }
        self.voices.next = self
            .voices
            .next
            .checked_add(1)
            .ok_or("Delphi dash voice identity exhausted")?;
        self.voices.cues.insert(self.voices.next, sound);
        self.send(crate::mission_audio::Event::ActorSound {
            owner: self.owner,
            sound,
            kind: giants_game::actor_sound::Kind::Owner,
        });
        Ok(self.voices.next)
    }
    fn duration(&mut self, handle: u32) -> Result<f32, String> {
        let sound = *self
            .voices
            .cues
            .get(&handle)
            .ok_or("Delphi dash voice handle absent")?;
        Ok(self.seconds[&sound])
    }
    fn volume(&mut self, handle: u32, fraction: f32) -> Result<(), String> {
        if !fraction.is_finite() || fraction < 0. || fraction > 1. + 1e-3 {
            return Err("Delphi dash fade outside finite unit profile".into());
        }
        let sound = *self
            .voices
            .cues
            .get(&handle)
            .ok_or("Delphi dash fade voice absent")?;
        self.send(crate::mission_audio::Event::ActorSoundVolume {
            owner: self.owner,
            sound,
            fraction: fraction.clamp(0., 1.),
        });
        Ok(())
    }
    fn stop(&mut self, handle: u32) -> Result<(), String> {
        let sound = self
            .voices
            .cues
            .remove(&handle)
            .ok_or("Delphi dash stopped voice absent")?;
        self.send(crate::mission_audio::Event::StopActorSound {
            owner: self.owner,
            sound,
        });
        Ok(())
    }
}
