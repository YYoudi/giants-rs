//! Destination calculation for the moving jump-request branch, before the
//! shared animation selector. This does not launch or land a character.
//! Prototype PS2 `kabuto_jump` is an unknown attribution; no prototype ABI or
//! field layout is used here. The stationary target search is a separate path.

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub position: [f32; 3],
    /// Current primary's already prepared horizontal direction.
    pub direction: [f32; 2],
    pub size: f32,
    pub base_size: f32,
    pub maximum_size: f32,
    pub minimum_distance: f32,
    pub base_distance: f32,
    pub maximum_distance: f32,
    pub maximum_rise: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Destination {
    pub distance: f32,
    pub point: [f32; 3],
}

/// Execute the acquired Double53, finite, nondegenerate arithmetic profile.
/// `height` must query the actual destination through the owned world service;
/// its argument retains the source Z until that query returns. The native
/// caller's input/standing/slope guards precede this function, and sound,
/// cooldown, selection, animation and physics follow it. None is acknowledged
/// here. Provider errors survive without producing a successful destination.
pub fn project(
    i: Input,
    height: impl FnOnce([f32; 3]) -> Result<f32, String>,
) -> Result<Destination, String> {
    if !i.position.iter().chain(&i.direction).all(|v| v.is_finite())
        || ![
            i.size,
            i.base_size,
            i.maximum_size,
            i.minimum_distance,
            i.base_distance,
            i.maximum_distance,
            i.maximum_rise,
        ]
        .into_iter()
        .all(f32::is_finite)
        || i.base_size == 0.
        || i.maximum_size == i.base_size
    {
        return Err("Kabuto jump destination outside acquired finite size profile".into());
    }
    let mut size_ratio = f64::from(i.size) / f64::from(i.base_size);
    if size_ratio > 1. {
        size_ratio = 1.;
    }
    let mut base = size_ratio * f64::from(i.base_distance);
    if base < f64::from(i.minimum_distance) {
        base = f64::from(i.minimum_distance);
    }
    let growth = ((f64::from(i.size) - f64::from(i.base_size))
        / (f64::from(i.maximum_size) - f64::from(i.base_size)))
    .clamp(0., 1.);
    // The distance is spilled before either direction multiplication.
    let distance =
        ((f64::from(i.maximum_distance) - f64::from(i.base_distance)) * growth + base) as f32;
    let mut point = [
        (f64::from(distance) * f64::from(i.direction[0]) + f64::from(i.position[0])) as f32,
        (f64::from(distance) * f64::from(i.direction[1]) + f64::from(i.position[1])) as f32,
        i.position[2],
    ];
    if !distance.is_finite() || !point.iter().all(|v| v.is_finite()) {
        return Err("Kabuto jump destination projection overflow".into());
    }
    let z = height(point)?;
    if !z.is_finite() {
        return Err("Kabuto jump destination height outside finite profile".into());
    }
    // Compare the wide difference, then round only the selected final store.
    point[2] = if f64::from(z) - f64::from(i.position[2]) > f64::from(i.maximum_rise) {
        (f64::from(i.maximum_rise) + f64::from(i.position[2])) as f32
    } else {
        z
    };
    if !point[2].is_finite() {
        return Err("Kabuto jump destination rise overflow".into());
    }
    Ok(Destination { distance, point })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> Input {
        Input {
            position: [10., -20., 5.],
            direction: [0.5, -0.5],
            size: 2.,
            base_size: 1.,
            maximum_size: 3.,
            minimum_distance: 4.,
            base_distance: 10.,
            maximum_distance: 30.,
            maximum_rise: 3.,
        }
    }

    #[test]
    fn queries_projected_point_before_limiting_its_rise() {
        let d = project(input(), |point| {
            assert_eq!(point, [20., -30., 5.]);
            Ok(100.)
        })
        .unwrap();
        assert_eq!(d.distance, 20.);
        assert_eq!(d.point, [20., -30., 8.]);
        let d = project(input(), |_| Ok(-10.)).unwrap();
        assert_eq!(d.point[2], -10.);
    }

    #[test]
    fn preserves_provider_failure_and_rejects_degenerate_sizes_before_query() {
        assert_eq!(
            project(input(), |_| Err("terrain owner absent".into())).unwrap_err(),
            "terrain owner absent"
        );
        let mut i = input();
        i.maximum_size = i.base_size;
        assert!(project(i, |_| panic!("invalid request must not query terrain")).is_err());
    }
}
