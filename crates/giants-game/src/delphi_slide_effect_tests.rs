use super::*;
use crate::{
    attached_effect_context::{Creation, DamageSmokePhase, Pool},
    resident_states::{Id as Actor, Session},
};

fn setup(ticket: u64) -> (SceneResources, Session, Actor) {
    let root = std::path::PathBuf::from(
        std::env::var_os("GIANTS_DELPHI_ROOT").expect("GIANTS_DELPHI_ROOT"),
    );
    let resources = SceneResources::load(&root, "w_Rstory1.bin", "English").unwrap();
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let weapons = giants_formats::weapons::parse_with_profile(
        &std::fs::read(root.join("Bin/weapondefs.bin")).unwrap(),
        giants_formats::weapons::Profile::Debug,
    )
    .unwrap();
    let factory = crate::delphi_special::Factory::load(&resources, &globals, &weapons).unwrap();
    let mut session = Session::new(ticket);
    let parent = factory
        .construct(
            &mut session,
            crate::delphi_special::Pose {
                position: [0., 0., 30.],
                angles: [0.; 3],
                scale: 1.,
            },
        )
        .unwrap();
    (resources, session, parent)
}
// Explicit CPU sound boundary, never a transport or playback receipt. The
// assertions cover the real prefix visible to a fallible audio implementation.
#[derive(Default)]
struct Boundary {
    fail: bool,
    calls: Vec<(Actor, u32)>,
    stops: Vec<(Actor, u32)>,
}
impl crate::positional_impact::Cue for Boundary {
    fn play(
        &mut self,
        session: &mut Session,
        actor: Actor,
        cue: u32,
        _: &mut Random,
    ) -> Result<(), String> {
        assert!(session.list(0).contains(&actor));
        assert!(!session.list(14).contains(&actor));
        assert_eq!(session.retained_emitter_sound(actor), Some(cue));
        assert_eq!(
            session.get(actor).unwrap().seed.storage.data().unwrap()[0x108..0x10c],
            cue.to_le_bytes()
        );
        self.calls.push((actor, cue));
        if self.fail {
            Err("late required cue refusal".into())
        } else {
            Ok(())
        }
    }
}
impl crate::positional_impact::Stop for Boundary {
    fn stop(&mut self, session: &mut Session, actor: Actor, cue: u32) -> Result<(), String> {
        assert_eq!(session.smoke_effect_stopped(actor), Some(true));
        assert_eq!(session.retained_emitter_sound(actor), Some(cue));
        self.stops.push((actor, cue));
        Ok(())
    }
}
struct Guides;
impl crate::mecc_smoke_effect::Guide for Guides {
    fn point(
        &mut self,
        session: &Session,
        actor: Actor,
        reference: u32,
    ) -> Result<[f32; 3], String> {
        // Actual sampled references, with an explicit supplied affine boundary.
        crate::mecc_smoke_effect::guide_point(
            session,
            actor,
            reference,
            crate::procedural_aim::Matrix::identity(),
        )
    }
}

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT; source ownership with supplied affine/audio boundaries, no runtime acceptance"]
fn source_delphi_slide_retains_two_channels_and_requires_audio_cleanup() {
    let (resources, mut session, parent) = setup(1901);
    let mut contexts = Pool::from_active_resources(session.ticket(), &resources);
    let mut random = Random(1);
    let (Creation::Prepared(origin), _) = contexts
        .prepare_extended_invariant("FX_reaper_slide", parent, 0, u32::MAX, &mut random)
        .unwrap()
    else {
        panic!("source absent")
    };
    let mut sound = Boundary::default();
    let actor = contexts
        .activate_slide_effect(origin, &mut session, &resources, &mut random, &mut sound)
        .unwrap();
    assert_eq!(
        contexts.get(origin).unwrap().slide_phase(),
        Some(DamageSmokePhase::Active)
    );
    assert_eq!(contexts.get(origin).unwrap().damage_smoke_phase(), None);
    assert!(session.list(14).contains(&actor));
    let mut stamp = crate::animation_epoch::Stamp::default();
    let mut guides = Guides;
    let first = session
        .advance_retained_emitter(
            actor,
            crate::mecc_smoke_effect::Frame {
                number: 1,
                seconds: 0.,
            },
            &mut contexts,
            &mut random,
            &mut stamp,
            &mut guides,
        )
        .unwrap();
    assert!(first.first && first.children.is_empty());
    session.prepare_actor_affine(parent).unwrap();
    // This cold fixture has no player animation turn; sample an actual declared
    // descriptor so a foreign-parent reference would be distinguishable.
    let parent_clip = *session
        .specification(parent)
        .unwrap()
        .animations
        .keys()
        .next()
        .unwrap();
    session
        .update_references_unblended(parent, parent_clip, 0.)
        .unwrap();
    let own = session.current_reference_matrices(actor).unwrap()[0];
    let parent_reference = session.reference_matrix(parent, 0).unwrap();
    assert_ne!(own.values, parent_reference.values);
    session.prepare_retained_emitter(actor).unwrap();
    let world = session.retained_emitter_world_matrix(actor).unwrap();
    let anchor = world.transform_point([own.values[3], own.values[7], own.values[11]]);
    let parent_position = session
        .get(parent)
        .unwrap()
        .construction_fields
        .as_ref()
        .unwrap()
        .position;
    for axis in 0..3 {
        assert!((anchor[axis] - parent_position[axis]).abs() < 0.0001);
    }
    let before = random.0;
    assert!(
        session
            .advance_smoke_effect(
                actor,
                crate::mecc_smoke_effect::Frame {
                    number: 2,
                    seconds: 1.
                },
                &mut contexts,
                &mut random,
                &mut stamp,
                &mut guides
            )
            .is_err()
    );
    assert_eq!(random.0, before);
    let second = session
        .advance_retained_emitter(
            actor,
            crate::mecc_smoke_effect::Frame {
                number: 2,
                seconds: 1.,
            },
            &mut contexts,
            &mut random,
            &mut stamp,
            &mut guides,
        )
        .unwrap();
    assert!(!second.first);
    assert_eq!(second.children.len(), 2);
    assert_ne!(second.children[0], second.children[1]);
    for child in second.children {
        contexts.release_prepared(child).unwrap();
    }
    contexts.release_slide_effect(origin, &mut session).unwrap();
    assert_eq!(session.smoke_effect_stopped(actor), Some(true));
    assert!(session.destroy_stopped_smoke(actor, &contexts).is_err());
    session
        .stop_retained_emitter_audio(actor, &contexts, &mut sound)
        .unwrap();
    session.destroy_stopped_smoke(actor, &contexts).unwrap();
    assert_eq!(sound.calls, sound.stops);
    assert!(session.get(actor).is_none());
    assert!(session.get(parent).is_some());
    assert!(contexts.active().is_empty());
}

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT; retained late-failure prefix, no audio transport"]
fn source_delphi_slide_late_cue_refusal_keeps_actor_and_blocks_replay() {
    let (resources, mut session, parent) = setup(1902);
    let mut contexts = Pool::from_active_resources(session.ticket(), &resources);
    let mut random = Random(1);
    let (Creation::Prepared(origin), _) = contexts
        .prepare_extended_invariant("FX_reaper_slide", parent, 0, u32::MAX, &mut random)
        .unwrap()
    else {
        panic!("source absent")
    };
    let mut sound = Boundary {
        fail: true,
        ..Default::default()
    };
    let count = session.list(0).len();
    assert!(
        contexts
            .activate_slide_effect(origin, &mut session, &resources, &mut random, &mut sound)
            .is_err()
    );
    let actor = contexts.damage_smoke_actor(origin).unwrap();
    assert_eq!(session.list(0).len(), count + 1);
    assert!(!session.list(14).contains(&actor));
    assert_eq!(contexts.get(origin).unwrap().flags(), 0x20004);
    assert_eq!(
        session.smoke_effect_failure(actor),
        Some("late required cue refusal")
    );
    let before = random.0;
    assert!(
        contexts
            .activate_slide_effect(origin, &mut session, &resources, &mut random, &mut sound)
            .is_err()
    );
    assert_eq!(random.0, before);
    assert_eq!(sound.calls.len(), 1);
    assert!(contexts.release_prepared(origin).is_err());
    assert!(contexts.release_slide_effect(origin, &mut session).is_err());
}

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT; real descendant resources with supplied empty/flat world and progress word, no rendered fidelity"]
fn source_delphi_slide_descendants_use_owned_timed_callbacks() {
    let (resources, mut session, _) = setup(1903);
    let mut contexts = Pool::from_active_resources(session.ticket(), &resources);
    let terrain = giants_formats::gti::Terrain {
        source_flags: 2,
        width: 5,
        height: 5,
        origin: [-80.; 2],
        spacing: 40.,
        height_bounds: [0.; 2],
        fallback_texture: String::new(),
        heights: vec![0.; 25],
        colors: vec![0; 25],
        tags: vec![0; 25],
        consumed_bytes: 0,
        opaque_tail: vec![],
    };
    let mut stamp = crate::animation_epoch::Stamp::default();
    for label in ["fx_reaper_slide_dust", "fx_reaper_slide_rubble"] {
        let image = &resources.classes.models.effects.last().unwrap().image;
        let offset = image.find(label).unwrap().1.offset;
        let mut random = Random(7);
        let (Creation::Prepared(origin), _) = contexts
            .prepare_retirement_offset_invariant(Some(offset), [0., 0., 30.], 0, 0, &mut random)
            .unwrap()
        else {
            panic!("source absent")
        };
        let actor = contexts
            .activate_slide_particle(origin, &mut session, &resources, &mut random)
            .unwrap();
        assert!(contexts.get(origin).is_none());
        let mut expired = false;
        for _ in 0..24 {
            session.begin_timed_positioned_frame(actor).unwrap();
            let mut world =
                crate::cinematic_timed::world::World::new(&terrain, &[], &[], &[], 0.1, &[])
                    .unwrap();
            session
                .prepare_timed_positioned_source(
                    actor,
                    crate::resident_states::TimedEffectSourcePreparation {
                        seconds: 0.1,
                        finalization_time: crate::actor_finalization::Time {
                            global_seconds: 0.1,
                            context: 0,
                            areas: &[],
                        },
                        progress: crate::actor_finalization::PhysicalProgress::PcCallerArgument,
                        pc_argument: Some(0), // Explicit supplied CPU boundary, not a native caller observation.
                    },
                    &mut stamp,
                    &mut world,
                )
                .unwrap();
            if session
                .get(actor)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .object_flags
                & 0x8000
                != 0
            {
                expired = true;
                break;
            }
        }
        assert!(expired);
        session
            .destroy_expired_mixed_particle(actor, &contexts)
            .unwrap();
        assert!(session.get(actor).is_none());
    }
    assert!(contexts.active().is_empty());
}
