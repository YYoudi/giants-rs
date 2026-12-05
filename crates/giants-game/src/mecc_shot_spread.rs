//! Acquired ordinary machinegun aim perturbation. Prototype PS2
//! mecc_fire_logic is an unknown navigation route, not a signature attribution.
//! The caller owns eligibility, the two ordered CRT draws and their live stream,
//! muzzle/target phase, later reference query, construction and ammunition.
pub fn apply(
    muzzle: [f32; 3],
    target: [f32; 3],
    draws: [u16; 2],
) -> Result<[f32; 3], &'static str> {
    if !muzzle.into_iter().chain(target).all(f32::is_finite) || draws.into_iter().any(|d| d > 32767)
    {
        return Err("machinegun spread requires finite points and two actual fifteen-bit draws");
    }
    let angles = draws.map(|d| (f64::from(d) * 360. * f64::from(1f32 / 32768.)) as f32);
    let (a_sin, a_cos) = crate::object_transform::sincos(angles[0]);
    let (b_sin, b_cos) = crate::object_transform::sincos(angles[1]);
    // Both products are stored as floats before the wide distance multiply.
    let direction = [
        (b_cos * a_sin) as f32,
        (b_cos * -a_cos) as f32,
        b_sin as f32,
    ];
    let delta: [f64; 3] = std::array::from_fn(|i| f64::from(target[i]) - f64::from(muzzle[i]));
    let distance = ((delta[0] * delta[0] + delta[1] * delta[1]) + delta[2] * delta[2]).sqrt();
    // The acquired multiplier is a FLOAT constant, widened for this operation.
    let radius = distance * f64::from(0.01f32);
    let result =
        std::array::from_fn(|i| (f64::from(direction[i]) * radius + f64::from(target[i])) as f32);
    if !result.into_iter().all(f32::is_finite) {
        return Err("machinegun spread result outside finite world profile");
    }
    Ok(result)
}
