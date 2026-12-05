//! Ticket-owned projected foot draw assets. A successful submission updates the
//! actual common unlit mesh; it is not a GPU/pixel or startup acknowledgement.
//! The current-frame batch is a source presentation adapter: native submission
//! lifetime, fading and schedule remain unverified. Bounded source movement is
//! separate from full native initializer and campaign admission.
//! Prototype PS2 FootDust remains an unknown navigation route.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::{
        render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
    },
};
use giants_game::{
    kabuto_step_draw::{Packet, Profile},
    resident_states::Id,
};
use std::sync::Arc;
type Material = crate::rigid_attachment_scene::Material;

struct Mounted {
    ticket: u64,
    owner: Id,
    asset: Arc<giants_game::WorldAsset>,
    entity: Entity,
    mesh: Handle<Mesh>,
    material: Handle<Material>,
    image: Handle<Image>,
    world: Handle<ShaderBuffer>,
    vertices: Vec<giants_game::cinematic_shadow_terrain::Vertex>,
    impact_factory: giants_game::kabuto_step_impact::Factory,
    impact_families: Vec<giants_game::kabuto_step_impact::Family>,
}
#[derive(Resource, Default)]
pub(crate) struct State {
    mounted: Option<Mounted>,
    attempted: Option<(u64, Id)>,
    failure: Option<String>,
}
fn attributes(mesh: &mut Mesh, vertices: &[giants_game::cinematic_shadow_terrain::Vertex]) {
    // The common source-view buffer performs the source -> Bevy axis change.
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vertices.iter().map(|v| v.position).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vertices.iter().map(|v| v.uv).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1f32; 4]; vertices.len()]);
}
impl Mounted {
    fn clear_frame(&mut self, meshes: &mut Assets<Mesh>) -> Result<(), String> {
        self.vertices.clear();
        let mut mesh = meshes
            .get_mut(&self.mesh)
            .ok_or("Kabuto foot render mesh retired")?;
        attributes(&mut mesh, &[]);
        Ok(())
    }
    fn release(self, world: &mut World) {
        world.despawn(self.entity);
        world.resource_mut::<Assets<Mesh>>().remove(self.mesh.id());
        world
            .resource_mut::<Assets<Material>>()
            .remove(self.material.id());
        world
            .resource_mut::<Assets<Image>>()
            .remove(self.image.id());
        world
            .resource_mut::<Assets<ShaderBuffer>>()
            .remove(self.world.id());
    }
    fn prepare(
        world: &mut World,
        ticket: u64,
        owner: Id,
        source: &giants_game::scene_resources::SceneResources,
        profile: &Profile,
        impact: giants_game::kabuto_step_impact::Parameters,
    ) -> Result<Self, String> {
        let impact_factory =
            giants_game::kabuto_step_impact::Factory::with_parameters(source, impact)?;
        let scene = world.resource::<crate::world_scene::Scene>();
        let camera = scene
            .validation_camera
            .as_ref()
            .ok_or("Kabuto foot draw requires the current source camera")?;
        if camera.viewport.z == 0 || camera.viewport.w == 0 {
            return Err("Kabuto foot draw viewport is empty".into());
        }
        let asset = scene.asset.clone();
        let fog = asset.config.fog;
        let pixel_fog = Vec4::new(
            1. / camera.viewport.z as f32,
            -1. / camera.viewport.w as f32,
            fog.start,
            fog.end,
        );
        let enabled = !scene.no_fog && fog.start < fog.end;
        let clip = world
            .resource::<crate::source_view::SourceView>()
            .source_buffer
            .clone();
        let image = match source.image_request(profile.texture_name()).decoded? {
            giants_formats::tga::Image::TrueColor(image) => image,
            _ => return Err("Kabuto foot texture requires its acquired true-color profile".into()),
        };
        let count = (image.width as usize)
            .checked_mul(image.height as usize)
            .ok_or("Kabuto foot image size overflow")?;
        if count == 0
            || image.pixels.len() != count * 3
            || image.alpha.as_ref().is_some_and(|a| a.len() != count)
        {
            return Err("Kabuto foot image extent differs from decoded pixels".into());
        }
        let mut rgba = Vec::with_capacity(count * 4);
        for (i, pixel) in image.pixels.as_chunks::<3>().0.iter().enumerate() {
            rgba.extend_from_slice(pixel);
            rgba.push(image.alpha.as_ref().map_or(255, |a| a[i]));
        }
        let mut texture = Image::new(
            Extent3d {
                width: image.width,
                height: image.height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        texture.sampler = crate::logo_material::sampler();
        let image = world.resource_mut::<Assets<Image>>().add(texture);
        let matrix = world
            .resource_mut::<Assets<ShaderBuffer>>()
            .add(crate::source_view::uniform_buffer(&Mat4::IDENTITY));
        // The acquired foot program selects texture RGB/alpha, straight-alpha
        // blending and no depth writes. With its actual white constant, the
        // common shader's alpha product is the same texture alpha. Other
        // constants/programs are not inferred by this bounded adapter.
        let material = crate::rigid_attachment_scene::owned_material(
            image.clone(),
            clip,
            matrix.clone(),
            giants_game::unlit_material::Profile {
                flags: 0x33c,
                vertex_rgb: false,
                add_vertex_rgb: false,
                blend: 2,
                alpha: 1.,
                texture_alpha: true,
            },
            false,
            pixel_fog,
            Vec3::from_array(fog.color.map(|v| v as f32 / 255.)),
            enabled,
        );
        let material = world.resource_mut::<Assets<Material>>().add(material);
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        attributes(&mut mesh, &[]);
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        let entity = world
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                bevy::camera::visibility::NoFrustumCulling,
            ))
            .id();
        Ok(Self {
            ticket,
            owner,
            asset,
            entity,
            mesh,
            material,
            image,
            world: matrix,
            vertices: vec![],
            impact_factory,
            impact_families: vec![],
        })
    }
}
impl State {
    pub(crate) fn resident(&self, ticket: u64, owner: Id) -> bool {
        self.failure.is_none()
            && self
                .mounted
                .as_ref()
                .is_some_and(|m| m.ticket == ticket && m.owner == owner)
    }
    #[cfg(test)]
    pub(crate) fn impact_families(&self) -> &[giants_game::kabuto_step_impact::Family] {
        self.mounted
            .as_ref()
            .map_or(&[], |m| m.impact_families.as_slice())
    }
    #[cfg(test)]
    pub(crate) fn begin_installed_control_frame(
        &mut self,
        meshes: &mut Assets<Mesh>,
    ) -> Result<(), String> {
        self.mounted
            .as_mut()
            .ok_or("Kabuto foot draw absent")?
            .clear_frame(meshes)
    }
    pub(crate) fn contact(
        &mut self,
        session: &mut giants_game::resident_states::Session,
        actor: giants_game::animation_event_dispatch::Actor<'_>,
        kind: u32,
        gain: f32,
        epoch: &mut giants_game::animation_epoch::Stamp,
    ) -> Result<(), String> {
        let draw = self
            .mounted
            .as_mut()
            .filter(|m| m.owner == actor.owner)
            .ok_or("Kabuto foot contact has no matching owner")?;
        if self.failure.is_some()
            || !matches!(kind, 8 | 9)
            || actor.fields.class != 1
            || actor.fields.object_flags & 0x100000 != 0
        {
            return Err("Kabuto foot contact outside acquired dry class-1 profile".into());
        }
        let reference = *actor
            .references
            .get(kind as usize)
            .ok_or("Kabuto contact reference absent")?;
        let affine = actor.affine.ok_or("Kabuto contact affine absent")?;
        let model = actor
            .model
            .ok_or("Kabuto contact current model rates absent")?;
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            &draw.asset.terrain,
            1. / draw.asset.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        let impact = giants_game::kabuto_step_contact::prepare(
            affine,
            reference,
            [model[1], model[2]],
            gain,
            |point| {
                query
                    .sample([point[0], point[1]])
                    .map(|p| p.plane)
                    .map_err(str::to_owned)
            },
        )?;
        if let Some(impact) = impact {
            // The common source world owns expiry and removes children before
            // their center. Keep only live family handles in this draw owner.
            draw.impact_families
                .retain(|family| session.get(family.center).is_some());
            let family = draw
                .impact_factory
                .construct(session, impact.position, impact.amount, epoch)
                .map_err(|e| {
                    format!(
                        "Kabuto impact birth failed after {:?}: {}",
                        e.created, e.error
                    )
                })?;
            draw.impact_families.push(family);
        }
        Ok(())
    }
    #[cfg(test)]
    pub(crate) fn prepare_for_installed_control(
        world: &mut World,
        ticket: u64,
        owner: Id,
        source: &giants_game::scene_resources::SceneResources,
        profile: &Profile,
        impact: giants_game::kabuto_step_impact::Parameters,
    ) -> Result<Self, String> {
        Ok(Self {
            mounted: Some(Mounted::prepare(
                world, ticket, owner, source, profile, impact,
            )?),
            attempted: Some((ticket, owner)),
            failure: None,
        })
    }
    #[cfg(test)]
    pub(crate) fn construct_impact_for_installed_control(
        &mut self,
        session: &mut giants_game::resident_states::Session,
        position: [f32; 3],
        amount: f32,
        epoch: &mut giants_game::animation_epoch::Stamp,
    ) -> Result<(), String> {
        let mounted = self.mounted.as_mut().ok_or("impact control not mounted")?;
        let family = mounted
            .impact_factory
            .construct(session, position, amount, epoch)
            .map_err(|error| error.error)?;
        mounted.impact_families.push(family);
        Ok(())
    }
    #[cfg(test)]
    pub(crate) fn vertex_count(&self) -> usize {
        self.mounted.as_ref().map_or(0, |m| m.vertices.len())
    }
    #[cfg(test)]
    pub(crate) fn release_for_installed_control(mut self, world: &mut World) {
        if let Some(draw) = self.mounted.take() {
            draw.release(world);
        }
    }
    pub(crate) fn draw(
        &mut self,
        ticket: u64,
        owner: Id,
        meshes: &mut Assets<Mesh>,
        packet: Packet,
    ) -> Result<(), String> {
        if let Some(error) = &self.failure {
            return Err(format!("Kabuto foot renderer quarantined: {error}"));
        }
        let draw = self
            .mounted
            .as_mut()
            .filter(|m| m.ticket == ticket && m.owner == owner)
            .ok_or("Kabuto foot renderer has no matching mounted owner")?;
        let mapping = packet.mapping().map_err(str::to_owned)?;
        let geometry =
            giants_game::cinematic_shadow_terrain::project_loaded(&draw.asset.terrain, &mapping)
                .map_err(str::to_owned)?;
        let mut mesh = meshes
            .get_mut(&draw.mesh)
            .ok_or("Kabuto foot render mesh retired")?;
        draw.vertices.extend(geometry.vertices);
        attributes(&mut mesh, &draw.vertices);
        Ok(())
    }
}
pub(super) fn update(world: &mut World) {
    let source = world
        .resource::<crate::mission_runtime::Runtime>()
        .kabuto_input_source();
    world.resource_scope(|world, mut state: Mut<State>| {
        let key = source.as_ref().map(|(ticket, owner, _)| (*ticket, *owner));
        if state.attempted != key {
            if let Some(old) = state.mounted.take() {
                old.release(world);
            }
            state.attempted = None;
            state.failure = None;
        }
        let Some((ticket, owner, executable)) = source else {
            return;
        };
        if !world.contains_resource::<crate::world_scene::Scene>()
            || !world.contains_resource::<crate::source_view::SourceView>()
            || !world.contains_resource::<Assets<Material>>()
        {
            return;
        }
        // A previous/default scene can still exist while this ticket's real
        // environment is being prepared. Do not retain a failed mount against
        // that unrelated scene; the equality guard below still rejects a
        // changed terrain after the correct environment owner is mounted.
        if world
            .get_resource::<crate::mission_environment::State>()
            .and_then(|state| state.mounted_ticket())
            != Some(ticket)
        {
            return;
        }
        if world
            .resource::<crate::world_scene::Scene>()
            .validation_camera
            .is_none()
        {
            return;
        }
        if state.attempted.is_none() {
            state.attempted = Some((ticket, owner));
            let result = (|| {
                let (resources, terrain, impact) = world
                    .resource::<crate::mission_runtime::Runtime>()
                    .kabuto_step_resources(ticket, owner)?;
                let scene = world.resource::<crate::world_scene::Scene>();
                let actual = &scene.asset.terrain;
                if terrain.width != actual.width
                    || terrain.height != actual.height
                    || terrain.origin != actual.origin
                    || terrain.spacing.to_bits() != actual.spacing.to_bits()
                    || terrain.heights != actual.heights
                    || terrain.tags != actual.tags
                {
                    return Err("Kabuto foot renderer and mission terrain differ".into());
                }
                let profile = Profile::read(&executable)?;
                Mounted::prepare(world, ticket, owner, &resources, &profile, impact)
            })();
            match result {
                Ok(draw) => state.mounted = Some(draw),
                Err(error) => {
                    error!("mission_kabuto_foot_renderer_refused ticket={ticket} error={error}");
                    state.failure = Some(error);
                }
            }
        }
        if let Some(draw) = state.mounted.as_mut() {
            // This source adapter submits a current-frame batch. Native queue
            // and lifetime fidelity still require graphical comparison.
            let alive = world.get_entity(draw.entity).is_ok()
                && world.resource::<Assets<Image>>().contains(draw.image.id())
                && world
                    .resource::<Assets<Material>>()
                    .contains(draw.material.id());
            let result = (|| {
                if !alive {
                    return Err("Kabuto foot draw owner/material/texture retired".to_string());
                }
                let scene = world.resource::<crate::world_scene::Scene>();
                let camera = scene
                    .validation_camera
                    .as_ref()
                    .ok_or("Kabuto foot source camera absent")?;
                if camera.viewport.z == 0 || camera.viewport.w == 0 {
                    return Err("Kabuto foot viewport is empty".into());
                }
                let (width, height) = (camera.viewport.z as f32, camera.viewport.w as f32);
                let fog = scene.asset.config.fog;
                let enabled = !scene.no_fog && fog.start < fog.end;
                {
                    let mut materials = world.resource_mut::<Assets<Material>>();
                    let mut material = materials
                        .get_mut(&draw.material)
                        .ok_or("Kabuto foot material retired")?;
                    material.set_draw_view(false, width, height);
                    material.set_owned_fog(
                        fog.start,
                        fog.end,
                        Vec3::from_array(fog.color.map(|v| v as f32 / 255.)),
                        enabled,
                    );
                }
                let mut meshes = world.resource_mut::<Assets<Mesh>>();
                draw.clear_frame(&mut meshes)
            })();
            if let Err(error) = result {
                state.failure = Some(error);
            }
        }
    });
}
