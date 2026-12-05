//! Source impact subset of the shared world walk. The caller supplies its real
//! frame, controlling actor and shared epoch. This is not whole-world admission.
use crate::{actor_fields::Fields, actor_finalization, collider_copy, resident_states::Id};

#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub number: u64,
    pub global_seconds: f32,
    pub areas: &'a [crate::object_time::SlowArea],
    pub controlled: Id,
}
#[derive(Debug)]
pub struct Report {
    pub(crate) ticket: u64,
    pub number: u64,
    pub updated: Vec<Id>,
    pub marked: Vec<Id>,
}

/// Current source-owned presentation inputs. This does not acknowledge the
/// native draw queue, LOD policy or the child specification modifier's meaning.
pub struct DrawState {
    pub class: i32,
    pub number: u64,
    pub epoch: u32,
    pub matrix: [f32; 16],
    pub personality: u32,
    pub position: [f32; 3],
    pub scale: f32,
    pub angle: f32,
    pub transparency: f32,
    pub specification_flags: u32,
}
#[derive(Debug)]
pub(crate) struct Owned {
    pub number: Option<u64>,
    pub failure: Option<String>,
    pub finalization: actor_finalization::State,
}
impl Owned {
    pub fn fresh(fields: &Fields, specification: u32) -> Result<Self, String> {
        if !matches!(fields.class, 671 | 672)
            || fields.configuration[20] != 63
            || fields.object_flags & 0x10010 != 0x10
        {
            return Err(
                "impact world requires acquired nonphysical no-ground-contact source class".into(),
            );
        }
        let c = fields.configuration;
        // The acquired shared constructor clears motion, footprint and physics.
        // Copy actual source configuration rather than inventing a collider.
        let mut f = collider_copy::Fields::zeroed();
        f.class = fields.class as u32;
        f.model = specification;
        f.current = fields.position;
        f.previous = fields.current;
        f.scale = fields.scale;
        f.angles = fields.angles;
        f.object_flags = fields.object_flags;
        f.response_flags = fields.response_flags;
        f.collision_flags = c[14];
        f.ground_offset = f32::from_bits(c[17]);
        f.center_offset = f32::from_bits(c[22]);
        f.height = f32::from_bits(c[23]);
        f.packed_parameters = c[25];
        f.radius_limit = f32::from_bits(c[26]);
        f.radius_override = f32::from_bits(c[27]);
        f.animation_slot = fields.channels[0][0];
        Ok(Self {
            number: None,
            failure: None,
            finalization: actor_finalization::State {
                fields: f,
                previous_physical_velocity: [0.; 3],
                friction: f32::from_bits(c[28]),
                parent_present: false,
                footprint: None,
                affine: None,
                physical_argument_word: None,
            },
        })
    }
}
