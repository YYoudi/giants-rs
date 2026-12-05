//! Positive-mode foot-contact continuation used by the class event caller.
//! The actual ground query and any required impact creation remain external.
//! Prototype PS2 FootDust is an unknown route, not a confirmed routine identity.
use crate::{actor_affine::Cache, procedural_aim::Matrix};

#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub position: [f32; 3],
    pub amount: f32,
}
pub fn prepare(
    world: Cache,
    reference: Matrix,
    model: [f32; 2],
    gain: f32,
    ground: impl FnOnce(&mut [f32; 3]) -> Result<[f32; 4], String>,
) -> Result<Option<Impact>, String> {
    let local = [
        reference.values[3],
        reference.values[7],
        reference.values[11],
    ];
    if world.flags & 0x20 != 0
        || !world.matrix[..12]
            .iter()
            .chain(local.iter())
            .chain(model.iter())
            .chain([&gain])
            .all(|x| x.is_finite())
        || gain <= 0.
    {
        return Err("Kabuto foot contact outside acquired finite positive-mode profile".into());
    }
    let mut point = Matrix {
        flags: world.flags,
        values: world.matrix,
    }
    .transform_point(local);
    let plane = ground(&mut point)?;
    if !point.into_iter().chain(plane).all(f32::is_finite) {
        return Err("Kabuto foot ground returned nonfinite data".into());
    }
    let p = point.map(f64::from);
    let n = plane.map(f64::from);
    let distance = ((p[2] * n[2] + p[1] * n[1]) + p[0] * n[0]) + n[3];
    if distance >= 12. {
        return Ok(None);
    }
    let mut position = std::array::from_fn(|r| (p[r] - n[r] * distance) as f32);
    let [a, b] = model.map(f64::from);
    let strength = (((a * a + b * b).sqrt() * (1. - n[2])) * f64::from(0.04f32)) as f32;
    if strength <= 0.4 {
        return Ok(None);
    }
    for r in 0..3 {
        position[r] = ((f64::from(strength) * n[r]) * 6. + f64::from(position[r])) as f32;
    }
    let amount = (f64::from(strength) * f64::from(gain)) as f32;
    if !position.into_iter().chain([amount]).all(f32::is_finite) {
        return Err("Kabuto foot contact output overflow".into());
    }
    Ok(Some(Impact { position, amount }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires private original-PC positive-mode contact controls; supplied ground and impact endpoints, no live world/GPU proof"]
    fn installed_kabuto_step_contact_matches_original() {
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_CONTACT_CONTROL").unwrap())
                .unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
        );
        let mut count = 0;
        for (case, line) in lines.enumerate() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            let f = |i| f32::from_bits(w[i]);
            assert!(w.len() == 31 || w.len() == 35);
            let matrix = std::array::from_fn(|i| f(i + 4));
            let mut reference = Matrix::identity();
            for (i, at) in [3, 7, 11].into_iter().enumerate() {
                reference.values[at] = f(20 + i);
            }
            let result = prepare(
                Cache {
                    flags: w[0],
                    matrix,
                },
                reference,
                [f(2), f(3)],
                f(1),
                |point| {
                    assert_eq!(
                        point.map(f32::to_bits),
                        w[27..30],
                        "ground input case{case}"
                    );
                    Ok(std::array::from_fn(|i| f(23 + i)))
                },
            )
            .unwrap();
            assert_eq!(result.is_some(), w[30] != 0, "case{case}");
            if let Some(result) = result {
                assert_eq!(
                    [
                        result.position[0].to_bits(),
                        result.position[1].to_bits(),
                        result.position[2].to_bits(),
                        result.amount.to_bits()
                    ],
                    w[31..35],
                    "case{case}"
                );
            }
            count += 1;
        }
        assert_eq!(count, 256);
    }
}
