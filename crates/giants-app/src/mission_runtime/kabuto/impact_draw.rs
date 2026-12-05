//! Bounded shared presentation of current source contact impacts. Uses the real
//! ANM epoch, affine, personality and fade; never advances world time or RNG.
//! The retained native queue/LOD and child specification modifier remain
//! unverified. In particular specification bit4 is not personality bit4.
use super::super::npc::{Draw, DrawOwner};
use giants_game::{
    resident_states::{Id, Session},
    scene_resources::{ModelAsset, SceneResources},
};
use std::{collections::BTreeMap, sync::Arc};

struct Geometry {
    specification: Arc<giants_game::specification::Prepared>,
    model: Arc<ModelAsset>,
}
pub(super) struct State {
    ticket: u64,
    resources: Arc<SceneResources>,
    geometry: BTreeMap<i32, Geometry>,
}
impl State {
    pub fn new(ticket: u64, resources: &Arc<SceneResources>) -> Self {
        Self {
            ticket,
            resources: resources.clone(),
            geometry: BTreeMap::new(),
        }
    }
    pub fn draws(
        &mut self,
        session: &mut Session,
        number: u64,
        view: [f32; 16],
    ) -> Result<Vec<Draw>, String> {
        if session.ticket() != self.ticket || !view.into_iter().all(f32::is_finite) {
            return Err("Kabuto impact draw ticket or view invalid".into());
        }
        let mut draws = vec![];
        for id in session.list(0) {
            if session.kabuto_step_impact(id).is_none() {
                continue;
            }
            if let Some(draw) = self.actor(session, id, number, view)? {
                draws.push(draw);
            }
        }
        Ok(draws)
    }
    fn actor(
        &mut self,
        session: &mut Session,
        id: Id,
        number: u64,
        view: [f32; 16],
    ) -> Result<Option<Draw>, String> {
        let Some(state) = session.kabuto_step_impact_draw(id, number)? else {
            return Ok(None);
        };
        let spec = session
            .specification(id)
            .ok_or("Kabuto impact draw specification absent")?
            .clone();
        if let std::collections::btree_map::Entry::Vacant(entry) = self.geometry.entry(state.class)
        {
            if self
                .resources
                .classes
                .models
                .first_program(state.class)
                .is_none_or(|program| program.catalog != spec.class_catalog)
            {
                return Err("Kabuto impact draw class catalog differs from source owner".into());
            }
            let source = spec
                .models
                .first()
                .and_then(Option::as_ref)
                .ok_or("Kabuto impact draw model absent")?;
            let model = self
                .resources
                .model_slot_for_body(
                    state.class,
                    0,
                    giants_game::scene_resources::TextureEncoding::Rgb565OrArgb4444,
                )
                .map_err(|e| e.to_string())?
                .ok_or("Kabuto impact geometry absent")?;
            if model.name != source.name
                || model.mesh.indices != source.prepared.mesh.indices
                || model.mesh.positions != source.prepared.mesh.positions
                || model.mesh.normal_count != 0
            {
                return Err(
                    "Kabuto impact source geometry identity or unlit profile differs".into(),
                );
            }
            entry.insert(Geometry {
                specification: spec.clone(),
                model: Arc::new(model),
            });
        }
        let geometry = &self.geometry[&state.class];
        if !Arc::ptr_eq(&geometry.specification, &spec) {
            return Err("Kabuto impact geometry belongs to another source specification".into());
        }
        for part in &geometry.model.mesh.subobjects {
            giants_game::unlit_material::prepare_with_object_transparency(
                &part.material,
                geometry
                    .model
                    .alpha_textures
                    .contains(&part.material.texture.to_ascii_lowercase()),
                state.transparency,
            )?;
        }
        let matrix = giants_game::camera_facing::draw_matrix(
            state.matrix,
            state.personality,
            giants_game::camera_facing::Input {
                view,
                position: state.position,
                scale: state.scale,
                angle: state.angle,
            },
            giants_game::arithmetic::Precision::Double53,
        )?;
        // Consume current source channels/banks; immutable geometry alone is
        // cached. The unacquired specification modifier is not reinterpreted
        // as a force flag or an instruction to turn every child billboard on.
        session.prepare_actor_positions(id, 0, state.epoch, false)?;
        let local = session
            .actor_model_positions(id, 0)?
            .ok_or("Kabuto impact current vertices absent")?;
        if local.len() != geometry.model.mesh.positions.len() {
            return Err("Kabuto impact current vertex extent differs".into());
        }
        let positions = local
            .iter()
            .map(|&point| {
                let p = giants_game::uncached_pose::transform(
                    matrix[..12].try_into().unwrap(),
                    point,
                    giants_game::arithmetic::Precision::Double53,
                )?;
                if !p.into_iter().all(f32::is_finite) {
                    return Err("Kabuto impact current vertex is not finite".to_owned());
                }
                Ok([p[0], p[2], -p[1]])
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Some(Draw {
            rigid: None,
            texture: None,
            vertex_alpha: None,
            class: state.class,
            transparency: state.transparency,
            id: DrawOwner::Actor(id),
            frame: state.number,
            geometry: geometry.model.clone(),
            positions,
            center: state.position,
        }))
    }
}
