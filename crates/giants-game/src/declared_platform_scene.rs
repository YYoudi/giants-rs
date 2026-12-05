//! Read-only platform queries over actual declared rigid projections. These are
//! not registered world actors, complete footprints or native callback owners.
//! Prototype PS2 search routes: collgrid_make_grid, collgrid_forcemake_grid;
//! attribution remains unknown. See docs/SYMBOL_NAVIGATION.md.
use crate::{
    arithmetic::Precision,
    footprint_builder::{self, PlatformBits},
    footprint_policy::{self, Plan},
    platform_queries::{self, PlatformSample, PreparedPlatform, UnpreparedPlatform},
};

struct Surface {
    class: i32,
    state: u32,
    kind: Plan,
    parent: u32,
    has_model: bool,
    input: UnpreparedPlatform,
    bits: Option<PlatformBits>,
    triangles: Vec<[[f32; 3]; 3]>,
}

pub struct Prepared {
    inputs: Vec<UnpreparedPlatform>,
    surfaces: Vec<Surface>,
    unresolved: Vec<UnpreparedPlatform>,
}
/// Receipt of actual current-body projection, not native grid registration.
pub struct Current<'a> {
    inputs: Vec<UnpreparedPlatform>,
    pub_ids: Vec<u32>,
    bodies: Vec<&'a crate::actor_environment::Collider>,
}
impl Current<'_> {
    pub fn inputs(&self) -> &[UnpreparedPlatform] {
        &self.inputs
    }
    pub fn pub_ids(&self) -> &[u32] {
        &self.pub_ids
    }
    pub fn matches_bodies(&self, current: &[crate::actor_environment::Collider]) -> bool {
        self.bodies.iter().all(|body| {
            if current
                .iter()
                .filter(|o| o.mesh.fields.id == body.mesh.fields.id)
                .count()
                != 1
            {
                return false;
            }
            let Some(other) = current
                .iter()
                .find(|o| o.mesh.fields.id == body.mesh.fields.id)
            else {
                return false;
            };
            let (a, b) = (body.mesh.fields, other.mesh.fields);
            body.class == other.class
                && body.state == other.state
                && a.parent == b.parent
                && a.object_flags == b.object_flags
                && a.collision_flags == b.collision_flags
                && a.has_model == b.has_model
                && a.bounds.min == b.bounds.min
                && a.bounds.max == b.bounds.max
                && body.mesh.triangles == other.mesh.triangles
        })
    }
}
impl Prepared {
    pub fn load(
        plan: &crate::instances::Plan,
        terrain: &giants_formats::gti::Terrain,
    ) -> Result<Self, String> {
        let source = crate::declared_mesh_scene::prepare_platform_candidates(plan, terrain);
        if let Some(need) = source.needs.first() {
            return Err(format!("declared platform {:?}: {}", need.key, need.reason));
        }
        let mut prepared = Self {
            inputs: Vec::new(),
            surfaces: Vec::new(),
            unresolved: Vec::new(),
        };
        for (mesh, record) in source.objects.into_iter().zip(source.records) {
            let fields = record.instance.fields;
            let input = || UnpreparedPlatform {
                id: mesh.fields.id,
                object_flags: fields.object_flags,
                collision_flags: fields.collision_flags,
                bounds_xy: [
                    [mesh.fields.bounds.min[0], mesh.fields.bounds.min[1]],
                    [mesh.fields.bounds.max[0], mesh.fields.bounds.max[1]],
                ],
            };
            prepared.inputs.push(input());
            if record.instance.footprint != 0 || matches!(record.instance.state, 74 | 83) {
                // Existing ownership and the separate building query have not
                // been supplied. Preserve these real source dependencies.
                prepared.unresolved.push(input());
                continue;
            }
            let selected = footprint_policy::select(
                footprint_policy::Input {
                    existing: false,
                    object_flags: fields.object_flags,
                    collision_flags: fields.collision_flags,
                    object_kind: record.instance.state,
                    // Not read by the acquired selector for these non-building states.
                    building_query: 0,
                    zero_gate: fields.plane[2],
                    z: fields.current[2],
                    floor: fields.floor,
                    ground_offset: fields.ground_offset,
                },
                Precision::Double53,
            )?;
            let bits = match selected {
                Plan::Raster3 => footprint_builder::platform_bits(
                    input().bounds_xy,
                    &mesh.triangles,
                    Precision::Double53,
                )?,
                Plan::Absent | Plan::Bounds1 | Plan::Pair2 | Plan::Packed4 | Plan::Circle5 => None,
                Plan::Existing => return Err("existing platform ownership required".into()),
            };
            prepared.surfaces.push(Surface {
                class: record.class,
                state: record.instance.state,
                kind: selected,
                parent: mesh.fields.parent,
                has_model: mesh.fields.has_model,
                input: input(),
                bits,
                triangles: mesh.triangles,
            });
        }
        Ok(prepared)
    }

    /// Bind the already acquired Raster3 query to the actual ordinary pub body.
    /// Only unchanged XY geometry/topology and the known class/state are admitted.
    /// Re-rasterize real current triangles, including their actual normals/Z;
    /// this supplies query geometry, not a native full footprint or world tick.
    /// Other classes, unresolved footprints and changed XY shapes keep their
    /// separate producers. All validation/raster work precedes cache mutation.
    pub fn bind_current<'a>(
        &mut self,
        current: &'a [crate::actor_environment::Collider],
    ) -> Result<Current<'a>, String> {
        let mut updates = Vec::new();
        let mut pub_ids = Vec::new();
        let mut bodies = Vec::new();
        for (index, surface) in self.surfaces.iter().enumerate() {
            if surface.class != 53 || surface.state != 7 {
                continue;
            }
            let input_index = self
                .inputs
                .iter()
                .position(|i| i.id == surface.input.id)
                .ok_or("bound platform input absent")?;
            if current
                .iter()
                .filter(|o| o.mesh.fields.id == surface.input.id)
                .count()
                != 1
            {
                return Err("current pub platform requires one actual body identity".into());
            }
            let Some(object) = current
                .iter()
                .find(|o| o.mesh.fields.id == surface.input.id)
            else {
                return Err("current pub platform body has not been published".into());
            };
            let fields = object.mesh.fields;
            if object.class != 53
                || object.state != 7
                || surface.kind != Plan::Raster3
                || fields.parent != surface.parent
                || fields.has_model != surface.has_model
                || fields.object_flags & 0x4000_c000 != 0
                || fields.collision_flags != surface.input.collision_flags
                || !fields
                    .bounds
                    .min
                    .into_iter()
                    .chain(fields.bounds.max)
                    .all(f32::is_finite)
                || [
                    [fields.bounds.min[0], fields.bounds.min[1]],
                    [fields.bounds.max[0], fields.bounds.max[1]],
                ] != surface.input.bounds_xy
                || object.mesh.triangles.len() != surface.triangles.len()
                || object
                    .mesh
                    .triangles
                    .iter()
                    .zip(&surface.triangles)
                    .any(|(a, b)| a.iter().zip(b).any(|(a, b)| a[..2] != b[..2]))
            {
                return Err(
                    "current pub platform requires a different footprint/profile owner".into(),
                );
            }
            pub_ids.push(fields.id);
            bodies.push(object);
            if fields.object_flags != surface.input.object_flags
                || object.mesh.triangles != surface.triangles
            {
                let input = UnpreparedPlatform {
                    id: fields.id,
                    object_flags: fields.object_flags,
                    collision_flags: fields.collision_flags,
                    bounds_xy: surface.input.bounds_xy,
                };
                let bits = footprint_builder::platform_bits(
                    input.bounds_xy,
                    &object.mesh.triangles,
                    Precision::Double53,
                )?;
                updates.push((
                    index,
                    input_index,
                    input,
                    bits,
                    object.mesh.triangles.clone(),
                ));
            }
        }
        for (index, input_index, input, bits, triangles) in updates {
            let surface = &mut self.surfaces[index];
            surface.input = input;
            surface.bits = bits;
            surface.triangles = triangles;
            self.inputs[input_index] = input;
        }
        Ok(Current {
            inputs: self.inputs.clone(),
            pub_ids,
            bodies,
        })
    }

    /// Require matching ordered query-candidate fields. This cannot
    /// erase another world's unresolved candidates or supplied platform owners.
    pub fn matches_inputs(&self, inputs: &[UnpreparedPlatform]) -> bool {
        inputs.len() == self.inputs.len()
            && inputs.iter().zip(&self.inputs).all(|(a, b)| {
                a.id == b.id
                    && a.object_flags == b.object_flags
                    && a.collision_flags == b.collision_flags
                    && a.bounds_xy == b.bounds_xy
            })
    }
    pub fn sample(&self, point: [f32; 3]) -> Result<PlatformSample, &'static str> {
        let surfaces = self
            .surfaces
            .iter()
            .map(|surface| {
                Ok(PreparedPlatform {
                    id: surface.input.id,
                    object_flags: surface.input.object_flags,
                    collision_flags: surface.input.collision_flags,
                    bounds_xy: surface.input.bounds_xy,
                    footprint_hit: match &surface.bits {
                        Some(bits) => bits.contains([point[0], point[1]], Precision::Double53)?,
                        None => false,
                    },
                    triangles: &surface.triangles,
                })
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        platform_queries::sample_with_unprepared(
            point,
            &surfaces,
            &self.unresolved,
            Precision::Double53,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(id: u32, z: f32) -> crate::actor_environment::Collider {
        crate::actor_environment::Collider {
            class: 53,
            state: 7,
            volume: None,
            mesh: crate::mecc_mesh_dispatch::MeshObject {
                fields: crate::mecc_collision_candidates::Object {
                    id,
                    parent: 0,
                    has_model: true,
                    object_flags: 0,
                    collision_flags: 8,
                    bounds: crate::volume_queries::Bounds {
                        min: [0., 0., z],
                        max: [20., 20., z],
                    },
                },
                triangles: vec![[[0., 0., z], [20., 0., z], [0., 20., z]]],
            },
        }
    }
    fn prepared() -> Prepared {
        let body = body(5, 0.);
        let input = UnpreparedPlatform {
            id: 5,
            object_flags: 0,
            collision_flags: 8,
            bounds_xy: [[0., 0.], [20., 20.]],
        };
        Prepared {
            inputs: vec![input],
            unresolved: vec![],
            surfaces: vec![Surface {
                class: 53,
                state: 7,
                kind: Plan::Raster3,
                parent: 0,
                has_model: true,
                input,
                bits: footprint_builder::platform_bits(
                    input.bounds_xy,
                    &body.mesh.triangles,
                    Precision::Double53,
                )
                .unwrap(),
                triangles: body.mesh.triangles,
            }],
        }
    }
    #[test]
    fn current_pub_query_uses_real_height_and_preserves_static_platform_guards() {
        let mut prepared = prepared();
        assert_eq!(prepared.sample([5., 5., 10.]).unwrap().height, 0.);
        assert!(prepared.bind_current(&[]).is_err());
        let mut current = body(5, 1.);
        current.mesh.fields.object_flags = 0x10080420;
        let current = vec![current];
        let binding = prepared.bind_current(&current).unwrap();
        assert_eq!(binding.pub_ids(), [5]);
        assert!(prepared.matches_inputs(binding.inputs()));
        assert_eq!(prepared.sample([5., 5., 10.]).unwrap().height, 1.);
        let world = crate::cinematic_timed::world::Prepared {
            objects: vec![],
            platform_objects: vec![body(5, 0.)],
            unresolved: vec![],
        };
        assert!(world.matches_static_platforms(&current, &binding));
        assert!(
            !world.matches_static_platforms(&[body(5, 1.)], &binding),
            "a receipt cannot authorize different current body flags"
        );
        let static_body = || {
            let mut b = body(9, 0.);
            b.class = 513;
            b.state = 101;
            b
        };
        let world_with_static = crate::cinematic_timed::world::Prepared {
            objects: vec![static_body()],
            platform_objects: vec![body(5, 0.), static_body()],
            unresolved: vec![],
        };
        let mut both = vec![body(5, 1.), static_body()];
        both[0].mesh.fields.object_flags = 0x10080420;
        assert!(world_with_static.matches_static_platforms(&both, &binding));
        both[1].mesh.triangles[0][0][2] = 1.;
        assert!(!world_with_static.matches_static_platforms(&both, &binding));
        both[1] = static_body();
        both[1].mesh.fields.object_flags = 0x8000;
        assert!(!world_with_static.matches_static_platforms(&both, &binding));
        both.pop();
        assert!(!world_with_static.matches_static_platforms(&both, &binding));
        let mut unknown = vec![body(5, 1.), body(9, 0.)];
        unknown[0].mesh.fields.object_flags = 0x10080420;
        assert!(!world.matches_static_platforms(&unknown, &binding));
        unknown.pop();
        unknown[0].mesh.triangles[0][0][0] += 1.;
        assert!(prepared.bind_current(&unknown).is_err());
        assert_eq!(prepared.sample([5., 5., 10.]).unwrap().height, 1.);
        unknown[0] = body(5, 2.);
        unknown[0].state = 61;
        assert!(prepared.bind_current(&unknown).is_err());
        unknown[0] = body(5, 2.);
        unknown[0].mesh.fields.object_flags = 0x8000;
        assert!(prepared.bind_current(&unknown).is_err());
    }
}
