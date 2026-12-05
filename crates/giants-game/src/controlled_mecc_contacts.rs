//! Dedicated collision geometry from the ordinary controller's actual clip and
//! clock. This composes the partial controller; it is not a native state2 frame,
//! a global vertex epoch, a health provider or an acknowledgement of damage.
use std::sync::Arc;

pub struct Resources {
    pub(crate) specification: Arc<crate::specification::Prepared>,
    pub(crate) bounds: crate::resident_environment::Resources,
}
impl Resources {
    pub fn load(
        source: &crate::scene_resources::SceneResources,
        specification: Arc<crate::specification::Prepared>,
    ) -> Result<Self, String> {
        if specification.class != 2 {
            return Err(
                "controlled Mecc contacts require the canonical class2 specification".into(),
            );
        }
        let bounds = crate::resident_environment::Resources::load(source, &specification)?;
        Ok(Self {
            specification,
            bounds,
        })
    }
}

/// Borrowed directly from the normal controller's selected descriptor/clock.
/// The producer must not advance either while composing this contact packet.
#[derive(Clone, Copy)]
pub struct Sample<'a> {
    pub slot: u8,
    pub name: &'a str,
    pub tree: &'a str,
    pub seconds: f32,
    /// Radius retained by the actual controller after its current contact step.
    /// This is independent of the animated mesh's bounds.
    pub radius: f32,
}

pub struct Snapshot {
    pub owner: crate::resident_states::Id,
    pub step: u64,
    pub slot: u8,
    pub tick: i32,
    pub active: u32,
    pub personality: u32,
    pub bounds: crate::volume_queries::Bounds,
    pub radius: f32,
    /// Actual current ANM auxiliary-box center for radial impulse consumers,
    /// independently selected from the dedicated triangle mesh and its AABB.
    pub radial_center: [f32; 3],
    pub mesh: crate::object_segment::Mesh,
    /// Actual selected body descriptor reference4 at this packet's tick.
    /// Kept as a failure until a hold needs it; unrelated contacts do not
    /// acknowledge a missing reference or use an identity substitute.
    pub(crate) grab_reference: Result<crate::procedural_aim::Matrix, String>,
    pub(crate) pose: crate::controlled_mecc::HitPose,
    pub(crate) specification: Arc<crate::specification::Prepared>,
    pub(crate) seconds: f32,
}

impl Snapshot {
    pub fn sample(&self) -> Result<Sample<'_>, String> {
        let descriptor = self
            .specification
            .animations
            .get(&self.slot)
            .ok_or("Mecc packet descriptor absent")?;
        let tree = descriptor
            .animation
            .trees
            .iter()
            .find(|t| t.offset == descriptor.animation.default_tree)
            .ok_or("Mecc packet default tree absent")?;
        Ok(Sample {
            slot: self.slot,
            name: &descriptor.name,
            tree: &tree.name,
            seconds: self.seconds,
            radius: self.radius,
        })
    }
    pub fn grab_child_reference(&self) -> Result<crate::procedural_aim::Matrix, String> {
        self.grab_reference.clone()
    }
    /// Validate the canonical resource/pose producer, independently of health.
    /// An actual earlier injury can change velocity without changing geometry.
    pub fn validate_current(
        &self,
        session: &crate::resident_states::Session,
        owner: crate::resident_states::Id,
        step: u64,
    ) -> Result<(), String> {
        let frame = &session.controlled_mecc_motion(owner, step)?.frame;
        let fields = session
            .get(owner)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("Mecc packet canonical fields absent")?;
        if self.owner != owner
            || self.step != step
            || self.active != fields.object_flags
            || self.personality != fields.configuration[14]
            || self.pose.position.map(f32::to_bits) != frame.position.map(f32::to_bits)
            || self.pose.angles.map(f32::to_bits) != frame.angles.map(f32::to_bits)
            || self.pose.scale.to_bits() != frame.scale.to_bits()
            || !Arc::ptr_eq(
                &self.specification,
                session
                    .specification(owner)
                    .ok_or("Mecc packet canonical specification absent")?,
            )
        {
            return Err("Mecc packet is stale or belongs to another resource/pose owner".into());
        }
        Ok(())
    }
}
