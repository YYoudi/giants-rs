use super::*;

#[test]
#[ignore = "Requires GIANTS_RIPPER_PATH_PRIMARY_CONTROL: private exact-PC mode0/21/22 fixtures with supplied actor/list/clock/globals/TLS; no live actor construction, ANM, affine, world, rendering or Windows input"]
fn path_primary_matches_original_prefix_aiming_and_volley_control() {
    let text =
        std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_PATH_PRIMARY_CONTROL").unwrap())
            .unwrap();
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("pc 690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead")
    );
    assert_eq!(
        lines.next(),
        Some("prototype be17fa4b1b5c5120dd685891894c93e65509e55bed59756110f39b0ea48258ef")
    );
    for (case, line) in lines.enumerate() {
        let words: Vec<u32> = line
            .split_whitespace()
            .map(|w| w.parse().unwrap())
            .collect();
        let (w, expected) = words.split_at(17);
        let mut channels = [[0u32; 9]; 4];
        channels[0][0] = w[16];
        let mut commands = [0; 8];
        commands[..4].copy_from_slice(&w[3].to_le_bytes());
        let mut machine = Machine::new(State::<u32, u32> {
            entry: Entry {
                class: 230,
                context: 9,
                mode: w[0],
                action: 1,
                flags: w[1],
                control: w[2],
                packed: w[3],
                position: [30., 40., 5.],
                parameter: 0.,
                active_limit: 0.,
                saved_parameter: 0.,
                retained_timer: 1.,
                target: None,
            },
            steering: Steering {
                position: [30., 40., 5.],
                heading: f32::from_bits(w[4]),
                flags: w[1],
                personality: 0,
                commands,
                target_heading: 0.,
                target_position: [0.; 3],
            },
            orbit: Orbit {
                angle: 0.,
                radius: 0.,
            },
            timer: f32::from_bits(w[5]),
            effect: None,
            retaliation: (w[8] != 0).then_some(42),
            primary: channels[0],
            parameter_184: 0.,
        });
        let mut context = OwnedPathContext {
            parameters: PathParameters {
                retry: [f32::from_bits(w[10]), f32::from_bits(w[11])],
                volley_max_delay: f32::from_bits(w[12]),
                volley_count: [w[13] as i32, w[14] as i32],
                ranged_range: 100.,
            },
            saved_heading: f32::from_bits(w[6]),
            counter: w[7] as i32,
            target_position: (w[8] != 0).then_some([100., 200., 5.]),
            force_attack_clip: false,
        };
        let frame = Frame::new(&[], &[]).unwrap();
        let mut random = Random(w[15]);
        machine
            .advance_path_prefix(
                FrameInput {
                    context: Context {
                        paused: false,
                        native_mode: 0,
                        parent_state: None,
                        player: Some(state23_entry::Player {
                            state: 2,
                            control: 0,
                            position: [0.; 3],
                            motion: Some([0.; 2]),
                        }),
                        delta: f64::from(f32::from_bits(w[9])),
                    },
                    frame: &frame,
                    range: 100.,
                },
                &mut context,
                &mut random,
            )
            .unwrap();
        if context.force_attack_clip {
            crate::animation_channels::select_primary(
                &mut channels,
                crate::animation_channels::Request {
                    slot: 50,
                    flags: 0x20,
                    speed_source: 0,
                    reference_speed: 0.,
                    blend_seconds: f32::from_bits(0x3e2aaaab),
                },
                crate::animation_channels::Blending::Disabled,
            )
            .unwrap();
        }
        let s = machine.state();
        let mut actual = vec![
            s.entry.mode,
            s.entry.context,
            s.entry.flags,
            s.entry.control,
            u32::from_le_bytes(s.steering.commands[..4].try_into().unwrap()),
            s.timer.to_bits(),
            s.steering.heading.to_bits(),
            context.counter as u32,
            s.steering.target_heading.to_bits(),
            u32::from(s.retaliation.is_some()),
            s.entry.retained_timer.to_bits(),
            random.0,
        ];
        actual.extend(channels.into_iter().flatten());
        assert_eq!(actual, expected, "original primary case{case}");
    }
}
