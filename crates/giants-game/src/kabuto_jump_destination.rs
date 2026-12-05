//! Destination calculations for stationary/moving jump requests, before the
//! shared animation selector. This does not launch or land a character.
//! Prototype PS2 `kabuto_jump` is an unknown attribution; no prototype ABI or
//! field layout is used here. The stationary target search is a separate path.

/// Acquired PC stationary jump-request search range, distinct from weapon range.
pub const STATIONARY_RANGE: f32 = 5000.;

/// Search using the preceding published camera, not the actor's current heading
/// or the newly requested look angles. Reuse the common static terrain ray and
/// table-derived direction. Preserve the last written point on a miss, while
/// retaining the miss result. When no sample ran, no point store is acquired.
pub fn stationary(
    query: &crate::terrain_queries::StaticTerrainQuery<'_>,
    camera: crate::first_person::Camera,
) -> Result<crate::mecc_aim::TerrainTrace, String> {
    Ok(crate::mecc_aim::terrain_trace(
        query,
        camera.position,
        crate::mecc_aim::direction(camera.angles)?,
        STATIONARY_RANGE,
    )?)
}

#[derive(Clone, Copy, Debug)]
pub struct Stationary {
    /// Actual query output, including its last visited point on a miss.
    pub point: Option<[f32; 3]>,
    /// Selected request slot only; no animation has been committed.
    pub slot: Option<u32>,
}

/// Consume the actual stationary terrain result through the acquired horizontal
/// distance and height guards. This excludes the earlier input/latch/slope gates
/// and later sound, cooldown, common selection, animation and physics consumers.
/// `range_limit` is an upper bound here, independently of its different use in
/// the moving destination formula. Do not compare a three-dimensional distance.
pub fn select_stationary(
    trace: crate::mecc_aim::TerrainTrace,
    position: [f32; 3],
    range_limit: f32,
    near_limit: f32,
    maximum_rise: f32,
) -> Result<Stationary, String> {
    let Some(mut point) = trace.ray.point else {
        return Ok(Stationary {
            point: trace.written_point,
            slot: None,
        });
    };
    if !position
        .into_iter()
        .chain(point)
        .chain([range_limit, near_limit, maximum_rise])
        .all(f32::is_finite)
    {
        return Err("Kabuto stationary destination outside finite profile".into());
    }
    let dx = f64::from(point[0]) - f64::from(position[0]);
    let dy = f64::from(point[1]) - f64::from(position[1]);
    let squared = dx * dx + dy * dy;
    if f64::from(point[2]) - f64::from(position[2]) > f64::from(maximum_rise) {
        point[2] = (f64::from(maximum_rise) + f64::from(position[2])) as f32;
    }
    if !point[2].is_finite() {
        return Err("Kabuto stationary destination rise overflow".into());
    }
    // The first comparison uses the unspilled result; the second rereads its
    // earlier float32 store after the sound/notification calls in the caller.
    let slot = if squared < f64::from(range_limit) * f64::from(range_limit) {
        Some(
            if f64::from(squared as f32) < f64::from(near_limit) * f64::from(near_limit) {
                166
            } else {
                167
            },
        )
    } else {
        None
    };
    Ok(Stationary {
        point: Some(point),
        slot,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub position: [f32; 3],
    /// Current primary's already prepared horizontal direction.
    pub direction: [f32; 2],
    /// Actual physical world-speed; the earlier field name is retained.
    pub size: f32,
    /// Lower speed-curve argument, with its earlier field name retained.
    pub base_size: f32,
    /// Upper speed-curve argument, with its earlier field name retained.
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

    fn trace(point: Option<[f32; 3]>) -> crate::mecc_aim::TerrainTrace {
        crate::mecc_aim::TerrainTrace {
            ray: crate::mecc_aim::Ray {
                point,
                distance: 10.,
                queries: 1,
            },
            written_point: point.or(Some([10., 20., 30.])),
        }
    }

    #[test]
    fn stationary_uses_horizontal_distance_and_strict_range_and_near_limits() {
        let hit = trace(Some([3., 4., 1000.]));
        let rejected = select_stationary(hit, [0.; 3], 5., 6., 2.).unwrap();
        assert_eq!(rejected.slot, None);
        assert_eq!(rejected.point, Some([3., 4., 2.]));
        assert_eq!(
            select_stationary(hit, [0.; 3], 6., 5., 2.).unwrap().slot,
            Some(167)
        );
        assert_eq!(
            select_stationary(hit, [0.; 3], 6., 6., 2.).unwrap().slot,
            Some(166)
        );
    }

    #[test]
    fn stationary_miss_preserves_the_query_store_without_selecting() {
        let miss = select_stationary(trace(None), [0.; 3], 100., 100., 0.).unwrap();
        assert_eq!(miss.slot, None);
        assert_eq!(miss.point, Some([10., 20., 30.]));
    }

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
