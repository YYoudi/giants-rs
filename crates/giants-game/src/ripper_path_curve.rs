//! Acquired static class1052 path curve for the Ripper action1 consumer.
//! PC debug-1.1 0x0047a730/0x0047b100; prototype PS2 `marker_create_path`
//! remains an unknown naming relationship. No actor admission or frame is
//! acknowledged here. Adjusted-reference paths require their actual consumer.
use crate::animation;

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub index: u8,
    pub position: [f32; 3],
    pub incoming_weight: f32,
    pub outgoing_weight: f32,
}
#[derive(Clone, Debug)]
struct Key {
    tick: i32,
    incoming: [f32; 3],
    outgoing: [f32; 3],
    position: [f32; 3],
}
#[derive(Clone, Debug)]
pub struct Curve {
    track: Vec<u8>,
    ticks: Vec<i32>,
    indices: Vec<u8>,
}
fn normalize(value: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = value.map(f64::from);
    let sum = (x * x + y * y) + z * z;
    if sum < f64::from(1e-4f32) {
        [0.; 3]
    } else {
        let inverse = 1. / sum.sqrt();
        value.map(|v| (f64::from(v) * inverse) as f32)
    }
}
fn distance(a: [f32; 3], b: [f32; 3]) -> Result<i32, String> {
    let [x, y, z] = std::array::from_fn(|i| f64::from(a[i]) - f64::from(b[i]));
    let value = ((x * x + y * y) + z * z).sqrt() + 0.5;
    if !value.is_finite() || value > f64::from(i32::MAX) {
        return Err("path distance outside acquired finite signed profile".into());
    }
    Ok(value.trunc() as i32)
}
fn encode(keys: &[Key]) -> Vec<u8> {
    // Feed the existing shared vector Bezier evaluator with owned generated
    // keys; this imports no original track bytes or prototype memory layout.
    let header = 12 + keys.len() * 4;
    let mut bytes = vec![5, 1, 1, 0, 0, 0, 0, 0];
    bytes.extend((keys.len() as u32).to_le_bytes());
    for i in 0..keys.len() {
        bytes.extend(((header + i * 44) as u32).to_le_bytes());
    }
    for key in keys {
        bytes.extend(key.tick.to_le_bytes());
        bytes.extend(0u32.to_le_bytes());
        for value in key
            .incoming
            .into_iter()
            .chain(key.outgoing)
            .chain(key.position)
        {
            bytes.extend(value.to_le_bytes());
        }
    }
    bytes
}
fn sample(track: &[u8], tick: i32) -> Result<[f32; 3], String> {
    animation::vector_track(track, 0, tick).map_err(|e| e.to_string())
}
impl Curve {
    /// Real static points only, with their acquired current weights. This
    /// preserves native sparse index order and closes to the actual index0.
    pub fn build(points: &[Point]) -> Result<Self, String> {
        if !(3..=97).contains(&points.len()) {
            return Err("path requires 3..97 actual points".into());
        }
        let mut points = points.to_vec();
        points.sort_by_key(|p| p.index);
        if points[0].index != 0
            || points.last().unwrap().index >= 100
            || points.windows(2).any(|p| p[0].index == p[1].index)
            || points.iter().any(|p| {
                !p.position
                    .into_iter()
                    .chain([p.incoming_weight, p.outgoing_weight])
                    .all(f32::is_finite)
            })
        {
            return Err("path requires unique finite indices and its actual root".into());
        }
        let n = points.len();
        let mut keys: Vec<Key> = Vec::with_capacity(n + 1);
        for (i, p) in points.iter().enumerate() {
            let previous = points[(i + n - 1) % n].position;
            let next = points[(i + 1) % n].position;
            let incoming = normalize(std::array::from_fn(|j| previous[j] - next[j]));
            let outgoing = normalize(std::array::from_fn(|j| next[j] - previous[j]));
            let tick = if i == 0 {
                0
            } else {
                keys[i - 1]
                    .tick
                    .checked_add(distance(p.position, points[i - 1].position)?.max(1))
                    .ok_or("path initial knot overflow")?
            };
            keys.push(Key {
                tick,
                incoming: incoming.map(|v| (f64::from(p.incoming_weight) * f64::from(v)) as f32),
                outgoing: outgoing.map(|v| (f64::from(p.outgoing_weight) * f64::from(v)) as f32),
                position: p.position,
            });
        }
        let mut closing = keys[0].clone();
        closing.tick = keys[n - 1]
            .tick
            .checked_add(distance(points[0].position, points[n - 1].position)?.max(1))
            .ok_or("path closing knot overflow")?;
        keys.push(closing);
        // Even a declared zero tangent adjustment goes through the acquired
        // rotation kernel. Its SIMD cosine approximation is not exact identity.
        let cosine = animation::simd_trig(0., true);
        for key in &mut keys {
            for tangent in [&mut key.incoming, &mut key.outgoing] {
                tangent[0] = (f64::from(tangent[0]) * f64::from(cosine)) as f32;
                tangent[1] = (f64::from(tangent[1]) * f64::from(cosine)) as f32;
            }
        }
        if keys[n].tick > 1_000_000 {
            return Err("path exceeds the bounded construction sample budget".into());
        }
        let initial = encode(&keys);
        let mut lengths = vec![0i32; n + 1];
        let mut previous = sample(&initial, 0)?;
        let mut segment = 1usize;
        let mut tick = 0i32;
        // The acquired builder samples successive integer ticks and retains
        // each positive half-rounded step distance until the next exact point.
        // A refusal never supplies a replacement path or a completed frame.
        loop {
            let current = sample(&initial, tick)?;
            lengths[segment] = lengths[segment]
                .checked_add(distance(previous, current)?)
                .ok_or("path sampled length overflow")?;
            previous = current;
            if current.map(f32::to_bits) == keys[segment].position.map(f32::to_bits) {
                segment += 1;
                if segment > n {
                    break;
                }
            }
            tick = tick.checked_add(1).ok_or("path sample tick overflow")?;
            if tick > keys[n].tick {
                return Err("path sampler did not reach actual authored knots".into());
            }
        }
        let mut total = 0i32;
        for i in 0..=n {
            if i > 0 {
                total = total
                    .checked_add(lengths[i].max(1))
                    .ok_or("path final length overflow")?;
            }
            keys[i].tick = total.checked_mul(1000).ok_or("path final tick overflow")?;
            let p = &points[i % n];
            keys[i].incoming = normalize(keys[i].incoming).map(|v| {
                ((f64::from(p.incoming_weight) * f64::from(v)) * f64::from(0.001f32)) as f32
            });
            keys[i].outgoing = normalize(keys[i].outgoing).map(|v| {
                ((f64::from(p.outgoing_weight) * f64::from(v)) * f64::from(0.001f32)) as f32
            });
        }
        Ok(Self {
            track: encode(&keys),
            ticks: keys.iter().map(|k| k.tick).collect(),
            indices: points.iter().map(|p| p.index).collect(),
        })
    }
    pub fn period_ticks(&self) -> i32 {
        *self.ticks.last().unwrap()
    }
    pub fn knot_ticks(&self) -> &[i32] {
        &self.ticks
    }
    pub fn point_indices(&self) -> &[u8] {
        &self.indices
    }
    /// Ripper passes the same current parameter twice and ignores the marker
    /// crossing result. Only its sampled position is consumed here.
    pub fn position(&self, parameter: f32) -> Result<[f32; 3], String> {
        let wide = f64::from(parameter) * 1000. + 0.5;
        if !parameter.is_finite() || parameter < 0. || wide > f64::from(i32::MAX) {
            return Err("path parameter outside acquired positive signed profile".into());
        }
        sample(&self.track, (wide.trunc() as i32) % self.period_ticks())
    }
}

#[cfg(test)]
mod tests;
