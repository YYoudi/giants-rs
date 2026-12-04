//! Acquired PC normal-camera floor decision with an explicit actor health owner.
//! The separately confirmed `SetupCameraDataNormal` identity does not establish
//! full camera equivalence. Terrain queries, chase, walls and view remain external.

#[derive(Clone, Copy, Debug)]
pub struct Subject {
    pub personality: u32,
    pub damage: f32,
    pub maximum_damage: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sample {
    Terrain,
    Keep(f32),
}
pub fn sample(
    subject: Subject,
    position_z: f32,
    eye_height: f32,
    skip_floor: bool,
) -> Result<Sample, &'static str> {
    if ![
        subject.damage,
        subject.maximum_damage,
        position_z,
        eye_height,
    ]
    .into_iter()
    .all(f32::is_finite)
    {
        return Err("Delphi camera floor subject outside finite profile");
    }
    Ok(if skip_floor {
        Sample::Keep(eye_height)
    } else if subject.personality & 1 != 0
        && subject.damage >= subject.maximum_damage
        && position_z < 0.
    {
        Sample::Keep(eye_height.max(4.))
    } else {
        Sample::Terrain
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires private GIANTS_DELPHI_CAMERA_FLOOR_CONTROL original PC decision observations; no complete camera or rendering claim"]
    fn original_pc_camera_floor_decisions() {
        let text = std::fs::read_to_string(
            std::env::var_os("GIANTS_DELPHI_CAMERA_FLOOR_CONTROL").unwrap(),
        )
        .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(w.len(), 8);
            let output = sample(
                Subject {
                    personality: w[1],
                    damage: f32::from_bits(w[2]),
                    maximum_damage: f32::from_bits(w[3]),
                },
                f32::from_bits(w[4]),
                f32::from_bits(w[5]),
                w[0] & 0x10 != 0,
            )
            .unwrap();
            match output {
                Sample::Terrain => assert_eq!(w[6], 1),
                Sample::Keep(height) => {
                    assert_eq!(w[6], 0);
                    assert_eq!(height.to_bits(), w[7]);
                }
            }
            count += 1;
        }
        assert_eq!(count, 512);
    }
}
