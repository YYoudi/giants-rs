use super::*;

fn target() -> Candidate<u32> {
    Candidate {
        id: 2,
        class: 1000,
        state: 2,
        active: 0,
        affinity: 0,
        parent: None,
        personality: 0x20000,
        control: 0,
        damage: 0.,
        limit: 100.,
        bounds: Some(Bounds {
            min: [0.; 3],
            max: [0.; 3],
        }),
        radius: Some(1.),
    }
}
fn owner() -> Owner {
    Owner {
        affinity: 100,
        control: 0,
        retained_timer: None,
    }
}

#[test]
fn strict_range_and_list_order_do_not_choose_nearest_or_accept_equal_radius() {
    let mut a = target();
    a.bounds = Some(Bounds {
        min: [4., 0., 0.],
        max: [4., 0., 0.],
    });
    let mut b = target();
    b.id = 3;
    assert_eq!(
        select_after_reference(&mut owner(), [0.; 3], 3., &[a, b]),
        Ok(Some(3))
    );
    a.bounds = Some(Bounds {
        min: [3., 0., 0.],
        max: [3., 0., 0.],
    });
    assert_eq!(
        select_after_reference(&mut owner(), [0.; 3], 3., &[a, b]),
        Ok(Some(2))
    );
}

#[test]
fn duplicate_nodes_keep_control_prefix_and_missing_geometry_is_never_empty_success() {
    let mut a = target();
    a.state = 3;
    a.control = 8;
    a.bounds = None;
    let mut o = owner();
    assert_eq!(select_after_reference(&mut o, [0.; 3], 8., &[a]), Ok(None));
    assert_eq!(o.control, 0x10);
    assert!(select_after_reference(&mut o, [0.; 3], 8., &[a]).is_err());
    assert_eq!(o.control, 0x10);
    a.bounds = target().bounds;
    o.control = 0;
    assert_eq!(
        select_after_reference(&mut o, [0.; 3], 8., &[a, a]),
        Ok(Some(2))
    );
    let mut clear = a;
    clear.id = 3;
    clear.control = 0;
    clear.bounds = None;
    assert!(select_after_reference(&mut o, [0.; 3], 8., &[clear]).is_err());
    assert_eq!(o.control, 0);
}

#[test]
fn held_lookup_does_not_apply_grab_eligibility_or_require_geometry() {
    let mut a = target();
    a.class = 0;
    a.state = 94;
    a.personality = 0;
    a.parent = Some(7);
    a.bounds = None;
    a.radius = None;
    assert_eq!(held_target(7, &[a]), Some(2));
    a.damage = f32::NAN;
    assert_eq!(held_target(7, &[a]), None);
}

#[test]
#[ignore = "Requires GIANTS_RIPPER_GRAB_NATIVE_ROWS; identity-bound original helper rows with supplied reference point/cohort, not runtime contact or hold availability"]
fn original_grab_and_held_selection_match_provided_native_rows() {
    let path = std::env::var_os("GIANTS_RIPPER_GRAB_NATIVE_ROWS").unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    assert_eq!(
        lines.next().unwrap(),
        "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
    );
    let mut rows = 0;
    for line in lines {
        let w: Vec<u32> = line
            .split_whitespace()
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        let f = |i| f32::from_bits(w[i]);
        let mut o = Owner {
            control: w[0],
            affinity: w[1],
            retained_timer: Some(f(2)),
        };
        let count = w[7] as usize;
        assert_eq!(w.len(), 8 + count * 17 + 3);
        let candidates: Vec<_> = (0..count)
            .map(|i| {
                let at = 8 + i * 17;
                Candidate {
                    id: w[at],
                    class: w[at + 1] as i32,
                    state: w[at + 2],
                    active: w[at + 3],
                    affinity: w[at + 4],
                    parent: (w[at + 5] != 0).then_some(w[at + 5]),
                    personality: w[at + 6],
                    control: w[at + 7],
                    damage: f(at + 8),
                    limit: f(at + 9),
                    bounds: Some(Bounds {
                        min: [f(at + 10), f(at + 11), f(at + 12)],
                        max: [f(at + 13), f(at + 14), f(at + 15)],
                    }),
                    radius: Some(f(at + 16)),
                }
            })
            .collect();
        let end = 8 + count * 17;
        assert_eq!(
            select_after_reference(&mut o, [f(4), f(5), f(6)], f(3), &candidates)
                .unwrap()
                .unwrap_or(0),
            w[end],
            "row{rows}"
        );
        assert_eq!(o.control, w[end + 1], "row{rows}");
        assert_eq!(
            held_target(0x1111, &candidates).unwrap_or(0),
            w[end + 2],
            "row{rows}"
        );
        rows += 1;
    }
    assert!(rows >= 20);
}
