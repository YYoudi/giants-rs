use super::*;

struct Empty;
impl crate::kabuto_classification::Peers for Empty {
    fn profile(&mut self, _: u32) -> Result<crate::kabuto_contact::Peer, &'static str> {
        Err("empty prepared scene")
    }
    fn bind_support(&mut self, _: u32, _: u32) -> Result<(), &'static str> {
        Err("empty prepared scene")
    }
}
fn words_line(w: impl IntoIterator<Item = u32>) -> String {
    w.into_iter()
        .map(|v| format!("{v:08x}"))
        .collect::<Vec<_>>()
        .join(" ")
        + "\n"
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; optional private stage-input/receipt exports; no window or sound"]
fn source_kabuto_model_motion_reuses_owned_classified_state_and_preserves_primary() {
    run_model(false, false, false, None);
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; optional private ANM/gravity inputs and receipts; no window or sound"]
fn source_kabuto_animation_gravity_uses_model_phase_and_retains_primary() {
    run_model(true, false, false, None);
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; real completed ANM/model buffers, stale/failed/foreign phase guards; supplied independent physical contexts, no GPU or gameplay claim"]
fn source_kabuto_body_uses_completed_animation_buffers_and_refuses_stale_phases() {
    run_model_with_body(true, false, false, None, true, None);
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; composed owned query/filter with supplied ray/bounds/world entries; no App/GPU/input claim"]
fn source_kabuto_owned_query_publishes_target_and_caller_before_services() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Success),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; late marker refusal must retain query and clock prefix and quarantine replay"]
fn source_kabuto_owned_query_retains_late_refusal() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Failure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; removed owner cannot be restored after a required query service"]
fn source_kabuto_owned_query_does_not_restore_removed_owner() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Clear),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; query must reread real reference and pose after mutating marker entry"]
fn source_kabuto_owned_query_rereads_marker_effects() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Mutate),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; a replacement Session must not inherit the old query failure"]
fn source_kabuto_owned_query_does_not_quarantine_replacement_session() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Replace),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; composed query/effect publication with supplied transform; no GPU or input claim"]
fn source_kabuto_query_feedback_updates_real_final_effect() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Feedback),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; required feedback transform refusal retains query prefix and prevents replay"]
fn source_kabuto_query_feedback_retains_transform_refusal() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::FeedbackFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; ordered query/feedback/mode/transition/header on actual Session, no ordinary input/GPU claim"]
fn source_kabuto_query_geometry_preserves_ordinary_mode_and_laziness() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::GeometryIdle),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; supplied active commands/raw clock/camera, current phase contexts and early-tail result"]
fn source_kabuto_query_geometry_publishes_mode_and_camera_header() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::GeometryCamera),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; late camera refusal retains mode/transition effects and disabled header"]
fn source_kabuto_query_geometry_retains_late_projection_refusal() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::GeometryFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; real query/geometry->common reaction producer/consumer, supplied sound/network/clock entries"]
fn source_kabuto_reaction_admission_uses_retained_caller_and_live_state() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Reaction),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; late sound-provider refusal retains flags and query/mode prefix"]
fn source_kabuto_reaction_admission_retains_provider_refusal() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::ReactionFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; unacquired global request must stop before sound/clock/charge"]
fn source_kabuto_reaction_admission_refuses_unacquired_request() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::ReactionDeferred),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; actual reaction/resource caller into the no-edge action prefix"]
fn source_kabuto_action_charge_preserves_owned_caller() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Charge),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; real retained charge, target provider effects and refusal quarantine"]
fn source_kabuto_action_charge_retains_provider_refusal() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::ChargeFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; real retained charge and owned action stores, supplied status entry"]
fn source_kabuto_action_charge_produces_directed_selection() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::ChargeSelect),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; actual reaction/charge -> ordinary policy -> admitted locomotion selector"]
fn source_kabuto_action_policy_admits_owned_locomotion() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Policy),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; late policy sound refusal keeps effects and quarantines frame"]
fn source_kabuto_action_policy_retains_provider_refusal() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::PolicyFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; actual charge selection -> common gate without selector completion"]
fn source_kabuto_action_policy_resolves_actual_charge_selection() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::PolicySelection),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; actual owned policy/ANM/tail completion admits next history/motion/contact without resets"]
fn source_kabuto_frame_preserves_state_and_admits_next_frame() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::Frame),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; real late tail refusal cannot earn a frame or another history entry"]
fn source_kabuto_frame_refuses_failed_tail() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::FrameTailFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; actual directed charge/ANM/tail route earns next frame without a fake selector"]
fn source_kabuto_frame_accepts_directed_selection() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::FrameSelection),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; tail completion cannot seal a stale actual affine"]
fn source_kabuto_frame_refuses_stale_pose() {
    run_model_with_body(
        true,
        true,
        true,
        None,
        false,
        Some(super::reference_frame_tests::Case::FrameStale),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; optional private post-gravity control inputs/receipts; no window or sound"]
fn source_kabuto_control_force_uses_owned_animated_state_and_preserves_primary() {
    run_model(true, true, false, None);
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; source resource phase and private composed receipts; no window or audio"]
fn source_kabuto_resources_publish_before_services_and_preserve_primary() {
    run_model(true, true, true, None);
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; owned reference bank and declared mutating binding entry; no window or sound"]
fn source_kabuto_held_bank_publishes_and_rereads_owned_callback_effects() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Success),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; retained reference-bank effects and quarantine; no window or sound"]
fn source_kabuto_held_bank_retains_late_failure_and_refuses_replay() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Failure),
    );
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; retained resource sample across live channel/mode changes; no window or sound"]
fn source_kabuto_held_bank_consumes_captured_resource_sample() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Captured),
    );
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; actual setter/zero-second ANM and retained descriptor; no window or sound"]
fn source_kabuto_animation_commit_reuses_owned_channels_and_retained_descriptor() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Commit),
    );
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; retained selector/notification effects on late failure; no window or sound"]
fn source_kabuto_animation_commit_retains_late_notification_failure() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::CommitFailure),
    );
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; owner removal during notification without stale stores; no window or sound"]
fn source_kabuto_animation_commit_refuses_removed_owner() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::CommitClear),
    );
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; owned action selection and external definitions/services; no window or sound"]
fn source_kabuto_action_selection_preserves_directed_continuations_and_packet_aliases() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Actions),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; retained selection gate and actual shared ANM; silent"]
fn source_kabuto_action_gate_commits_only_resolved_selections() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::ActionGate),
    );
}

#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; real Session links/mark/reference-camera; silent"]
fn source_kabuto_primary_tail_uses_owned_links_and_common_camera() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Tail),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; late UI failure retains actual state; silent"]
fn source_kabuto_primary_tail_retains_late_widget_failure() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::TailFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; callback removes owner; silent"]
fn source_kabuto_primary_tail_refuses_removed_owner() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::TailClear),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; late sound failure keeps selection prefix and world writes"]
fn source_kabuto_action_selection_retains_late_sound_failure() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::ActionsFailure),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT/EXECUTABLE; sound callback removes owner without stale restoration"]
fn source_kabuto_action_selection_refuses_removed_owner() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::ActionsClear),
    );
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_ROOT; owner invalidation without stale reference restoration; no window or sound"]
fn source_kabuto_held_bank_does_not_restore_a_removed_owner() {
    run_model(
        true,
        true,
        true,
        Some(super::held_reference_tests::Case::Clear),
    );
}
#[path = "kabuto_resources_phase_tests.rs"]
mod resource_tests;
fn run_model(
    animation: bool,
    control: bool,
    resources: bool,
    handoff: Option<super::held_reference_tests::Case>,
) {
    run_model_with_body(animation, control, resources, handoff, false, None);
}
fn run_model_with_body(
    animation: bool,
    control: bool,
    resources: bool,
    handoff: Option<super::held_reference_tests::Case>,
    body: bool,
    query: Option<super::reference_frame_tests::Case>,
) {
    let (mut factory, _) = super::transition_tests::factories();
    if matches!(
        query,
        Some(
            super::reference_frame_tests::Case::Charge
                | super::reference_frame_tests::Case::Policy
                | super::reference_frame_tests::Case::Frame
                | super::reference_frame_tests::Case::FrameTailFailure
                | super::reference_frame_tests::Case::PolicyFailure
                | super::reference_frame_tests::Case::ChargeFailure
                | super::reference_frame_tests::Case::ChargeSelect
                | super::reference_frame_tests::Case::PolicySelection
                | super::reference_frame_tests::Case::FrameSelection
                | super::reference_frame_tests::Case::FrameStale
        )
    ) {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
        let executable = std::env::var_os("GIANTS_KABUTO_EXECUTABLE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("Giants.exe"));
        let definitions = crate::kabuto_animation_cache::Definitions::read(&executable).unwrap();
        factory.prepare_animation_definitions(&definitions).unwrap();
    }
    let (foreign, _) = super::transition_tests::factories();
    let mut s = Session::new(991);
    let id = factory
        .construct(
            &mut s,
            ColdFrame {
                position: [0., 0., 10.],
                current: [0.; 3],
                previous: [0.; 3],
                angles: [0.; 3],
            },
            Blending::Disabled,
            1,
        )
        .unwrap();
    let mut resource_controls = resource_tests::Controls::default();
    resource_controls.handoff = handoff;
    resource_controls.query = query;
    let mut commits = super::animation_commit_tests::Controls::default();
    let mut actions = super::action_select_tests::Controls::default();
    let mut tails = super::primary_tail_tests::Controls::default();
    let baseline_fields = s.get(id).unwrap().construction_fields.clone().unwrap();
    let baseline_payload = s.get(id).unwrap().seed.storage.data().unwrap().to_vec();
    let baseline_references = s.specifications.get(&id.serial).unwrap().0.clone();
    let mut contexts = crate::attached_effect_context::Pool::new(991, None);
    let mut random = crate::audio_parameters::Random(1);
    let mut stamp = crate::animation_epoch::Stamp(0);
    let mut animation_inputs = String::new();
    let mut animation_receipt = String::new();
    let mut control_inputs = String::new();
    let mut control_receipt = String::new();
    let mut targeted = 0;
    let radius = s.kabuto_group(id).unwrap().radius;
    let root = std::path::PathBuf::from(std::env::var("GIANTS_KABUTO_ROOT").unwrap());
    let body_plan = body.then(|| {
        let source = crate::world_source::resolve(&root, "Kstory1").unwrap();
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
            u32::MAX,
            true,
        )
        .unwrap();
        crate::mission_loading::prepare(&root, menu.request("Kstory1", 0).unwrap())
            .unwrap()
            .instance_plan(&root, "English")
            .unwrap()
    });
    let mut previous_body: Option<crate::player_body::Prepared> = None;
    let mut body_samples = 0;
    let mut changed_body_samples = 0;
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let mut inputs = String::new();
    let mut receipt = String::new();
    let mut moving = 0;
    for case in 0..if animation && !resources { 513 } else { 512 } {
        let stopped_action = case == 511
            && matches!(
                handoff,
                Some(
                    super::held_reference_tests::Case::ActionsFailure
                        | super::held_reference_tests::Case::ActionsClear
                )
            );
        // Independent contexts replay the real preceding phases; resetting this
        // fixture is not acknowledgment of a completed native frame.
        s.specifications.get_mut(&id.serial).unwrap().0 = baseline_references.clone();
        let a = s.residents.get_mut(&id.serial).unwrap();
        a.construction_fields = Some(baseline_fields.clone());
        a.channels = Some(baseline_fields.channels);
        a.mecc_animation_stamp = 0;
        if resources {
            a.mecc_damage = Some(0.);
        }
        let f = a.construction_fields.as_mut().unwrap();
        f.position = [
            case as f32 * 0.125 - 32.,
            (case % 17) as f32 - 8.,
            10. + (case % 5) as f32,
        ];
        f.current = f.position;
        if control {
            f.position[2] = [-100., -10., -1., 1., 50., 100.][case % 6];
            f.current = f.position;
            if case % 7 == 0 {
                f.object_flags |= 0x10;
            }
            if case % 3 == 0 {
                f.object_flags |= 0x8000000;
            }
        }
        f.angles[0] = (case % 27) as f32 * 13.;
        a.affine_cache = None;
        a.seed
            .storage
            .data_mut()
            .unwrap()
            .copy_from_slice(&baseline_payload);
        let p = a.seed.storage.data_mut().unwrap();
        if control {
            // The preceding speed latch is a supplied input. Its next-frame
            // producer runs only in the separately requested resource phase.
            let at = [0x160, 0x164, 0x168, 0x16c][case % 4];
            let incoming = p[at..at + 4].to_vec();
            p[0x160..0x164].copy_from_slice(&incoming);
        }
        for (i, v) in [
            case as f32 - 200.,
            100. - case as f32,
            (case % 13) as f32 - 6.,
        ]
        .into_iter()
        .enumerate()
        {
            p[0xfc + i * 4..0x100 + i * 4].copy_from_slice(&v.to_bits().to_le_bytes());
        }
        if resources {
            // Declared prior resource state, not an original computed output.
            p[0x12c..0x130].copy_from_slice(&u32::from(case % 3 != 0).to_le_bytes());
            p[0x128..0x12c].copy_from_slice(&[0f32, 0.5][case % 2].to_le_bytes());
            p[0x130..0x134].copy_from_slice(&0.2f32.to_le_bytes());
            if case == 511
                && matches!(
                    query,
                    Some(
                        super::reference_frame_tests::Case::ChargeFailure
                            | super::reference_frame_tests::Case::ChargeSelect
                            | super::reference_frame_tests::Case::PolicySelection
                            | super::reference_frame_tests::Case::FrameSelection
                            | super::reference_frame_tests::Case::FrameStale
                    )
                )
            {
                // Supply the resource producer's input, never its output View.
                p[0x15c..0x160].copy_from_slice(&3f32.to_le_bytes());
                p[0x134..0x138].copy_from_slice(&1f32.to_le_bytes());
                p[0x140..0x144].copy_from_slice(&0f32.to_le_bytes());
                p[0x13c..0x140].copy_from_slice(&globals.scalar(0x9e0).unwrap().to_le_bytes());
            }
        }
        if stopped_action {
            // Declared idle inputs to the preceding real motion/model phases,
            // rather than replacing their computed activity output.
            p[0xfc..0x108].fill(0);
        }
        let physics = crate::kabuto_physics::Physics::from_owned_payload(p);
        a.camera_look_angle = Some(0.);
        let g = a.kabuto_group.as_mut().unwrap();
        g.physics = Some(physics);
        g.radius = radius;
        g.motion = Default::default();
        g.motion.velocity = [case as f32 * 0.01, -2., (case % 3) as f32 - 1.];
        if stopped_action {
            g.motion.velocity = [0.; 3];
        }
        g.contact = Default::default();
        g.motion_history = None;
        g.motion_prefix_completed = None;
        g.classification_completed = None;
        g.object_contacts_entered = None;
        g.object_contacts_completed = None;
        g.model_motion_completed = None;
        g.animation_gravity_entered = None;
        g.animation_gravity_completed = None;
        g.control_force_completed = None;
        g.geometry_transition_failure = None;
        g.resource_phase_entered = None;
        g.resource_phase_completed = None;
        g.resource_phase_view = None;
        g.animation_commit_entered = None;
        g.animation_commit_running = false;
        g.animation_commit_completed = None;
        g.animation_commit_current_frame = None;
        g.primary_tail_entered = None;
        g.primary_tail_running = false;
        g.primary_tail_completed = None;
        g.primary_tail_links = crate::kabuto_primary_tail::Links {
            transient: None,
            interaction: None,
            progress: [None; 2],
        };
        g.action_select_entered = None;
        g.action_select_running = false;
        g.action_select_completed = None;
        g.action_select_scratch = None;
        g.action_gate_completed = None;
        g.action_gate_next = None;
        g.action_select_next = None;
        let number = case as u64 + 1;
        let seconds = [0., 0.001, 1. / 60., 0.1][case % 4];
        let command = [0u8, 1, 32, 127, 255, 224, 128];
        let mut commands = [0, 0, command[case % 7], command[(case / 7) % 7], 0, 0, 0, 0];
        if resources {
            let buttons = [0u32, 0x10, 0x800, 0x810][case % 4];
            commands[4..].copy_from_slice(&buttons.to_le_bytes());
        }
        if stopped_action {
            commands[2..4].fill(0);
        }
        s.begin_kabuto_motion_history(id, number, commands).unwrap();
        factory
            .advance_motion_prefix(
                &mut s,
                id,
                number,
                crate::kabuto_motion_prefix::Frame {
                    global_seconds: seconds,
                    areas: &[],
                    sensitivity: 1.,
                    local_owner: true,
                    skip_heading: false,
                    parent_present: false,
                },
            )
            .unwrap();
        let floor = if control && case % 5 == 0 {
            -200f32
        } else {
            0f32
        };
        factory
            .advance_classification(
                &mut s,
                id,
                number,
                crate::kabuto_classification::Scene {
                    owner: 1,
                    objects: &[],
                    peers: &mut Empty,
                },
                |xy| {
                    Ok(crate::physical_ground::Ground {
                        plane: [0., 0., 1., -floor],
                        height: -((f64::from(xy[0]) * 0. + f64::from(xy[1]) * 0.)
                            - f64::from(floor)) as f32,
                        key: [0, 0],
                    })
                },
            )
            .unwrap();
        let context = crate::kabuto_geometry_mode::NotificationContext {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: 0,
        };
        assert!(
            factory
                .advance_model_motion(&mut s, id, number, seconds, &[])
                .is_err()
        );
        factory
            .advance_object_contacts(
                &mut s,
                id,
                number,
                crate::kabuto_object_contacts::Scene {
                    owner: 1,
                    disabled: false,
                    peers: &mut [],
                    context: &context,
                },
                |_, _, _| panic!("empty scene action"),
                |_| {},
            )
            .unwrap();
        let position = s
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position;
        let owner_context = s
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .dispatch_context;
        let areas = [
            crate::object_time::SlowArea {
                source_owner: owner_context,
                center: position,
                radius_squared: 100.,
                factor: 0.,
            },
            crate::object_time::SlowArea {
                source_owner: owner_context.wrapping_add(1),
                center: position,
                radius_squared: 1.,
                factor: [0., 0.1, 0.7, 2.][case % 4],
            },
        ];
        let before = super::motion_tests::snapshot(&s, id);
        let counts = s.counts();
        let lists = (0..15).map(|i| s.list(i)).collect::<Vec<_>>();
        assert!(
            foreign
                .advance_model_motion(&mut s, id, number, seconds, &areas)
                .is_err()
        );
        assert!(
            factory
                .advance_model_motion(&mut s, id, number + 1, seconds, &areas)
                .is_err()
        );
        assert!(
            factory
                .advance_model_motion(&mut s, id, number, f32::NAN, &areas)
                .is_err()
        );
        assert_eq!(before, super::motion_tests::snapshot(&s, id));
        let cache = s.residents.get_mut(&id.serial).unwrap().affine_cache.take();
        assert!(
            factory
                .advance_model_motion(&mut s, id, number, seconds, &areas)
                .is_err()
        );
        s.residents.get_mut(&id.serial).unwrap().affine_cache = cache;
        let g = s.kabuto_group(id).unwrap();
        let fourth = g.motion.model[3].to_bits();
        let mut input = vec![1];
        input.extend(&before[..193]);
        input.extend(g.physics.unwrap().words());
        input.extend([
            seconds.to_bits(),
            globals.words[0x6e0 / 4],
            globals.words[0x6e4 / 4],
            areas.len() as u32,
        ]);
        for a in areas {
            input.extend([
                a.source_owner,
                a.center[0].to_bits(),
                a.center[1].to_bits(),
                a.center[2].to_bits(),
                a.radius_squared.to_bits(),
                a.factor.to_bits(),
            ]);
        }
        // Export the actual stage-entry state BEFORE running the Rust consumer.
        inputs.push_str(&words_line(input));
        let out = factory
            .advance_model_motion(&mut s, id, number, seconds, &areas)
            .unwrap();
        receipt.push_str(&words_line(
            out.model
                .map(f32::to_bits)
                .into_iter()
                .chain([out.world_speed.to_bits()]),
        ));
        let after = super::motion_tests::snapshot(&s, id);
        assert!(before.iter().zip(&after).enumerate().all(|(i, (a, b))| {
            [0x108 / 4, 0x10c / 4, 0x110 / 4, 193 + (0xe4 + 9 * 4) / 4].contains(&i) || a == b
        }));
        let g = s.kabuto_group(id).unwrap();
        assert_eq!(g.motion.model[3].to_bits(), fourth);
        assert_eq!(g.model_motion_completed, Some(number));
        assert_eq!(g.motion_history, Some(number));
        assert_eq!(g.object_contacts_completed, Some(number));
        assert_eq!(g.pending.len(), 4);
        assert_eq!(s.counts(), counts);
        assert_eq!((0..15).map(|i| s.list(i)).collect::<Vec<_>>(), lists);
        assert!(
            factory
                .advance_model_motion(&mut s, id, number, seconds, &areas)
                .is_err()
        );
        assert!(
            s.begin_kabuto_motion_history(id, number + 1, commands)
                .is_err()
        );
        if out.world_speed > 0. {
            moving += 1;
        }
        if animation {
            if case == 255 {
                stamp.0 = u32::MAX;
            }
            if case == 512 {
                // A separate real-resource context crosses an actual required
                // contact event. Missing services must retain ANM effects and
                // prevent gravity, not silently discard the event.
                let spec = s.specification(id).unwrap();
                let (slot, time) = spec
                    .metadata
                    .events
                    .iter()
                    .find_map(|t| {
                        let duration = spec.animations.get(&t.slot)?.template.duration;
                        t.events
                            .iter()
                            .find(|e| {
                                e.kind & 0x10008 != 0 && e.time > 0.02 && e.time < duration - 0.02
                            })
                            .map(|e| (t.slot, e.time))
                    })
                    .expect("Kabuto declared contact event");
                let a = s.residents.get_mut(&id.serial).unwrap();
                let mut channels = a.channels.unwrap();
                crate::animation_channels::select_primary(
                    &mut channels,
                    crate::animation_channels::Request {
                        slot,
                        flags: 1,
                        speed_source: 0,
                        reference_speed: 0.,
                        blend_seconds: 0.,
                    },
                    Blending::Disabled,
                )
                .unwrap();
                channels[0][1] = (time - 0.01).to_bits();
                channels[0][2] = channels[0][1];
                a.channels = Some(channels);
                let f = a.construction_fields.as_mut().unwrap();
                f.channels = channels;
                f.object_flags |= 0x100000;
                let payload = a.seed.storage.data().unwrap().to_vec();
                let epoch = stamp.0;
                let mut services = crate::actor_animation_phase::Services {
                    contexts: &mut contexts,
                    random: &mut random,
                    stamp: &mut stamp,
                    blending: Blending::Disabled,
                };
                let error = factory
                    .advance_animation_gravity(
                        &mut s,
                        id,
                        number,
                        crate::kabuto_animation_gravity::Frame {
                            global_seconds: 0.02,
                            areas: &[],
                            materials: None,
                        },
                        &mut services,
                    )
                    .unwrap_err();
                assert!(error.contains("unsupported service"), "{error}");
                resource_tests::refuse_failed_animation(&factory, &mut s, id, number);
                assert_ne!(services.stamp.0, epoch);
                assert_eq!(s.get(id).unwrap().seed.storage.data().unwrap(), payload);
                assert_ne!(s.get(id).unwrap().channels.unwrap(), channels);
                assert!(s.reference_cache_storage(id).unwrap().sampled);
                let g = s.kabuto_group(id).unwrap();
                assert_eq!(g.animation_gravity_entered, Some(number));
                assert_eq!(g.animation_gravity_completed, None);
                assert!(g.geometry_transition_failure.is_some());
                assert_eq!(g.model_motion_completed, Some(number));
                assert_eq!(g.motion_history, Some(number));
                assert_eq!(g.pending.len(), 4);
                assert!(
                    factory
                        .advance_animation_gravity(
                            &mut s,
                            id,
                            number,
                            crate::kabuto_animation_gravity::Frame {
                                global_seconds: 0.02,
                                areas: &[],
                                materials: None,
                            },
                            &mut services
                        )
                        .is_err()
                );
                assert!(factory.advance_control_force(&mut s, id, number).is_err());
                continue;
            }
            let before = super::motion_tests::snapshot(&s, id);
            let refs = s.reference_cache_storage(id).unwrap();
            let refs_words: Vec<_> = refs
                .matrices
                .iter()
                .flat_map(|m| std::iter::once(m.flags).chain(m.values.map(f32::to_bits)))
                .collect();
            let mut input = vec![seconds.to_bits(), stamp.0, random.0, areas.len() as u32];
            input.extend(&before);
            input.push(refs.matrices.len() as u32);
            input.extend(refs_words);
            for a in areas {
                input.extend([
                    a.source_owner,
                    a.center[0].to_bits(),
                    a.center[1].to_bits(),
                    a.center[2].to_bits(),
                    a.radius_squared.to_bits(),
                    a.factor.to_bits(),
                ]);
            }
            animation_inputs.push_str(&words_line(input));
            let mut services = crate::actor_animation_phase::Services {
                contexts: &mut contexts,
                random: &mut random,
                stamp: &mut stamp,
                blending: Blending::Disabled,
            };
            if control {
                assert!(factory.advance_control_force(&mut s, id, number).is_err());
            }
            assert!(
                foreign
                    .advance_animation_gravity(
                        &mut s,
                        id,
                        number,
                        crate::kabuto_animation_gravity::Frame {
                            global_seconds: seconds,
                            areas: &areas,
                            materials: None
                        },
                        &mut services
                    )
                    .is_err()
            );
            assert!(
                factory
                    .advance_animation_gravity(
                        &mut s,
                        id,
                        number + 1,
                        crate::kabuto_animation_gravity::Frame {
                            global_seconds: seconds,
                            areas: &areas,
                            materials: None
                        },
                        &mut services
                    )
                    .is_err()
            );
            assert!(
                factory
                    .advance_animation_gravity(
                        &mut s,
                        id,
                        number,
                        crate::kabuto_animation_gravity::Frame {
                            global_seconds: f32::NAN,
                            areas: &areas,
                            materials: None,
                        },
                        &mut services
                    )
                    .is_err()
            );
            assert_eq!(before, super::motion_tests::snapshot(&s, id));
            if let Some(plan) = &body_plan {
                assert!(previous_body.as_ref().is_none_or(|b| !b.current(&s)));
                assert!(
                    crate::player_body::Prepared::from_kabuto_frame(
                        plan.resources(),
                        &mut s,
                        id,
                        number,
                    )
                    .is_err()
                );
            }
            let view = factory
                .advance_animation_gravity(
                    &mut s,
                    id,
                    number,
                    crate::kabuto_animation_gravity::Frame {
                        global_seconds: seconds,
                        areas: &areas,
                        materials: None,
                    },
                    &mut services,
                )
                .unwrap();
            let after = super::motion_tests::snapshot(&s, id);
            assert!(before.iter().zip(&after).enumerate().all(|(i, (a, b))| {
                i == 3
                    || (4..40).contains(&i)
                    || [6, 7, 8, 11]
                        .into_iter()
                        .any(|n| i == 193 + (0xe4 + n * 4) / 4)
                    || a == b
            }));
            let mut output = after;
            output.extend([services.stamp.0, services.random.0]);
            output.extend(
                s.reference_cache_storage(id)
                    .unwrap()
                    .matrices
                    .iter()
                    .flat_map(|m| std::iter::once(m.flags).chain(m.values.map(f32::to_bits))),
            );
            animation_receipt.push_str(&words_line(output));
            let g = s.kabuto_group(id).unwrap();
            assert_eq!(g.animation_gravity_entered, Some(number));
            assert_eq!(g.animation_gravity_completed, Some(number));
            assert_eq!(g.model_motion_completed, Some(number));
            assert_eq!(g.motion_history, Some(number));
            assert_eq!(g.pending.len(), 4);
            assert_eq!(view.stamp, services.stamp.0);
            assert_eq!(s.counts(), counts);
            assert_eq!((0..15).map(|i| s.list(i)).collect::<Vec<_>>(), lists);
            if let Some(plan) = &body_plan {
                let snapshot = super::motion_tests::snapshot(&s, id);
                assert!(
                    crate::player_body::Prepared::from_kabuto_frame(
                        plan.resources(),
                        &mut s,
                        id,
                        0,
                    )
                    .is_err()
                );
                assert!(
                    crate::player_body::Prepared::from_kabuto_frame(
                        plan.resources(),
                        &mut s,
                        id,
                        number + 1,
                    )
                    .is_err()
                );
                assert!(
                    crate::player_body::Prepared::from_delphi_frame(
                        plan.resources(),
                        &mut s,
                        id,
                        number,
                    )
                    .is_err()
                );
                let rendered = crate::player_body::Prepared::from_kabuto_frame(
                    plan.resources(),
                    &mut s,
                    id,
                    number,
                )
                .unwrap();
                if previous_body
                    .as_ref()
                    .is_some_and(|old| old.positions != rendered.positions)
                {
                    changed_body_samples += 1;
                }
                assert!(rendered.current(&s));
                assert_eq!(
                    rendered.positions.len(),
                    rendered.model.mesh.positions.len()
                );
                assert_eq!(
                    rendered.positions,
                    s.actor_model_positions(id, 0).unwrap().unwrap()
                );
                assert!(rendered.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(!rendered.vertices(0).is_empty());
                assert_eq!(snapshot, super::motion_tests::snapshot(&s, id));
                // This negative control invalidates a completed partial phase;
                // it does not supply a runtime failure/recovery producer.
                s.residents
                    .get_mut(&id.serial)
                    .unwrap()
                    .kabuto_group
                    .as_mut()
                    .unwrap()
                    .geometry_transition_failure = Some("body refusal control".into());
                assert!(!rendered.current(&s));
                assert!(
                    crate::player_body::Prepared::from_kabuto_frame(
                        plan.resources(),
                        &mut s,
                        id,
                        number,
                    )
                    .is_err()
                );
                s.residents
                    .get_mut(&id.serial)
                    .unwrap()
                    .kabuto_group
                    .as_mut()
                    .unwrap()
                    .geometry_transition_failure = None;
                assert!(rendered.current(&s));
                previous_body = Some(rendered);
                body_samples += 1;
            }
            assert!(
                factory
                    .advance_animation_gravity(
                        &mut s,
                        id,
                        number,
                        crate::kabuto_animation_gravity::Frame {
                            global_seconds: seconds,
                            areas: &areas,
                            materials: None
                        },
                        &mut services
                    )
                    .is_err()
            );
            assert!(
                s.begin_kabuto_motion_history(id, number + 1, commands)
                    .is_err()
            );
            if control {
                let before = super::motion_tests::snapshot(&s, id);
                let header = &before[..193];
                let input = [globals.words[0x5fc / 4], globals.words[0x600 / 4]]
                    .into_iter()
                    .chain(before.iter().copied());
                control_inputs.push_str(&words_line(input));
                assert!(foreign.advance_control_force(&mut s, id, number).is_err());
                assert!(
                    factory
                        .advance_control_force(&mut s, id, number + 1)
                        .is_err()
                );
                let cached = s.residents.get_mut(&id.serial).unwrap().affine_cache.take();
                assert!(factory.advance_control_force(&mut s, id, number).is_err());
                s.residents.get_mut(&id.serial).unwrap().affine_cache = cached;
                assert_eq!(before, super::motion_tests::snapshot(&s, id));
                let view = factory.advance_control_force(&mut s, id, number).unwrap();
                let after = super::motion_tests::snapshot(&s, id);
                assert!(before.iter().zip(&after).enumerate().all(|(i, (a, b))| {
                    [6, 7, 8, 11]
                        .into_iter()
                        .any(|n| i == 193 + (0xe4 + n * 4) / 4)
                        || a == b
                }));
                let mut output = after;
                output.extend([
                    view.speed.to_bits(),
                    view.speed.to_bits(),
                    globals.words[0x5fc / 4],
                    globals.words[0x600 / 4],
                    header[0xd8 / 4] & 0x10,
                ]);
                output.push(if view.desired_velocity.is_some() {
                    3
                } else {
                    0
                });
                if let Some(desired) = view.desired_velocity {
                    output.extend(desired.map(f32::to_bits));
                    targeted += 1;
                }
                control_receipt.push_str(&words_line(output));
                let g = s.kabuto_group(id).unwrap();
                assert_eq!(g.control_force_completed, Some(number));
                assert_eq!(g.animation_gravity_completed, Some(number));
                assert_eq!(g.motion_history, Some(number));
                assert_eq!(g.pending.len(), 4);
                assert_eq!(s.counts(), counts);
                assert_eq!((0..15).map(|i| s.list(i)).collect::<Vec<_>>(), lists);
                assert!(factory.advance_control_force(&mut s, id, number).is_err());
                assert!(
                    s.begin_kabuto_motion_history(id, number + 1, commands)
                        .is_err()
                );
                if resources {
                    resource_controls.advance(
                        &factory,
                        &foreign,
                        &mut s,
                        id,
                        number,
                        seconds,
                        &globals,
                        &mut services,
                    );
                    if let Some(
                        kind @ (super::held_reference_tests::Case::Actions
                        | super::held_reference_tests::Case::ActionGate
                        | super::held_reference_tests::Case::Tail
                        | super::held_reference_tests::Case::TailFailure
                        | super::held_reference_tests::Case::TailClear
                        | super::held_reference_tests::Case::ActionsFailure
                        | super::held_reference_tests::Case::ActionsClear),
                    ) = handoff
                        && (matches!(
                            kind,
                            super::held_reference_tests::Case::Actions
                                | super::held_reference_tests::Case::ActionGate
                                | super::held_reference_tests::Case::Tail
                        ) || case == 511)
                    {
                        actions.advance(
                            (&factory, &foreign),
                            &mut s,
                            id,
                            number,
                            kind,
                            &mut random,
                        );
                    }
                    if let Some(
                        kind @ (super::held_reference_tests::Case::Commit
                        | super::held_reference_tests::Case::ActionGate
                        | super::held_reference_tests::Case::Tail
                        | super::held_reference_tests::Case::TailFailure
                        | super::held_reference_tests::Case::TailClear
                        | super::held_reference_tests::Case::CommitFailure
                        | super::held_reference_tests::Case::CommitClear),
                    ) = handoff
                        && (matches!(
                            kind,
                            super::held_reference_tests::Case::Commit
                                | super::held_reference_tests::Case::ActionGate
                                | super::held_reference_tests::Case::Tail
                        ) || case == 511)
                    {
                        let mut animation = crate::actor_animation_phase::Services {
                            contexts: &mut contexts,
                            random: &mut random,
                            stamp: &mut stamp,
                            blending: if case % 2 == 0 {
                                Blending::Disabled
                            } else {
                                Blending::Enabled
                            },
                        };
                        commits.advance(
                            (&factory, &foreign),
                            &mut s,
                            id,
                            number,
                            kind,
                            &mut animation,
                        );
                        if matches!(
                            kind,
                            super::held_reference_tests::Case::Tail
                                | super::held_reference_tests::Case::TailFailure
                                | super::held_reference_tests::Case::TailClear
                        ) {
                            tails.advance(
                                (&factory, &foreign),
                                &mut s,
                                id,
                                number,
                                kind,
                                &mut stamp,
                            );
                        }
                    }
                }
            }
        }
    }
    if resources {
        resource_controls.finish();
    }
    commits.finish();
    actions.finish();
    tails.finish();
    assert!(moving > 300);
    if body {
        assert!(body_samples > 500);
        assert!(
            changed_body_samples > 0,
            "completed animation samples must change body vertices"
        );
        s.clear();
        assert!(!previous_body.unwrap().current(&s));
    }
    if let Some(p) = std::env::var_os("GIANTS_KABUTO_MODEL_INPUTS") {
        std::fs::write(p, inputs).unwrap();
    }
    if let Some(p) = std::env::var_os("GIANTS_KABUTO_MODEL_RECEIPT") {
        std::fs::write(p, receipt).unwrap();
    }
    if animation {
        if let Some(p) = std::env::var_os("GIANTS_KABUTO_ANIMATION_INPUTS") {
            std::fs::write(p, animation_inputs).unwrap();
        }
        if let Some(p) = std::env::var_os("GIANTS_KABUTO_ANIMATION_RECEIPT") {
            std::fs::write(p, animation_receipt).unwrap();
        }
    }
    if control {
        assert!(targeted > 50 && targeted < 500, "{targeted}");
        if let Some(p) = std::env::var_os("GIANTS_KABUTO_CONTROL_INPUTS") {
            std::fs::write(p, control_inputs).unwrap();
        }
        if let Some(p) = std::env::var_os("GIANTS_KABUTO_CONTROL_RECEIPT") {
            std::fs::write(p, control_receipt).unwrap();
        }
    }
}
