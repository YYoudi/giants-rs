//! Ticket-owned body/weapon drawing and selected-mission controller.
//! Opening handoff, continuity and team remain incomplete; no readiness event.
use crate::{
    actor_scene,
    mission_runtime::{PlayerInitial, Runtime},
};
use bevy::{asset::RenderAssetUsages, prelude::*};
use std::collections::BTreeMap;
mod controller;
pub(crate) mod delphi_probe;
pub(crate) mod jet;
pub(crate) mod kabuto;
pub(crate) mod kabuto_steps;
pub(crate) mod ripper_probe;
pub(crate) mod route_probe;
pub(crate) use controller::Controller;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerUpdate;
pub struct Plugin;
impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<MaterialPlugin<actor_scene::Material>>() {
            app.add_plugins(MaterialPlugin::<actor_scene::Material>::default());
        }
        if !app.is_plugin_added::<MaterialPlugin<actor_scene::LitMaterial>>() {
            app.add_plugins(MaterialPlugin::<actor_scene::LitMaterial>::default());
        }
        app.add_message::<crate::mission_buildings::Update>()
            .add_message::<crate::mission_buildings::ordinary::Pose>()
            .init_resource::<State>()
            .init_resource::<delphi_probe::State>()
            .init_resource::<kabuto::Input>()
            .init_resource::<kabuto::probe::State>()
            .init_resource::<kabuto::probe::InputProbe>()
            .init_resource::<kabuto_steps::State>()
            .add_systems(
                Update,
                (
                    kabuto::probe::inject_input,
                    kabuto_steps::update,
                    kabuto::update,
                    delphi_entry,
                    delphi_motion,
                    sync,
                    controller::update,
                )
                    .chain()
                    .in_set(PlayerUpdate)
                    .after(crate::mission_environment::EnvironmentUpdate)
                    .before(crate::source_view::ViewUpdate)
                    .run_if(crate::mecc_session::frontend_available),
            )
            .add_systems(
                Update,
                opening_visibility
                    .after(PlayerUpdate)
                    .after(crate::mission_opening::OpeningUpdate),
            )
            .add_systems(
                Update,
                (
                    crate::static_scene::house_updates,
                    crate::static_scene::ordinary_pose_updates,
                    crate::foliage_scene::building_updates,
                )
                    .after(PlayerUpdate)
                    .before(crate::source_view::ViewUpdate)
                    .run_if(crate::mecc_session::frontend_available),
            );
    }
}
#[derive(Component)]
pub struct DrawnPlayer {
    pub ticket: u64,
    pub slot: usize,
    pub part: usize,
}
#[derive(Component)]
pub(super) struct DrawnArms {
    ticket: u64,
    part: usize,
    buffer: Handle<bevy::render::storage::ShaderBuffer>,
}
type OpeningDraw<'a> = (
    &'a mut Visibility,
    Option<&'a DrawnPlayer>,
    Option<&'a controller::HeldPart>,
    Option<&'a DrawnArms>,
);
fn opening_visibility(
    owner: Option<Res<crate::mission_opening::Owner>>,
    cinematic: Option<Res<crate::cinematic_camera::Cinematic>>,
    runtime: Res<Runtime>,
    mut draws: Query<OpeningDraw<'_>>,
) {
    if let Some((ticket, _)) = runtime.initial_player_body() {
        let hidden = cinematic.is_some() && owner.as_ref().is_some_and(|owner| owner.0 == ticket);
        let wanted = if hidden {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        for (mut visibility, player, _, _) in &mut draws {
            if player.is_some_and(|p| p.ticket == ticket) && *visibility != wanted {
                *visibility = wanted;
            }
        }
    }
    if cinematic.is_none() {
        return;
    }
    let Some(owner) = owner else { return };
    for (mut visibility, player, held, arms) in &mut draws {
        if player.is_some_and(|p| p.ticket == owner.0)
            || held.is_some_and(|p| p.ticket == owner.0)
            || arms.is_some_and(|p| p.ticket == owner.0)
        {
            *visibility = Visibility::Hidden;
        }
    }
}
struct Mounted {
    ticket: u64,
    body_frame: Option<u64>,
    snapshot_model: Option<String>,
    entities: Vec<Entity>,
    meshes: Vec<Handle<Mesh>>,
    images: Vec<Handle<Image>>,
    materials: Vec<Handle<actor_scene::Material>>,
    lit: Vec<Handle<actor_scene::LitMaterial>>,
    buffers: Vec<Handle<bevy::render::storage::ShaderBuffer>>,
}
#[derive(Resource, Default)]
struct State {
    mounted: Option<Mounted>,
}
pub(crate) fn refresh_body_meshes(
    body: &giants_game::player_body::Prepared,
    handles: &[Handle<Mesh>],
    meshes: &mut Assets<Mesh>,
) -> Result<(), &'static str> {
    if handles.len() != body.model.mesh.subobjects.len()
        || handles.iter().any(|handle| !meshes.contains(handle.id()))
    {
        return Err("evaluated body mesh consumers absent or changed");
    }
    for (part_index, handle) in handles.iter().enumerate() {
        let mut mesh = meshes.get_mut(handle).unwrap();
        let ids: Vec<_> = body.model.mesh.subobjects[part_index]
            .triangles
            .iter()
            .flatten()
            .map(|id| usize::from(*id))
            .collect();
        let positions = if body.normals.is_some() {
            ids.iter()
                .map(|id| body.positions[usize::from(body.model.mesh.indices[*id])])
                .collect::<Vec<_>>()
        } else {
            body.vertices(part_index)
        };
        if positions.len() != mesh.count_vertices() {
            return Err("player snapshot vertex topology changed before remount");
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        if let Some(normals) = &body.normals {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                ids.iter().map(|id| normals[*id]).collect::<Vec<_>>(),
            );
        }
    }
    Ok(())
}
pub(crate) fn resident(world: &mut World, ticket: u64) -> bool {
    let Some(state) = world.get_resource::<State>() else {
        return false;
    };
    let Some(mounted) = state.mounted.as_ref().filter(|m| m.ticket == ticket) else {
        return false;
    };
    if mounted.entities.is_empty()
        || !mounted
            .entities
            .iter()
            .all(|e| world.get::<Mesh3d>(*e).is_some())
    {
        return false;
    }
    world
        .query::<(&PlayerInitial, &Controller)>()
        .iter(world)
        .any(|(p, c)| p.ticket == ticket && c.prepared(ticket))
}

fn delphi_entry(
    mut runtime: ResMut<Runtime>,
    scene: Option<ResMut<crate::world_scene::Scene>>,
    view: Res<crate::source_view::SourceView>,
    mut materials: crate::world_scene::SceneMaterials,
) {
    // Avoid marking the scene/upload assets changed on every unrelated frame.
    if !runtime.delphi_entry_pending() {
        return;
    }
    let Some(mut scene) = scene else { return };
    match runtime.enter_delphi_scene(&mut scene, &view, &mut materials.buffers) {
        Ok(true) => crate::world_scene::apply_camera(&scene, &mut materials),
        Ok(false) => {}
        Err(error) => error!("mission_delphi_scene_entry_refused error={error} ready=false"),
    }
}

/// Physical movement actions in the order the shared channel writer expects.
/// The acquired source camera looks along the object's -Y with the object's +X
/// on the screen's left, so a positive side axis moves toward that left. Resolve
/// physical actions at this host boundary, as the Kabuto driver does; the shared
/// native channel, force and rotation kernels keep their contracts.
const DELPHI_MOVEMENT: [&str; 4] = ["InpRunFwd", "InpRunBkwd", "InpSideLeft", "InpSideRight"];
/// A rising heading turns that same view left. Device counters that increase to
/// the right therefore enter the heading channel negated; look is unchanged.
fn delphi_mouse(delta: Vec2) -> Vec2 {
    Vec2::new(-delta.x, delta.y)
}

#[allow(clippy::too_many_arguments)]
fn delphi_motion(
    mut runtime: ResMut<Runtime>,
    frontend: Res<crate::frontend_scene::Scene>,
    mut showcase: ResMut<crate::mission_showcase::State>,
    mut environment: ResMut<crate::mission_environment::State>,
    mut audio: controller::AudioRequests,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    delta: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    mut windows: Query<(&Window, &mut bevy::window::CursorOptions)>,
    scene: Option<ResMut<crate::world_scene::Scene>>,
    view: Res<crate::source_view::SourceView>,
    mut materials: crate::world_scene::SceneMaterials,
    mut input: Local<(Option<u64>, giants_game::player_input_channels::State)>,
    mut cursor_owner: Local<Option<u64>>,
    mut probe: ResMut<delphi_probe::State>,
) {
    if !showcase.is_delphi_preview() {
        if cursor_owner.take().is_some() {
            input.1 = Default::default();
            for (_, mut cursor) in &mut windows {
                cursor.visible = true;
                cursor.grab_mode = bevy::window::CursorGrabMode::None;
            }
        }
        return;
    }
    let mut focused = false;
    for (window, mut cursor) in &mut windows {
        focused |= window.focused;
        cursor.visible = !window.focused;
        cursor.grab_mode = if window.focused {
            bevy::window::CursorGrabMode::Locked
        } else {
            bevy::window::CursorGrabMode::None
        };
    }
    *cursor_owner = runtime.active_ticket();
    if !focused && !delphi_probe::enabled() {
        input.1 = Default::default();
        return;
    }
    let Some(mut scene) = scene else { return };
    if input.0 != runtime.active_ticket() {
        *input = (runtime.active_ticket(), Default::default());
    }
    let options = frontend.mecc_controls();
    let held = |name| {
        let Some((row, (_, initial, _))) = giants_game::control_layout::REAPER
            .iter()
            .enumerate()
            .find(|(_, action)| action.0 == name)
        else {
            return false;
        };
        let binding = options.0[1]
            .get(&(row as u8))
            .map_or(*initial, String::as_str);
        crate::mecc_input::physical_pressed(binding, &keys, &mouse, false)
            || crate::mecc_input::physical_pressed(binding, &keys, &mouse, true)
    };
    let result = (|| -> Result<(), String> {
        let probe_commands = if delphi_probe::enabled() {
            let Some(commands) = probe.commands(
                runtime
                    .active_ticket()
                    .ok_or("Delphi probe ticket absent")?,
            )?
            else {
                return Ok(());
            };
            Some(commands)
        } else {
            None
        };
        let seconds = if probe_commands.is_some() {
            1. / 60.
        } else {
            runtime.clock_stamp()?.state.seconds
        };
        // The partial driver admits positive physical steps only. Preserve a
        // genuine zero counter delta instead of substituting a made-up step.
        if seconds == 0. {
            return Ok(());
        }
        let mut commands = crate::mecc_input::owned_commands(
            Some(options),
            &mut input.1,
            delphi_mouse(delta.delta),
            true,
            Vec2::new(0., 0.),
            false,
            false,
        )?;
        let [forward, side] =
            giants_game::player_input_channels::movement_commands(DELPHI_MOVEMENT.map(held));
        commands.axes[2] = forward;
        commands.axes[3] = side;
        commands.buttons = if held("InpJump") { 0x200 } else { 0 };
        if runtime.delphi_in_water()? && held("InpTurbo") {
            commands.buttons |= 0x2000000;
        } else if held("InpTurbo") {
            // Acquired request word: the held turbo input of the ordinary
            // land path is the input action bit itself.
            commands.buttons |= 0x10;
        }
        if let Some(supplied) = probe_commands {
            commands = supplied;
        }
        runtime.advance_delphi_motion(
            commands,
            seconds,
            1.,
            &mut scene,
            &view,
            &mut materials.buffers,
        )?;
        if let Some(ticket) = runtime
            .active_ticket()
            .filter(|ticket| runtime.delphi_landing_has_work(*ticket))
        {
            let owner = runtime
                .delphi_landing_owner(ticket)
                .ok_or("Delphi landing owner absent")?;
            let cues = runtime.owned_impact_cues(ticket)?;
            if !audio.owned.impact_ready(ticket, &cues) {
                return Err("Delphi landing requires actual reserved impact sinks".into());
            }
            let retained_cues = runtime.owned_slide_cues(ticket)?;
            if !audio.owned.retained_ready(ticket, &retained_cues) {
                return Err("Delphi slide requires actual reserved local sinks".into());
            }
            let listener = scene
                .validation_camera
                .as_ref()
                .ok_or("Delphi landing camera absent")?
                .view;
            audio.owned.with_impact(
                ticket,
                frontend.feedback_volume(),
                listener,
                owner,
                |device| runtime.advance_delphi_landing_world(ticket, seconds, device),
            )?;
        }
        crate::world_scene::apply_camera(&scene, &mut materials);
        if let Some(eye) = scene.camera_origin {
            environment.follow(runtime.active_ticket().ok_or("Delphi ticket absent")?, eye);
        }
        if probe_commands.is_some() {
            let splash = if delphi_probe::fast_water() {
                let camera = scene
                    .validation_camera
                    .as_ref()
                    .ok_or("Delphi probe camera absent")?;
                runtime.smoke_draws(camera.view)?.is_some_and(|(_, draws)| {
                    draws.iter().any(|d| {
                        d.geometry.class == 966
                            && d.frame.vertex_alpha
                            && d.frame.colors.iter().any(|c| c[3] > 0.)
                    })
                })
            } else {
                false
            };
            let (boost, mode) = runtime.delphi_swim_boost_state()?;
            let held_visible =
                delphi_probe::shore_capture() && runtime.delphi_shore_held_visible()?;
            probe.observe(
                runtime.delphi_in_water()?,
                splash,
                boost,
                mode,
                held_visible,
            );
            if delphi_probe::landing_capture() {
                let ticket = runtime
                    .active_ticket()
                    .ok_or("Delphi landing probe ticket absent")?;
                let camera = scene
                    .validation_camera
                    .as_ref()
                    .ok_or("Delphi landing probe camera absent")?;
                let visible = runtime.smoke_draws(camera.view)?.is_some_and(|(_, draws)| {
                    if delphi_probe::slide_capture() {
                        for draw in &draws {
                            if runtime.delphi_slide_contains(ticket, draw.id) {
                                probe.report_slide_draw(
                                    draw.id,
                                    draw.geometry.class,
                                    &draw.frame,
                                    scene.camera_origin,
                                );
                            }
                        }
                    }
                    draws.iter().any(|draw| {
                        (if delphi_probe::slide_capture() {
                            runtime.delphi_slide_contains(ticket, draw.id)
                        } else {
                            runtime.delphi_landing_contains(ticket, draw.id)
                        }) && draw.frame.colors.iter().any(|c| c[3] > 0.)
                            && draw.frame.profiles.iter().any(|p| p.alpha > 0.)
                    })
                });
                probe.observe_landing(visible, runtime.delphi_landing_has_work(ticket));
            }
        }
        Ok(())
    })();
    // Preserve completed transport submissions even if a later camera or
    // secondary service refuses. Ticket/owner routing uses the common engine.
    if let Some(ticket) = runtime.active_ticket() {
        for event in runtime.take_delphi_sounds(ticket) {
            audio
                .local
                .write(crate::mission_audio::Request { ticket, event });
        }
    }
    if let Err(error) = result {
        error!("mission_delphi_motion_refused error={error}");
        runtime.retain_delphi_motion_failure(&error);
        showcase.playback_failed(&error);
    }
}

#[allow(clippy::too_many_arguments)]
fn sync(
    mut commands: Commands,
    runtime: Res<Runtime>,
    players: Query<&PlayerInitial>,
    scene: Option<Res<crate::world_scene::Scene>>,
    view: Res<crate::source_view::SourceView>,
    mut state: ResMut<State>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<actor_scene::Material>>,
    mut lit: ResMut<Assets<actor_scene::LitMaterial>>,
    mut buffers: ResMut<Assets<bevy::render::storage::ShaderBuffer>>,
) {
    let selected = players
        .iter()
        .find(|p| Some(p.ticket) == runtime.active_ticket());
    let snapshot = runtime.initial_player_body();
    let wanted = selected
        .map(|p| p.ticket)
        .or_else(|| snapshot.map(|(ticket, _)| ticket));
    if state.mounted.as_ref().is_some_and(|m| {
        Some(m.ticket) != wanted
            || m.snapshot_model.as_deref() != snapshot.map(|(_, b)| b.model.name.as_str())
    }) {
        let old = state.mounted.take().unwrap();
        for entity in old.entities {
            commands.entity(entity).try_despawn();
        }
        for handle in &old.materials {
            materials.remove(handle.id());
        }
        for handle in &old.lit {
            lit.remove(handle.id());
        }
        for handle in &old.buffers {
            buffers.remove(handle.id());
        }
        for handle in &old.meshes {
            meshes.remove(handle.id());
        }
        for handle in &old.images {
            images.remove(handle.id());
        }
        assert!(old.materials.iter().all(|h| !materials.contains(h.id())));
        assert!(old.lit.iter().all(|h| !lit.contains(h.id())));
        assert!(old.buffers.iter().all(|h| !buffers.contains(h.id())));
        assert!(old.meshes.iter().all(|h| !meshes.contains(h.id())));
        assert!(old.images.iter().all(|h| !images.contains(h.id())));
        println!(
            "mission_player_draw_released ticket={} meshes={} images={} materials={} buffers={} remaining_assets=0",
            old.ticket,
            old.meshes.len(),
            old.images.len(),
            old.materials.len() + old.lit.len(),
            old.buffers.len()
        );
    }
    if let (Some((_, body)), Some(mounted)) = (snapshot, state.mounted.as_mut())
        && (body.completed_frame().is_none() || body.completed_frame() != mounted.body_frame)
    {
        if let Err(error) = refresh_body_meshes(body, &mounted.meshes, &mut meshes) {
            error!(
                "mission_player_body_refresh_refused ticket={} error={error}",
                mounted.ticket
            );
            return;
        }
        mounted.body_frame = body.completed_frame();
    }
    let current_snapshot_camera = scene
        .as_ref()
        .filter(|s| s.camera_source == "kabuto_entry_world")
        .and_then(|_| snapshot.and_then(|_| runtime.environment_candidate().ok().flatten()))
        .map(|candidate| candidate.camera);
    if let (Some((_, body)), Some(scene), Some(mounted)) =
        (snapshot, scene.as_ref(), state.mounted.as_ref())
        && let Some(camera) = current_snapshot_camera
            .as_ref()
            .or(scene.validation_camera.as_ref())
        && let Ok(lights) = giants_game::lighting::first_world(&scene.asset.config)
    {
        for (part, handle) in body.model.mesh.subobjects.iter().zip(&mounted.buffers) {
            if let Some(mut buffer) = buffers.get_mut(handle) {
                *buffer = crate::gun_scene::source_parameters(
                    &part.material,
                    Mat4::from_cols_array(&body.matrix).transpose(),
                    camera,
                    &lights,
                    scene.asset.config.fog,
                    scene.no_fog,
                )
                .buffer();
            }
        }
    }
    if state.mounted.is_some() {
        return;
    }
    let (Some(ticket), Some(scene)) = (wanted, scene) else {
        return;
    };
    if !(matches!(
        scene.camera_source,
        "mission_candidate"
            | "mission_player_inspection"
            | "declared_start_debug_camera"
            | "kabuto_profile_inspection"
            | "delphi_source_entry_inspection"
            | "delphi_source_live"
            | "kabuto_entry_world"
    ) || scene.camera_source == "showcase_free" && snapshot.is_some())
    {
        return;
    }
    let snapshot_lights = if snapshot.is_some_and(|(_, body)| body.normals.is_some()) {
        if scene.validation_camera.is_none() {
            return;
        }
        match giants_game::lighting::first_world(&scene.asset.config) {
            Ok(lights) => lights,
            Err(error) => {
                error!("Initial player body lighting refused: {error}");
                return;
            }
        }
    } else {
        Vec::new()
    };
    let p = selected.map(|player| &player.prepared);
    let mut mounted = Mounted {
        ticket,
        body_frame: snapshot.and_then(|(_, body)| body.completed_frame()),
        snapshot_model: snapshot.map(|(_, body)| body.model.name.clone()),
        entities: Vec::new(),
        meshes: Vec::new(),
        images: Vec::new(),
        materials: Vec::new(),
        lit: Vec::new(),
        buffers: Vec::new(),
    };
    let owned_models = if p.is_some()
        && std::env::var("GIANTS_MISSION_MECC_BACKEND").as_deref() == Ok("owned-inspection")
    {
        match runtime.owned_body_models(ticket) {
            Ok(models) => models,
            Err(error) => {
                error!("Owned draw models refused: {error}");
                return;
            }
        }
    } else {
        Vec::new()
    };
    let variants = if let Some((_, body)) = snapshot {
        vec![(
            0,
            &body.model.mesh,
            &body.model.textures,
            &body.model.alpha_textures,
        )]
    } else if owned_models.is_empty() {
        let p = p.expect("selected Mecc body");
        vec![(0, &p.body.mesh, &p.body.textures, &p.body.alpha_textures)]
    } else {
        owned_models
            .iter()
            .map(|(slot, m)| (*slot, &m.mesh, &m.textures, &m.alpha_textures))
            .collect()
    };
    for (body_slot, body_mesh, body_textures, body_alpha) in variants {
        let mut textures = BTreeMap::new();
        for source in body_textures {
            let mut image = Image::new(
                bevy::render::render_resource::Extent3d {
                    width: source.width,
                    height: source.height,
                    depth_or_array_layers: 1,
                },
                bevy::render::render_resource::TextureDimension::D2,
                source.rgba.clone(),
                bevy::render::render_resource::TextureFormat::Rgba8Unorm,
                RenderAssetUsages::default(),
            );
            image.sampler = crate::logo_material::sampler();
            let handle = images.add(image);
            textures.insert(source.name.to_ascii_lowercase(), handle.clone());
            mounted.images.push(handle);
        }
        for (part_index, part) in body_mesh.subobjects.iter().enumerate() {
            let ids: Vec<_> = part
                .triangles
                .iter()
                .flatten()
                .map(|i| usize::from(*i))
                .collect();
            let colors: Vec<_> = ids
                .iter()
                .map(|i| {
                    if part.material.flags & 0x20 != 0 {
                        let rgb = body_mesh.rgb[*i];
                        [
                            rgb[0] as f32 / 255.,
                            rgb[1] as f32 / 255.,
                            rgb[2] as f32 / 255.,
                            1.,
                        ]
                    } else {
                        [1.; 4]
                    }
                })
                .collect();
            let mesh = Mesh::new(
                bevy::render::render_resource::PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                if let Some((_, body)) = snapshot {
                    if body.normals.is_some() {
                        ids.iter()
                            .map(|i| body.positions[usize::from(body_mesh.indices[*i])])
                            .collect()
                    } else {
                        body.vertices(part_index)
                    }
                } else if body_slot == 0 {
                    p.unwrap().vertices(part_index)
                } else {
                    ids.iter()
                        .map(|i| {
                            let q = body_mesh.positions[usize::from(body_mesh.indices[*i])];
                            let m = p.unwrap().matrix;
                            let q = std::array::from_fn::<_, 3, _>(|r| {
                                m[r * 4] * q[0]
                                    + m[r * 4 + 1] * q[1]
                                    + m[r * 4 + 2] * q[2]
                                    + m[r * 4 + 3]
                            });
                            [q[0], q[2], -q[1]]
                        })
                        .collect::<Vec<_>>()
                },
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_UV_0,
                ids.iter().map(|i| body_mesh.uv[*i]).collect::<Vec<_>>(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            if let Some((_, body)) = snapshot
                && let Some(normals) = &body.normals
            {
                let mesh = meshes.add(mesh.with_inserted_attribute(
                    Mesh::ATTRIBUTE_NORMAL,
                    ids.iter().map(|i| normals[*i]).collect::<Vec<_>>(),
                ));
                let camera = scene.validation_camera.as_ref().unwrap();
                let parameters = crate::gun_scene::source_parameters(
                    &part.material,
                    Mat4::from_cols_array(&body.matrix).transpose(),
                    camera,
                    &snapshot_lights,
                    scene.asset.config.fog,
                    scene.no_fog,
                );
                let buffer = buffers.add(parameters.buffer());
                let material = lit.add(actor_scene::shared_lit_material(
                    textures[&part.material.texture.to_ascii_lowercase()].clone(),
                    buffer.clone(),
                    body_alpha.contains(&part.material.texture.to_ascii_lowercase()),
                ));
                let entity = commands
                    .spawn((
                        DrawnPlayer {
                            ticket,
                            part: part_index,
                            slot: body_slot,
                        },
                        crate::mission_runtime::MissionOwned(ticket),
                        Name::new(format!("Mission initial player / {}", part.name)),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        bevy::camera::visibility::NoFrustumCulling,
                    ))
                    .id();
                mounted.entities.push(entity);
                mounted.meshes.push(mesh);
                mounted.lit.push(material);
                mounted.buffers.push(buffer);
                continue;
            }
            let mesh = meshes.add(mesh);
            let alpha = if part.material.flags & 1 != 0 {
                ((1. - part.material.falloff) * 255.) as u8 as f32 / 255.
            } else {
                1.
            };
            let fog = scene.asset.config.fog;
            let material = materials.add(actor_scene::Material::from(actor_scene::Bindings {
                texture: textures[&part.material.texture.to_ascii_lowercase()].clone(),
                clip_from_bevy: view.buffer.clone(),
                validation: Vec4::new(1., 1. / 1920., -1. / 1080., alpha),
                fog: Vec4::new(fog.start, fog.end, 1., 0.),
                fog_color: if part.material.flags & 1 != 0 {
                    Vec4::ZERO
                } else {
                    Vec4::new(
                        fog.color[0] as f32 / 255.,
                        fog.color[1] as f32 / 255.,
                        fog.color[2] as f32 / 255.,
                        0.,
                    )
                },
                force_additive: false,
                blend: body_alpha.contains(&part.material.texture.to_ascii_lowercase()),
            }));
            let entity = commands
                .spawn((
                    DrawnPlayer {
                        ticket,
                        part: part_index,
                        slot: body_slot,
                    },
                    crate::mission_runtime::MissionOwned(ticket),
                    Name::new(format!("Mission initial Mecc / {}", part.name)),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    if body_slot == 0 {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    },
                    bevy::camera::visibility::NoFrustumCulling,
                ))
                .id();
            mounted.entities.push(entity);
            mounted.meshes.push(mesh);
            mounted.materials.push(material);
        }
    }
    let (Some(player), Some(p)) = (selected, p) else {
        let kind = if runtime.kabuto_body().is_some() {
            "kabuto"
        } else {
            "delphi"
        };
        println!(
            "mission_{kind}_body_draw_staged ticket={ticket} meshes={} materials={} current_channel_snapshot=true live_animation=false controller=false ready=false",
            mounted.meshes.len(),
            mounted.lit.len()
        );
        state.mounted = Some(mounted);
        return;
    };
    // The selected cold equipment resolves through the common icon/class and
    // animated-hand consumers. This is a fixed initial attachment, not firing.
    let weapon = &p.weapon;
    let mut weapon_textures = BTreeMap::new();
    for source in &weapon.model.textures {
        let mut image = Image::new(
            bevy::render::render_resource::Extent3d {
                width: source.width,
                height: source.height,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            source.rgba.clone(),
            bevy::render::render_resource::TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        image.sampler = crate::logo_material::sampler();
        let handle = images.add(image);
        weapon_textures.insert(source.name.to_ascii_lowercase(), handle.clone());
        mounted.images.push(handle);
    }
    let lights = &p.lights;
    let camera = scene
        .validation_camera
        .as_ref()
        .expect("mission inspection camera");
    match &p.subjective {
        Ok(arms) => {
            let mut arm_textures = BTreeMap::new();
            for source in &arms.model.textures {
                let mut image = Image::new(
                    bevy::render::render_resource::Extent3d {
                        width: source.width,
                        height: source.height,
                        depth_or_array_layers: 1,
                    },
                    bevy::render::render_resource::TextureDimension::D2,
                    source.rgba.clone(),
                    bevy::render::render_resource::TextureFormat::Rgba8Unorm,
                    RenderAssetUsages::default(),
                );
                image.sampler = crate::logo_material::sampler();
                let handle = images.add(image);
                arm_textures.insert(source.name.to_ascii_lowercase(), handle.clone());
                mounted.images.push(handle);
            }
            for (index, part) in arms.model.mesh.subobjects.iter().enumerate() {
                let ids = part
                    .triangles
                    .iter()
                    .flatten()
                    .map(|v| usize::from(*v))
                    .collect::<Vec<_>>();
                let mesh = Mesh::new(
                    bevy::render::render_resource::PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_POSITION,
                    ids.iter()
                        .map(|id| arms.initial_positions[usize::from(arms.model.mesh.indices[*id])])
                        .collect::<Vec<_>>(),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_NORMAL,
                    ids.iter()
                        .map(|id| arms.initial_normals[*id])
                        .collect::<Vec<_>>(),
                )
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_UV_0,
                    ids.iter()
                        .map(|id| arms.model.mesh.uv[*id])
                        .collect::<Vec<_>>(),
                );
                let mesh = meshes.add(mesh);
                let buffer = buffers.add(
                    crate::gun_scene::source_parameters(
                        &part.material,
                        Mat4::IDENTITY,
                        camera,
                        lights,
                        scene.asset.config.fog,
                        scene.no_fog,
                    )
                    .buffer(),
                );
                let material = lit.add(actor_scene::shared_lit_material(
                    arm_textures[&part.material.texture.to_ascii_lowercase()].clone(),
                    buffer.clone(),
                    arms.model
                        .alpha_textures
                        .contains(&part.material.texture.to_ascii_lowercase()),
                ));
                let entity = commands
                    .spawn((
                        crate::mission_runtime::MissionOwned(player.ticket),
                        DrawnArms {
                            ticket: player.ticket,
                            part: index,
                            buffer: buffer.clone(),
                        },
                        Name::new(format!("Mission subjective arms / {}", part.name)),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        Visibility::Hidden,
                        bevy::camera::visibility::NoFrustumCulling,
                    ))
                    .id();
                mounted.entities.push(entity);
                mounted.meshes.push(mesh);
                mounted.lit.push(material);
                mounted.buffers.push(buffer);
            }
            println!(
                "mission_subjective_bound ticket={} parts={} textures={} offset={:?} icon_index={} pass=shared_lit source_placement=true actor_backend_ready=false",
                player.ticket,
                arms.model.mesh.subobjects.len(),
                arms.model.textures.len(),
                arms.offset,
                arms.icon_index
            );
        }
        Err(error) => println!(
            "mission_subjective_resources_refused ticket={} reason={error:?} actor_backend_ready=false",
            player.ticket
        ),
    }
    for (index, part) in weapon.model.mesh.subobjects.iter().enumerate() {
        let ids: Vec<_> = part
            .triangles
            .iter()
            .flatten()
            .map(|i| usize::from(*i))
            .collect();
        let mesh = Mesh::new(
            bevy::render::render_resource::PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            ids.iter()
                .map(|i| weapon.model.mesh.positions[usize::from(weapon.model.mesh.indices[*i])])
                .collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            ids.iter().map(|i| p.weapon_normals[*i]).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            ids.iter()
                .map(|i| weapon.model.mesh.uv[*i])
                .collect::<Vec<_>>(),
        );
        let mesh = meshes.add(mesh);
        let parameters = crate::gun_scene::source_parameters(
            &part.material,
            Mat4::from_cols_array(&p.weapon_matrix).transpose(),
            camera,
            lights,
            scene.asset.config.fog,
            scene.no_fog,
        );
        let buffer = buffers.add(parameters.buffer());
        let material = lit.add(actor_scene::shared_lit_material(
            weapon_textures[&part.material.texture.to_ascii_lowercase()].clone(),
            buffer.clone(),
            false,
        ));
        let entity = commands
            .spawn((
                crate::mission_runtime::MissionOwned(player.ticket),
                controller::HeldPart {
                    ticket: player.ticket,
                    index,
                    buffer: buffer.clone(),
                },
                Name::new(format!("Mission initial held weapon / {}", part.name)),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                bevy::camera::visibility::NoFrustumCulling,
            ))
            .id();
        mounted.entities.push(entity);
        mounted.meshes.push(mesh);
        mounted.lit.push(material);
        mounted.buffers.push(buffer);
    }
    println!(
        "mission_player_draw_staged ticket={} meshes={} images={} materials={} pose=initial_slot1 lod=explicit_zero equipment={:?} requested_companions={} weapon_drawing=initial_attachment animation_clock=false controller=false ready=false",
        player.ticket,
        mounted.meshes.len(),
        mounted.images.len(),
        mounted.materials.len() + mounted.lit.len(),
        p.equipment.weapons,
        p.requested_companions
    );
    state.mounted = Some(mounted);
}

#[cfg(test)]
mod delphi_entry_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn world() -> World {
        let mut world = World::new();
        world.init_resource::<Runtime>();
        world.init_resource::<Assets<bevy::render::storage::ShaderBuffer>>();
        world.init_resource::<crate::source_view::SourceView>();
        world.init_resource::<Assets<crate::world_scene::WorldColorMaterial>>();
        world.init_resource::<Assets<crate::sky_scene::SkyMaterial>>();
        world.init_resource::<Assets<crate::underside_scene::UndersideMaterial>>();
        world.init_resource::<Assets<crate::world_composition::Presentation>>();
        world.init_resource::<Assets<crate::water_scene::Material>>();
        world.init_resource::<Assets<crate::water_texture::Material>>();
        world
    }

    #[test]
    fn delphi_entry_system_borrows_shared_buffers_once() {
        let mut world = world();
        world.run_system_once(delphi_entry).unwrap();
    }

    #[test]
    fn delphi_side_actions_and_mouse_keep_their_named_screen_sides() {
        use giants_game::{
            arithmetic::Precision, mecc_camera_update as camera, mecc_control_target,
            player_input_channels as channels, player_rotation, uncached_pose,
        };
        let profile = camera::Profile::normal(false);
        let parameters = player_rotation::Parameters {
            acceleration: 3600.,
            maximum_rate: 180.,
            deceleration: 3600.,
        };
        for yaw in [0., 45., 90., 180., 270.] {
            let affine = uncached_pose::matrix(
                uncached_pose::Pose {
                    position: [0.; 3],
                    angles: [yaw, 0., 0.],
                    scale: 1.,
                },
                Precision::Double53,
            )
            .unwrap();
            let mut matrix = [0.; 16];
            matrix[..12].copy_from_slice(&affine);
            matrix[15] = 1.;
            let pose = profile.unclipped_pose([0.; 3], yaw, 0.).unwrap();
            let view =
                Mat4::from_cols_array(&camera::view(pose.eye, pose.forward, pose.up).unwrap());
            for (index, expected) in [(2, -1.), (3, 1.)] {
                let mut held = [false; 4];
                held[index] = true;
                let [_, side] = channels::movement_commands(held);
                let displacement = mecc_control_target::direct(
                    matrix,
                    1.,
                    [0, side],
                    [1.; 2],
                    Precision::Double53,
                )
                .unwrap();
                let screen = view.transform_vector3(Vec3::from_array(displacement)).x;
                assert!(
                    screen * expected > 0.99,
                    "{} yaw={yaw} screen={screen}",
                    DELPHI_MOVEMENT[index]
                );
            }
            // A sample that increases to the right enters the heading channel
            // negated, and the resulting heading turns the view to the right.
            let mut state = channels::State::default();
            let commands = crate::mecc_input::owned_commands(
                None,
                &mut state,
                delphi_mouse(Vec2::new(2., 0.)),
                true,
                Vec2::ZERO,
                false,
                false,
            )
            .unwrap();
            assert_eq!(commands.axes, [-2, 0, 0, 0]);
            let turned = player_rotation::advance(
                player_rotation::State {
                    heading: yaw,
                    look: 0.,
                    rate: 0.,
                    previous_rate: 0.,
                },
                parameters,
                player_rotation::Input {
                    turn: commands.axes[0],
                    look: commands.axes[1],
                    seconds: 1. / 60.,
                    sensitivity: 1.,
                    local_owner: true,
                    paused: false,
                    automatic_heading: false,
                },
            )
            .unwrap();
            let next = profile.unclipped_pose([0.; 3], turned.heading, 0.).unwrap();
            let screen_right = Vec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x);
            let along = Vec3::from_array(next.forward).dot(screen_right);
            assert!(
                along > 0.,
                "mouse right yaw={yaw} heading={} along={along}",
                turned.heading
            );
        }
    }

    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT; inactive shared scene change detection, no graphics/input"]
    fn source_delphi_entry_leaves_unrelated_scene_and_uploads_unchanged() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_DELPHI_ROOT").unwrap());
        let mut world = world();
        world.insert_resource(crate::world_scene::Scene {
            asset: std::sync::Arc::new(giants_game::load_world(&root, "Rstory1").unwrap()),
            oblique: false,
            validation_camera: None,
            camera_source: "test_unrelated_scene",
            camera_origin: None,
            cinematic_capture_ready: false,
            no_fog: false,
            render_terrain: true,
            render_sky: true,
            render_underside: false,
            reflection_profile: false,
            water: None,
            render_water: false,
        });
        world.clear_trackers();
        world.run_system_once(delphi_entry).unwrap();
        assert!(
            !world
                .get_resource_ref::<crate::world_scene::Scene>()
                .unwrap()
                .is_changed()
        );
        assert!(
            !world
                .get_resource_ref::<Assets<bevy::render::storage::ShaderBuffer>>()
                .unwrap()
                .is_changed()
        );
        assert!(!world.get_resource_ref::<Runtime>().unwrap().is_changed());
    }
}
