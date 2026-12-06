//! Narrow projection of the actual configuration-start reset, not completion of
//! the original configuration provider or an audio-device acknowledgement.
use bevy::prelude::Resource;
use giants_game::startup_playback::Playback;

#[derive(Resource)]
pub(crate) struct Configuration {
    playback: Playback,
    combat_process: Option<giants_game::mission_guard_state::Process>,
    spell_access: Option<giants_game::spell_access::Process>,
    input_context: Option<giants_game::input_context::Process>,
    clock: Option<crate::process_clock::Clock>,
    dialogs: Option<crate::mission_runtime::dialogs::Dialogs>,
}

impl Configuration {
    /// Called by launch before dispatching options. The Rust CLI currently
    /// accepts neither native no-play nor safe-mode options; unsupported options
    /// still fail there, and option values must never be scanned as options.
    pub(crate) fn begin() -> Self {
        let mut playback = Playback::default();
        playback.begin_configuration();
        let mut combat_process = giants_game::mission_guard_state::Process::start_process();
        combat_process
            .begin_configuration()
            .expect("fresh process configuration prefix");
        Self {
            playback,
            combat_process: Some(combat_process),
            spell_access: Some(giants_game::spell_access::Process::start_process()),
            input_context: Some(giants_game::input_context::Process::start_process()),
            clock: Some(crate::process_clock::Clock::begin()),
            dialogs: Some(crate::mission_runtime::dialogs::Dialogs::begin()),
        }
    }

    pub(crate) fn playback(&self) -> Playback {
        self.playback
    }
    pub(crate) fn take_combat_process(
        &mut self,
    ) -> Option<giants_game::mission_guard_state::Process> {
        self.combat_process.take()
    }
    pub(crate) fn take_spell_access(&mut self) -> Option<giants_game::spell_access::Process> {
        self.spell_access.take()
    }
    pub(crate) fn take_input_context(&mut self) -> Option<giants_game::input_context::Process> {
        self.input_context.take()
    }
    pub(crate) fn take_clock(&mut self) -> Option<crate::process_clock::Clock> {
        self.clock.take()
    }
    pub(crate) fn take_dialogs(&mut self) -> Option<crate::mission_runtime::dialogs::Dialogs> {
        self.dialogs.take()
    }
}
