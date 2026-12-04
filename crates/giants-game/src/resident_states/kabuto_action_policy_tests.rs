use super::reference_frame_tests::Case;
use super::*;
use crate::{
    kabuto_action_policy as policy, kabuto_action_select as select, kabuto_initial::Factory,
};
struct World {
    fail: bool,
    threshold: f32,
    calls: usize,
}
impl policy::Services for World {
    fn sound(
        &mut self,
        s: &mut Session,
        owner: Id,
        kind: select::Sound,
        id: u32,
    ) -> Result<(), String> {
        self.calls += 1;
        assert!(matches!(kind, select::Sound::Stop));
        assert_eq!(id, 0x472);
        assert!(s.kabuto_group(owner).unwrap().action_policy.running);
        // A declared original-entry mutation distinguishes live motion from a
        // stale pre-callback sample. It is not real gameplay input acceptance.
        let a = s.residents.get_mut(&owner.serial).unwrap();
        a.kabuto_group.as_mut().unwrap().motion.velocity[2] = self.threshold;
        a.construction_fields.as_mut().unwrap().object_flags |= 0x400;
        if self.fail {
            Err("declared policy sound refused after effects".into())
        } else {
            Ok(())
        }
    }
    fn network(
        &mut self,
        s: &Session,
        owner: Id,
    ) -> Result<crate::kabuto_resource_phase::Network, String> {
        self.calls += 1;
        Ok(crate::kabuto_resource_phase::Network {
            session_mode: 4,
            peer_ids: vec![19],
            local_peer: 19,
            owner_word: s
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .dispatch_context,
        })
    }
    fn notify(
        &mut self,
        s: &mut Session,
        owner: Id,
        kind: select::Sound,
        alias: select::PacketWord,
        packet: &mut u32,
    ) -> Result<(), String> {
        self.calls += 1;
        assert!(matches!(
            (kind, alias),
            (select::Sound::Stop, select::PacketWord::RetainedTime)
        ));
        assert_eq!(*packet, 0x472);
        assert_eq!(
            s.kabuto_group(owner)
                .unwrap()
                .action_policy
                .caller
                .unwrap()
                .retained_time,
            0x472
        );
        *packet ^= 0x12340000;
        Ok(())
    }
}
struct Selector {
    random: crate::audio_parameters::Random,
    peers: [u32; 1],
    sounds: Vec<u32>,
}
struct Commit {
    notices: usize,
}
impl crate::kabuto_animation_commit::World for Commit {
    fn network<'a>(
        &'a self,
        s: &Session,
        owner: Id,
    ) -> Result<crate::kabuto_geometry_mode::NotificationContext<'a>, String> {
        Ok(crate::kabuto_geometry_mode::NotificationContext {
            session_mode: 4,
            peer_ids: &[19],
            local_peer: 19,
            owner_word: s
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .dispatch_context,
        })
    }
    fn notify(
        &mut self,
        s: &mut Session,
        owner: Id,
        request: crate::animation_channels::Request,
    ) -> Result<(), String> {
        self.notices += 1;
        assert_eq!(
            u32::from(request.slot),
            s.kabuto_group(owner)
                .unwrap()
                .action_select_scratch
                .unwrap()
                .slot
        );
        Ok(())
    }
}
impl select::Services for Selector {
    fn other_reference_present(&self, s: &Session, owner: Id) -> Result<bool, String> {
        let p = s.get(owner).unwrap().seed.storage.data().unwrap();
        Ok(u32::from_le_bytes(p[8..12].try_into().unwrap()) != 0)
    }
    fn definition_slot(&self, s: &Session, owner: Id, key: u32) -> Result<u32, String> {
        s.kabuto_group(owner)
            .unwrap()
            .cold_animation_cache
            .as_ref()
            .unwrap()
            .entries()
            .get(key as usize)
            .map(|e| e.definition.animation as u32)
            .ok_or_else(|| "actual cold definition absent".into())
    }
    fn random(&mut self, _: &Session, _: Id, upper: u32) -> Result<u32, String> {
        Ok((self.random.next_15() * upper) >> 15)
    }
    fn sound(
        &mut self,
        s: &mut Session,
        owner: Id,
        _: select::Sound,
        id: u32,
    ) -> Result<(), String> {
        assert!(s.kabuto_group(owner).unwrap().action_select_running);
        self.sounds.push(id);
        Ok(())
    }
    fn network<'a>(
        &'a self,
        s: &Session,
        owner: Id,
    ) -> Result<crate::kabuto_geometry_mode::NotificationContext<'a>, String> {
        Ok(crate::kabuto_geometry_mode::NotificationContext {
            session_mode: 4,
            peer_ids: &self.peers,
            local_peer: 19,
            owner_word: s
                .get(owner)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .dispatch_context,
        })
    }
    fn notify(
        &mut self,
        _: &mut Session,
        _: Id,
        _: select::Sound,
        _: select::PacketWord,
        packet: &mut u32,
    ) -> Result<(), String> {
        *packet ^= 0x12340000;
        Ok(())
    }
}
pub(super) fn probe(
    factory: &Factory,
    foreign: &Factory,
    s: &mut Session,
    owner: Id,
    number: u64,
    case: Case,
    animation: &mut crate::actor_animation_phase::Services<'_>,
) {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let charge = factory.captured_action_charge(s, owner, number).unwrap();
    let decision = s
        .kabuto_group(owner)
        .unwrap()
        .resource_phase_view
        .unwrap()
        .resources
        .unwrap();
    let mut world = World {
        fail: case == Case::PolicyFailure,
        threshold: globals.scalar(0x6ec).unwrap(),
        calls: 0,
    };
    assert!(factory.captured_action_policy(s, owner, number).is_err());
    assert!(
        foreign
            .advance_action_policy(s, owner, number, &mut world)
            .is_err()
    );
    assert!(
        factory
            .advance_action_policy(s, owner, number + 1, &mut world)
            .is_err()
    );
    assert_eq!(world.calls, 0);
    let result = factory.advance_action_policy(s, owner, number, &mut world);
    let g = s.kabuto_group(owner).unwrap();
    assert!(!g.action_policy.running);
    assert_eq!(g.pending.len(), 4);
    assert_eq!(g.motion_history, Some(number));
    assert!(g.action_select_completed.is_none());
    assert!(g.animation_commit_completed.is_none());
    assert!(g.primary_tail_completed.is_none());
    if world.fail {
        assert!(result.unwrap_err().contains("policy sound refused"));
        assert_eq!(world.calls, 1);
        assert!(g.geometry_transition_failure.is_some());
        assert!(g.action_policy.completed.is_none());
        assert_eq!(g.motion.velocity[2], world.threshold);
        assert_eq!(
            g.action_policy.caller.unwrap().retained_time,
            charge.caller.retained_time
        );
        assert!(factory.captured_action_policy(s, owner, number).is_err());
    } else {
        let view = result.unwrap();
        assert_eq!((view.owner, view.number), (owner, number));
        if matches!(
            case,
            Case::PolicySelection | Case::FrameSelection | Case::FrameStale
        ) {
            assert!(view.input.is_none());
            assert_eq!(world.calls, 0);
            assert_eq!(
                view.next,
                policy::Next::Selection(select::Next::CheckSelection)
            );
            assert_eq!(view.caller.slot, charge.caller.slot);
            assert_eq!(
                factory.resolve_action_policy(s, owner, number).unwrap(),
                select::Continuation::Commit
            );
            let g = s.kabuto_group(owner).unwrap();
            assert!(g.action_select_completed.is_none());
            assert_eq!(g.action_gate_completed, Some(number));
            let mut commit = Commit { notices: 0 };
            let committed = factory
                .commit_resolved_actions(s, owner, number, None, animation, &mut commit)
                .unwrap();
            assert!(committed.animation_processed);
            assert_eq!(
                s.kabuto_group(owner).unwrap().animation_commit_completed,
                Some(number)
            );
            assert!(factory.resolve_action_policy(s, owner, number).is_err());
        } else {
            assert_eq!(view.next, policy::Next::Locomotion);
            assert_eq!(view.input.unwrap().previous_clip, decision.slot);
            assert_eq!(
                view.input.unwrap().previous_definition,
                decision.previous_selection as i32
            );
            assert_eq!(view.caller.retained_time, 0x12340472);
            assert_eq!(world.calls, 3);
            assert!(factory.resolve_action_policy(s, owner, number).is_err());
            let mut selector = Selector {
                random: crate::audio_parameters::Random(17),
                peers: [19],
                sounds: vec![],
            };
            assert!(
                foreign
                    .select_admitted_actions(s, owner, number, &mut selector)
                    .is_err()
            );
            let next = factory
                .select_admitted_actions(s, owner, number, &mut selector)
                .unwrap();
            assert_eq!(
                s.kabuto_group(owner).unwrap().action_select_completed,
                Some(number)
            );
            assert!(
                factory
                    .select_admitted_actions(s, owner, number, &mut selector)
                    .is_err()
            );
            let continuation = factory.resolve_actions(s, owner, number).unwrap();
            assert_eq!(
                continuation == select::Continuation::HeldReferences,
                next == select::Next::HeldReferences
            );
            assert_eq!(continuation, select::Continuation::Commit);
            let mut commit = Commit { notices: 0 };
            let committed = factory
                .commit_resolved_actions(s, owner, number, None, animation, &mut commit)
                .unwrap();
            assert!(committed.animation_processed);
        }
        assert!(factory.captured_action_policy(s, owner, number).is_ok());
    }
    let calls = world.calls;
    assert!(
        factory
            .advance_action_policy(s, owner, number, &mut world)
            .is_err()
    );
    assert_eq!(world.calls, calls);
    assert_eq!(
        s.kabuto_group(owner).unwrap().animation_commit_completed,
        (case != Case::PolicyFailure).then_some(number)
    );
    assert!(
        s.begin_kabuto_motion_history(owner, number + 1, [0; 8])
            .is_err()
    );
    if matches!(
        case,
        Case::Frame | Case::FrameTailFailure | Case::FrameSelection | Case::FrameStale
    ) {
        super::frame_tests::probe(factory, foreign, s, owner, number, case, animation.stamp);
    }
}
