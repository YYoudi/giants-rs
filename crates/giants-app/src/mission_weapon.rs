//! Mission-owned projectile diagnostics and HUD with supplied interface art.
//! Artwork and inventory display do not establish native firing or targeting.
//! The reticle follows the Session's advisory prepass flags; it never decides
//! them from the rendered image, a hover or a distance of its own.
use bevy::{asset::RenderAssetUsages, prelude::*};
mod art;

#[derive(Resource, Default)]
struct State {
    mounted: Option<Mounted>,
    failed: Option<u64>,
}
struct Mounted {
    ticket: u64,
    entities: Vec<Entity>,
    label: Entity,
    gauges: [(Entity, Entity); 2],
    mesh: Handle<Mesh>,
    image: Handle<Image>,
    material: Handle<crate::actor_scene::Material>,
    fired: u32,
    active: usize,
    artwork: art::Artwork,
    inventory_view: art::View,
    reticle: Option<art::Reticle>,
}
#[derive(Resource)]
struct HudPalette {
    panel: Color,
    track: Color,
    healthy: [Color; 2],
    low: Color,
    critical: Color,
}
impl Default for HudPalette {
    fn default() -> Self {
        Self {
            panel: Color::srgba(0.02, 0.03, 0.04, 0.85),
            track: Color::srgb(0.12, 0.16, 0.19),
            healthy: [Color::srgb(0.25, 0.85, 0.42), Color::srgb(0.2, 0.75, 1.)],
            low: Color::srgb(1., 0.65, 0.15),
            critical: Color::srgb(1., 0.2, 0.18),
        }
    }
}
pub struct Plugin;
impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<State>()
            .init_resource::<HudPalette>()
            .add_systems(
                Update,
                update
                    .after(crate::mission_player::PlayerUpdate)
                    .before(crate::source_view::ViewUpdate)
                    .run_if(crate::mecc_session::frontend_available),
            );
    }
}
fn release(world: &mut World) {
    let Some(m) = world.resource_mut::<State>().mounted.take() else {
        return;
    };
    let entities = m.entities.len();
    let hud_images = m.artwork.texture_count();
    for entity in m.entities {
        world.despawn(entity);
    }
    m.artwork.release(world);
    world.resource_mut::<Assets<Mesh>>().remove(m.mesh.id());
    world.resource_mut::<Assets<Image>>().remove(m.image.id());
    world
        .resource_mut::<Assets<crate::actor_scene::Material>>()
        .remove(m.material.id());
    assert!(!world.resource::<Assets<Mesh>>().contains(m.mesh.id()));
    assert!(!world.resource::<Assets<Image>>().contains(m.image.id()));
    assert!(
        !world
            .resource::<Assets<crate::actor_scene::Material>>()
            .contains(m.material.id())
    );
    println!(
        "mission_weapon_released ticket={} fired={} last_active={} entities={entities} hud_images={hud_images} remaining_assets=0 shared_font_preserved=true",
        m.ticket, m.fired, m.active
    );
}
fn mount(world: &mut World, ticket: u64) -> Result<(), String> {
    use crate::mission_runtime::MissionOwned;
    let artwork = art::Artwork::load(world)?;
    let hud_images = artwork.texture_count();
    let view = world
        .resource::<crate::source_view::SourceView>()
        .buffer
        .clone();
    let font = world
        .resource::<crate::frontend_scene::InspectionFont>()
        .0
        .clone();
    let image = world.resource_mut::<Assets<Image>>().add(Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &[255; 4],
        bevy::render::render_resource::TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    ));
    let material = world
        .resource_mut::<Assets<crate::actor_scene::Material>>()
        .add(crate::actor_scene::Material::from(
            crate::actor_scene::Bindings {
                texture: image.clone(),
                clip_from_bevy: view,
                validation: Vec4::new(1., 1. / 1920., -1. / 1080., 1.),
                fog: Vec4::new(0., 1., 1., 0.),
                fog_color: Vec4::ZERO,
                blend: false,
                force_additive: false,
            },
        ));
    let mesh = world.resource_mut::<Assets<Mesh>>().add(Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    ));
    let draw = world
        .spawn((
            MissionOwned(ticket),
            Name::new("Mission projectile preview"),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            bevy::camera::visibility::NoFrustumCulling,
        ))
        .id();
    let camera = world
        .spawn((
            MissionOwned(ticket),
            Camera2d,
            Camera {
                order: 101,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            Msaa::Off,
        ))
        .id();
    let root = world
        .spawn((
            MissionOwned(ticket),
            UiTargetCamera(camera),
            Node {
                position_type: PositionType::Absolute,
                left: px(24.),
                bottom: px(24.),
                padding: UiRect::all(px(12.)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8.),
                ..default()
            },
            BackgroundColor(world.resource::<HudPalette>().panel),
        ))
        .id();
    let label = world
        .spawn((
            ChildOf(root),
            Text::new(""),
            TextFont::from_font_size(FontSize::Px(20.)).with_font(font.clone()),
            TextColor(Color::WHITE),
        ))
        .id();
    let gauges = std::array::from_fn(|index| {
        let label = world
            .spawn((
                ChildOf(root),
                Text::new(""),
                TextFont::from_font_size(FontSize::Px(16.)).with_font(font.clone()),
                TextColor(Color::WHITE),
            ))
            .id();
        let track = world
            .spawn((
                ChildOf(root),
                Node {
                    width: px(200.),
                    height: px(7.),
                    ..default()
                },
                BackgroundColor(world.resource::<HudPalette>().track),
            ))
            .id();
        let fill = world
            .spawn((
                ChildOf(track),
                Node {
                    width: percent(100.),
                    height: percent(100.),
                    ..default()
                },
                BackgroundColor(world.resource::<HudPalette>().healthy[index]),
            ))
            .id();
        (label, fill)
    });
    let inventory_view = artwork.mount(world, ticket, camera, font);
    let inventory_root = inventory_view.root;
    let crosshair = inventory_view.crosshair;
    let lock = inventory_view.lock;
    let range = inventory_view.range;
    world.resource_mut::<State>().mounted = Some(Mounted {
        ticket,
        entities: vec![draw, root, camera, crosshair, lock, range, inventory_root],
        label,
        gauges,
        mesh,
        image,
        material,
        fired: 0,
        active: 0,
        artwork,
        inventory_view,
        reticle: None,
    });
    println!(
        "mission_weapon_mounted ticket={ticket} projectile_assets=3 hud_images={hud_images} borrowed_font=true hud=health_fuel_owned_slots source_art=true reticle=neutral_lock_range flags=acquired_local_prepass native_layout=false effects=diagnostic"
    );
    Ok(())
}
fn quad(v: &mut Vec<[f32; 3]>, colors: &mut Vec<[f32; 4]>, p: [Vec3; 4], color: [f32; 4]) {
    for i in [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0] {
        let p = p[i];
        v.push([p.x, p.z, -p.y]);
        colors.push(color);
    }
}
fn update(world: &mut World) {
    let frontend = world.resource::<crate::frontend_scene::Scene>();
    let wanted = world
        .resource::<crate::mission_showcase::State>()
        .controls(frontend.flow.phase)
        .then_some(frontend.flow.ticket)
        .filter(|t| {
            world
                .resource::<crate::mission_runtime::Runtime>()
                .active_ticket()
                == Some(*t)
        });
    if world
        .resource::<State>()
        .mounted
        .as_ref()
        .is_some_and(|m| Some(m.ticket) != wanted)
    {
        release(world);
    }
    let Some(ticket) = wanted else { return };
    if world.resource::<State>().failed == Some(ticket) {
        return;
    }
    let mut query = world.query::<&crate::mission_player::Controller>();
    let Some(controller) = query.iter(world).find(|c| c.prepared(ticket)) else {
        return;
    };
    let Some(pistol) = controller.pistol() else {
        return;
    };
    let (health, fuel, _boost) = controller.hud();
    let (fired, active) = (pistol.fired, pistol.shots.len());
    let mut v = Vec::new();
    let mut colors = Vec::new();
    for (p, _) in &pistol.impacts {
        let p = Vec3::from_array(*p);
        quad(
            &mut v,
            &mut colors,
            [
                p - Vec3::X * 0.8,
                p + Vec3::Z * 0.8,
                p + Vec3::X * 0.8,
                p - Vec3::Z * 0.8,
            ],
            [1., 0.35, 0.05, 1.],
        );
    }
    let hud = match world
        .resource::<crate::mission_runtime::Runtime>()
        .weapon_hud(ticket)
    {
        Ok(hud) => hud,
        Err(error) => {
            release(world);
            world.resource_mut::<State>().failed = Some(ticket);
            error!(
                "mission_weapon_hud_refused ticket={ticket} error={error} fabricated_inventory=false"
            );
            return;
        }
    };
    // An unrun or refused prepass leaves the reticle neutral. The flags come
    // only from the Session publication of the controlled Mecc.
    let reticle = world
        .resource::<crate::mission_runtime::Runtime>()
        .controlled_reticle(ticket)
        .unwrap_or(None)
        .map_or(art::Reticle::Neutral, |(target, terrain)| {
            art::Reticle::state(target, terrain)
        });
    if world.resource::<State>().mounted.is_none()
        && let Err(error) = mount(world, ticket)
    {
        world.resource_mut::<State>().failed = Some(ticket);
        error!("mission_weapon_art_refused ticket={ticket} error={error} fallback=false");
        return;
    }
    let m = world.resource::<State>().mounted.as_ref().unwrap();
    let mesh = m.mesh.clone();
    let gauges = m.gauges;
    if v.is_empty() {
        v = vec![[0.; 3]; 3];
        colors = vec![[1.; 4]; 3];
    }
    if let Some(mut mesh) = world.resource_mut::<Assets<Mesh>>().get_mut(&mesh) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.; 2]; v.len()]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, v);
    }
    world.resource_scope(|world, state: Mut<State>| {
        let mounted = state.mounted.as_ref().unwrap();
        mounted
            .artwork
            .write_inventory(world, &mounted.inventory_view, &hud, mounted.label);
        mounted
            .artwork
            .write_reticle(world, &mounted.inventory_view, reticle);
    });
    // Existing functional health/fuel gauges retain their actual controller values.
    for (index, ((label, fill), (name, value))) in gauges
        .into_iter()
        .zip([("HEALTH", health), ("FUEL", fuel)])
        .enumerate()
    {
        let value = value.clamp(0., 100.);
        world.get_mut::<Text>(label).unwrap().0 = format!("{name} {value:.0}");
        world.get_mut::<Node>(fill).unwrap().width = percent(value);
        let palette = world.resource::<HudPalette>();
        let color = if value <= 10. {
            palette.critical
        } else if value <= 25. {
            palette.low
        } else {
            palette.healthy[index]
        };
        world.get_mut::<BackgroundColor>(fill).unwrap().0 = color;
    }
    let mut state = world.resource_mut::<State>();
    let m = state.mounted.as_mut().unwrap();
    m.fired = fired;
    m.active = active;
    if m.reticle != Some(reticle) {
        println!("mission_reticle_state ticket={ticket} state={reticle:?}");
        m.reticle = Some(reticle);
    }
}
