//! Acquired jump-launch velocity/acceleration arithmetic, with explicit inputs.
//! The caller still owns the clip crossing, duration, target and actual physical
//! fields. Prototype PS2 `kabuto_jump` remains an unknown parent search route;
//! no counterpart or prototype layout is assigned to this helper.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animation {
    Hold,
    Launch,
    Following(u32),
}

/// Acquired guard before the physical launch body. The times must come from
/// the retained source descriptor/channel conversion, without resetting phase.
pub fn animation(
    slot: u32,
    previous: i32,
    current: i32,
    wrapped: bool,
) -> Result<Animation, String> {
    let threshold = match slot {
        166 => 2400,
        167 => 1920,
        170 => return Ok(Animation::Launch),
        _ => return Err("Kabuto jump animation guard requires its actual start clip".into()),
    };
    Ok(if previous < threshold && current >= threshold {
        Animation::Launch
    } else if wrapped {
        Animation::Following(168)
    } else {
        Animation::Hold
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub source: [f32; 3],
    pub target: [f32; 3],
    pub acceleration: [f32; 3],
    pub peak_limits: [f32; 3],
    pub seconds: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Launch {
    pub velocity: [f32; 3],
    pub acceleration: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct Prepared {
    pub launch: Launch,
    pub seconds: f32,
    pub gravity_mass: f32,
}

/// Acquired parent duration and gravity conversion, with actual source-owned
/// fields. The parent copies acceleration for the scalar helper, then consumes
/// its Z result; it does not replace the actor's three acceleration-cache words.
pub fn prepare(
    source: [f32; 3],
    target: [f32; 3],
    acceleration: [f32; 3],
    maximum_rise: f32,
    mass: f32,
) -> Result<Prepared, String> {
    if !source
        .into_iter()
        .chain(target)
        .chain(acceleration)
        .chain([maximum_rise, mass])
        .all(f32::is_finite)
        || mass <= 0.
    {
        return Err("Kabuto jump parent requires finite fields and positive owned mass".into());
    }
    let delta: [f64; 3] = std::array::from_fn(|j| f64::from(target[j]) - f64::from(source[j]));
    let squared = (delta[0] * delta[0] + delta[1] * delta[1]) + delta[2] * delta[2];
    let seconds = (squared.powf(0.25) * f64::from(0.1_f32)) as f32;
    let launch = calculate(Input {
        source,
        target,
        acceleration,
        peak_limits: [1000., 1000., maximum_rise],
        seconds,
    })?;
    let gravity_mass =
        (f64::from(launch.acceleration[2]) * f64::from(mass) * f64::from(-0.03108095_f32)) as f32;
    if !gravity_mass.is_finite() {
        return Err("Kabuto jump parent gravity conversion overflow".into());
    }
    Ok(Prepared {
        launch,
        seconds,
        gravity_mass,
    })
}

/// Double53, finite-output, positive-duration profile of the complete scalar
/// helper. No upward impulse, duration or acceleration is invented. This is
/// neither the parent animation continuation nor an acknowledgement of a launch.
/// Native exceptional arithmetic and aliased argument storage are excluded.
pub fn calculate(i: Input) -> Result<Launch, String> {
    if !i
        .source
        .into_iter()
        .chain(i.target)
        .chain(i.acceleration)
        .chain(i.peak_limits)
        .chain([i.seconds])
        .all(f32::is_finite)
        || i.seconds <= 0.
    {
        return Err("Kabuto jump launch requires finite fields and positive duration".into());
    }
    let time = f64::from(i.seconds);
    let inverse = 1. / time;
    let stored_inverse = f64::from(inverse as f32);
    // The native helper spills X's rate and Z's displacement, while retaining
    // Y's displacement/rate and the first reciprocal calculation wide.
    let rates = [
        f64::from((inverse * (f64::from(i.target[0]) - f64::from(i.source[0]))) as f32),
        stored_inverse * (f64::from(i.target[1]) - f64::from(i.source[1])),
        stored_inverse * f64::from((f64::from(i.target[2]) - f64::from(i.source[2])) as f32),
    ];
    let initial: [f64; 3] =
        std::array::from_fn(|j| rates[j] - time * f64::from(i.acceleration[j]) * 0.5);
    let stored = initial.map(|v| v as f32);
    if !rates.into_iter().chain(initial).all(f64::is_finite)
        || !stored.into_iter().all(f32::is_finite)
    {
        return Err("Kabuto jump launch initial velocity overflow".into());
    }
    let mut acceleration = i.acceleration;
    for axis in 0..3 {
        let a = f64::from(i.acceleration[axis]);
        if a == 0. {
            continue;
        }
        let v = if axis == 2 {
            initial[axis]
        } else {
            f64::from(stored[axis])
        };
        let mut peak = -(v * v / (a + a));
        if axis != 2 {
            peak = f64::from(peak as f32);
        }
        if peak > f64::from(i.peak_limits[axis]) {
            peak = f64::from(i.peak_limits[axis]);
        }
        let peak_time = -(f64::from(stored[axis]) / a);
        acceleration[axis] = ((peak * -2.) / (peak_time * peak_time)) as f32;
    }
    let velocity =
        std::array::from_fn(|j| (rates[j] - time * f64::from(acceleration[j]) * 0.5) as f32);
    if !velocity.into_iter().chain(acceleration).all(f32::is_finite) {
        return Err("Kabuto jump launch outside finite peak-time profile".into());
    }
    Ok(Launch {
        velocity,
        acceleration,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_guard_waits_for_crossing_without_relaunching_after_it() {
        for (slot, threshold) in [(166, 2400), (167, 1920)] {
            assert_eq!(
                animation(slot, threshold - 1, threshold - 1, false).unwrap(),
                Animation::Hold
            );
            assert_eq!(
                animation(slot, threshold - 1, threshold, false).unwrap(),
                Animation::Launch
            );
            assert_eq!(
                animation(slot, threshold, threshold + 1, false).unwrap(),
                Animation::Hold
            );
            assert_eq!(
                animation(slot, threshold, 0, true).unwrap(),
                Animation::Following(168)
            );
        }
        assert_eq!(animation(170, 0, 0, false).unwrap(), Animation::Launch);
    }

    #[test]
    fn zero_acceleration_retains_the_actual_duration_and_target_displacement() {
        let i = Input {
            source: [10., 20., 30.],
            target: [14., 12., 32.],
            acceleration: [0.; 3],
            peak_limits: [100.; 3],
            seconds: 2.,
        };
        let l = calculate(i).unwrap();
        assert_eq!(l.velocity, [2., -4., 1.]);
        assert_eq!(l.acceleration, [0.; 3]);
        assert!(calculate(Input { seconds: 0., ..i }).is_err());
    }
}
