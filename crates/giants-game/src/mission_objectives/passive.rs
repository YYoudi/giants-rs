//! Immutable bounds resources for an acquired callbackless canonical target.
//! Runtime pose, affine, current channel and one-shot marks stay in Session.
use crate::{actor_fields::Fields, scene_resources::SceneResources, specification::Prepared};
use std::{collections::BTreeMap, sync::Arc};

pub struct PassiveTarget {
    pub(crate) specification: Arc<Prepared>,
    primary: [f32; 6],
    animations: BTreeMap<u8, [f32; 6]>,
    pub(crate) bound: Option<(crate::resident_states::Id, Arc<Prepared>)>,
}
impl PassiveTarget {
    pub(super) fn prepare(resources: &SceneResources, class: i32) -> Result<Self, String> {
        let specification = Arc::new(Prepared::load_registered(resources, class)?);
        let fields = Fields::load(resources, class, &specification)?;
        if !specification.needs.is_empty()
            || !crate::herd_frame::Owned::supports_state0(&fields, &specification)
        {
            return Err("proximity target requires its acquired eventless state0 profile".into());
        }
        let primary = resources
            .collision_resource_bounds(class, None)
            .map_err(|e| e.to_string())?
            .primary;
        let mut animations = BTreeMap::new();
        for &slot in specification.animations.keys() {
            let bounds = resources
                .collision_resource_bounds(class, Some(slot))
                .map_err(|e| e.to_string())?;
            animations.insert(
                slot,
                bounds
                    .animation
                    .ok_or("declared proximity animation bounds absent")?,
            );
        }
        Ok(Self {
            specification,
            primary,
            animations,
            bound: None,
        })
    }
    pub(crate) fn matches(&self, specification: &Prepared) -> bool {
        let expected = &self.specification;
        expected.class == specification.class
            && expected.class_catalog == specification.class_catalog
            && expected.specification == specification.specification
            && expected.specification_catalog == specification.specification_catalog
            && expected.animations.len() == specification.animations.len()
            && expected.animations.iter().all(|(slot, animation)| {
                specification
                    .animations
                    .get(slot)
                    .is_some_and(|actual| actual.name == animation.name)
            })
            && expected.models.len() == specification.models.len()
            && expected
                .models
                .iter()
                .zip(&specification.models)
                .all(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => {
                        a.name == b.name
                            && a.geometry_source == b.geometry_source
                            && a.skeleton_source == b.skeleton_source
                    }
                    (None, None) => true,
                    _ => false,
                })
    }
    pub(crate) fn models(&self, slot: u32) -> Result<crate::collision_bounds::Models, String> {
        let auxiliary = if slot == 254 {
            None
        } else {
            Some(
                *self
                    .animations
                    .get(&u8::try_from(slot).map_err(|_| "proximity channel slot overflow")?)
                    .ok_or("proximity channel has no declared bounds")?,
            )
        };
        Ok(crate::collision_bounds::Models {
            primary: self.primary,
            auxiliary,
            slot,
        })
    }
}
