use super::reference_frame_tests::Case;
use super::*;
use crate::{animation_epoch::Stamp, kabuto_initial::Factory};
fn geometry_words(s: crate::kabuto_submission::State) -> Vec<u32> {
    std::iter::once(u32::from(s.enabled))
        .chain(
            s.position
                .into_iter()
                .chain(s.direction)
                .chain(s.scale)
                .chain([s.weight])
                .map(f32::to_bits),
        )
        .chain([s.flags, s.state_word])
        .collect()
}
fn contact_words(s: crate::kabuto_classification::Contact) -> Vec<u32> {
    std::iter::once(s.floor)
        .chain(s.plane)
        .map(f32::to_bits)
        .chain([s.support, s.hit, s.support_part, s.support_triangle])
        .collect()
}
pub(super) fn probe(
    factory: &Factory,
    foreign: &Factory,
    s: &mut Session,
    owner: Id,
    number: u64,
    case: Case,
    stamp: &mut Stamp,
) {
    let executable = std::env::var_os("GIANTS_KABUTO_EXECUTABLE").unwrap();
    let ranges =
        crate::kabuto_primary_tail::CameraRanges::read(std::path::Path::new(&executable)).unwrap();
    let mut world = super::primary_tail_tests::World::ordinary(
        factory,
        &ranges,
        owner,
        number,
        case == Case::FrameTailFailure,
    );
    assert!(factory.captured_completed_frame(s, owner, number).is_err());
    assert!(
        foreign
            .complete_frame(s, owner, number, stamp, &mut world)
            .is_err()
    );
    assert!(
        factory
            .complete_frame(s, owner, number + 1, stamp, &mut world)
            .is_err()
    );
    assert_eq!(world.widget_count(), 0);
    let result = factory.complete_frame(s, owner, number, stamp, &mut world);
    if case == Case::FrameStale {
        assert!(result.unwrap_err().contains("affine is stale"));
        assert!(s.kabuto_group(owner).unwrap().completed_frame.is_none());
        assert_eq!(
            s.kabuto_group(owner).unwrap().primary_tail_completed,
            Some(number)
        );
        assert!(factory.captured_completed_frame(s, owner, number).is_err());
        assert!(
            s.begin_kabuto_motion_history(owner, number + 1, [0; 8])
                .is_err()
        );
    } else if case == Case::FrameTailFailure {
        assert!(result.unwrap_err().contains("late tail widget"));
        let g = s.kabuto_group(owner).unwrap();
        assert!(g.completed_frame.is_none());
        assert!(g.primary_tail_completed.is_none());
        assert_eq!(g.motion.mode, 99);
        assert!(factory.captured_completed_frame(s, owner, number).is_err());
        assert!(
            s.begin_kabuto_motion_history(owner, number + 1, [0; 8])
                .is_err()
        );
    } else {
        let done = result.unwrap();
        assert!(done.current(s));
        assert_eq!((done.owner(), done.number()), (owner, number));
        assert_ne!(done.epoch(), 0);
        assert_eq!(world.widget_count(), 21);
        assert_eq!(
            factory.captured_completed_frame(s, owner, number).unwrap(),
            done
        );
        assert!(
            factory
                .complete_frame(s, owner, number, stamp, &mut world)
                .is_err()
        );
        assert!(
            s.begin_kabuto_motion_history(owner, number, [0; 8])
                .is_err()
        );
        assert!(s.begin_kabuto_motion_history(owner, 0, [0; 8]).is_err());
        let g = s.kabuto_group(owner).unwrap();
        let targets = g.reference_query.targets.unwrap();
        let geometry = g.query_geometry.header.unwrap();
        let contact = g.contact;
        let links = g.primary_tail_links;
        let action_target = g.charge.target;
        let rates = g.motion.model;
        let data = s.get(owner).unwrap().seed.storage.data().unwrap().to_vec();
        assert!(
            s.begin_kabuto_motion_history(owner, number + 1, [0, 0, 32, 0, 0, 0, 0, 0])
                .unwrap()
        );
        assert!(!done.current(s));
        assert!(factory.captured_completed_frame(s, owner, number).is_err());
        let g = s.kabuto_group(owner).unwrap();
        assert_eq!(g.motion.previous_model, rates);
        assert_eq!(g.reference_query.targets.unwrap().raw, targets.raw);
        assert_eq!(
            g.reference_query.targets.unwrap().retained,
            targets.retained
        );
        assert_eq!(
            geometry_words(g.query_geometry.header.unwrap()),
            geometry_words(geometry)
        );
        assert_eq!(contact_words(g.contact), contact_words(contact));
        assert_eq!(g.charge.target, action_target);
        assert_eq!(g.primary_tail_links.interaction, links.interaction);
        // Prior receipts stay intact. Current-frame captures cannot accept them;
        // real producers overwrite their own frame numbers as they execute.
        assert_eq!(g.animation_gravity_completed, Some(number));
        assert_eq!(g.primary_tail_completed, Some(number));
        assert_eq!(s.get(owner).unwrap().seed.storage.data().unwrap(), data);
        factory
            .advance_motion_prefix(
                s,
                owner,
                number + 1,
                crate::kabuto_motion_prefix::Frame {
                    global_seconds: 1. / 60.,
                    areas: &[],
                    sensitivity: 1.,
                    local_owner: true,
                    skip_heading: false,
                    parent_present: false,
                },
            )
            .unwrap();
        super::motion_tests::classify(factory, s, owner, number + 1).unwrap();
        let g = s.kabuto_group(owner).unwrap();
        assert_eq!(g.motion_prefix_completed, Some(number + 1));
        assert_eq!(g.classification_completed, Some(number + 1));
        assert_eq!(g.animation_gravity_completed, Some(number));
        assert_eq!(g.pending.len(), 4);
        assert!(
            s.begin_kabuto_motion_history(owner, number + 2, [0; 8])
                .is_err()
        );
    }
}
