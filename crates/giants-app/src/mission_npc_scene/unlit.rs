//! Completed unlit attributes in the common mission renderer. No effect clock,
//! animation evaluation or alpha sampling is performed by this consumer.
//! Prototype PS2 `object_render` remains an unknown attribution search route.
use crate::mission_runtime::NpcDraw;
use giants_game::unlit_material::Profile;

pub(super) fn validate(draw: &NpcDraw) -> Result<(), String> {
    let Some(alpha) = &draw.vertex_alpha else {
        return Ok(());
    };
    if draw.rigid.is_some()
        || matches!(draw.class, 8 | 73 | 219 | 230)
        || draw.geometry.mesh.normal_count != 0
        || alpha.len() != draw.geometry.mesh.indices.len()
        || draw.geometry.mesh.rgb.len() != alpha.len()
    {
        return Err("vertical alpha requires matching unlit vertex-reference attributes".into());
    }
    for index in 0..draw.geometry.mesh.subobjects.len() {
        profile(draw, index)?;
    }
    Ok(())
}

pub(super) fn profile(draw: &NpcDraw, index: usize) -> Result<Profile, String> {
    let material = &draw
        .geometry
        .mesh
        .subobjects
        .get(index)
        .ok_or("unlit draw part absent")?
        .material;
    let texture_alpha = draw
        .geometry
        .alpha_textures
        .contains(&material.texture.to_ascii_lowercase());
    if draw.vertex_alpha.is_some() {
        // The existing cinematic particle renderer admits the source additive
        // texture-alpha program separately from the acquired gradient override.
        if texture_alpha {
            let p = giants_game::unlit_material::prepare_with_object_transparency(
                material,
                true,
                draw.transparency,
            )?;
            if p.blend != 1 || !p.texture_alpha {
                return Err(
                    "vertical alpha requires the source additive texture-alpha program".into(),
                );
            }
            Ok(p)
        } else {
            giants_game::unlit_material::prepare_with_vertical_alpha(
                material,
                false,
                draw.transparency,
            )
            .map_err(str::to_owned)
        }
    } else {
        giants_game::unlit_material::prepare_with_object_transparency(
            material,
            texture_alpha,
            draw.transparency,
        )
        .map_err(str::to_owned)
    }
}

pub(super) fn colors(
    draw: &NpcDraw,
    index: usize,
    profile: Option<Profile>,
) -> Result<Vec<[f32; 4]>, String> {
    let mesh = &draw.geometry.mesh;
    let part = mesh
        .subobjects
        .get(index)
        .ok_or("unlit color part absent")?;
    part.triangles
        .iter()
        .flatten()
        .map(|&reference| {
            let reference = usize::from(reference);
            let mut color =
                if profile.is_some_and(|p| p.vertex_rgb) || part.material.flags & 0x20 != 0 {
                    let c = mesh
                        .rgb
                        .get(reference)
                        .ok_or("unlit RGB reference absent")?;
                    [
                        c[0] as f32 / 255.,
                        c[1] as f32 / 255.,
                        c[2] as f32 / 255.,
                        1.,
                    ]
                } else {
                    [1.; 4]
                };
            if let Some(alpha) = &draw.vertex_alpha {
                color[3] =
                    f32::from(*alpha.get(reference).ok_or("unlit alpha reference absent")?) / 255.;
            }
            Ok(color)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;

    #[test]
    #[ignore = "requires GIANTS_DELPHI_ROOT; source attributes/material ownership, not GPU pixels"]
    fn source_delphi_splash_vertex_alpha_uses_reference_order_and_additive_program() {
        let root = std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap());
        let resources =
            giants_game::scene_resources::SceneResources::load(&root, "w_Rstory1.bin", "English")
                .unwrap();
        let geometry = std::sync::Arc::new(
            resources
                .model_slot_for_body(
                    966,
                    0,
                    giants_game::scene_resources::TextureEncoding::Rgb565OrArgb4444,
                )
                .unwrap()
                .unwrap(),
        );
        let alpha: Vec<_> = (0..geometry.mesh.indices.len())
            .map(|i| (i % 256) as u8)
            .collect();
        let mut draw = NpcDraw {
            vertex_alpha: Some(alpha.clone()),
            rigid: None,
            texture: None,
            class: 966,
            transparency: 0.,
            id: crate::mission_runtime::NpcDrawOwner::BuildingEffect(1),
            frame: 1,
            positions: geometry.mesh.positions.clone(),
            geometry,
            center: [0.; 3],
        };
        validate(&draw).unwrap();
        assert!(!draw.geometry.mesh.subobjects.is_empty());
        let mut meshes = Assets::<Mesh>::default();
        let mut owned = vec![];
        for (index, part) in draw.geometry.mesh.subobjects.iter().enumerate() {
            let p = profile(&draw, index).unwrap();
            assert_eq!(p.blend, 1);
            let colors = colors(&draw, index, Some(p)).unwrap();
            for (color, &reference) in colors.iter().zip(part.triangles.iter().flatten()) {
                assert_eq!(color[3], f32::from(alpha[usize::from(reference)]) / 255.);
            }
            let mesh = Mesh::new(
                bevy::render::render_resource::PrimitiveTopology::TriangleList,
                bevy::asset::RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            owned.push(meshes.add(mesh));
        }
        // A later completed callback replaces the same owned attributes. Alpha
        // must not be cached from the first draw or indexed by position index.
        draw.vertex_alpha.as_mut().unwrap().fill(0);
        draw.frame += 1;
        for (index, handle) in owned.iter().enumerate() {
            let colors = colors(&draw, index, Some(profile(&draw, index).unwrap())).unwrap();
            assert!(colors.iter().all(|c| c[3] == 0.));
            meshes
                .get_mut(handle)
                .unwrap()
                .insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        }
        for handle in owned {
            assert!(meshes.remove(handle.id()).is_some());
        }
        assert!(meshes.is_empty());
        draw.vertex_alpha.as_mut().unwrap().pop();
        assert!(validate(&draw).is_err());
        draw.vertex_alpha = Some(alpha);
        draw.class = 8;
        assert!(validate(&draw).is_err());
        draw.class = 966;
        draw.transparency = f32::NAN;
        assert!(validate(&draw).is_err());
    }
}
