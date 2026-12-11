//! Actual inventory/clock/RNG boundary for the ordinary partial weapon transport.
//! This does not acknowledge the canonical primary or projectile world phases.
use super::Runtime;
use giants_game::{audio_parameters::Random, mecc_pistol::Frame, object_time};

/// Controlled Mecc view handed to the acquired local-player prepass. The
/// terrain ray uses the camera; the actor query uses the viewport origin and
/// forward. The partial controller supplies its single camera-center ray.
pub(crate) struct ReticleView {
    pub camera: giants_game::first_person::Camera,
    pub viewport_origin: [f32; 3],
    pub viewport_forward: [f32; 3],
}

impl Runtime {
    /// Original local-player prepass and reticle decision for the controlled
    /// Mecc's selected weapon. Missing headers, current poses or collision
    /// meshes refuse the whole prepass; nothing is substituted for them.
    pub(crate) fn update_controlled_reticle(
        &mut self,
        ticket: u64,
        view: ReticleView,
        declaration: giants_game::mecc_target_owned::Declaration,
        epoch: u32,
        terrain: &giants_game::terrain_queries::StaticTerrainQuery<'_>,
    ) -> Result<giants_game::mecc_target_owned::Output, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("reticle ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some() || active.controlled_mecc_owner != Some(owner) {
            return Err("reticle requires its ordinary controlled Mecc owner".into());
        }
        let resources = active.payload.plan.resources();
        active
            .resident_states
            .prepare_mecc_target_candidates(owner)?;
        active.resident_states.scan_mecc_reticle(
            resources,
            giants_game::mecc_target_owned::Input {
                source: owner,
                camera: view.camera,
                viewport_origin: view.viewport_origin,
                viewport_forward: view.viewport_forward,
                declaration,
                vertex_epoch: epoch,
                force_vertices: false,
            },
            terrain,
            &mut giants_game::mecc_target_owned::OwnedHeaders,
        )
        .inspect(|output| {
            // Diagnostic only: every thirtieth prepass of this process.
            static FRAMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            if std::env::var("GIANTS_MISSION_RETICLE_TRACE").as_deref() == Ok("1")
                && FRAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed).is_multiple_of(30)
            {
                let gap = std::array::from_fn::<_, 3, _>(|i| output.point[i] - view.viewport_origin[i]);
                println!(
                    "mission_reticle_trace ticket={ticket} target={:?} near_terrain={} ray={:?} origin={:?} forward={:?} gap={gap:?} geometry_visits={} mesh_visits={:?}",
                    output.target,
                    output.near_terrain,
                    output.ray,
                    view.viewport_origin,
                    view.viewport_forward,
                    output.geometry_visits.len(),
                    output.mesh_visits,
                );
            }
        })
    }
    /// Explicit diagnostic text for the reticle prepass of actors of one class.
    /// It is never ordinary output and changes no state.
    pub(crate) fn reticle_diagnostics(
        &self,
        ticket: u64,
        scan: &giants_game::mecc_target_owned::Output,
        class: i32,
    ) -> Result<String, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("reticle ticket absent")?;
        let owner = active.player_owner()?;
        let session = &active.resident_states;
        let player = session.mecc_target_header(owner);
        let mut actors = Vec::new();
        for id in session.list(0) {
            let Some(actor) = session.get(id) else {
                continue;
            };
            if actor.class != class {
                continue;
            }
            let fields = actor.construction_fields.as_ref();
            actors.push(format!(
                "{:?}:state={}:flags={:#x}:personality={:#x}:context={:?}:position={:?}:model={}:affine={}:channels={}",
                id,
                actor.seed.storage.state(),
                fields.map_or(0, |f| f.object_flags),
                fields.map_or(0, |f| f.configuration[14]),
                fields.map(|f| f.dispatch_context),
                fields.map(|f| f.position),
                session.specification(id).is_some(),
                session.actor_current_affine(id).is_ok(),
                actor.channels.is_some(),
            ));
        }
        Ok(format!(
            "selector={} selected={:?} point={:?} near_terrain={} ray_point={:?} ray_distance={} ray_queries={} geometry_visits={} mesh_visits={} player_header={:?} class_actors=[{}]",
            scan.target.is_some(),
            scan.target,
            scan.point,
            scan.near_terrain,
            scan.ray.point,
            scan.ray.distance,
            scan.ray.queries,
            scan.geometry_visits.len(),
            scan.mesh_visits.len(),
            player.as_ref().map(|h| h.context).map_err(Clone::clone),
            actors.join(", ")
        ))
    }
    /// Clear both advisory reticle flags of the controlled Mecc without a scan.
    pub(crate) fn reset_controlled_reticle(&mut self, ticket: u64) -> Result<(), String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("reticle ticket absent")?;
        let owner = active.player_owner()?;
        active.resident_states.reset_mecc_reticle(owner)
    }
    /// Both advisory reticle flags of the controlled Mecc: an eligible target
    /// actually aimed at within the selected weapon's declared range, and
    /// terrain closer than that range along the aim ray. None before the first
    /// prepass of the current ticket.
    pub(crate) fn controlled_reticle(&self, ticket: u64) -> Result<Option<(bool, bool)>, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("reticle ticket absent")?;
        let owner = active.player_owner()?;
        let session = &active.resident_states;
        Ok(session
            .mecc_local_target_in_range()
            .filter(|(id, _)| *id == owner)
            .zip(session.mecc_local_reticle().filter(|(id, _)| *id == owner))
            .map(|((_, target), (_, terrain))| (target, terrain)))
    }
}

impl Runtime {
    pub(crate) fn step_controlled_weapon(
        &mut self,
        ticket: u64,
        step: u64,
        global_delta: f32,
        operation: impl FnOnce(i32, bool, &mut Random) -> Result<Frame, String>,
    ) -> Result<Frame, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("weapon ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some()
            || active.controlled_mecc_owner != Some(owner)
            || !global_delta.is_finite()
            || global_delta <= 0.
            || active.payload.signals.weapon_failure.is_some()
            || active
                .payload
                .signals
                .weapon_step
                .is_some_and(|previous| step <= previous)
        {
            return Err("weapon requires a fresh unfailed ordinary physical step".into());
        }
        active.resident_states.controlled_mecc_motion(owner, step)?;
        let selected = active.resident_states.mecc_selected_weapon(owner)?;
        let available = active
            .resident_states
            .mecc_ammunition(owner, selected)?
            .amount
            > 0;
        let fields = active
            .resident_states
            .get(owner)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("weapon source fields absent")?;
        let areas = active.payload.signals.areas.snapshot(|id| {
            active
                .resident_states
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.dispatch_context)
                .ok_or_else(|| "weapon slow-area owner absent".into())
        })?;
        let seconds = object_time::seconds(
            global_delta,
            Some(object_time::Sample {
                owner: fields.dispatch_context,
                position: fields.position,
            }),
            None,
            &areas,
        );
        // Consume this invocation before the fallible emitter: an effect or
        // emission failure must never replay RNG, contacts or inventory stores.
        active.payload.signals.weapon_step = Some(step);
        let result: Result<Frame, String> = (|| {
            let frame = operation(selected, available, &mut active.variant_random)?;
            if frame.fired {
                if !available || !matches!(selected, 1 | 3 | 5) {
                    return Err("partial weapon emitted outside admitted inventory profile".into());
                }
                active
                    .resident_states
                    .consume_mecc_selected_weapon(owner, seconds)?;
            }
            Ok(frame)
        })();
        if let Err(error) = &result {
            active.payload.signals.weapon_failure = Some(error.clone());
        }
        result
    }
}

impl Runtime {
    pub(crate) fn rpg_effect(
        &mut self,
        ticket: u64,
        state: &mut crate::mecc_dev_scene::State,
        code: Option<u32>,
        point: [f32; 3],
    ) -> Result<Vec<crate::mission_audio::Event>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("RPG effect ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some() || active.controlled_mecc_owner != Some(owner) {
            return Err("RPG FX requires its ordinary source owner".into());
        }
        let definition = state
            .mission_pistol
            .as_ref()
            .and_then(|p| p.declared_projectile(6))
            .ok_or("RPG declaration absent")?;
        let name = if let Some(code) = code {
            giants_game::projectile_effect_requests::message(
                definition,
                definition.flags,
                code,
                point,
            )
            .map_err(str::to_owned)?
            .map(|r| r.name)
        } else {
            definition.effects[3].as_deref()
        }
        .map(str::to_owned);
        let Some(name) = name else {
            return Ok(vec![]);
        };
        let frame = if code.is_none() {
            if active.resident_states.mecc_selected_weapon(owner)? != 3 {
                return Err("RPG muzzle effect without selected RPG".into());
            }
            Some(state.rpg_nozzle_frame()?)
        } else {
            None
        };
        let point = frame.map_or(point, |m| [m.values[3], m.values[7], m.values[11]]);
        let camera = state.subjective_inputs().0.position;
        state.buildings.weapon_effect(
            ticket,
            &name,
            point,
            frame,
            camera,
            &active.resident_states,
            &mut active.variant_random,
        )
    }
}

impl Runtime {
    /// Supplied directional edges use the canonical inventory. This bridge
    /// preserves forward-before-backward and actual source feedback requests;
    /// it does not acknowledge the whole native input/primary/wield phases.
    pub(crate) fn cycle_controlled_weapon(
        &mut self,
        ticket: u64,
        step: u64,
        requested: [bool; 2],
    ) -> Result<Vec<crate::mission_audio::Event>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("weapon command ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some()
            || active.controlled_mecc_owner != Some(owner)
            || active.payload.signals.weapon_failure.is_some()
            || active
                .payload
                .signals
                .weapon_command_step
                .is_some_and(|old| step <= old)
        {
            return Err("weapon commands require a fresh unfailed ordinary physical step".into());
        }
        active.resident_states.controlled_mecc_motion(owner, step)?;
        active.payload.signals.weapon_command_step = Some(step);
        let result: Result<Vec<crate::mission_audio::Event>, String> = (|| {
            use crate::mission_audio::Event;
            use giants_game::mecc_weapon_inventory::Direction;
            let mut events = Vec::new();
            // The original primary handles these two source bits independently.
            for (requested, direction) in requested
                .into_iter()
                .zip([Direction::Forward, Direction::Backward])
            {
                if !requested {
                    continue;
                }
                if let Some(cycle) = active.resident_states.cycle_mecc_weapon(owner, direction)? {
                    events.push(Event::StopActorSound {
                        owner,
                        sound: 0x5a5,
                    });
                    if let Some(sound) = cycle.sound {
                        events.push(Event::ActorSound {
                            owner,
                            sound,
                            kind: giants_game::actor_sound::Kind::Attachment,
                        });
                    }
                    println!(
                        "mission_weapon_cycle ticket={ticket} step={step} direction={direction:?} slot={} icon={} moved={} source_inventory=true native_primary_acknowledged=false",
                        cycle.slots.selected, cycle.icon, cycle.moved
                    );
                }
            }
            Ok(events)
        })();
        if let Err(error) = &result {
            active.payload.signals.weapon_failure = Some(error.clone());
        }
        result
    }
}
