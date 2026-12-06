//! One launch-owned clock, sampled through menus and gameplay. The ordinary
//! application exposes no native debug slow/fixed/synthetic commands; their
//! producers remain external to this explicit normal profile.
use giants_game::{
    arithmetic::Precision,
    frame_clock::{self, Counter},
};
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT_SOURCE: AtomicU64 = AtomicU64::new(1);
fn next_source() -> u64 {
    // Keep the declared Rust baseline as well as newer toolchains: this is the
    // same checked relaxed update without the renamed convenience method.
    let mut previous = NEXT_SOURCE.load(Ordering::Relaxed);
    loop {
        let next = previous.checked_add(1).expect("clock identity exhausted");
        match NEXT_SOURCE.compare_exchange_weak(
            previous,
            next,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(value) => return value,
            Err(value) => previous = value,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Stamp {
    pub source: u64,
    pub frame: u64,
    pub revision: u64,
    pub state: frame_clock::State,
}
struct Platform;
impl Counter for Platform {
    fn milliseconds(&mut self) -> Result<u32, String> {
        #[cfg(windows)]
        {
            #[link(name = "winmm")]
            unsafe extern "system" {
                fn timeGetTime() -> u32;
            }
            // Win32's no-argument DWORD counter; no original code is called.
            Ok(unsafe { timeGetTime() })
        }
        #[cfg(not(windows))]
        {
            static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            Ok(START
                .get_or_init(std::time::Instant::now)
                .elapsed()
                .as_millis() as u32)
        }
    }
}
pub(crate) struct Clock {
    process: frame_clock::Process,
    platform: Option<Platform>,
    source: u64,
    frame: u64,
    revision: u64,
    failure: Option<String>,
}
impl Clock {
    pub(crate) fn begin() -> Self {
        Self::new(
            frame_clock::Process::start_process(Precision::Double53),
            Some(Platform),
        )
    }
    fn new(process: frame_clock::Process, platform: Option<Platform>) -> Self {
        Self {
            process,
            platform,
            source: next_source(),
            frame: 0,
            revision: 0,
            failure: None,
        }
    }
    fn modes() -> frame_clock::Modes {
        frame_clock::Modes {
            synthetic: false,
            slow: false,
            fixed: false,
            scale: 1.,
        }
    }
    fn next(&self) -> Result<(u64, u64), String> {
        Ok((
            self.frame.checked_add(1).ok_or("clock frame exhausted")?,
            self.revision
                .checked_add(1)
                .ok_or("clock revision exhausted")?,
        ))
    }
    fn sample_inner(&mut self) -> Result<(), String> {
        let (frame, revision) = self.next()?;
        let source = self
            .platform
            .as_mut()
            .ok_or("actual platform clock absent")?;
        self.process.sample(Self::modes(), source)?;
        self.frame = frame;
        self.revision = revision;
        Ok(())
    }
    fn reset_inner(&mut self) -> Result<(), String> {
        let revision = self
            .revision
            .checked_add(1)
            .ok_or("clock revision exhausted")?;
        let source = self
            .platform
            .as_mut()
            .ok_or("actual platform clock absent")?;
        self.process.reset(false, source)?;
        self.revision = revision;
        Ok(())
    }
    fn check(&self) -> Result<(), String> {
        if let Some(error) = &self.failure {
            return Err(format!("shared clock is quarantined: {error}"));
        }
        Ok(())
    }
    fn run(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        self.check()?;
        let result = operation(self);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    pub(crate) fn sample(&mut self) -> Result<(), String> {
        self.run(Self::sample_inner)
    }
    pub(crate) fn reset(&mut self) -> Result<(), String> {
        self.run(Self::reset_inner)
    }
    pub(crate) fn current(&self) -> Result<Stamp, String> {
        self.check()?;
        if self.frame == 0 {
            return Err("process clock has no actual frame publication".into());
        }
        Ok(Stamp {
            source: self.source,
            frame: self.frame,
            revision: self.revision,
            state: self.process.current()?,
        })
    }
    #[cfg(test)]
    pub(crate) fn for_control() -> Self {
        // Explicit supplied origin/state for the established CPU controls;
        // never a replacement for missing launch or a live OS backend.
        let (state, _) = frame_clock::Process::start_process(Precision::Double53).prefix();
        Self::new(
            frame_clock::Process::from_snapshot(state, 0, Precision::Double53),
            None,
        )
    }
    #[cfg(test)]
    pub(crate) fn sample_supplied(&mut self, milliseconds: u32) -> Result<(), String> {
        self.check()?;
        struct Supplied(u32);
        impl Counter for Supplied {
            fn milliseconds(&mut self) -> Result<u32, String> {
                Ok(self.0)
            }
        }
        let (frame, revision) = self.next()?;
        self.process
            .sample(Self::modes(), &mut Supplied(milliseconds))?;
        self.frame = frame;
        self.revision = revision;
        Ok(())
    }
}
pub(crate) fn update(
    mut runtime: bevy::prelude::ResMut<crate::mission_runtime::Runtime>,
    mut reported: bevy::prelude::Local<bool>,
) {
    let Some(clock) = runtime.clock.as_mut() else {
        return;
    };
    if let Err(error) = clock.sample()
        && !*reported
    {
        *reported = true;
        bevy::log::error!("process_clock_refused error={error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_platform_reset_changes_the_same_publication_and_retains_counters() {
        let mut clock = Clock::begin();
        assert!(clock.current().is_err());
        clock.sample().unwrap();
        let before = clock.current().unwrap();
        clock.reset().unwrap();
        let after = clock.current().unwrap();
        assert_eq!(
            (after.source, after.frame, after.revision),
            (before.source, before.frame, before.revision + 1)
        );
        assert_eq!(
            (
                after.state.last_ms,
                after.state.virtual_ms,
                after.state.deadline_ms
            ),
            (
                before.state.last_ms,
                before.state.virtual_ms,
                before.state.deadline_ms
            )
        );
        assert_eq!(
            (
                after.state.warmup,
                after.state.seconds,
                after.state.smoothed_seconds,
                after.state.blend
            ),
            (0, 0.025, 0.025, 0.)
        );
        clock.sample().unwrap();
        assert_eq!(clock.current().unwrap().frame, after.frame + 1);
    }
    #[test]
    fn supplied_counter_fixture_does_not_substitute_a_missing_live_platform() {
        let mut clock = Clock::for_control();
        clock.sample_supplied(1000).unwrap();
        assert!(clock.sample().is_err());
        assert!(clock.current().is_err());
        assert!(clock.sample_supplied(1016).is_err());
    }
}
