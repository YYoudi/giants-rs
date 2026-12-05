//! Inventory-owned rigid weapon presentation using supplied references and
//! common lit/reflection materials. Native wield timing and FPS remain separate.
use bevy::{asset::RenderAssetUsages, prelude::*};
use giants_game::body_pipeline::Surface;
type Key = (u64, i32);
#[derive(Resource, Default)]
pub(crate) struct State {
    equipped: Option<Key>,
    failed: Option<Key>,
    mounted: Option<Mounted>,
    drawn_frames: u8,
    last_draw_gate: Option<(bool, bool, bool)>,
}
impl State {
    pub(crate) fn ready_for_probe(&self, ticket: u64) -> bool {
        self.equipped.is_some_and(|k| k.0 == ticket && k.1 != 1)
            && self.failed.is_none()
            && self.drawn_frames >= 3
    }
}
struct Mounted {
    key: Key,
    parts: Vec<Part>,
    images: Vec<Handle<Image>>,
    lit: Vec<Handle<crate::actor_scene::LitMaterial>>,
    cube: Vec<Handle<crate::sword_scene::Material>>,
}
struct Part {
    entity: Entity,
    mesh: Handle<Mesh>,
    buffer: Handle<bevy::render::storage::ShaderBuffer>,
    source: giants_formats::gbs::Material,
    surface: Surface,
}
pub struct Plugin;
impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<State>()
            .add_systems(
                Update,
                prepare
                    .after(crate::mission_shops::ShopUpdate)
                    .before(crate::mission_player::PlayerUpdate)
                    .run_if(crate::mecc_session::frontend_available),
            )
            .add_systems(
                Update,
                draw.after(crate::mission_player::PlayerUpdate)
                    .before(crate::source_view::ViewUpdate)
                    .run_if(crate::mecc_session::frontend_available),
            );
    }
}
fn release(world: &mut World, state: &mut State) {
    state.drawn_frames = 0;
    state.last_draw_gate = None;
    let Some(m) = state.mounted.take() else {
        return;
    };
    for p in &m.parts {
        world.despawn(p.entity);
        world.resource_mut::<Assets<Mesh>>().remove(p.mesh.id());
        world
            .resource_mut::<Assets<bevy::render::storage::ShaderBuffer>>()
            .remove(p.buffer.id());
    }
    for h in m.images {
        world.resource_mut::<Assets<Image>>().remove(h.id());
    }
    for h in m.lit {
        world
            .resource_mut::<Assets<crate::actor_scene::LitMaterial>>()
            .remove(h.id());
    }
    for h in m.cube {
        world
            .resource_mut::<Assets<crate::sword_scene::Material>>()
            .remove(h.id());
    }
    println!(
        "mission_weapon_equipment_released ticket={} icon={} parts={} shared_reflection_preserved=true",
        m.key.0,
        m.key.1,
        m.parts.len()
    );
}
fn prepare(world: &mut World) {
    world.resource_scope(|world, mut state: Mut<State>| {
        let wanted = {
            let runtime=world.resource::<crate::mission_runtime::Runtime>();
            runtime.active_ticket().and_then(|ticket| runtime.weapon_hud(ticket).ok()
                .map(|h|(ticket,h.slots.icons[h.slots.selected])))
        };
        let Some(key)=wanted else {
            release(world,&mut state);state.equipped=None;state.failed=None;return;
        };
        if state.equipped.is_some_and(|k|k.0!=key.0) {
            release(world,&mut state);state.equipped=None;state.failed=None;
        }
        if state.equipped==Some(key)||state.failed==Some(key){return;}
        if key.1==1&&state.equipped.is_none() {
            state.equipped=Some(key);return;
        }
        let root=world.resource::<crate::frontend_scene::Scene>().data_root().to_owned();
        let result=world.resource::<crate::mission_runtime::Runtime>()
            .prepare_selected_weapon_art(key.0,key.1,&root);
        let prepared=match result {
            Ok(p)=>p,
            Err(error)=> {state.failed=Some(key);error!("mission_weapon_equipment_refused ticket={} icon={} error={error}",key.0,key.1);return;}
        };
        let needs_cube=prepared.surfaces.iter().any(|s|s.cube_profile().is_some());
        let cube=world.get_resource::<crate::reflection_cube::Build>()
            .filter(|b|b.playback_ready()).and_then(|b|b.handle());
        if needs_cube&&cube.is_none(){
            if let Err(error)=crate::mission_environment::prepare_reflection(world,key.0) {
                state.failed=Some(key);error!("mission_weapon_equipment_refused ticket={} icon={} error={error}",key.0,key.1);
            }
            return;
        }
        if prepared.surfaces.iter().any(|s| *s!=Surface::Lit&&s.lit_additive().is_none()&&s.cube_profile().is_none()) {
            state.failed=Some(key);error!("mission_weapon_equipment_refused ticket={} icon={} unsupported_surface=true",key.0,key.1);return;
        }
        let textures=prepared.weapon.model.textures.iter().map(|t|t.name.to_ascii_lowercase()).collect::<std::collections::BTreeSet<_>>();
        if prepared.weapon.model.mesh.subobjects.iter().any(|p|!textures.contains(&p.material.texture.to_ascii_lowercase())) {
            state.failed=Some(key);error!("mission_weapon_equipment_refused ticket={} icon={} texture_absent=true",key.0,key.1);return;
        }
        release(world,&mut state);
        let class=prepared.weapon.class;
        let Some((camera,fog,no_fog,lights))=world.get_resource::<crate::world_scene::Scene>().and_then(|s| {
            Some((s.validation_camera.clone()?,s.asset.config.fog,s.no_fog,
                giants_game::lighting::first_world(&s.asset.config).ok()?))
        }) else {return};
        let mut mounted=Mounted{key,parts:Vec::new(),images:Vec::new(),lit:Vec::new(),cube:Vec::new()};
        if key.1!=1 {
            let mut images=std::collections::BTreeMap::new();
            for t in &prepared.weapon.model.textures {
                let mut image=Image::new(bevy::render::render_resource::Extent3d{width:t.width,height:t.height,depth_or_array_layers:1},
                    bevy::render::render_resource::TextureDimension::D2,t.rgba.clone(),
                    bevy::render::render_resource::TextureFormat::Rgba8Unorm,RenderAssetUsages::default());
                image.sampler=crate::logo_material::sampler();
                let handle=world.resource_mut::<Assets<Image>>().add(image);
                images.insert(t.name.to_ascii_lowercase(),handle.clone());mounted.images.push(handle);
            }
            for (part_index,part) in prepared.weapon.model.mesh.subobjects.iter().enumerate() {
                let source=&prepared.weapon.model.mesh;
                let ids=part.triangles.iter().flatten().map(|v|usize::from(*v)).collect::<Vec<_>>();
                let mesh=Mesh::new(bevy::render::render_resource::PrimitiveTopology::TriangleList,RenderAssetUsages::default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,ids.iter().map(|i|source.positions[usize::from(source.indices[*i])]).collect::<Vec<_>>())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,ids.iter().map(|i|prepared.normals[*i]).collect::<Vec<_>>())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,ids.iter().map(|i|source.uv[*i]).collect::<Vec<_>>());
                let mesh=world.resource_mut::<Assets<Mesh>>().add(mesh);
                let surface=prepared.surfaces[part_index];
                let initial=if let Some((factor,blend))=surface.cube_profile() {
                    crate::sword_scene::source_parameters(&part.material,Mat4::IDENTITY,&camera,&lights,fog,no_fog)
                        .cube_factor(Some(factor)).blended(blend!=0).buffer()
                } else {
                    crate::gun_scene::source_parameters(&part.material,Mat4::IDENTITY,&camera,&lights,fog,no_fog)
                        .additive_profile(surface.lit_additive()).buffer()
                };
                let buffer=world.resource_mut::<Assets<bevy::render::storage::ShaderBuffer>>().add(initial);
                let texture=images[&part.material.texture.to_ascii_lowercase()].clone();
                let entity=world.spawn((crate::mission_runtime::MissionOwned(key.0),Name::new(format!("Selected weapon / {}",part.name)),
                    Mesh3d(mesh.clone()),Visibility::Hidden,bevy::camera::visibility::NoFrustumCulling)).id();
                if let Some((_,blend))=surface.cube_profile() {
                    let material=world.resource_mut::<Assets<crate::sword_scene::Material>>().add(
                        crate::sword_scene::Material::new(texture,cube.clone().unwrap(),buffer.clone()).with_blend(blend));
                    world.entity_mut(entity).insert(MeshMaterial3d(material.clone()));mounted.cube.push(material);
                } else {
                    let material=world.resource_mut::<Assets<crate::actor_scene::LitMaterial>>().add(
                        crate::actor_scene::shared_lit_material(texture,buffer.clone(),false).with_additive(surface.lit_additive().is_some()));
                    world.entity_mut(entity).insert(MeshMaterial3d(material.clone()));mounted.lit.push(material);
                }
                mounted.parts.push(Part{entity,mesh,buffer,source:part.material.clone(),surface});
            }
        }
        let mut query=world.query::<&mut crate::mission_player::Controller>();
        let result=query.iter_mut(world).find(|c|c.equipment_ticket()==key.0)
            .ok_or_else(||"controlled equipment owner absent".to_owned())
            .and_then(|mut c|c.equip_weapon_art(key.1,prepared.weapon));
        state.mounted=Some(mounted);
        if let Err(error)=result {
            release(world,&mut state);state.failed=Some(key);error!("mission_weapon_equipment_refused ticket={} icon={} error={error}",key.0,key.1);return;
        }
        state.equipped=Some(key);state.failed=None;
        println!("mission_weapon_equipment_prepared ticket={} icon={} class={class} parts={} canonical_inventory=true native_wield_timing_acknowledged=false",key.0,key.1,state.mounted.as_ref().unwrap().parts.len());
    });
}
fn draw(world: &mut World) {
    world.resource_scope(|world, mut state: Mut<State>| {
        let selected = {
            let runtime = world.resource::<crate::mission_runtime::Runtime>();
            runtime.active_ticket().and_then(|ticket| {
                runtime
                    .weapon_hud(ticket)
                    .ok()
                    .map(|h| (ticket, h.slots.icons[h.slots.selected]))
            })
        };
        if let Some((ticket, _)) = selected.filter(|(_, icon)| *icon != 1) {
            for (gun, mut visibility) in world
                .query::<(&crate::mission_player::HeldPart, &mut Visibility)>()
                .iter_mut(world)
            {
                if gun.ticket == ticket {
                    *visibility = Visibility::Hidden;
                }
            }
        }
        let Some(m) = &state.mounted else { return };
        let gameplay = world.resource::<crate::frontend_scene::Scene>().flow.phase
            == giants_game::mission_loading::Phase::Gameplay;
        let producer = world
            .query::<&crate::mission_player::Controller>()
            .iter(world)
            .find(|c| c.equipment_ticket() == m.key.0)
            .map(|c| (c.equipment_visibility(),c.equipment_pose()));
        let visibility = producer.as_ref().map(|(v,_)|*v);
        let pose = match producer {
            Some((_,Ok(pose))) => pose,
            Some((_,Err(error))) => {
                if state.failed != Some(m.key) {
                    error!("mission_weapon_equipment_pose_refused ticket={} icon={} error={error}",m.key.0,m.key.1);
                }
                state.failed=Some(m.key);
                return;
            }
            None => None,
        };
        if m.key.1 != 1 {
            for (gun, mut visibility) in world
                .query::<(&crate::mission_player::HeldPart, &mut Visibility)>()
                .iter_mut(world)
            {
                if gun.ticket == m.key.0 {
                    *visibility = Visibility::Hidden;
                }
            }
        }
        let snapshot = world
            .get_resource::<crate::world_scene::Scene>()
            .and_then(|s| {
                Some((
                    s.validation_camera.clone()?,
                    s.asset.config.fog,
                    s.no_fog,
                    giants_game::lighting::first_world(&s.asset.config).ok()?,
                ))
            });
        for part in &m.parts {
            let visible = gameplay && pose.is_some() && snapshot.is_some();
            if let Some(mut v) = world.get_mut::<Visibility>(part.entity) {
                *v = if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            let (Some(matrix), Some((camera, fog, no_fog, lights))) = (pose, snapshot.as_ref())
            else {
                continue;
            };
            let matrix = Mat4::from_cols_array(&matrix).transpose();
            let mut buffers = world.resource_mut::<Assets<bevy::render::storage::ShaderBuffer>>();
            let Some(mut buffer) = buffers.get_mut(&part.buffer) else {
                continue;
            };
            if let Some((factor, blend)) = part.surface.cube_profile() {
                crate::sword_scene::source_parameters(
                    &part.source,
                    matrix,
                    camera,
                    lights,
                    *fog,
                    *no_fog,
                )
                .cube_factor(Some(factor))
                .blended(blend != 0)
                .write_buffer(&mut buffer);
            } else {
                crate::gun_scene::source_parameters(
                    &part.source,
                    matrix,
                    camera,
                    lights,
                    *fog,
                    *no_fog,
                )
                .additive_profile(part.surface.lit_additive())
                .write_buffer(&mut buffer);
            }
        }
        let gate = (gameplay, pose.is_some(), snapshot.is_some());
        if state.last_draw_gate != Some(gate) {
            println!("mission_weapon_equipment_draw_gate ticket={} icon={} gameplay={} current_pose={} view={} parts={} controller_alive_subjective={visibility:?}",m.key.0,m.key.1,gate.0,gate.1,gate.2,m.parts.len());
        }
        if gameplay && pose.is_some() && snapshot.is_some() && !m.parts.is_empty() {
            state.drawn_frames = state.drawn_frames.saturating_add(1);
        }
        state.last_draw_gate=Some(gate);
    });
}
