//! Bounded contact-impact growth and state63 callback. Prototype PS2 FootDust
//! remains an unknown search route, not a confirmed identity for these PC bodies.
//! Actor allocation, animation, drawing and retirement require actual owners;
//! these kernels acknowledge none of those services.
use giants_formats::global_data::GlobalData;
mod birth;
pub use birth::{Factory, Failure, Family, Metadata};
mod world;
pub(crate) use world::Owned as WorldOwned;
pub use world::{DrawState, Frame as WorldFrame, Report as WorldReport};

#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    sizes: [f32; 3],
    times: [f32; 2],
    fade_start: f32,
}
impl Parameters {
    pub fn from_globals(globals: &GlobalData) -> Result<Self, String> {
        let value = |at| globals.scalar(at).map_err(|e| e.to_string());
        let out = Self {
            sizes: [value(0x50c)?, value(0x510)?, value(0x514)?],
            times: [value(0x518)?, value(0x51c)?],
            fade_start: value(0x520)?,
        };
        if !out
            .sizes
            .into_iter()
            .chain(out.times)
            .chain([out.fade_start])
            .all(f32::is_finite)
            || out.sizes.iter().any(|v| *v <= 0.)
            || out.times[0] <= 0.
            || out.times[1] <= out.times[0]
            || out.fade_start < 0.
            || out.fade_start >= out.times[1]
        {
            return Err(
                "Kabuto impact configuration outside acquired finite growth profile".into(),
            );
        }
        Ok(out)
    }
    /// Actual class construction supplies transparency; birth does not reset it.
    pub fn birth(&self, amount: f32, transparency: f32) -> Result<Center, String> {
        if !amount.is_finite() || amount <= 0. || !transparency.is_finite() {
            return Err(
                "Kabuto impact requires finite positive amount and constructor opacity".into(),
            );
        }
        let [a, b, c] = self
            .sizes
            .map(|v| (f64::from(v) * f64::from(amount)) as f32);
        let [decay, amplitude] = fit([a, b, c, self.times[0], self.times[1]])?;
        Ok(Center {
            age: 0.,
            scale: a,
            initial_scale: a,
            decay,
            amplitude,
            transparency,
        })
    }
    /// Clock and family marking stay at their real callback boundaries. A failed
    /// mark retains the new age and does not publish the later scale/opacity.
    pub fn advance(
        &self,
        center: &mut Center,
        seconds: f64,
        mark_family: impl FnOnce(&Center) -> Result<(), String>,
    ) -> Result<(), String> {
        if !seconds.is_finite() || seconds < 0. || !center.finite() || center.decay == 0. {
            return Err(
                "Kabuto impact clock/state outside acquired finite callback profile".into(),
            );
        }
        let age = f64::from(center.age) + seconds;
        if !(age as f32).is_finite() {
            return Err("Kabuto impact age overflow".into());
        }
        center.age = age as f32;
        // The expiry comparison precedes the age spill's later consumers.
        if age > f64::from(self.times[1]) {
            mark_family(center)?;
        }
        let factor = 1. - (-f64::from(center.age) * f64::from(center.decay)).exp();
        center.scale = ((f64::from(center.amplitude) / f64::from(center.decay)) * factor
            + f64::from(center.initial_scale)) as f32;
        if self.fade_start < center.age {
            center.transparency = if self.times[1] <= center.age {
                1.
            } else {
                ((f64::from(center.age) - f64::from(self.fade_start))
                    / (f64::from(self.times[1]) - f64::from(self.fade_start)))
                    as f32
            };
        }
        if !center.finite() {
            return Err("Kabuto impact callback output overflow".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Center {
    pub age: f32,
    pub scale: f32,
    pub initial_scale: f32,
    pub decay: f32,
    pub amplitude: f32,
    pub transparency: f32,
}
impl Center {
    fn finite(&self) -> bool {
        [
            self.age,
            self.scale,
            self.initial_scale,
            self.decay,
            self.amplitude,
            self.transparency,
        ]
        .into_iter()
        .all(f32::is_finite)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Parent {
    pub scale: f32,
    pub transparency: f32,
    pub marked: bool,
}
/// Other state63 actors with no parent retain their state. The callback copies
/// its parent's scalars even after a successful mark; marking is not deletion.
pub fn follow(
    scale: &mut f32,
    transparency: &mut f32,
    parent: Option<Parent>,
    mark: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let Some(parent) = parent else {
        return Ok(());
    };
    if !parent.scale.is_finite() || !parent.transparency.is_finite() {
        return Err("Kabuto impact parent scalars nonfinite".into());
    }
    if parent.marked {
        mark()?;
    }
    *scale = parent.scale;
    *transparency = parent.transparency;
    Ok(())
}
/// Only two constructor angles are replaced. Keep the third from the class.
pub fn child_angles(index: u8, mut constructor: [f32; 3]) -> Result<[f32; 3], String> {
    if index >= 6 || !constructor.into_iter().all(f32::is_finite) {
        return Err("Kabuto impact child outside acquired six-object profile".into());
    }
    constructor[0] = (f64::from(index) * 30.) as f32;
    constructor[1] = (f64::from(index) * 50.) as f32;
    Ok(constructor)
}
/// Five spilled caller inputs, ten bounded iterations and the original fallback
/// to the first scalar when no bracket exists. Do not replace it with a clamp.
pub fn fit([a, b, c, t, u]: [f32; 5]) -> Result<[f32; 2], String> {
    if ![a, b, c, t, u].into_iter().all(f32::is_finite) || a <= 0. || t <= 0. || u <= t {
        return Err("Kabuto impact fit outside acquired finite positive-time profile".into());
    }
    let [a, b, c, t, u] = [a, b, c, t, u].map(f64::from);
    let delta = b - a;
    let mut lo = 0.01f32;
    let mut hi = 10f32;
    let mut low = (c
        - ((delta * f64::from(lo) / (1. - (-t * f64::from(lo)).exp()))
            * (1. - (-u * f64::from(lo)).exp())
            * 100.
            + a)) as f32;
    let mut high = (c
        - ((delta * 10. / (1. - (-t * 10.).exp())) * (1. - (-u * 10.).exp()) * f64::from(0.1f32)
            + a)) as f32;
    let mut decay = a;
    for _ in 0..10 {
        if f64::from(low) * f64::from(high) >= 0. {
            break;
        }
        decay = (f64::from(hi) + f64::from(lo)) * 0.5;
        let coefficient = delta * decay / (1. - (-decay * t).exp());
        let residual = (c - (coefficient * ((1. - (-decay * u).exp()) / decay) + a)) as f32;
        if f64::from(low) * f64::from(residual) < 0. {
            high = residual;
            hi = decay as f32;
        } else {
            low = residual;
            lo = decay as f32;
        }
    }
    let amplitude = delta * decay / (1. - (-decay * t).exp());
    let out = [decay as f32, amplitude as f32];
    if !out.into_iter().all(f32::is_finite) {
        return Err("Kabuto impact fit output nonfinite".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(key: &str) -> Vec<Vec<u32>> {
        let text = std::fs::read_to_string(std::env::var_os(key).unwrap()).unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
        );
        lines
            .map(|l| {
                l.split_whitespace()
                    .map(|s| u32::from_str_radix(s, 16).unwrap())
                    .collect()
            })
            .collect()
    }
    #[test]
    #[ignore = "Requires private original-PC impact controls; supplied clock, linked-list and mark endpoints, no world/device proof"]
    fn installed_kabuto_impact_fit_and_primary_match_original() {
        let inputs = rows("GIANTS_KABUTO_IMPACT_FIT");
        assert_eq!(inputs.len(), 64);
        for (i, w) in inputs.iter().enumerate() {
            assert_eq!(w.len(), 7);
            let actual = fit(std::array::from_fn(|j| f32::from_bits(w[j]))).unwrap();
            assert_eq!(actual.map(f32::to_bits), w[5..], "fit {i}");
        }
        let inputs = rows("GIANTS_KABUTO_IMPACT_TICK");
        assert_eq!(inputs.len(), 96);
        for (i, w) in inputs.iter().enumerate() {
            let f = |j| f32::from_bits(w[j]);
            let mut s = Center {
                age: f(4),
                scale: f(5),
                initial_scale: f(6),
                decay: f(7),
                amplitude: f(8),
                transparency: f(9),
            };
            let mut marks = vec![];
            if w[0] == 0 {
                let p = Parameters {
                    sizes: [1., 3., 9.],
                    times: [0.2, f(1)],
                    fade_start: f(2),
                };
                p.advance(&mut s, f64::from(f(3)), |age| {
                    assert_eq!(age.scale.to_bits(), w[5]);
                    marks.extend([2, 0]);
                    Ok(())
                })
                .unwrap();
            } else {
                follow(
                    &mut s.scale,
                    &mut s.transparency,
                    (w[0] == 1).then_some(Parent {
                        scale: f(10),
                        transparency: f(11),
                        marked: w[12] & 0x8000 != 0,
                    }),
                    || {
                        marks.push(0);
                        Ok(())
                    },
                )
                .unwrap();
            }
            let output = [
                s.age,
                s.scale,
                s.initial_scale,
                s.decay,
                s.amplitude,
                s.transparency,
            ]
            .map(f32::to_bits);
            assert_eq!(output, w[13..19], "tick {i}");
            assert_eq!(marks.len(), w[19] as usize);
            assert_eq!(marks, w[20..], "mark order {i}");
        }
    }
}
