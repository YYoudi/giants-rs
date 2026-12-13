//! Mission-owned Delphi crosshair. The acquired local target caller's aim
//! point is projected through the actual publication and drawn with the
//! supplied crosshair art: target art when an object owns the point, surface
//! art otherwise, hidden when no point is available. The original HUD scale,
//! blend and icon offset are not acquired; the size and centring here are
//! presentation choices.
use bevy::{asset::RenderAssetUsages, prelude::*};

/// Supplied art of the two shown states of the acquired status callback.
const SURFACE: &str = "Rp_xhair_blue.tga";
const TARGET: &str = "Rp_xhair_red.tga";
const EDGE: u32 = 64;
/// Presentation size: the art's own pixels at the reference publication,
/// scaled with the publication's height.
const REFERENCE_HEIGHT: f32 = 1080.;

#[derive(Resource, Default)]
struct State {
    mounted: Option<Mounted>,
    /// Art refusal of the current ticket; it is not retried every frame.
    failure: Option<String>,
}
struct Mounted {
    ticket: u64,
    entities: Vec<Entity>,
    icon: Entity,
    images: [Handle<Image>; 2],
}

/// Decode the two supplied icons, surface first, as top-down sRGB RGBA.
fn load(root: &std::path::Path) -> Result<[Image; 2], String> {
    let bytes = std::fs::read(root.join("Bin").join("w_menus.gzp"))
        .map_err(|error| format!("Delphi crosshair art is unreadable: {error}"))?;
    let archive = giants_formats::gzp::Archive::parse(&bytes).map_err(|e| e.to_string())?;
    let mut images = Vec::new();
    for name in [SURFACE, TARGET] {
        let art = giants_formats::tga::decode(&archive.read(name).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let alpha = art
            .alpha
            .as_ref()
            .ok_or("Delphi crosshair art has no alpha channel")?;
        if (art.width, art.height) != (EDGE, EDGE) || alpha.iter().all(|&a| a == 255) {
            return Err("Delphi crosshair art differs from the supplied 64-pixel icon".into());
        }
        let rgba = art
            .pixels
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .flat_map(|(i, c)| [c[0], c[1], c[2], alpha[i]])
            .collect();
        let mut image = Image::new(
            bevy::render::render_resource::Extent3d {
                width: art.width,
                height: art.height,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            rgba,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = crate::logo_material::sampler();
        images.push(image);
    }
    Ok([images.remove(0), images.remove(0)])
}

/// Centre of the icon in window logical pixels, or `None` behind the eye or
/// outside the publication. Source coordinates convert as the scene does.
fn project(point: [f32; 3], clip: Mat4, viewport: UVec4, window: Vec2) -> Option<Vec2> {
    let clip = clip * Vec3::new(point[0], point[2], -point[1]).extend(1.);
    if !clip.is_finite() || clip.w <= 0. {
        return None;
    }
    let [left, bottom, width, height] = viewport.as_vec4().to_array();
    let x = left + (clip.x / clip.w + 1.) * 0.5 * width;
    let y = window.y - (bottom + (clip.y / clip.w + 1.) * 0.5 * height);
    let inside = (left..=left + width).contains(&x)
        && (window.y - bottom - height..=window.y - bottom).contains(&y);
    (inside && y.is_finite()).then_some(Vec2::new(x, y))
}

fn release(world: &mut World) {
    let Some(mounted) = world.resource_mut::<State>().mounted.take() else {
        return;
    };
    let count = mounted.entities.len();
    for entity in mounted.entities {
        world.despawn(entity);
    }
    for image in mounted.images {
        world.resource_mut::<Assets<Image>>().remove(image.id());
    }
    println!(
        "mission_delphi_crosshair_released ticket={} entities={count} remaining_assets=0",
        mounted.ticket
    );
}
fn mount(world: &mut World, ticket: u64) -> Result<(), String> {
    use crate::mission_runtime::MissionOwned;
    let root = world
        .resource::<crate::frontend_scene::Scene>()
        .data_root()
        .to_path_buf();
    let images = load(&root)?;
    let images = images.map(|image| world.resource_mut::<Assets<Image>>().add(image));
    let camera = world
        .spawn((
            MissionOwned(ticket),
            Camera2d,
            Camera {
                order: 102,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            Msaa::Off,
        ))
        .id();
    let icon = world
        .spawn((
            MissionOwned(ticket),
            UiTargetCamera(camera),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            ImageNode {
                image: images[0].clone(),
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    world.resource_mut::<State>().mounted = Some(Mounted {
        ticket,
        entities: vec![icon, camera],
        icon,
        images,
    });
    println!(
        "mission_delphi_crosshair_mounted ticket={ticket} art=supplied_rp_xhair icons=2 entities=2 scale=presentation hud_blend=alpha native_scale=false"
    );
    Ok(())
}

pub fn delphi_preview(world: &World) -> bool {
    world
        .resource::<crate::mission_showcase::State>()
        .is_delphi_preview()
}

fn update(world: &mut World) {
    let ticket = world
        .resource::<crate::mission_runtime::Runtime>()
        .active_ticket();
    {
        let state = world.resource::<State>();
        let foreign = state
            .mounted
            .as_ref()
            .is_some_and(|mounted| Some(mounted.ticket) != ticket);
        let refused = state.failure.is_some();
        if foreign {
            release(world);
        }
        if refused {
            world.resource_mut::<State>().failure = None;
        }
    }
    let Some(ticket) = ticket else {
        return;
    };
    let unmounted = {
        let state = world.resource::<State>();
        state.mounted.is_none() && state.failure.is_none()
    };
    if unmounted && let Err(error) = mount(world, ticket) {
        error!("mission_delphi_crosshair_refused ticket={ticket} error={error}");
        world.resource_mut::<State>().failure = Some(error);
        return;
    }
    let (icon, images) = {
        let state = world.resource::<State>();
        let Some(mounted) = state.mounted.as_ref() else {
            return;
        };
        (mounted.icon, mounted.images.clone())
    };
    let window = window_size(world);
    let crosshair = world
        .resource::<crate::mission_runtime::Runtime>()
        .delphi_crosshair(ticket);
    let (node, image, visible) =
        match (crosshair, world.get_resource::<crate::world_scene::Scene>()) {
            (Some(crosshair), Some(scene)) => {
                let camera = scene.validation_camera.as_ref();
                match camera.zip(window).and_then(|(camera, window)| {
                    project(
                        crosshair.point,
                        camera.clip_from_bevy(),
                        camera.viewport,
                        window,
                    )
                    .map(|centre| (centre, camera.viewport.as_vec4().w))
                }) {
                    Some((centre, height)) => {
                        let side = EDGE as f32 * height / REFERENCE_HEIGHT;
                        (
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(centre.x - side * 0.5),
                                top: px(centre.y - side * 0.5),
                                width: px(side),
                                height: px(side),
                                ..default()
                            },
                            usize::from(crosshair.target),
                            Visibility::Visible,
                        )
                    }
                    None => hidden(),
                }
            }
            _ => hidden(),
        };
    if let Some(mut current) = world.get_mut::<Node>(icon) {
        *current = node;
    }
    if let Some(mut current) = world.get_mut::<ImageNode>(icon) {
        current.image = images[image].clone();
    }
    if let Some(mut current) = world.get_mut::<Visibility>(icon) {
        *current = visible;
    }
}
fn hidden() -> (Node, usize, Visibility) {
    (
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        0,
        Visibility::Hidden,
    )
}
fn window_size(world: &mut World) -> Option<Vec2> {
    let mut query = world.query_filtered::<&Window, With<bevy::window::PrimaryWindow>>();
    let window = query.single(world).ok()?;
    let scale = window.scale_factor();
    (scale > 0.).then(|| {
        Vec2::new(
            window.physical_width() as f32 / scale,
            window.physical_height() as f32 / scale,
        )
    })
}

pub struct Plugin;
impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<State>().add_systems(
            Update,
            update
                .after(crate::mission_player::PlayerUpdate)
                .before(crate::source_view::ViewUpdate)
                .run_if(delphi_preview),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_icons_decode_with_alpha() {
        let Ok(root) = std::env::var("GIANTS_DELPHI_ROOT") else {
            return;
        };
        let images = load(std::path::Path::new(&root)).unwrap();
        for image in &images {
            assert_eq!(
                (image.width(), image.height()),
                (EDGE, EDGE),
                "supplied crosshair icon edge"
            );
            assert_eq!(
                image.texture_descriptor.format,
                bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb
            );
            let data = image.data.as_ref().unwrap();
            assert!(data.iter().skip(3).step_by(4).any(|&a| a == 0));
            assert!(data.iter().skip(3).step_by(4).any(|&a| a == 255));
        }
    }

    #[test]
    fn projection_follows_the_publication_and_hides_outside() {
        // Eye at the origin looking down -Z in Bevy coordinates; source
        // (x, y, z) maps to Bevy (x, z, -y).
        // x, y and -z over -z: unit scale at the eye plane, forward -Z.
        let clip = Mat4::from_cols(
            Vec4::new(1., 0., 0., 0.),
            Vec4::new(0., 1., 0., 0.),
            Vec4::new(0., 0., -1., -1.),
            Vec4::ZERO,
        );
        let viewport = UVec4::new(0, 135, 1920, 810);
        let window = Vec2::new(1920., 1080.);
        // A point 10 units ahead lands at the letterboxed publication's centre.
        let centre = project([0., 10., 0.], clip, viewport, window).unwrap();
        assert!((centre - Vec2::new(960., 540.)).abs().max_element() < 1e-3);
        // Behind the eye, above the publication and beside it are hidden.
        assert_eq!(project([0., -10., 0.], clip, viewport, window), None);
        let above = clip * Vec3::new(0., 20., -10.).extend(1.);
        assert!(above.y / above.w > 1.);
        assert_eq!(project([0., 10., 20.], clip, viewport, window), None);
        let beside = clip * Vec3::new(-20., 0., -10.).extend(1.);
        assert!(beside.x / beside.w < -1.);
        assert_eq!(project([-20., 10., 0.], clip, viewport, window), None);
    }
}
