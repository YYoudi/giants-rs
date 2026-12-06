//! Finite PC camera-view conversion and viewport components. This prepares data;
//! owner selection, the lens and the rendering consumer belong to the forced
//! branch of `player_camera`. This is not a view submission or camera receipt.
//! Prototype PS2 `XFSetCamera4x4` / `XFSetCameraComponents` are unknown navigation
//! routes only; no prototype ABI, matrix layout or routine identity is asserted.
use crate::arithmetic::Precision;

#[derive(Clone, Copy, Debug)]
pub struct Output {
    pub view: [f32; 16],
    pub origin: [f32; 3],
    /// Right, up and forward, in the published PC view convention.
    pub axes: [[f32; 3]; 3],
}

/// Convert an authored view to the PC renderer's view convention, then acquire
/// its viewport components. The publication is the consumer's own step.
pub fn from_authored(view: [f32; 16], precision: Precision) -> Result<Output, &'static str> {
    let mut view = view;
    for index in [2, 6, 10, 14] {
        view[index] = -view[index];
    }
    from_view(view, precision)
}

/// Read components of an already converted view. The acquired expression is
/// preserved for arbitrary finite inputs; this is not a general matrix inverse.
/// The caller owns prefix retention and failure if a later consumer refuses.
pub fn from_view(view: [f32; 16], precision: Precision) -> Result<Output, &'static str> {
    if !view.into_iter().all(f32::is_finite) {
        return Err("camera view requires finite matrix words");
    }
    let origin = std::array::from_fn(|row| {
        let at = row * 4;
        let product = |a, b| precision.round(f64::from(a) * f64::from(b));
        let z = precision.round(f64::from(view[at + 3]) - product(view[at + 2], view[14]));
        let y = precision.round(z - product(view[13], view[at + 1]));
        precision.round(y - product(view[12], view[at])) as f32
    });
    if !origin.into_iter().all(f32::is_finite) {
        return Err("camera view components exceed the finite profile");
    }
    Ok(Output {
        view,
        origin,
        axes: std::array::from_fn(|column| [view[column], view[4 + column], view[8 + column]]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_view_negates_its_depth_axis_and_yields_rigid_components() {
        // Right, up and back columns with the inverse rigid translation row.
        let authored = [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., -1., 0., -10., 0., 0., 1.,
        ];
        let output = from_authored(authored, Precision::Double53).unwrap();
        assert_eq!(
            output.view,
            [
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -10., 0., 0., 1.
            ]
        );
        assert_eq!(output.origin, [10., 0., 0.]);
        assert_eq!(output.axes, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        // An already converted view is read without another negation.
        assert_eq!(
            from_view(output.view, Precision::Single24).unwrap().origin,
            [10., 0., 0.]
        );
        // Nonfinite words and components refuse instead of publishing.
        assert!(from_authored([f32::NAN; 16], Precision::Double53).is_err());
        assert!(from_view([f32::MAX; 16], Precision::Double53).is_err());
    }

    #[test]
    #[ignore = "Requires private GIANTS_CAMERA_VIEW_CONTROL; complete original PC view bodies with a recording device boundary, no original renderer or gameplay claim"]
    fn original_pc_view_conversion_and_components() {
        let text = std::fs::read_to_string(std::env::var_os("GIANTS_CAMERA_VIEW_CONTROL").unwrap())
            .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let words: Vec<u32> = line
                .split_whitespace()
                .map(|word| u32::from_str_radix(word, 16).unwrap())
                .collect();
            assert_eq!(words.len(), 46);
            let precision = match words[1] {
                24 => Precision::Single24,
                53 => Precision::Double53,
                _ => panic!("undeclared precision"),
            };
            let matrix: [u32; 16] = words[2..18].try_into().unwrap();
            let output = match words[0] {
                0 => from_authored(matrix.map(f32::from_bits), precision),
                1 => from_view(matrix.map(f32::from_bits), precision),
                _ => panic!("undeclared entry"),
            }
            .unwrap();
            let actual: Vec<u32> = output
                .view
                .into_iter()
                .chain(output.origin)
                .chain(output.axes.into_iter().flatten())
                .map(f32::to_bits)
                .collect();
            assert_eq!(actual, words[18..], "case {count}");
            count += 1;
        }
        assert_eq!(count, 512);
    }
}
