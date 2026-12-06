//! Ordinary dropped Ripper health items: source primary, terrain ground,
//! world obstruction, expiry, Mecc collection and attached guide/glow owners.
//! No pickup, healing, notice or pixel is acknowledged before its real service.
use super::*;
use giants_game::{
    actor_session_predicates,
    attached_effect_context::Pool,
    audio_parameters::Random,
    enemy_projectile_scene,
    ripper_health_drop::{
        CollectionOutcome, CollectionServices, PickupDefinition, PickupNotice, PrimaryInput,
        PrimaryPrefix, PrimaryServices,
    },
    ripper_health_fx::cohort::{Cohort, Frame as CohortFrame, Update},
    terrain_queries::StaticTerrainQuery,
};
use std::collections::{BTreeMap, BTreeSet};

/// Live items are discovered from their source birth in the common list.
#[derive(Default)]
pub(super) struct Items {
    cohorts: BTreeMap<Id, Cohort>,
    failed: BTreeSet<Id>,
    /// First ordinary collection of this mission entry.
    pub(super) collected: Option<(Id, u64)>,
}
struct Primary<'a> {
    terrain: &'a StaticTerrainQuery<'a>,
    areas: &'a [giants_game::object_time::SlowArea],
    scene: Option<&'a enemy_projectile_scene::Scene>,
}
impl PrimaryServices for Primary<'_> {
    /// The item ground wrapper (PC debug-1.1 0x00458970) reads only the static
    /// terrain block: the acquired height query, never a platform or plane.
    fn ground(&mut self, _: &Session, _: Id, position: [f32; 3]) -> Result<f32, String> {
        Ok(self.terrain.sample([position[0], position[1]])?.height)
    }
    /// The source list5 walk is the projectile obstruction query over the
    /// current ordinary scene. A missing scene is an error, never free fall.
    fn blocked(
        &mut self,
        _: &Session,
        _: Id,
        from: [f32; 3],
        to: [f32; 3],
    ) -> Result<bool, String> {
        self.scene
            .as_ref()
            .ok_or("health obstruction requires the current ordinary scene registry")?
            .obstructs(from, to)
            .map_err(str::to_owned)
    }
    /// The source marks first, then notifies only its network session owner.
    /// Single player owns no such notification; another mode is an error.
    fn expired(&mut self, _: &Session, _: Id) -> Result<(), String> {
        let slots = [];
        let snapshot = actor_session_predicates::Snapshot {
            mode: 0,
            declared_count: 0,
            current_key: 0,
            slots: &slots,
        };
        if actor_session_predicates::second(&snapshot, 0)? {
            return Err("health expiry notification requires its actual session owner".into());
        }
        Ok(())
    }
}

struct Collect<'a, D: ?Sized> {
    device: &'a mut D,
    sounds: &'a mut Vec<crate::mission_audio::Event>,
    catalog: &'a giants_formats::gtext::Catalog,
    now: f32,
}
impl<D: combat::Services> CollectionServices for Collect<'_, D> {
    fn local_cue(
        &mut self,
        session: &Session,
        _: Id,
        recipient: Id,
        cue: u32,
    ) -> Result<(), String> {
        // The source starts the item cue on its recipient through the common
        // sound queue; playback remains the audio backend's work.
        session
            .get(recipient)
            .ok_or("health cue recipient absent")?;
        self.sounds.push(crate::mission_audio::Event::ActorSound {
            owner: recipient,
            sound: cue,
            kind: giants_game::actor_sound::Kind::Owner,
        });
        Ok(())
    }
    fn copy_health(
        &mut self,
        session: &Session,
        response: giants_game::controlled_mecc::HitResponse,
    ) -> Result<(), String> {
        self.device.recoil(session, response)
    }
    fn pickup_notice(
        &mut self,
        session: &mut Session,
        _: Id,
        notice: PickupNotice,
    ) -> Result<(), String> {
        notice.post(session, self.catalog, self.now)
    }
}

struct Release<'a, D: ?Sized> {
    contexts: &'a mut Pool<Id>,
    device: &'a mut D,
}
impl<D: giants_game::actor_retirement::Services> giants_game::actor_retirement::Services
    for Release<'_, D>
{
    fn release(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        self.contexts.release_recipient_prepared(id)?;
        self.device.release(session, id)
    }
}

/// Nearest live dropped item and the first collection, for the supplied pilot.
pub(in crate::mission_runtime) type Probe = (Option<(Id, [f32; 3])>, Option<(Id, u64)>);

/// Outcome of one item frame for the diagnostic line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Live,
    Collected,
    Ended,
}

/// Cold owners moved out of the component for one frame.
struct Owners {
    factory: Result<giants_game::ripper_health_drop::Factory, String>,
    definition: Result<PickupDefinition, String>,
    catalog: Result<giants_formats::gtext::Catalog, String>,
}
/// One frame's resolved owners, shared by every item.
struct Services<'a> {
    factory: &'a giants_game::ripper_health_drop::Factory,
    definition: &'a PickupDefinition,
    catalog: &'a giants_formats::gtext::Catalog,
    primary: Primary<'a>,
}
impl State {
    pub(super) fn advance_health(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        random: &mut Random,
        sounds: &mut Vec<crate::mission_audio::Event>,
        device: &mut impl combat::Services,
    ) -> Result<(), String> {
        // Move the cold owners out for this frame; nothing else runs meanwhile.
        let owners = Owners {
            factory: std::mem::replace(&mut self.health_factory, Err(String::new())),
            definition: std::mem::replace(&mut self.health_definition, Err(String::new())),
            catalog: std::mem::replace(&mut self.notice_catalog, Err(String::new())),
        };
        let result = self.advance_health_items(session, frame, random, sounds, device, &owners);
        self.health_factory = owners.factory;
        self.health_definition = owners.definition;
        self.notice_catalog = owners.catalog;
        result
    }

    fn advance_health_items(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        random: &mut Random,
        sounds: &mut Vec<crate::mission_audio::Event>,
        device: &mut impl combat::Services,
        owners: &Owners,
    ) -> Result<(), String> {
        let items: Vec<Id> = session
            .list(0)
            .into_iter()
            .filter(|&id| session.ripper_health_drop(id).is_some())
            .collect();
        if items.is_empty() {
            return Ok(());
        }
        let (Ok(factory), Ok(definition), Ok(catalog)) =
            (&owners.factory, &owners.definition, &owners.catalog)
        else {
            return Ok(());
        };
        let terrain = StaticTerrainQuery::new(
            &frame.world.terrain,
            1. / frame.world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let airborne = items.iter().any(|&id| {
            session
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .zip(session.ripper_health_drop(id))
                .is_some_and(|(f, d)| f.object_flags & 0x8000 == 0 && f.position[2] > d.floor + 3.)
        });
        let scene = if airborne {
            Some(self.health_obstruction_scene(session, frame)?)
        } else {
            None
        };
        let mut services = Services {
            factory,
            definition,
            catalog,
            primary: Primary {
                terrain: &terrain,
                areas: frame.areas,
                scene: scene.as_ref(),
            },
        };
        for item in items {
            if self.health.failed.contains(&item) {
                continue;
            }
            let outcome = self.advance_health_item(
                session,
                frame,
                random,
                sounds,
                device,
                item,
                &mut services,
            );
            match outcome {
                Ok(Outcome::Live) => {}
                Ok(outcome) => println!(
                    "mission_ripper_health_{} ticket={} step={} item={item:?} source=ordinary_state37 guide_drawn=false children_drawn=true",
                    if outcome == Outcome::Collected {
                        "collected"
                    } else {
                        "ended"
                    },
                    frame.ticket,
                    frame.step
                ),
                Err(error) => {
                    eprintln!(
                        "mission_ripper_health_failed ticket={} step={} item={item:?} error={error} independent_ai_continues=true",
                        frame.ticket, frame.step
                    );
                    self.health.failed.insert(item);
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn advance_health_item(
        &mut self,
        session: &mut Session,
        frame: &live::Frame<'_>,
        random: &mut Random,
        sounds: &mut Vec<crate::mission_audio::Event>,
        device: &mut impl combat::Services,
        item: Id,
        services: &mut Services<'_>,
    ) -> Result<Outcome, String> {
        let marked = |session: &Session| {
            session
                .get(item)
                .and_then(|a| a.construction_fields.as_ref())
                .is_none_or(|f| f.object_flags & 0x8000 != 0)
        };
        let mut collected = false;
        if !marked(session) {
            // The item's own animation/affine precedes any attachment binding.
            let pending = match services.factory.advance_primary_prefix(
                session,
                item,
                PrimaryInput {
                    step: frame.step,
                    global_seconds: frame.seconds,
                    areas: services.primary.areas,
                    paused: false,
                    force_ground: false,
                },
                &mut services.primary,
            )? {
                PrimaryPrefix::Collection(pending) => Some(pending),
                PrimaryPrefix::Paused => None,
            };
            if let Some(pending) = pending {
                let player = self
                    .controlled_contact
                    .as_ref()
                    .filter(|c| c.owner == frame.controlled && c.step == frame.step)
                    .ok_or("health collection requires the current normal Mecc contact packet")?;
                if services.factory.finish_collection(
                    session,
                    &pending,
                    player,
                    *services.definition,
                    &mut Collect {
                        device,
                        sounds,
                        catalog: services.catalog,
                        now: frame.elapsed_seconds,
                    },
                )? == CollectionOutcome::Collected
                {
                    collected = true;
                    self.health.collected.get_or_insert((item, frame.step));
                    println!(
                        "mission_mecc_health_collected ticket={} step={} item={item:?} recipient={:?} amount={} hud_notice_queued=true",
                        frame.ticket,
                        frame.step,
                        frame.controlled,
                        session
                            .ripper_health_drop(item)
                            .map(|d| d.amount)
                            .unwrap_or(0)
                    );
                }
            }
        }
        let contexts = self
            .contexts
            .as_mut()
            .ok_or("health context owner absent")?;
        if !marked(session) {
            if let std::collections::btree_map::Entry::Vacant(entry) =
                self.health.cohorts.entry(item)
            {
                let Some(origin) = session.ripper_health_drop(item).and_then(|d| d.context) else {
                    return Ok(Outcome::Live);
                };
                let cohort = Cohort::adopt(session, contexts, frame.resources, item, origin)
                    .map_err(|e| format!("guide adoption: {e}"))?;
                entry.insert(cohort);
            }
            let areas = frame.areas;
            if let Some(cohort) = self.health.cohorts.get_mut(&item) {
                cohort
                    .advance(
                        session,
                        CohortFrame {
                            number: frame.sample,
                            global_seconds: frame.seconds,
                            areas,
                        },
                        Update {
                            pool: contexts,
                            resources: frame.resources,
                            random,
                            stamp: &mut self.driver.stamp,
                        },
                    )
                    .map_err(|e| format!("guide/children frame: {e}"))?;
                cohort.consume();
            }
            return Ok(Outcome::Live);
        }
        // Collected or expired: release the attached owners, then the item core.
        if let Some(mut cohort) = self.health.cohorts.remove(&item) {
            cohort
                .cleanup(session, contexts)
                .map_err(|e| format!("guide/children cleanup: {e}"))?;
        }
        let counts = giants_game::resident_states::cleanup_dead_health_item(
            session,
            item,
            services.factory.body(),
            &mut Release { contexts, device },
        )
        .map_err(|e| format!("item release: {e}"))?;
        println!(
            "mission_ripper_health_retired ticket={} step={} item={item:?} residents={} payload_bytes={} registrations={} attached_owners_released=true",
            frame.ticket, frame.step, counts.residents, counts.payload_bytes, counts.registrations
        );
        Ok(if collected {
            Outcome::Collected
        } else {
            Outcome::Ended
        })
    }

    /// Same ordered obstruction scene as the Ripper projectile flight.
    fn health_obstruction_scene(
        &self,
        session: &mut Session,
        frame: &live::Frame<'_>,
    ) -> Result<enemy_projectile_scene::Scene, String> {
        use giants_game::enemy_projectile_scene::{Entry, Target};
        let contact = self
            .controlled_contact
            .as_ref()
            .filter(|c| c.owner == frame.controlled && c.step == frame.step)
            .ok_or("health obstruction requires the current normal Mecc contact packet")?;
        let (_, registry, peers) = self
            .projectile_scene
            .as_ref()
            .filter(|(step, _, _)| *step == frame.step)
            .ok_or("health obstruction requires the current ordinary scene registry")?;
        let mut entries = registry.declarations.clone();
        let parent_key = session
            .enemy_projectile_scene_parent(contact.owner)?
            .map(|parent| {
                registry
                    .actors
                    .get(&parent)
                    .copied()
                    .ok_or("held Mecc parent absent")
            })
            .transpose()?
            .unwrap_or(0);
        entries.push(Entry {
            target: Target::Actor(contact.owner),
            object: giants_game::projectile_world::Object {
                id: 1,
                parent: parent_key,
                active: contact.active,
                personality: contact.personality,
                bounds: contact.bounds,
                mesh: contact.mesh.clone(),
            },
        });
        let snapshots = self.contact_snapshots(session, frame.ticket)?;
        let peers = peers.as_ref().map_err(Clone::clone)?;
        for snapshot in peers.iter().chain(snapshots.iter()) {
            let actor = snapshot.actor;
            let key = *registry
                .actors
                .get(&actor.id)
                .ok_or("obstruction NPC missing from common controller registry")?;
            if actor.parent.is_some() {
                return Err("ordinary obstruction parent binding not acquired".into());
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
        enemy_projectile_scene::Scene::new(entries)
    }
}
