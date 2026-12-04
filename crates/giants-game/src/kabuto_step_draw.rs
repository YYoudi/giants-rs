//! Ordered foot-contact projection input from current actor/reference matrices.
//! Prototype PS2 FootDust is an unknown navigation candidate, not an attribution
//! of this PC graphics caller. A packet is not world clipping or a GPU draw.
use crate::{
    actor_affine::Cache,
    animation::{cross, normalize},
    procedural_aim::Matrix,
};

pub struct Profile {
    up: [f32; 3],
    texture: String,
}
impl Profile {
    pub fn read(path: &std::path::Path) -> Result<Self, String> {
        let bytes = crate::executable_metadata::read(path)?;
        let image = crate::executable_metadata::Image::decode(&bytes)?;
        if image.layout != crate::executable_metadata::Layout::DebugReference {
            return Err("Kabuto foot projection metadata layout unacquired".into());
        }
        let mut up = [0.; 3];
        for (i, value) in up.iter_mut().enumerate() {
            *value = f32::from_bits(image.initial_word(0x55c838 + i as u32 * 4 - image.data.base)?);
        }
        if up.map(f32::to_bits) != [0, 0, 1f32.to_bits()] {
            return Err("Kabuto foot projection outside acquired up-axis profile".into());
        }
        // Actual bounded filename passed by the PC resource owner. Keep its
        // data in the supplied image; no texture payload is bundled here.
        let bytes = image.data.data(0x55c8b0 - image.data.base, 128)?;
        let end = bytes
            .iter()
            .position(|v| *v == 0)
            .ok_or("Kabuto foot texture name unterminated")?;
        let texture =
            std::str::from_utf8(&bytes[..end]).map_err(|_| "Kabuto foot texture name invalid")?;
        if texture.is_empty()
            || !texture
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || v == b'_')
        {
            return Err("Kabuto foot texture name outside bounded profile".into());
        }
        Ok(Self {
            up,
            texture: texture.into(),
        })
    }
    pub fn texture_name(&self) -> &str {
        &self.texture
    }
    pub fn prepare(&self, world: Cache, reference: Matrix, scale: f32) -> Result<Packet, String> {
        prepare(world, reference, scale, self.up)
    }
}
#[derive(Clone, Debug)]
pub struct Packet {
    pub matrix: Matrix,
    pub bounds: [f32; 6],
}
impl Packet {
    /// The common acquired plane-to-texture mapper is also used by source
    /// silhouettes. Clipping/current terrain and the device remain separate.
    pub fn mapping(&self) -> Result<crate::cinematic_shadow::Mapping, &'static str> {
        crate::cinematic_shadow::Mapping::prepare(
            self.matrix,
            [
                self.bounds[0],
                self.bounds[1],
                self.bounds[3],
                self.bounds[4],
            ],
        )
    }
}
fn prepare(world: Cache, reference: Matrix, scale: f32, up: [f32; 3]) -> Result<Packet, String> {
    if !world
        .matrix
        .into_iter()
        .chain(reference.values)
        .chain([scale])
        .all(f32::is_finite)
        || scale <= 0.
    {
        return Err(
            "Kabuto foot projection requires finite current matrices and positive scale".into(),
        );
    }
    let combined = Matrix {
        flags: world.flags,
        values: world.matrix,
    }
    .mul(reference)?;
    let heading = normalize([combined.values[2], combined.values[6], combined.values[10]])
        .map_err(|e| e.to_string())?;
    let side = normalize(cross(heading, up)).map_err(|e| e.to_string())?;
    let forward = cross(up, side);
    let mut matrix = Matrix {
        flags: 0x13,
        values: [0.; 16],
    };
    for r in 0..3 {
        matrix.values[r * 4] = (f64::from(side[r]) * f64::from(scale)) as f32;
        matrix.values[r * 4 + 1] = (f64::from(forward[r]) * f64::from(scale)) as f32;
        matrix.values[r * 4 + 2] = up[r];
        matrix.values[r * 4 + 3] = combined.values[r * 4 + 3];
    }
    matrix.values[15] = 1.;
    Ok(Packet {
        matrix,
        bounds: [-8., -1.3000003, 0., 8., 24.699999, 0.],
    })
}
#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "Requires explicit private original-PC step caller packets; graphics endpoints supplied, not a GPU proof."]
    fn reference_kabuto_step_draw_matches_native_packets() {
        let raw =
            std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_STEP_DRAW_CASES").unwrap())
                .unwrap();
        let mut cases = 0;
        for line in raw.lines() {
            let w = line
                .split_whitespace()
                .map(|s| s.parse::<u32>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(w.len(), 59);
            let world = crate::actor_affine::Cache {
                flags: w[2],
                matrix: <[u32; 16]>::try_from(&w[3..19])
                    .unwrap()
                    .map(f32::from_bits),
            };
            let reference = crate::procedural_aim::Matrix {
                flags: w[19],
                values: <[u32; 16]>::try_from(&w[20..36])
                    .unwrap()
                    .map(f32::from_bits),
            };
            let packet =
                super::prepare(world, reference, f32::from_bits(w[1]), [0., 0., 1.]).unwrap();
            let actual = std::iter::once(packet.matrix.flags)
                .chain(
                    packet
                        .matrix
                        .values
                        .into_iter()
                        .chain(packet.bounds)
                        .map(f32::to_bits),
                )
                .collect::<Vec<_>>();
            assert_eq!(actual, &w[36..], "case {cases}");
            cases += 1;
        }
        assert_eq!(cases, 256);
    }
}
