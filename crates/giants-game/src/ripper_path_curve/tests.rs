use super::*;

#[test]
fn static_curve_requires_real_root_and_unique_finite_points() {
    let p = Point {
        index: 0,
        position: [0.; 3],
        incoming_weight: 1.,
        outgoing_weight: 1.,
    };
    assert!(Curve::build(&[p, p, p]).is_err());
    let mut points = [
        p,
        Point {
            index: 4,
            position: [10., 0., 0.],
            ..p
        },
        Point {
            index: 8,
            position: [0., 10., 0.],
            ..p
        },
    ];
    let curve = Curve::build(&points).unwrap();
    assert_eq!(curve.point_indices(), &[0, 4, 8]);
    assert_eq!(curve.position(0.).unwrap(), p.position);
    assert_eq!(
        curve.position(curve.period_ticks() as f32 / 1000.).unwrap(),
        p.position
    );
    assert!(curve.knot_ticks().windows(2).all(|p| p[0] < p[1]));
    assert!(curve.position(-1.).is_err());
    assert!(curve.position(f32::NAN).is_err());
    points[0].index = 2;
    assert!(Curve::build(&points).is_err());
    points[0].index = 0;
    points[1].position[0] = f32::NAN;
    assert!(Curve::build(&points).is_err());
}

#[test]
#[ignore = "Requires GIANTS_RIPPER_PATH_CONTROL: private exact-PC builder/sampler fixtures; supplied points/list/header/allocator, no native actor constructor, frame or graphics proof"]
fn source_path_curve_matches_original_builder_and_samples() {
    let raw =
        std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_PATH_CONTROL").unwrap()).unwrap();
    let mut words = raw.split_whitespace();
    assert_eq!(words.next(), Some("pc"));
    assert_eq!(
        words.next(),
        Some("690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead")
    );
    assert_eq!(words.next(), Some("prototype"));
    assert_eq!(
        words.next(),
        Some("be17fa4b1b5c5120dd685891894c93e65509e55bed59756110f39b0ea48258ef")
    );
    while let Some(label) = words.next() {
        assert_eq!(label, "path");
        let count: usize = words.next().unwrap().parse().unwrap();
        let mut points = Vec::new();
        let next = |words: &mut std::str::SplitWhitespace<'_>| {
            words.next().unwrap().parse::<u32>().unwrap()
        };
        for _ in 0..count {
            let index = next(&mut words).try_into().unwrap();
            let incoming_weight = f32::from_bits(next(&mut words));
            let outgoing_weight = f32::from_bits(next(&mut words));
            let position = std::array::from_fn(|_| f32::from_bits(next(&mut words)));
            points.push(Point {
                index,
                incoming_weight,
                outgoing_weight,
                position,
            });
        }
        let curve = Curve::build(&points).unwrap();
        assert_eq!(words.next(), Some("keys"));
        let keys = next(&mut words) as usize;
        assert_eq!(keys, count + 1);
        for i in 0..keys {
            let pointer =
                u32::from_le_bytes(curve.track[12 + i * 4..16 + i * 4].try_into().unwrap())
                    as usize;
            for k in 0..11 {
                let expected = next(&mut words);
                assert_eq!(
                    u32::from_le_bytes(
                        curve.track[pointer + k * 4..pointer + k * 4 + 4]
                            .try_into()
                            .unwrap()
                    ),
                    expected,
                    "key={i} word={k}"
                );
            }
        }
        assert_eq!(words.next(), Some("samples"));
        for _ in 0..next(&mut words) {
            let parameter = f32::from_bits(next(&mut words));
            let expected: [u32; 3] = std::array::from_fn(|_| next(&mut words));
            assert_eq!(
                curve.position(parameter).unwrap().map(f32::to_bits),
                expected
            );
        }
    }
}
