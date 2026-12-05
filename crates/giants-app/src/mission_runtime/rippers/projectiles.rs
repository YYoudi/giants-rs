//! Ordinary launch/current-scene flight and acquired missed-ground reactions.
//! Active damage and other contact branches remain required consumers. Flights
//! consume the real source ANM clock and current affine before body submission.
use super::*;

impl State {
    pub(in crate::mission_runtime) fn publish_projectile_scene(
        &mut self,
        step: u64,
        registry: giants_game::enemy_projectile_scene::Registry,
        contacts: Result<Vec<giants_game::actor_contacts::Snapshot>, String>,
    ) {
        self.projectile_scene = Some((step, registry, contacts));
    }
    pub(in crate::mission_runtime) fn publish_controlled_contact(
        &mut self,
        session: &mut Session,
        owner: Id,
        step: u64,
        resources: &giants_game::scene_resources::SceneResources,
        sample: giants_game::controlled_mecc_contacts::Sample<'_>,
    ) -> Result<(), String> {
        self.controlled_contact = None;
        if self.controlled_contact_resources.is_none() {
            let spec = session
                .specification(owner)
                .ok_or("Mecc canonical contact specification absent")?
                .clone();
            self.controlled_contact_resources = Some(
                giants_game::controlled_mecc_contacts::Resources::load(resources, spec)?,
            );
        }
        self.controlled_contact = Some(session.controlled_mecc_contact_snapshot(
            owner,
            step,
            self.controlled_contact_resources.as_ref().unwrap(),
            sample,
        )?);
        Ok(())
    }
    pub(super) fn advance_projectile_flight(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        random: &mut giants_game::audio_parameters::Random,
        sounds: &mut Vec<crate::mission_audio::Event>,
        device: &mut impl super::combat::Services,
    ) -> Result<(), String> {
        let owners: std::collections::BTreeSet<_> = self
            .bound
            .as_ref()
            .unwrap()
            .1
            .iter()
            .map(|v| v.id)
            .collect();
        let shots: Vec<_> = session
            .list(0)
            .into_iter()
            .filter(|&id| {
                !self.driver.projectile_failures.contains_key(&id)
                    && session
                        .enemy_projectile(id)
                        .and_then(|p| p.launch.as_ref())
                        .is_some_and(|launch| owners.contains(&launch.source))
            })
            .collect();
        let terrain = giants_game::terrain_queries::StaticTerrainQuery::new(
            &frame.world.terrain,
            1. / frame.world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        for &id in &shots {
            if self.driver.projectiles.insert(id) {
                session.prepare_enemy_projectile_environment(id, frame.resources, &terrain)?;
                println!(
                    "mission_ripper_projectile_launched ticket={} owner={id:?} class={} step={} source=ordinary_actor_callback owned_muzzle=true prepared_fx_only=true flight_complete=false ripper_source={:?}",
                    frame.ticket,
                    session.get(id).unwrap().class,
                    frame.step,
                    session
                        .enemy_projectile(id)
                        .and_then(|m| m.launch.as_ref())
                        .map(|l| l.source)
                );
            }
        }
        if !shots.is_empty() {
            let contact = self
                .controlled_contact
                .as_ref()
                .filter(|c| c.owner == frame.controlled && c.step == frame.step)
                .ok_or(
                    "Ripper projectile requires the current normal Mecc dedicated contact packet",
                )?;
            session.controlled_mecc_motion(contact.owner, contact.step)?;
            let (_, registry, peers) = self
                .projectile_scene
                .as_ref()
                .filter(|(step, _, _)| *step == frame.step)
                .ok_or("Ripper projectile requires the current ordinary scene registry")?;
            use giants_game::enemy_projectile_scene::{Entry, Scene, Target};
            let mut entries = registry.declarations.clone();
            // Key1 is the partial controller's query-local player slot, not a
            // Session serial. Prepared declaration keys start at2.
            let player_parent = session
                .enemy_projectile_scene_parent(contact.owner)?
                .map(|parent| {
                    registry
                        .actors
                        .get(&parent)
                        .copied()
                        .ok_or("held Mecc projectile parent absent from ordinary registry")
                })
                .transpose()?
                .unwrap_or(0);
            entries.push(Entry {
                target: Target::Actor(contact.owner),
                object: giants_game::projectile_world::Object {
                    id: 1,
                    parent: player_parent,
                    active: contact.active,
                    personality: contact.personality,
                    bounds: contact.bounds,
                    mesh: contact.mesh.clone(),
                },
            });
            let peers = peers.as_ref().map_err(Clone::clone)?;
            let snapshots = self.contact_snapshots(session, frame.ticket)?;
            // Vimp packets come from the completed preceding component in this
            // actual partial schedule; Ripper packets are copied after this turn.
            let mut ordered = peers.iter().chain(snapshots.iter()).collect::<Vec<_>>();
            let list = session.list(0);
            ordered.sort_by_key(|s| list.iter().position(|id| *id == s.actor.id));
            for snapshot in ordered {
                let actor = snapshot.actor;
                let key = *registry
                    .actors
                    .get(&actor.id)
                    .ok_or("projectile NPC missing from common controller registry")?;
                if actor.parent.is_some() {
                    return Err("ordinary projectile parent binding not acquired".into());
                }
                entries.push(Entry {
                    target: Target::Actor(actor.id),
                    object: giants_game::projectile_world::Object {
                        id: key,
                        parent: 0,
                        active: actor.flags.active,
                        personality: actor.flags.personality,
                        bounds: snapshot.bounds,
                        mesh: snapshot.mesh.clone(),
                    },
                });
            }
            let query = giants_game::segment_queries::StaticCellQuery::new(
                &frame.world.terrain,
                giants_game::arithmetic::Precision::Double53,
            )?;
            for id in shots {
                // A refused source/query belongs to this shot. A source may
                // have left the completed-contact cohort after a later actor
                // failure; never fabricate its current packet or stop peers.
                // Prototype `projectile_logic` is an unknown attribution route.
                let outcome = match session.advance_enemy_projectile_singleplayer_scene(
                    id,
                    giants_game::enemy_projectile::SceneFlightWorld {
                        terrain: &query,
                        inverse_spacing: 1. / frame.world.terrain.spacing,
                        seconds: frame.seconds,
                        areas: frame.areas,
                    },
                    Scene::new(entries.clone())?,
                ) {
                    Ok(outcome) => outcome,
                    Err(error) => {
                        self.quarantine_projectile(session, frame, id, error);
                        continue;
                    }
                };
                if matches!(
                    outcome,
                    giants_game::enemy_projectile::FlightOutcome::GroundContact { .. }
                ) {
                    if let Err(error) =
                        self.ground_impact(session, frame, id, random, sounds, device)
                    {
                        self.quarantine_projectile(session, frame, id, error);
                    }
                    continue;
                }
                if matches!(
                    outcome,
                    giants_game::enemy_projectile::FlightOutcome::Expired
                ) {
                    if let Err(error) =
                        self.expire_projectile(session, frame, id, random, sounds, device)
                    {
                        self.quarantine_projectile(session, frame, id, error);
                    }
                    continue;
                }
                let contact = match outcome {
                    giants_game::enemy_projectile::FlightOutcome::ObjectContact { .. } => {
                        Some(session.complete_enemy_projectile_object_contact(
                            id,
                            random,
                            &mut super::combat::Object {
                                device,
                                step: frame.step,
                                source: id,
                            },
                        ))
                    }
                    giants_game::enemy_projectile::FlightOutcome::DeclaredContact { .. } => {
                        Some(session.complete_enemy_projectile_declared_contact(
                            id,
                            random,
                            &mut super::combat::Declared { device, source: id },
                        ))
                    }
                    _ => None,
                };
                if let Some(result) = contact {
                    let result = match result {
                        Ok(result) => result,
                        Err(error) => {
                            self.quarantine_projectile(
                                session,
                                frame,
                                id,
                                format!("object contact {outcome:?}: {error}"),
                            );
                            continue;
                        }
                    };
                    if let giants_game::enemy_projectile::FlightOutcome::DeclaredContact {
                        target,
                        ..
                    } = outcome
                    {
                        println!(
                            "mission_ripper_declared_contact ticket={} step={} shot={id:?} target={target:?} outcome={result:?} canonical_callback_completed=true retirement_completed=false",
                            frame.ticket, frame.step
                        );
                    }
                    if result == giants_game::enemy_projectile::ObjectContactOutcome::Marked {
                        session.cleanup_enemy_projectile_object_contact(
                            id,
                            &mut super::impacts::Retirement {
                                contexts: self
                                    .contexts
                                    .as_mut()
                                    .ok_or("Ripper object retirement contexts absent")?,
                                device,
                            },
                        )?;
                        self.driver.projectiles.remove(&id);
                        self.driver.flights.remove(&id);
                        continue;
                    }
                }
                if !matches!(
                    outcome,
                    giants_game::enemy_projectile::FlightOutcome::Flying
                        | giants_game::enemy_projectile::FlightOutcome::ObjectContact { .. }
                        | giants_game::enemy_projectile::FlightOutcome::DeclaredContact { .. }
                ) {
                    self.quarantine_projectile(
                        session,
                        frame,
                        id,
                        format!("ordinary Ripper projectile has pending {outcome:?}; impact/damage/retirement consumers not connected"),
                    );
                    continue;
                }
                session.advance_enemy_projectile_presentation(id, &mut self.driver.stamp)?;
                let count = self.driver.flights.entry(id).or_default();
                *count += 1;
                if *count == 1 {
                    println!(
                        "mission_ripper_projectile_flight ticket={} owner={id:?} step={} objects={} current_scene=true animated_body_prepared=true damage=false",
                        frame.ticket,
                        frame.step,
                        entries.len()
                    );
                }
            }
        }
        Ok(())
    }

    // An unavailable impact consumer fails this shot, not every independent
    // living actor. Retain its canonical partial state for scope retirement;
    // never replay, draw it as flying, mark a fake death or acknowledge damage.
    fn quarantine_projectile(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        id: Id,
        mut error: String,
    ) {
        if let Err(latch) = session.retain_enemy_projectile_failure(id, &error) {
            error = format!("{error}; canonical failure latch refused: {latch}");
        }
        eprintln!(
            "mission_ripper_projectile_quarantined ticket={} step={} owner={id:?} error={error} full_reaction_completed=false partial_prefix_retained=true retained_until_mission_retirement=true independent_ai_continues=true",
            frame.ticket, frame.step
        );
        self.driver.projectile_failures.insert(id, error);
        self.driver.first_quarantine_step.get_or_insert(frame.step);
        self.driver.flights.remove(&id);
    }
}
