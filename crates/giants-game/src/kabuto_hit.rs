//! Ordered target-hit helper after an earned animation-window contact.
//! Prototype PS2 `kabuto_attack_or_eat` is an unknown navigation route, not a
//! confirmed attribution. Typed point references must retain their real owner;
//! effects and the common hit recipient are required services, not acknowledgments.

#[derive(Clone, Copy, Debug)]
pub struct Input<K, P> {
    pub source: K,
    pub target: Option<K>,
    pub point: Option<P>,
    pub origin: P,
    pub amount: f32,
    pub flags: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    TooSmall,
    ProtectedClass,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    NoTarget,
    IneligibleSource,
    Refused(Notice),
    NotAuthoritative,
    Dispatched,
}
#[derive(Clone, Copy, Debug)]
pub struct Action<K, P> {
    pub kind: u32,
    pub amount: f32,
    pub target: K,
    pub source: K,
    pub point: Option<P>,
}
pub type PendingServices<'a> = dyn FnMut(
        &mut crate::resident_states::Session,
        crate::kabuto_attack_pending::View,
    ) -> Result<(), String>
    + 'a;
/// A required actual receiver. The Session revalidates the earned contact;
/// accepting this callback is not permission to fabricate actor/frame inputs.
pub type Receiver<'a> = dyn FnMut(
        &mut crate::resident_states::Session,
        crate::kabuto_attack_pending::View,
        Action<crate::resident_states::Id, [f32; 3]>,
        crate::hit_routing::Context,
        &mut crate::audio_parameters::Random,
    ) -> Result<(), String>
    + 'a;
pub trait World<K, P> {
    fn state(&mut self, actor: K) -> Result<u32, String>;
    fn parent(&mut self, actor: K) -> Result<Option<K>, String>;
    fn class(&mut self, actor: K) -> Result<i32, String>;
    fn size(&mut self, actor: K) -> Result<f32, String>;
    fn notice(&mut self, notice: Notice) -> Result<(), String>;
    fn notification_eligible(&mut self, actor: K) -> Result<bool, String>;
    fn notify(&mut self, actor: K, input: Input<K, P>) -> Result<(), String>;
    fn impact_factor(&mut self, actor: K) -> Result<f32, String>;
    fn point(&mut self, point: P) -> Result<[f32; 3], String>;
    /// Wide result of the main-executable interval, before the coordinate spill.
    fn jitter(&mut self) -> Result<f64, String>;
    fn impact(&mut self, point: [f32; 3], factor: f32) -> Result<(), String>;
    /// In the acquired debug profile this selects descriptors, without playback.
    /// Its main-CRT draws still belong in order, even when lookup returns absent.
    fn material_lookup(&mut self, target: K, point: P) -> Result<(), String>;
    fn authoritative(&mut self, actor: K) -> Result<bool, String>;
    fn action(&mut self, action: Action<K, P>) -> Result<(), String>;
}
/// A failure retains preceding service effects and draws. This helper never
/// clears a target, retries an effect or acknowledges the surrounding primary.
pub fn apply<K: Copy, P: Copy>(
    input: Input<K, P>,
    world: &mut impl World<K, P>,
) -> Result<Outcome, String> {
    let Some(target) = input.target else {
        return Ok(Outcome::NoTarget);
    };
    let root = if matches!(world.state(input.source)?, 1 | 15) {
        input.source
    } else if let Some(parent) = world.parent(input.source)? {
        if !matches!(world.state(parent)?, 1 | 15) {
            return Ok(Outcome::IneligibleSource);
        }
        parent
    } else {
        return Ok(Outcome::IneligibleSource);
    };
    let class = world.class(target)?;
    if matches!(class, 1207..=1209) {
        let size = world.size(root)?;
        if !size.is_finite() {
            return Err("Kabuto hit size outside acquired finite profile".into());
        }
        if size < (class - 1206) as f32 {
            world.notice(Notice::TooSmall)?;
            return Ok(Outcome::Refused(Notice::TooSmall));
        }
    }
    if class == 1277 && input.flags & 0x40 == 0 {
        world.notice(Notice::ProtectedClass)?;
        return Ok(Outcome::Refused(Notice::ProtectedClass));
    }
    if world.notification_eligible(root)? && world.state(root)? == 1 && input.flags & 0x20 == 0 {
        world.notify(root, input)?;
    }
    if let Some(reference) = input.point {
        if input.flags & 0x10 == 0 {
            let factor = if world.state(root)? == 1 {
                world.impact_factor(root)?
            } else {
                1.
            };
            if !factor.is_finite() {
                return Err("Kabuto hit impact factor is nonfinite".into());
            }
            for _ in 0..3 {
                // Reload the pointed vector before each birth, not once before
                // services that can mutate its actual owner or random stream.
                let mut point = world.point(reference)?;
                for coordinate in &mut point {
                    let jitter = world.jitter()?;
                    if !coordinate.is_finite() || !jitter.is_finite() {
                        return Err("Kabuto hit impact input is nonfinite".into());
                    }
                    *coordinate = (f64::from(*coordinate) + jitter) as f32;
                    if !coordinate.is_finite() {
                        return Err("Kabuto hit impact coordinate overflow".into());
                    }
                }
                world.impact(point, factor)?;
            }
        }
        world.material_lookup(target, reference)?;
    }
    // The final authority test uses the original source, not its qualified parent.
    if !world.authoritative(input.source)? {
        return Ok(Outcome::NotAuthoritative);
    }
    if !input.amount.is_finite() {
        return Err("Kabuto hit amount outside acquired finite profile".into());
    }
    world.action(Action {
        kind: if input.flags & 0xc != 0 { 6 } else { 4 },
        amount: input.amount,
        target,
        source: input.source,
        point: input.point,
    })?;
    Ok(Outcome::Dispatched)
}

#[cfg(test)]
mod tests;
