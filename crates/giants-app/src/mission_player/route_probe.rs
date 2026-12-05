//! Sampled terrain route for the explicit offscreen input fixture only. This is not
//! reconstructed NPC navigation, a mission predicate or an actor-position writer.
use giants_formats::gti::Terrain;
use giants_game::{arithmetic::Precision, terrain_queries::StaticTerrainQuery};
use std::{cmp::Reverse, collections::BinaryHeap};
/// Diagnostic pilot memory only. A stalled player tries held RMB/Space through
/// the existing controls; collision geometry and actor state are never changed.
#[derive(Default)]
pub(crate) struct Escape {
    sample: Option<[f32; 3]>,
    still: u32,
    lift: u32,
}
impl Escape {
    pub fn commands(
        &mut self,
        position: [f32; 3],
        target: [f32; 3],
        fuel: f32,
        recharge: &mut bool,
    ) -> ([f32; 2], bool, bool) {
        let mut input = commands(position, target, fuel, recharge);
        let sample = self.sample.get_or_insert(position);
        if (position[0] - sample[0]).hypot(position[1] - sample[1]) >= 3. {
            *sample = position;
            self.still = 0;
            // Stop the diagnostic escape once movement resumes. Keeping its
            // boost across later waypoints can send the pilot past a cliff turn.
            self.lift = 0;
        } else {
            self.still = self.still.saturating_add(1);
        }
        if self.still >= 240 && self.lift == 0 && !*recharge && fuel >= 60. {
            self.lift = 300;
            self.still = 0;
        }
        if self.lift > 0 {
            self.lift -= 1;
            if !*recharge {
                input = ([0., 1.], true, true);
            }
        }
        input
    }
}

/// Supplied keyboard/jet levels only. Rest and boost use the ordinary resource
/// service; no pose, velocity, fuel or campaign state is written here.
pub(crate) fn commands(
    position: [f32; 3],
    target: [f32; 3],
    fuel: f32,
    recharge: &mut bool,
) -> ([f32; 2], bool, bool) {
    let gap = target[2] - position[2];
    let distance = (target[0] - position[0]).hypot(target[1] - position[1]);
    let mut axes = if gap > 35. && distance < 8. {
        [0., 0.]
    } else {
        [0., 1.]
    };
    let mut thrust = gap > 15.;
    if fuel < 10. {
        *recharge = true;
    }
    if fuel >= 95. {
        *recharge = false;
    }
    if *recharge {
        axes = [0., 0.];
        thrust = false;
    }
    (axes, thrust, thrust)
}

/// Re-express navigation commands while looking elsewhere. The partial
/// controller's positive side input is minus object columnX (native SideLeft
/// has the opposite byte sign), so this is navigation-minus-look rotation.
pub(crate) fn look_relative_axes(axes: [f32; 2], navigation_yaw: f32, look_yaw: f32) -> [f32; 2] {
    let (sin, cos) = (navigation_yaw - look_yaw).sin_cos();
    [axes[0] * cos - axes[1] * sin, axes[0] * sin + axes[1] * cos]
}

pub(crate) struct Route {
    points: Vec<[f32; 3]>,
    cursor: usize,
}
impl Route {
    /// Pilot destination when a sampled walking route is disconnected. The
    /// existing movement/thrust commands still own every physical step.
    pub fn direct(terrain: &Terrain, start: [f32; 3], goal: [f32; 3]) -> Result<Self, String> {
        let query = StaticTerrainQuery::new(terrain, 1. / terrain.spacing, Precision::Double53)?;
        let distance = (goal[0] - start[0]).hypot(goal[1] - start[1]);
        let steps = (distance / 48.).ceil().max(1.) as usize;
        let mut points = Vec::with_capacity(steps);
        for step in 1..steps {
            let fraction = step as f32 / steps as f32;
            let xy = std::array::from_fn::<_, 2, _>(|i| start[i] + (goal[i] - start[i]) * fraction);
            let sample = query.sample(xy)?;
            if !sample.in_bounds {
                return Err("diagnostic flight approach leaves source terrain".into());
            }
            points.push([xy[0], xy[1], sample.height.max(0.) + 8.]);
        }
        points.push(goal);
        Ok(Self { points, cursor: 0 })
    }
    pub fn prepare(
        terrain: &Terrain,
        start: [f32; 3],
        goal: [f32; 3],
        minimum_normal: f32,
    ) -> Result<Self, String> {
        Self::prepare_avoiding(terrain, start, goal, minimum_normal, &[])
    }
    /// Conservative fixture clearance around actual other collision owners.
    /// This is a pilot route, never native pathfinding or a collision substitute.
    pub fn prepare_avoiding(
        terrain: &Terrain,
        start: [f32; 3],
        goal: [f32; 3],
        minimum_normal: f32,
        obstacles: &[[[f32; 3]; 2]],
    ) -> Result<Self, String> {
        Self::sampled(terrain, start, goal, minimum_normal, obstacles, false)
    }
    /// Pilot route across the water surface to a walkable shore. Actual water,
    /// jet and collision behavior stays with the ordinary player controller.
    pub fn prepare_shore(
        terrain: &Terrain,
        start: [f32; 3],
        goal: [f32; 3],
        minimum_normal: f32,
    ) -> Result<Self, String> {
        Self::sampled(terrain, start, goal, minimum_normal, &[], true)
    }
    fn sampled(
        terrain: &Terrain,
        start: [f32; 3],
        goal: [f32; 3],
        minimum_normal: f32,
        obstacles: &[[[f32; 3]; 2]],
        water_surface: bool,
    ) -> Result<Self, String> {
        if !minimum_normal.is_finite() || minimum_normal <= 0. || minimum_normal > 1. {
            return Err("invalid source walkable slope threshold".into());
        }
        let maximum_grade = (1. / (minimum_normal * minimum_normal) - 1.).sqrt() + 0.001;
        let query = StaticTerrainQuery::new(terrain, 1. / terrain.spacing, Precision::Double53)?;
        let minimum = std::array::from_fn::<_, 2, _>(|i| terrain.origin[i] + terrain.spacing);
        let maximum = std::array::from_fn::<_, 2, _>(|i| {
            terrain.origin[i]
                + (if i == 0 {
                    terrain.width - 2
                } else {
                    terrain.height - 2
                }) as f32
                    * terrain.spacing
        });
        let mut step = 8.;
        let dimensions = loop {
            let d = std::array::from_fn::<_, 2, _>(|i| {
                ((maximum[i] - minimum[i]) / step).ceil().max(1.) as usize + 1
            });
            if d[0] * d[1] <= 1000000 {
                break d;
            }
            step *= 2.;
        };
        let [width, height] = dimensions;
        let point = |n: usize| {
            [
                minimum[0] + (n % width) as f32 * step,
                minimum[1] + (n / width) as f32 * step,
            ]
        };
        let mut heights = vec![None; width * height];
        for (n, height) in heights.iter_mut().enumerate() {
            let p = point(n);
            let sample = query.sample(p)?;
            let obstructed = obstacles.iter().any(|b| {
                p[0] >= b[0][0] - 8.
                    && p[0] <= b[1][0] + 8.
                    && p[1] >= b[0][1] - 8.
                    && p[1] <= b[1][1] + 8.
                    && sample.height + 20. >= b[0][2]
                    && sample.height <= b[1][2] + 8.
            });
            if sample.in_bounds
                && (sample.height >= 0. || water_surface)
                && (sample.plane[2] >= minimum_normal || water_surface && sample.height < 0.)
                && !obstructed
            {
                *height = Some(if water_surface {
                    sample.height.max(0.)
                } else {
                    sample.height
                });
            }
        }
        let closest = |p: [f32; 3]| -> Result<usize, String> {
            heights
                .iter()
                .enumerate()
                .filter(|(_, h)| h.is_some())
                .min_by(|(a, _), (b, _)| {
                    let distance = |n| {
                        let q = point(n);
                        (p[0] - q[0]).hypot(p[1] - q[1])
                    };
                    distance(*a).total_cmp(&distance(*b))
                })
                .map(|(i, _)| i)
                .ok_or("input route has no candidate terrain".into())
        };
        let first = closest(start)?;
        let last = closest(goal)?;
        let heuristic = |n: usize| {
            let dx = (n % width).abs_diff(last % width);
            let dy = (n / width).abs_diff(last / width);
            (100 * dx.max(dy) + 41 * dx.min(dy)) as u64
        };
        let mut distance = vec![u64::MAX; heights.len()];
        let mut parent = vec![usize::MAX; heights.len()];
        let mut queue = BinaryHeap::new();
        distance[first] = 0;
        queue.push(Reverse((heuristic(first), 0u64, first)));
        while let Some(Reverse((_, cost, n))) = queue.pop() {
            if cost != distance[n] {
                continue;
            }
            if n == last {
                break;
            }
            for dy in -1isize..=1 {
                for dx in -1isize..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let x = n % width;
                    let y = n / width;
                    let Some(x) = x.checked_add_signed(dx).filter(|&x| x < width) else {
                        continue;
                    };
                    let Some(y) = y.checked_add_signed(dy).filter(|&y| y < height) else {
                        continue;
                    };
                    let next = y * width + x;
                    let Some(z) = heights[next] else { continue };
                    let rise = (z - heights[n].unwrap()).abs();
                    let length = if dx != 0 && dy != 0 {
                        step * std::f32::consts::SQRT_2
                    } else {
                        step
                    };
                    if rise > length * maximum_grade {
                        continue;
                    }
                    let a = point(n);
                    let b = point(next);
                    let middle = query.sample([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])?;
                    if !middle.in_bounds
                        || middle.plane[2] < minimum_normal
                            && !(water_surface && middle.height < 0.)
                    {
                        continue;
                    }
                    let value =
                        cost + if dx != 0 && dy != 0 { 141 } else { 100 } + (rise * 10.) as u64;
                    if value < distance[next] {
                        distance[next] = value;
                        parent[next] = n;
                        queue.push(Reverse((value + heuristic(next), value, next)));
                    }
                }
            }
        }
        if distance[last] == u64::MAX {
            return Err("no sampled input route to declared destination".into());
        }
        let mut indices = vec![last];
        while *indices.last().unwrap() != first {
            indices.push(parent[*indices.last().unwrap()]);
        }
        indices.reverse();
        let mut points = indices
            .into_iter()
            .map(|n| {
                let p = point(n);
                [p[0], p[1], heights[n].unwrap() + 8.]
            })
            .collect::<Vec<_>>();
        points.push(goal);
        println!(
            "mission_campaign_route points={} step={step} normal_threshold={minimum_normal} obstacles={} supplied_input_only=true terrain_sampled=true positions_written=false",
            points.len(),
            obstacles.len()
        );
        Ok(Self { points, cursor: 0 })
    }
    pub fn next(&mut self, position: [f32; 3]) -> Option<[f32; 3]> {
        while self.cursor < self.points.len()
            && (self.points[self.cursor][0] - position[0])
                .hypot(self.points[self.cursor][1] - position[1])
                < 6.
        {
            self.cursor += 1;
        }
        self.points.get(self.cursor).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::Escape;

    #[test]
    fn supplied_route_goes_around_ground_obstacle_without_relocating_endpoints() {
        let terrain = giants_formats::gti::Terrain {
            source_flags: 3,
            width: 64,
            height: 64,
            origin: [0.; 2],
            spacing: 4.,
            height_bounds: [0.; 2],
            fallback_texture: String::new(),
            heights: vec![0.; 4096],
            colors: vec![],
            tags: vec![5; 4096],
            consumed_bytes: 0,
            opaque_tail: vec![],
        };
        let start = [12., 60., 8.];
        let goal = [164., 60., 8.];
        let obstacle = [[64., 32., 0.], [112., 96., 80.]];
        let route =
            super::Route::prepare_avoiding(&terrain, start, goal, 0.6, &[obstacle]).unwrap();
        assert_eq!(route.points.first(), Some(&start));
        assert_eq!(route.points.last(), Some(&goal));
        assert!(
            route
                .points
                .iter()
                .all(|p| { p[0] < 56. || p[0] > 120. || p[1] < 24. || p[1] > 104. })
        );
        let barrier = [[64., -100., 0.], [112., 300., 80.]];
        assert!(super::Route::prepare_avoiding(&terrain, start, goal, 0.6, &[barrier]).is_err());
        // A disconnected walking route must not aim at the roof throughout
        // the approach and exhaust the ordinary jet before reaching it.
        let roof = [goal[0], goal[1], 150.];
        let flight = super::Route::direct(&terrain, start, roof).unwrap();
        assert!(flight.points.len() > 1);
        assert!(
            flight.points[..flight.points.len() - 1]
                .iter()
                .all(|p| p[2] == 8.)
        );
        assert_eq!(flight.points.last(), Some(&roof));
        let mut water = terrain;
        water.heights.fill(-40.);
        assert!(super::Route::prepare(&water, start, goal, 0.6).is_err());
        let crossing = super::Route::prepare_shore(&water, start, goal, 0.6).unwrap();
        assert_eq!(crossing.points.first(), Some(&start));
        assert_eq!(crossing.points.last(), Some(&goal));
        assert!(crossing.points.iter().all(|p| p[2] == 8.));
    }

    #[test]
    fn supplied_route_consumes_its_destination_for_live_target_replanning() {
        let mut route = super::Route {
            points: vec![[0., 0., 8.], [40., 0., 8.], [80., 0., 8.]],
            cursor: 0,
        };
        assert_eq!(route.next([0., 0., 8.]), Some([40., 0., 8.]));
        assert_eq!(route.next([40., 0., 8.]), Some([80., 0., 8.]));
        assert_eq!(route.next([80., 0., 8.]), None);
        assert_eq!(route.next([0., 0., 8.]), None);
    }

    #[test]
    fn independent_look_preserves_existing_signed_control_target_direction() {
        use giants_game::{arithmetic::Precision, mecc_control_target, object_transform};
        let target = |yaw: f32, axes: [f32; 2]| {
            mecc_control_target::direct(
                object_transform::euler([0.; 3], [yaw.to_degrees(), 0., 0.], 1.).unwrap(),
                1.,
                [(axes[1] * 32.) as i8, (-axes[0] * 32.) as i8],
                [1.; 2],
                Precision::Double53,
            )
            .unwrap()
        };
        for nav in [-2.7_f32, -1.5, 0., 1.5, 2.7] {
            for look in [-2.7_f32, -1.5, 0., 1.5, 2.7] {
                for axes in [[0., 1.], [1., 0.], [0., -1.]] {
                    let expected = target(nav, axes);
                    let actual = target(look, super::look_relative_axes(axes, nav, look));
                    for i in 0..3 {
                        assert!(
                            (actual[i] - expected[i]).abs() < 0.07,
                            "nav={nav} look={look} expected={expected:?} actual={actual:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn escape_releases_boost_when_movement_resumes() {
        let mut escape = Escape::default();
        let mut recharge = false;
        let target = [100., 0., 8.];
        for _ in 0..239 {
            assert_eq!(
                escape.commands([0.; 3], target, 100., &mut recharge),
                ([0., 1.], false, false)
            );
        }
        assert_eq!(
            escape.commands([0.; 3], target, 100., &mut recharge),
            ([0., 1.], true, true)
        );
        assert_eq!(
            escape.commands([4., 0., 0.], target, 100., &mut recharge),
            ([0., 1.], false, false)
        );
    }
}
