//! Acquired camera-point branch of the PC Delphi primary (FUN_004c2520),
//! using the position getter FUN_0040d1f0 and axis getter FUN_0051dfc0.
//! Prototype PS2 search routes `camera_get_info` and `XFGetCameraAxis` remain
//! unknown correspondences; no prototype ABI or layout is imported.
//! This does not select a viewport route, admit a target or activate movement.

#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    distance: f32,
}
impl Parameters {
    /// Read the immutable scalar from user-supplied PC data. Header recognition
    /// selects an acquired layout; it does not authenticate the executable.
    pub fn read(executable: &std::path::Path) -> Result<Self, String> {
        Self::decode(&crate::executable_metadata::read(executable)?)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        use crate::executable_metadata::{Image, Layout, word};
        let image = Image::decode(bytes)?;
        if image.layout != Layout::DebugReference {
            return Err("Delphi camera target metadata layout not acquired".into());
        }
        let section = image
            .read_only
            .ok_or("Delphi camera target read-only section absent")?;
        if section.rva != 0x156000 || section.bytes.len() != 12_288 {
            return Err("Delphi camera target read-only layout not acquired".into());
        }
        let distance = f32::from_bits(word(section.data(0x15652c, 4)?, 0)?);
        if !distance.is_finite() || distance <= 0. {
            return Err("Delphi camera target requires a positive finite distance".into());
        }
        Ok(Self { distance })
    }
    /// Actual camera position and published third axis, with wide multiply/add
    /// and one final storage rounding. In particular, the position getter is
    /// not the inverse-view viewport origin. The owner must bind these inputs
    /// to the successful preceding camera phase; no missing-data defaults apply.
    pub fn point(&self, position: [f32; 3], axis: [f32; 3]) -> Result<[f32; 3], String> {
        if !position.into_iter().chain(axis).all(f32::is_finite) {
            return Err("Delphi camera target requires finite source camera data".into());
        }
        let point = std::array::from_fn(|i| {
            (f64::from(position[i]) + f64::from(axis[i]) * f64::from(self.distance)) as f32
        });
        if !point.into_iter().all(f32::is_finite) {
            return Err("Delphi camera target point outside finite profile".into());
        }
        Ok(point)
    }
    pub fn from_camera(
        &self,
        camera: &crate::mecc_camera_update::Output,
    ) -> Result<[f32; 3], String> {
        self.point(camera.camera.position, camera.viewport_forward)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn metadata(distance: f32) -> Vec<u8> {
        use crate::executable_metadata::{Layout, synthetic_image};
        let mut bytes = synthetic_image(Layout::DebugReference);
        let put = |bytes: &mut [u8], at, value: u32| {
            bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        };
        let section = 376 + 40;
        bytes[section..section + 8].copy_from_slice(b".rdata\0\0");
        for (offset, value) in [
            (8, 12_288),
            (12, 0x156000),
            (16, 12_288),
            (20, 209_920),
            (36, 0x40000040),
        ] {
            put(&mut bytes, section + offset, value);
        }
        put(&mut bytes, 211_244, distance.to_bits());
        bytes
    }
    #[test]
    fn relocated_external_scalar_is_required_and_invalid_profiles_are_refused() {
        let p = Parameters::decode(&metadata(3.)).unwrap();
        assert_eq!(
            p.point([1., 2., 3.], [2., -4., 0.]).unwrap(),
            [7., -10., 3.]
        );
        for invalid in [0., -1., f32::INFINITY, f32::NAN] {
            assert!(Parameters::decode(&metadata(invalid)).is_err());
        }
        use crate::executable_metadata::{Layout, synthetic_image};
        for layout in [Layout::DebugReference, Layout::Retail, Layout::Original] {
            assert!(Parameters::decode(&synthetic_image(layout)).is_err());
        }
        assert!(p.point([f32::NAN, 0., 0.], [0.; 3]).is_err());
        assert!(p.point([0.; 3], [f32::INFINITY, 0., 0.]).is_err());
        assert!(p.point([f32::MAX; 3], [f32::MAX; 3]).is_err());
    }
    #[test]
    fn target_point_keeps_product_wide_until_position_is_added() {
        let p = Parameters::decode(&metadata(3.)).unwrap();
        let result = p
            .point([-3., 0., 0.], [f32::from_bits(0x3f800001), 0., 0.])
            .unwrap();
        assert_eq!(result[0].to_bits(), (3. * 2f32.powi(-23)).to_bits());
        assert_ne!(result[0], f32::from_bits(0x3f800001) * 3. - 3.);
    }
    #[test]
    fn camera_point_reads_position_and_published_axis_independently_of_pose_and_view_origin() {
        let p = Parameters::decode(&metadata(3.)).unwrap();
        let mut output = crate::mecc_camera_update::Output {
            number: 7,
            camera: crate::first_person::Camera {
                position: [1., 2., 3.],
                angles: [90., 45., 0.],
            },
            pose: crate::mecc_camera::Pose {
                eye: [20.; 3],
                forward: [30.; 3],
                up: [0., 0., 1.],
                vertical_fov: 60.,
            },
            view: [0.; 16],
            viewport_origin: [40.; 3],
            viewport_forward: [2., -4., 0.],
            floor_queries: 0,
            chase: [0.; 4],
        };
        assert_eq!(p.from_camera(&output).unwrap(), [7., -10., 3.]);
        output.viewport_origin = [f32::NAN; 3];
        output.pose.forward = [f32::NAN; 3];
        assert_eq!(p.from_camera(&output).unwrap(), [7., -10., 3.]);
        output.camera.position[0] = f32::NAN;
        assert!(p.from_camera(&output).is_err());
    }
    #[test]
    #[ignore = "Requires private GIANTS_DELPHI_CAMERA_TARGET_CONTROL and GIANTS_DELPHI_EXECUTABLE; bounded original PC camera-point observations only"]
    fn source_delphi_camera_target_matches_original_points() {
        let path = std::env::var_os("GIANTS_DELPHI_EXECUTABLE").unwrap();
        let parameters = Parameters::read(std::path::Path::new(&path)).unwrap();
        let rows = std::fs::read_to_string(
            std::env::var_os("GIANTS_DELPHI_CAMERA_TARGET_CONTROL").unwrap(),
        )
        .unwrap();
        let mut count = 0;
        for line in rows.lines() {
            let words = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(words.len(), 10);
            assert_eq!(parameters.distance.to_bits(), words[6]);
            let position = std::array::from_fn(|i| f32::from_bits(words[i]));
            let axis = std::array::from_fn(|i| f32::from_bits(words[i + 3]));
            assert_eq!(
                parameters.point(position, axis).unwrap().map(f32::to_bits),
                words[7..10]
            );
            count += 1;
        }
        assert!(count > 0);
    }
}
