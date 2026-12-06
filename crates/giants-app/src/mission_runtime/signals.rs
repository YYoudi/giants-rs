//! Ticket-owned consumers of the one process clock, plus local noise/areas.
//! A published clock copy is a receipt, not a separately advancing time owner.
//! Native world admission and the complete callback schedule remain separate.
use giants_game::{arithmetic::Precision, frame_clock, resident_states::Id, world_noise::Noise};

#[derive(Default)]
pub(super) struct State {
    pub(super) weapon_step: Option<u64>,
    pub(super) weapon_command_step: Option<u64>,
    pub(super) weapon_failure: Option<String>,
    owner: Option<Id>,
    clock: Option<frame_clock::State>,
    frames: u64,
    stamp: Option<(u64, u64, u64)>,
    pub(super) noise: Noise<Id>,
    pub(super) areas: giants_game::slow_areas::Pool<Id>,
}
impl State {
    pub(super) fn current(&self) -> Option<(u64, frame_clock::State)> {
        self.clock.map(|c| (self.frames, c))
    }
    pub(super) fn publish(
        &mut self,
        owner: Id,
        stamp: crate::process_clock::Stamp,
    ) -> Result<(), String> {
        if self.owner.is_some_and(|old| old != owner) {
            return Err("mission clock controlled owner changed".into());
        }
        if let Some((source, frame, revision)) = self.stamp
            && (source != stamp.source || stamp.frame <= frame || stamp.revision <= revision)
        {
            return Err("mission clock publication is foreign, stale or repeated".into());
        }
        let next = stamp.state;
        self.owner = Some(owner);
        self.clock = Some(next);
        self.frames = self
            .frames
            .checked_add(1)
            .ok_or("mission clock frame exhausted")?;
        self.stamp = Some((stamp.source, stamp.frame, stamp.revision));
        // The owned namespace is advanced before ordinary actor callbacks.
        // Current normal input exposes no slow-area weapon/birth action; a
        // future producer must register actual owners rather than assume areas.
        let _retired = self
            .areas
            .advance(next.seconds, Precision::Double53)
            .map_err(str::to_owned)?;
        Ok(())
    }
    pub(super) fn publish_noise(&mut self, owner: Id, position: [f32; 3]) -> Result<f32, String> {
        if self.owner != Some(owner) {
            return Err("mission noise requires its actual clock owner".into());
        }
        let clock = self.clock.ok_or("mission noise clock not sampled")?;
        if !position.into_iter().all(f32::is_finite) {
            return Err("mission noise position is nonfinite".into());
        }
        self.noise.publish(owner, clock.elapsed_seconds, position);
        Ok(clock.elapsed_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_and_foreign_process_publications_preserve_the_last_receipt() {
        let mut session = giants_game::resident_states::Session::new(73);
        let seed = giants_game::state_storage::Seed {
            storage: giants_game::state_storage::Storage::new(
                giants_game::state_storage::Profile::Debug,
            ),
            transitions: vec![],
            unexecuted: vec![],
            diagnostics: vec![],
            unresolved: vec![],
        };
        let owner = session.register(0, &seed, &[], Default::default()).unwrap();
        let mut clock = crate::process_clock::Clock::for_control();
        clock.sample_supplied(1000).unwrap();
        let receipt = clock.current().unwrap();
        let mut state = State::default();
        state.publish(owner, receipt).unwrap();
        assert!(state.publish(owner, receipt).is_err());
        let mut other = crate::process_clock::Clock::for_control();
        other.sample_supplied(1016).unwrap();
        assert!(state.publish(owner, other.current().unwrap()).is_err());
        assert_eq!(state.current().unwrap().0, 1);
        clock.sample_supplied(1016).unwrap();
        state.publish(owner, clock.current().unwrap()).unwrap();
        assert_eq!(state.current().unwrap().0, 2);
    }
    #[test]
    fn clock_and_emissions_keep_the_ticket_owner_and_reset_on_new_session() {
        use giants_game::{
            resident_states::Session,
            state_storage::{Profile, Seed, Storage},
        };
        let seed = Seed {
            storage: Storage::new(Profile::Debug),
            transitions: vec![],
            unexecuted: vec![],
            diagnostics: vec![],
            unresolved: vec![],
        };
        let mut session = Session::new(19);
        let owner = session.register(0, &seed, &[], Default::default()).unwrap();
        let foreign = Session::new(20)
            .register(0, &seed, &[], Default::default())
            .unwrap();
        let mut clock = crate::process_clock::Clock::for_control();
        let mut sample = |state: &mut State, owner, ms| {
            clock.sample_supplied(ms)?;
            state.publish(owner, clock.current()?)
        };
        let mut state = State::default();
        assert!(state.publish_noise(owner, [0.; 3]).is_err());
        sample(&mut state, owner, 0).unwrap();
        assert_eq!(state.clock.unwrap().last_ms, 0);
        sample(&mut state, owner, 12).unwrap();
        sample(&mut state, owner, 28).unwrap();
        assert_eq!(state.frames, 3);
        let now = state.clock.unwrap().elapsed_seconds;
        assert_eq!(state.publish_noise(owner, [1., 2., 3.]).unwrap(), now);
        assert_eq!(
            (state.noise.owner, state.noise.position),
            (Some(owner), [1., 2., 3.])
        );
        assert!(sample(&mut state, foreign, 29).is_err());
        assert!(state.publish_noise(foreign, [4.; 3]).is_err());
        assert!(state.publish_noise(owner, [f32::NAN; 3]).is_err());
        assert_eq!(state.noise.position, [1., 2., 3.]);
        let mut fresh = State::default();
        sample(&mut fresh, foreign, 32).unwrap();
        assert_eq!(fresh.noise.owner, None);
        assert_eq!(fresh.noise.seconds, 0.);
        assert_eq!(fresh.frames, 1);
        fresh
            .areas
            .insert(
                giants_game::slow_areas::Birth {
                    owner: foreign,
                    center: [1., 2., 3.],
                    radius: 4.,
                    seconds: 0.02,
                    factor: 0.5,
                },
                Precision::Double53,
            )
            .unwrap();
        sample(&mut fresh, foreign, 48).unwrap();
        assert_eq!(
            fresh
                .areas
                .snapshot(|id| if id == foreign {
                    Ok(77)
                } else {
                    Err("wrong owner".into())
                })
                .unwrap()[0]
                .source_owner,
            77
        );
        sample(&mut fresh, foreign, 64).unwrap();
        assert!(fresh.areas.records().is_empty());
    }
}
