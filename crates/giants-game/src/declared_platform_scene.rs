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
    owner: Option<crate::resident_states::Id>,
    input: UnpreparedPlatform,
    bits: Option<PlatformBits>,
    triangles: Vec<[[f32; 3]; 3]>,
}
pub struct Prepared {
    inputs: Vec<UnpreparedPlatform>,
    surfaces: Vec<Surface>,
    unresolved: Vec<UnpreparedPlatform>,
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
                owner: None,
                input: input(),
                bits,
                triangles: mesh.triangles,
            });
        }
        Ok(prepared)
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
    /// Ordered actual candidates, including bound current pub projections.
    pub fn inputs(&self) -> &[UnpreparedPlatform] {
        &self.inputs
    }
    /// Bind only source-owned class53/state7 pub bodies. Unknown platforms and
    /// existing unprovided footprints remain dependencies. Validate the entire
    /// cohort against current canonical bodies before changing query inputs.
    pub fn refresh_current_pubs(
        &mut self,
        session: &crate::resident_states::Session,
        objects: &[crate::actor_environment::Collider],
    ) -> Result<Vec<u32>, String> {
        let mut pending = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for object in objects
            .iter()
            .filter(|o| o.class == 53 && o.state == 7 && o.mesh.fields.collision_flags & 8 != 0)
        {
            let id = object.mesh.fields.id;
            if !seen.insert(id) || self.unresolved.iter().any(|p| p.id == id) {
                return Err(
                    "pub platform has duplicate identity or an unprovided existing footprint"
                        .into(),
                );
            }
            let owner = session
                .list(0)
                .into_iter()
                .find(|&owner| {
                    session
                        .ordinary_building_body(owner)
                        .is_ok_and(|b| b.collision_identity() == id)
                })
                .ok_or("current pub platform requires its actual canonical body")?;
            if self
                .surfaces
                .iter()
                .any(|s| s.input.id == id && s.owner.is_some_and(|old| old != owner))
            {
                return Err("pub platform belongs to another canonical owner/session".into());
            }
            let platform = session.ordinary_building_platform(owner)?;
            if !platform.matches(&object.mesh) {
                return Err("pub platform projection differs from its current body".into());
            }
            pending.push(platform);
        }
        let ids = pending.iter().map(|p| p.id()).collect::<Vec<_>>();
        if self
            .surfaces
            .iter()
            .any(|s| s.owner.is_some() && !ids.contains(&s.input.id))
        {
            return Err(
                "owned pub platform disappeared without its current retirement projection".into(),
            );
        }
        for platform in pending {
            let bounds_xy = platform.bounds_xy();
            let input = || UnpreparedPlatform {
                id: platform.fields.id,
                object_flags: platform.fields.object_flags,
                collision_flags: platform.fields.collision_flags,
                bounds_xy,
            };
            if let Some(old) = self.inputs.iter_mut().find(|p| p.id == platform.id()) {
                *old = input();
            } else {
                self.inputs.push(input());
            }
            let surface = Surface {
                owner: Some(platform.owner),
                input: input(),
                bits: platform.bits,
                triangles: platform.triangles,
            };
            if let Some(old) = self
                .surfaces
                .iter_mut()
                .find(|p| p.input.id == surface.input.id)
            {
                *old = surface;
            } else {
                self.surfaces.push(surface);
            }
        }
        self.surfaces
            .sort_by_key(|s| self.inputs.iter().position(|p| p.id == s.input.id));
        Ok(ids)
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

    #[test]
    fn a_pub_shaped_collider_cannot_supply_an_absent_body_owner() {
        let session = crate::resident_states::Session::new(700);
        let mut prepared = Prepared {
            inputs: vec![],
            surfaces: vec![],
            unresolved: vec![],
        };
        let object = crate::actor_environment::Collider {
            class: 53,
            state: 7,
            volume: None,
            mesh: crate::mecc_mesh_dispatch::MeshObject {
                fields: crate::mecc_collision_candidates::Object {
                    id: 12,
                    object_flags: 16,
                    collision_flags: 8,
                    has_model: true,
                    parent: 0,
                    bounds: crate::volume_queries::Bounds {
                        min: [0.; 3],
                        max: [1.; 3],
                    },
                },
                triangles: vec![],
            },
        };
        assert!(prepared.refresh_current_pubs(&session, &[object]).is_err());
        assert!(prepared.inputs.is_empty() && prepared.surfaces.is_empty());
    }

    #[test]
    #[ignore = "requires GIANTS_BUILDING_ROOT; real current High Village pub and stale/foreign projections, no GPU/world readiness"]
    fn installed_pub_platform_requires_current_geometry_and_same_canonical_owner() {
        use crate::{
            declared_residents::{Key, Scope},
            resident_states::Session,
        };
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_BUILDING_ROOT").unwrap());
        let source = crate::world_source::resolve(&root, "Story2").unwrap();
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
            u32::MAX,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story2", 3).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let asset = packet.world_asset(&root).unwrap();
        let query = crate::terrain_queries::StaticTerrainQuery::new(
            &asset.terrain,
            1. / asset.terrain.spacing,
            Precision::Double53,
        )
        .unwrap();
        let key = plan
            .world_entries
            .iter()
            .position(|p| p.declaration.object_type == 53)
            .map(|index| Key {
                scope: Scope::World,
                index,
            })
            .or_else(|| {
                plan.entries
                    .iter()
                    .position(|p| p.serialized.object_type == 53)
                    .map(|index| Key {
                        scope: Scope::Mission,
                        index,
                    })
            })
            .unwrap();
        let object_id = (u32::try_from(key.index).unwrap() + 2)
            | if key.scope == Scope::World {
                0x40000000
            } else {
                0
            };
        let initialize = |ticket| {
            let mut session = Session::new(ticket);
            let _report = crate::declared_residents::construct_acquired(&plan, &mut session);
            let owner = session.declaration(key).unwrap();
            session
                .prepare_ordinary_building_body(owner, object_id, plan.resources(), |p| {
                    let sample = query.sample([p[0], p[1]])?;
                    Ok((sample.height, sample.plane))
                })
                .unwrap();
            (session, owner)
        };
        let (mut session, owner) = initialize(701);
        let collider = |session: &Session, owner| {
            let mesh = session.ordinary_building_player_mesh(owner).unwrap();
            crate::actor_environment::Collider {
                class: 53,
                state: 7,
                volume: None,
                mesh: crate::mecc_mesh_dispatch::MeshObject {
                    fields: mesh.fields,
                    triangles: mesh.triangles.iter().map(|t| t.vertices).collect(),
                },
            }
        };
        let mut prepared = Prepared::load(&plan, &asset.terrain).unwrap();
        let old_unresolved = prepared.unresolved.iter().map(|p| p.id).collect::<Vec<_>>();
        let old_inputs = prepared.inputs.len();
        let mut stale = collider(&session, owner);
        stale.mesh.triangles[0][0][2] += 1.;
        assert!(prepared.refresh_current_pubs(&session, &[stale]).is_err());
        assert_eq!(prepared.inputs.len(), old_inputs);
        assert!(prepared.surfaces.iter().all(|s| s.owner.is_none()));
        let current = [collider(&session, owner)];
        assert_eq!(
            prepared.refresh_current_pubs(&session, &current).unwrap(),
            vec![object_id]
        );
        assert!(prepared.inputs.iter().any(|p| p.id == object_id));
        assert_eq!(
            prepared.unresolved.iter().map(|p| p.id).collect::<Vec<_>>(),
            old_unresolved
        );
        crate::cinematic_timed::world::World::new(
            &asset.terrain,
            &current,
            &[],
            prepared.inputs(),
            0.,
            &[],
        )
        .unwrap()
        .with_declared_platforms(&prepared)
        .unwrap();
        session.clear();
        assert!(prepared.refresh_current_pubs(&session, &current).is_err());
        let (foreign, foreign_owner) = initialize(702);
        assert!(
            prepared
                .refresh_current_pubs(&foreign, &[collider(&foreign, foreign_owner)])
                .is_err()
        );
    }
}
