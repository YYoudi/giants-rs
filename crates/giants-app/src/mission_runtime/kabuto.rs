//! Common mission-owned Kabuto startup resources. Native material/device and
//! primary admission remain separate; this is not a successful controller stub.
use super::{Active, Runtime};
use giants_game::kabuto_geometry_registry::Registry;

pub(super) struct Entry {
    pub(super) registry: Registry,
    pub camera: Result<Camera, String>,
}

pub(super) struct Camera {
    pub owner: super::ActorId,
    pub output: giants_game::mecc_camera_update::Output,
    projection: giants_game::camera_projection::Output,
    signature: [u32; 9],
    // Keep the actual source lifecycle for subsequent ordinary camera passes.
    _modes: giants_game::camera_mode::State,
    _owners: giants_game::camera_owner::State<super::ActorId>,
    _pose: giants_game::mecc_camera_update::State,
}

impl Camera {
    fn signature(
        session: &giants_game::resident_states::Session,
        owner: super::ActorId,
    ) -> Result<[u32; 9], String> {
        let actor = session
            .get(owner)
            .ok_or("Kabuto camera owner absent or foreign")?;
        let group = session
            .kabuto_group(owner)
            .ok_or("Kabuto camera group absent")?;
        let f = actor
            .construction_fields
            .as_ref()
            .ok_or("Kabuto camera header absent")?;
        if actor.class != 1
            || actor.seed.storage.state() != 1
            || group.cleaned_up()
            || f.object_flags & 0x8000 != 0
        {
            return Err("Kabuto camera requires its live class-1 owner".into());
        }
        Ok([
            f.position[0].to_bits(),
            f.position[1].to_bits(),
            f.position[2].to_bits(),
            f.angles[0].to_bits(),
            session.camera_look_angle(owner)?.to_bits(),
            f.scale.to_bits(),
            f.object_flags,
            f.configuration[22],
            giants_game::kabuto_size::camera_gain(
                actor.seed.storage.data().ok_or("Kabuto payload absent")?,
            )?
            .to_bits(),
        ])
    }
    fn prepare(active: &mut Active, owner: super::ActorId) -> Result<Self, String> {
        use giants_game::{
            camera_initial, camera_mode, camera_owner, camera_profile, camera_projection,
        };
        Self::signature(&active.resident_states, owner)?;
        let prepared = active
            .payload
            .kabuto
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref()
            .ok_or("Kabuto factory absent")?;
        let catalog = camera_profile::ExecutableCatalog::read(&prepared.executable)?;
        let cold = camera_initial::Cold::read(&prepared.executable)?;
        // Explicit fresh Rust runtime policy: select this mission's controlled
        // player and request third person. Loader words seed this lifecycle;
        // they do not prove the native warm/reset/mission-entry writers.
        let owners = camera_owner::State::new(Some(owner), cold.reference_status);
        let mut modes = cold.modes()?;
        let mut projection = None;
        active.resident_states.change_camera_mode(
            &mut modes,
            &owners,
            camera_mode::Command {
                request: 1,
                extended: cold.extended_modes,
                controlled: Some(owner),
                scaled_input: cold.scaled_input,
            },
            &catalog,
            &mut |fov| {
                projection = Some(camera_projection::build(
                    fov,
                    cold.projection([1920., 1080.]),
                )?);
                Ok(())
            },
        )?;
        let signature = Self::signature(&active.resident_states, owner)?;
        let profile = catalog
            .record(camera_profile::from_session(
                &active.resident_states,
                &owners,
                &modes,
                Some(owner),
                cold.scaled_input,
            )?)?
            .camera
            .for_kabuto(f32::from_bits(signature[8]))?;
        let world = active.payload.world.as_ref().map_err(Clone::clone)?;
        let colliders =
            giants_game::declared_mesh_scene::prepare_players(&active.payload.plan, &world.terrain);
        // Use the same source-declared, prepared static cohort as the common
        // player route. Unknown building families remain explicit omissions;
        // this is not a claim about a complete native live camera object list.
        for need in &colliders.needs {
            println!(
                "mission_kabuto_camera_mesh_omission ticket={} key={:?} reason={}",
                active.ticket, need.key, need.reason,
            );
        }
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            &world.terrain,
            1. / world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let mut key = u32::MAX;
        while colliders.player_objects.iter().any(|o| o.fields.id == key) {
            key = key
                .checked_sub(1)
                .filter(|k| *k != 0)
                .ok_or("Kabuto camera identity exhausted")?;
        }
        let mut world =
            giants_game::mecc_camera_wall::World::new(&query, key, &colliders.player_objects);
        let f = active
            .resident_states
            .get(owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        let mut pose = giants_game::mecc_camera_update::State::default();
        let output = pose.advance(
            giants_game::mecc_camera_update::Input {
                number: 1,
                position: f.position,
                yaw: f.angles[0],
                pitch: active.resident_states.camera_look_angle(owner)?,
                look_height: f32::from_bits(f.configuration[22]),
                scale: f.scale,
                skip_floor: f.object_flags & 0x10 != 0,
                seconds: 0.,
                profile,
            },
            &mut world,
        )?;
        Ok(Self {
            owner,
            output,
            projection: projection.ok_or("Kabuto projection absent")?,
            signature,
            _modes: modes,
            _owners: owners,
            _pose: pose,
        })
    }
    pub fn current(&self, session: &giants_game::resident_states::Session) -> bool {
        Self::signature(session, self.owner).is_ok_and(|s| s == self.signature)
    }
    pub fn validation(&self) -> crate::validation_camera::ValidationCamera {
        crate::validation_camera::ValidationCamera {
            view: self.output.view,
            projection: self.projection.matrix,
            viewport: bevy::prelude::UVec4::new(0, 0, 1920, 1080),
        }
    }
}

impl Runtime {
    /// Runs once after the ordinary mission publishes its actual player owner,
    /// using the same random stream as its subsequent animation/audio phases.
    pub(super) fn initialize_kabuto_resources(&mut self, ticket: u64) {
        let Some(active) = self.active.as_mut().filter(|a| a.ticket == ticket) else {
            return;
        };
        if active.kabuto_resources.is_some() || !matches!(active.payload.kabuto, Ok(Some(_))) {
            return;
        }
        let result = (|| {
            let owner = active.player_owner()?;
            let prepared = active
                .payload
                .kabuto
                .as_ref()
                .map_err(Clone::clone)?
                .as_ref()
                .ok_or("Kabuto factory absent")?;
            prepared
                .animation_definitions
                .as_ref()
                .map_err(Clone::clone)?;
            let mut registry = Registry::new(ticket);
            prepared.factory.register_geometry(
                &mut active.resident_states,
                owner,
                &mut registry,
                &mut active.variant_random,
            )?;
            Ok(registry)
        })();
        let result = result.map(|registry| Entry {
            registry,
            camera: active
                .player_owner()
                .and_then(|owner| Camera::prepare(active, owner)),
        });
        match &result {
            Ok(entry) => println!(
                "mission_kabuto_resources ticket={ticket} registered={} shared_random=true gpu_material=false controller=false ready=false",
                entry.registry.len(),
            ),
            Err(error) => active
                .blocked
                .push(format!("Kabuto owned resources: {error}")),
        }
        // A failed attempt is retained. Ordinary frame polling must not replay
        // completed resource effects or repeatedly advance the shared stream.
        active.kabuto_resources = Some(result);
    }
}

pub(super) fn release(active: &mut Active) {
    let Some(Ok(entry)) = active.kabuto_resources.as_mut() else {
        return;
    };
    let registry = &mut entry.registry;
    let owners: Vec<_> = registry.order().collect();
    for owner in owners {
        match active
            .resident_states
            .cleanup_registered_kabuto(owner, registry)
        {
            Ok(cleanup) => println!(
                "mission_kabuto_resources_released ticket={} marked={} material_retired={} remaining={} gpu_material=false",
                active.ticket,
                cleanup.marked.len(),
                cleanup.material_retired,
                registry.len(),
            ),
            Err(error) => bevy::log::error!(
                "mission_kabuto_resource_release_refused ticket={} error={error}",
                active.ticket
            ),
        }
    }
}
