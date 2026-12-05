//! Periodic, unbounded, position-based emission only. This is the measured
//! state78 update kernel, not effect allocation, command dispatch or rendering.
#[derive(Clone, Copy, Debug)]
pub struct Periodic {
    pub interval: f32,
    pub remaining: f32,
    pub phase: f32,
    pub previous_position: [f32; 3],
}
#[derive(Clone, Debug)]
pub struct Step {
    pub state: Periodic,
    pub positions: Vec<[f32; 3]>,
}
/// A failed consumer retains the native clock prefix. No subsequent request,
/// final position cache or phase update is acknowledged after that failure.
#[derive(Debug, PartialEq)]
pub enum Error<E> {
    Clock(&'static str),
    Consumer(E),
}
impl Periodic {
    pub fn advance(self, dt: f32, position: [f32; 3]) -> Result<Step, &'static str> {
        let mut state = self;
        let mut positions = Vec::new();
        let result = state.emit_with(dt, position, |point| {
            positions.push(point);
            Ok::<_, std::convert::Infallible>(())
        });
        match result {
            Ok(()) => Ok(Step { state, positions }),
            Err(Error::Clock(error)) => Err(error),
            Err(Error::Consumer(never)) => match never {},
        }
    }
    /// Interleave each real context consumer with the source timer increment.
    /// A failed consumer cannot replay its request through an unchanged clock.
    /// The caller must quarantine the enclosing callback on any error.
    pub fn emit_with<E>(
        &mut self,
        dt: f32,
        position: [f32; 3],
        mut emit: impl FnMut([f32; 3]) -> Result<(), E>,
    ) -> Result<(), Error<E>> {
        if !dt.is_finite()
            || dt <= 0.
            || !self.interval.is_finite()
            || self.interval <= 0.
            || !self.remaining.is_finite()
            || !self.phase.is_finite()
            || self.previous_position.iter().any(|v| !v.is_finite())
            || position.iter().any(|v| !v.is_finite())
        {
            return Err(Error::Clock(
                "periodic emission outside finite positive-time profile",
            ));
        }
        self.remaining = (f64::from(self.remaining) - f64::from(dt)) as f32;
        let mut pass = 1_f64;
        let mut emitted_count = 0;
        while self.remaining < 0. {
            if emitted_count >= 4096 {
                return Err(Error::Clock("periodic emission catch-up budget"));
            }
            let phase = pass * f64::from(self.interval) - f64::from(self.phase);
            let weight = phase / f64::from(dt);
            let emitted = std::array::from_fn(|i| {
                let previous = f64::from(self.previous_position[i]);
                let delta = f64::from(position[i]) - previous;
                (delta * weight + previous) as f32
            });
            if emitted.iter().any(|v| !v.is_finite()) {
                return Err(Error::Clock("periodic emission position overflow"));
            }
            emit(emitted).map_err(Error::Consumer)?;
            emitted_count += 1;
            let next = (f64::from(self.interval) + f64::from(self.remaining)) as f32;
            if next <= self.remaining {
                return Err(Error::Clock(
                    "periodic emission interval cannot advance clock",
                ));
            }
            self.remaining = next;
            pass += 1.;
        }
        self.previous_position = position;
        self.phase = (f64::from(self.interval) - f64::from(self.remaining)) as f32;
        if !self.phase.is_finite() || !self.remaining.is_finite() {
            return Err(Error::Clock("periodic emission clock overflow"));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires private GIANTS_FIXED_EMISSION_PREFIX_CONTROLS; original kernel request/clock prefixes with intercepted factory, no constructed descendant or world proof"]
    fn original_fixed_emission_consumer_stops_retain_exact_clock_prefixes() {
        let text = std::fs::read_to_string(
            std::env::var_os("GIANTS_FIXED_EMISSION_PREFIX_CONTROLS").unwrap(),
        )
        .unwrap();
        let mut cases = 0;
        for line in text.lines() {
            let words = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            let abort = words[0] as usize;
            let input = &words[1..11];
            let mut clock = Periodic {
                interval: f32::from_bits(input[0]),
                remaining: f32::from_bits(input[1]),
                phase: f32::from_bits(input[2]),
                previous_position: input[3..6]
                    .try_into()
                    .map(|v: [u32; 3]| v.map(f32::from_bits))
                    .unwrap(),
            };
            let mut points = Vec::new();
            let result = clock.emit_with(
                f32::from_bits(input[6]),
                [input[7], input[8], input[9]].map(f32::from_bits),
                |point| {
                    points.push(point);
                    if points.len() == abort {
                        Err("supplied consumer stop")
                    } else {
                        Ok(())
                    }
                },
            );
            assert_eq!(result.is_err(), abort != 0);
            let mut actual = vec![clock.remaining.to_bits(), clock.phase.to_bits()];
            actual.extend(clock.previous_position.map(f32::to_bits));
            actual.push(points.len() as u32);
            actual.extend(points.into_iter().flatten().map(f32::to_bits));
            assert_eq!(actual, words[11..], "original kernel row {cases}");
            cases += 1;
        }
        assert_eq!(cases, 12);
    }
    #[test]
    fn catch_up_strict_boundary_and_cold_cache_are_preserved() {
        let initial = Periodic {
            interval: 0.5,
            remaining: 0.,
            phase: 0.,
            previous_position: [0.; 3],
        };
        let cold = initial.advance(0.01, [1., 2., 3.]).unwrap();
        assert_eq!(cold.positions, [[50., 100., 150.]]);
        let boundary = Periodic {
            remaining: 0.5,
            ..initial
        }
        .advance(0.5, [1.; 3])
        .unwrap();
        assert!(boundary.positions.is_empty());
        let caught = initial.advance(1.25, [5., 6., 7.]).unwrap();
        assert_eq!(caught.positions.len(), 3);
        assert_eq!(caught.state.remaining, 0.25);
        assert!(initial.advance(0., [0.; 3]).is_err());
        assert!(initial.advance(f32::NAN, [0.; 3]).is_err());
        assert!(
            Periodic {
                interval: 1e-10,
                ..initial
            }
            .advance(1., [0.; 3])
            .is_err()
        );
    }
}
