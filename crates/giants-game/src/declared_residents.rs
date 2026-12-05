//! Construct acquired state profiles from source declarations, including the
//! acquired herd/marker world properties. Other world modifiers, native load
//! flags, behavior and mission readiness remain separate.
//! Prototype PS2 `object_allocate_type` and `object_copy_personality` remain
//! unknown-attribution navigation routes to this bounded cold construction.
use crate::{
    actor_fields::Fields,
    instances::Plan,
    object_lists::DirectFlags,
    resident_states::{Construction, Id, Session},
    scene_resources::{SceneResources, SourcePlacement},
    specification, state_resources,
    state_storage::{Profile, Seed},
};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    World,
    Mission,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub scope: Scope,
    pub index: usize,
}
pub struct Record {
    pub key: Key,
    pub source_offset: Option<usize>,
    pub class: Option<i32>,
    pub result: Result<Id, String>,
}
#[derive(Default)]
pub struct Report {
    pub records: Vec<Record>,
    pub other_states: usize,
}
impl Report {
    pub fn constructed(&self) -> usize {
        self.records.iter().filter(|r| r.result.is_ok()).count()
    }
    pub fn refused(&self) -> usize {
        self.records.len() - self.constructed()
    }
}

struct Template {
    seed: Seed,
    bindings: Vec<crate::model_registry::StateBinding>,
    flags: DirectFlags,
    specification: Arc<specification::Prepared>,
    resources: Arc<state_resources::Prepared>,
    fields: Fields,
}
// Cold constructor coverage is separate from callback/frame admission. These
// additional class/state pairs have independently checked native copy/payload
// profiles; do not extend all state7/51/98 classes from a shared numeric state.
// Prototype PS2 `object_allocate_type` / `object_copy_personality` are unknown
// attribution routes for the pub's cold owner, not its pending live physics.
pub(crate) fn constructor_profile(class: i32, state: u8) -> bool {
    matches!(state, 0 | 23)
        || class == 53 && state == 7
        || class == 215 && state == 51
        || class == 1052 && state == 96
        || matches!(class, 686 | 1060 | 1226) && state == 98
        // The acquired mini-shop state has its own source-owned two-list
        // payload. Cold construction does not acknowledge its live callback.
        || class == 1092 && state == 102
}
impl Template {
    fn load(resources: &SceneResources, class: i32) -> Result<Self, String> {
        let program = resources
            .classes
            .models
            .first_program(class)
            .ok_or("declared actor class absent")?
            .program
            .as_ref()
            .map_err(Clone::clone)?;
        let seed = Seed::from_program_for(
            program,
            Profile::Debug,
            crate::arithmetic::Precision::Double53,
        )?;
        if !constructor_profile(class, seed.storage.state())
            || (matches!(seed.storage.state(), 0 | 7 | 98) && seed.storage.data().is_some())
            || !seed.diagnostics.is_empty()
        {
            return Err("declared template has unsupported state data".into());
        }
        let specification = Arc::new(specification::Prepared::load_registered(resources, class)?);
        if !specification.needs.is_empty() {
            return Err(format!(
                "declared actor specification: {:?}",
                specification.needs
            ));
        }
        let state_resources = Arc::new(state_resources::Prepared::load(
            resources,
            class,
            Profile::Debug,
        )?);
        if !state_resources.needs().is_empty() {
            return Err(format!(
                "declared actor state resources: {:?}",
                state_resources.needs()
            ));
        }
        let fields = Fields::load(resources, class, &specification)?;
        Ok(Self {
            seed,
            bindings: resources.class_state_bindings_for(class, Profile::Debug)?,
            flags: DirectFlags::project(class, program),
            specification,
            resources: state_resources,
            fields,
        })
    }
    fn construct(
        &self,
        session: &mut Session,
        key: Key,
        source: &SourcePlacement,
        pitch_roll: Option<[f32; 2]>,
        writes: &[&giants_formats::mission::StateWriteKind],
    ) -> Result<Id, String> {
        if source.mission_word_174.is_some()
            && !(key.scope == Scope::Mission
                && ((self.seed.storage.state() == 98 && matches!(source.class, 1060 | 1226))
                    || (source.class == 1052 && self.seed.storage.state() == 96)))
        {
            return Err("declared actor word174 consumer is not implemented".into());
        }
        if matches!(self.seed.storage.state(), 7 | 51 | 98) && source.mission_values_f4.is_some() {
            return Err(
                "cold alert/building actor common F4 placement values remain unbound".into(),
            );
        }
        if source.direct_flags != self.flags {
            return Err("declared actor flags override is not constructed".into());
        }
        let mut fields = self.fields.placed(crate::collider_init::DeclaredPose {
            class: source.class as u32,
            position: source.position,
            yaw: source.yaw,
            pitch_roll,
        })?;
        let initial = crate::uncached_pose::Pose {
            position: fields.position,
            angles: fields.angles,
            scale: fields.scale,
        };
        fields.set_declared_scale(source.scale)?;
        if let Some(selector) = source.mission_selector {
            fields.action = u32::from(selector);
        }
        let input = Construction {
            class: source.class,
            seed: &self.seed,
            bindings: &self.bindings,
            flags: self.flags,
            specification: self.specification.clone(),
            state_resources: self.resources.clone(),
            fields,
        };
        let id = if key.scope == Scope::Mission {
            session.construct_mission_declaration_with_pose(key, input, writes, initial)
        } else {
            session.construct_declaration_with_state_writes(key, input, writes)
        }?;
        if let Some(value) = source.mission_word_174.filter(|_| source.class != 1052) {
            session.retain_barracks_word_174(key, id, value)?;
        }
        Ok(id)
    }
}

/// World declarations precede mission declarations in this subset. The global
/// native order, including dynamic actors, is not certified by that ordering.
pub fn construct_zero(plan: &Plan, session: &mut Session) -> Report {
    construct_states(plan, session, |state| state == 0, false)
}
pub fn construct_acquired(plan: &Plan, session: &mut Session) -> Report {
    construct_states(
        plan,
        session,
        |state| matches!(state, 0 | 7 | 23 | 51 | 96 | 98 | 102),
        true,
    )
}

fn construct_states(
    plan: &Plan,
    session: &mut Session,
    acquired: impl Fn(u8) -> bool,
    source_herds: bool,
) -> Report {
    let mut templates: BTreeMap<i32, Result<Template, String>> = BTreeMap::new();
    let mut herd = None;
    let mut markers = None;
    let mut report = Report::default();
    let world = plan.world_entries.iter().enumerate().map(|(index, e)| {
        (
            Key {
                scope: Scope::World,
                index,
            },
            e.class_input(),
            e.declaration.pitch_roll,
        )
    });
    let mission = plan.entries.iter().enumerate().map(|(index, e)| {
        (
            Key {
                scope: Scope::Mission,
                index,
            },
            e.source.as_ref().map_err(Clone::clone),
            e.source.as_ref().ok().and_then(|s| s.pitch_roll),
        )
    });
    for (key, source, pitch_roll) in world.chain(mission) {
        let herd_placement = (source_herds && key.scope == Scope::World)
            .then(|| &plan.world_entries[key.index].declaration)
            .filter(|p| matches!(p.object_type, 49 | 679));
        if herd_placement.is_none()
            && let Ok(s) = &source
            && let Ok(seed) = &s.state_seed
            && (!acquired(seed.storage.state())
                || !constructor_profile(s.class, seed.storage.state()))
        {
            report.other_states += 1;
            continue;
        }
        let class = source.as_ref().ok().map(|s| s.class);
        let source_offset = source.as_ref().ok().map(|s| s.source_offset);
        let result = (|| {
            if session.declaration(key).is_some() {
                return Err("actor declaration already constructed".into());
            }
            if let Some(placement) = herd_placement {
                return session.construct_source_declaration(key, |session| {
                    match placement.object_type {
                        49 => herd
                            .get_or_insert_with(|| {
                                crate::herd_generator::Factory::load(plan.resources())
                            })
                            .as_ref()
                            .map_err(Clone::clone)?
                            .place(session, placement),
                        679 => markers
                            .get_or_insert_with(|| {
                                crate::herd_markers::Factory::load(plan.resources())
                            })
                            .as_ref()
                            .map_err(Clone::clone)?
                            .place(session, placement),
                        _ => unreachable!("filtered herd placement"),
                    }
                });
            }
            let source = source?;
            // State payloads and writes are reconstructed in Debug below.
            // Historical projection diagnostics cannot decide their validity.
            for update in &plan.mission_object_results {
                if key.scope == Scope::Mission
                    && update.object == giants_formats::mission::ObjectRef::Placement(key.index)
                    && update.result.is_err()
                {
                    return Err("declared actor has unresolved mission writes".into());
                }
            }
            let writes: Vec<_> = plan
                .mission_state_writes()
                .iter()
                .filter(|w| {
                    key.scope == Scope::Mission
                        && w.object == giants_formats::mission::ObjectRef::Placement(key.index)
                })
                .map(|w| &w.kind)
                .collect();
            if source_herds && key.scope == Scope::Mission && source.class == 679 {
                if !writes.is_empty() {
                    return Err(
                        "mission marker state writes outside acquired header-only profile".into(),
                    );
                }
                return session.construct_source_declaration(key, |session| {
                    markers
                        .get_or_insert_with(|| crate::herd_markers::Factory::load(plan.resources()))
                        .as_ref()
                        .map_err(Clone::clone)?
                        .place_mission(
                            session,
                            &plan.entries[key.index].serialized,
                            source.mission_selector,
                            source.mission_word_174,
                            source.mission_values_f4,
                        )
                });
            }
            templates
                .entry(source.class)
                .or_insert_with(|| Template::load(plan.resources(), source.class))
                .as_ref()
                .map_err(Clone::clone)?
                .construct(session, key, source, pitch_roll, &writes)
        })();
        let result = result.and_then(|id| {
            let actor = session.get(id).unwrap();
            if actor.class == 1052
                || (matches!(actor.class, 73 | 230)
                    && actor
                        .construction_fields
                        .as_ref()
                        .is_some_and(|f| f.action == 1))
            {
                let (index, words) = match key.scope {
                    Scope::World => {
                        let source = &plan.world_entries[key.index].declaration;
                        (source.word_174, source.values_f4)
                    }
                    Scope::Mission => {
                        let source = plan.entries[key.index]
                            .source
                            .as_ref()
                            .map_err(Clone::clone)?;
                        (source.mission_word_174, source.mission_values_f4)
                    }
                };
                session.retain_ripper_path_declaration(key, id, index, words)?;
            }
            let marks = plan.mission_objective_flags(key.index);
            if key.scope == Scope::Mission && marks != 0 {
                session.mark_declaration_objective(key, id, marks)?;
            }
            Ok(id)
        });
        report.records.push(Record {
            key,
            source_offset,
            class,
            result,
        });
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires GIANTS_SHOP_ROOT; actual declared stock/owner lifecycle, not shop entry or a live callback"]
    fn installed_minishop_stock_has_one_declared_owner_and_fresh_session() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_SHOP_ROOT").unwrap());
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story2.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story2", 3).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let mut previous = Vec::new();
        for ticket in [741, 742] {
            let mut session = Session::new(ticket);
            for &id in &previous {
                assert!(session.get(id).is_none());
            }
            let report = construct_acquired(&plan, &mut session);
            let shops = report
                .records
                .iter()
                .filter(|r| r.class == Some(1092))
                .collect::<Vec<_>>();
            assert!(
                !shops.is_empty(),
                "the selected mission must actually declare a mini-shop"
            );
            previous.clear();
            for record in shops {
                let id = *record.result.as_ref().unwrap();
                let actor = session.get(id).unwrap();
                assert_eq!(session.declaration(record.key), Some(id));
                assert_eq!(actor.seed.storage.profile(), Profile::Debug);
                assert_eq!(actor.seed.storage.state(), 102);
                assert!(session.list(1).contains(&id));
                assert!(session.actor_world_tick(id).is_err());
                let data = actor.seed.storage.data().unwrap();
                let stock = crate::minishop::Stock::read(data, 102, Profile::Debug).unwrap();
                let source = match record.key.scope {
                    Scope::Mission => plan.entries[record.key.index].source.as_ref().unwrap(),
                    Scope::World => plan.world_entries[record.key.index].class_input().unwrap(),
                };
                let initial = source.state_seed.as_ref().unwrap().storage.data().unwrap();
                for (slots, base) in [(&stock.delphi, 0), (&stock.mecc, 164)] {
                    let count =
                        u32::from_le_bytes(initial[base..base + 4].try_into().unwrap()) as usize;
                    assert_eq!(slots.len(), count);
                    for (index, slot) in slots.iter().enumerate() {
                        assert_eq!(
                            slot.icon,
                            i32::from_le_bytes(
                                initial[base + 4 + index * 4..base + 8 + index * 4]
                                    .try_into()
                                    .unwrap()
                            )
                        );
                        assert_eq!(slot.cooldown_bits, 0);
                    }
                }
                assert_eq!(
                    actor.construction_fields.as_ref().unwrap().position,
                    source.position
                );
                previous.push(id);
            }
            let repeated = construct_acquired(&plan, &mut session);
            assert!(
                repeated
                    .records
                    .iter()
                    .filter(|r| r.class == Some(1092))
                    .all(|r| r.result.is_err())
            );
        }
    }
    #[test]
    #[ignore = "requires GIANTS_SHOP_ROOT; source-owned primary/stock/anchor components, not GUI or complete world ticks"]
    fn installed_minishop_primary_keeps_real_stock_and_reference_identity() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_SHOP_ROOT").unwrap());
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story2.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story2", 3).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let mut old = None;
        for ticket in [851, 852] {
            // The common adapter uses this combined clock, distinct from the
            // individually controlled primary/reference methods below.
            let mut normal = Session::new(ticket + 100);
            let normal_report = construct_acquired(&plan, &mut normal);
            let normal_id = *normal_report
                .records
                .iter()
                .find(|r| r.class == Some(1092))
                .unwrap()
                .result
                .as_ref()
                .unwrap();
            normal
                .prepare_minishop_primary(normal_id, &globals)
                .unwrap();
            assert!(
                normal
                    .advance_minishop_components(normal_id, 2, 1. / 120., &[])
                    .is_err()
            );
            for step in 1..=120 {
                normal
                    .advance_minishop_components(normal_id, step, 1. / 120., &[])
                    .unwrap();
                let current = normal.minishop_snapshot(normal_id).unwrap();
                assert_eq!(current.component_frame, step);
                assert!(current.anchor.into_iter().all(f32::is_finite));
                assert!(
                    normal
                        .advance_minishop_components(normal_id, step, 1. / 120., &[])
                        .is_err()
                );
            }
            assert!(normal.actor_world_tick(normal_id).is_err());
            let mut session = Session::new(ticket);
            if let Some(id) = old {
                assert!(session.minishop_snapshot(id).is_err());
            }
            let report = construct_acquired(&plan, &mut session);
            let record = report
                .records
                .iter()
                .find(|r| r.class == Some(1092))
                .unwrap();
            let id = *record.result.as_ref().unwrap();
            assert!(session.minishop_snapshot(id).is_err());
            let before = session
                .get(id)
                .unwrap()
                .seed
                .storage
                .data()
                .unwrap()
                .to_vec();
            session.prepare_minishop_primary(id, &globals).unwrap();
            assert!(session.prepare_minishop_primary(id, &globals).is_err());
            assert_eq!(
                session.get(id).unwrap().seed.storage.data().unwrap(),
                before
            );
            assert_eq!(
                session.get(id).unwrap().channels.unwrap()[0][1],
                1f32.to_bits()
            );
            let snapshot = session.minishop_snapshot(id).unwrap();
            assert_eq!(snapshot.owner, id);
            assert_eq!(snapshot.global_word, globals.words[0x10e0 / 4]);
            assert_eq!(snapshot.damage, 0.);
            assert!(snapshot.limit > snapshot.damage);
            assert!(snapshot.anchor.into_iter().all(f32::is_finite));
            assert!(session.actor_world_tick(id).is_err());
            let item = snapshot.stock.mecc.first().unwrap().icon;
            assert_eq!(
                session
                    .apply_minishop_use_notice(id, crate::minishop::Customer::Mecc, item, 2.)
                    .unwrap(),
                Some(0)
            );
            session.advance_minishop_primary(id, 1, 0.5).unwrap();
            assert_eq!(
                session.minishop_snapshot(id).unwrap().stock.mecc[0].cooldown_bits,
                1.5f32.to_bits()
            );
            assert!(session.advance_minishop_primary(id, 1, 0.5).is_err());
            assert!(session.advance_minishop_primary(id, 3, 0.5).is_err());
            session.advance_minishop_primary(id, 2, 2.).unwrap();
            assert_eq!(
                session.minishop_snapshot(id).unwrap().stock.mecc[0].cooldown_bits,
                (-0.5f32).to_bits()
            );
            session.advance_minishop_references(id, 1. / 120.).unwrap();
            for number in 3..123 {
                session
                    .advance_minishop_primary(id, number, 1. / 120.)
                    .unwrap();
                session.advance_minishop_references(id, 1. / 120.).unwrap();
                assert!(
                    session
                        .minishop_snapshot(id)
                        .unwrap()
                        .anchor
                        .into_iter()
                        .all(f32::is_finite)
                );
            }
            println!(
                "minishop_primary_owned ticket={ticket} anchor={:?} limit={} references={} slot1_events={} world_tick_acknowledged=false",
                snapshot.anchor,
                snapshot.limit,
                session
                    .specification(id)
                    .unwrap()
                    .metadata
                    .references
                    .names
                    .len(),
                session
                    .specification(id)
                    .unwrap()
                    .metadata
                    .events
                    .iter()
                    .filter(|t| t.slot == 1)
                    .map(|t| t.events.len())
                    .sum::<usize>()
            );
            old = Some(id);
        }
    }
    #[test]
    #[ignore = "requires GIANTS_BUILDING_ROOT; pub cold identity/resource/list ownership and retained live-pose refusal, not physics or rendered acceptance"]
    fn installed_pub_cold_owner_keeps_live_pose_and_callback_boundaries() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_BUILDING_ROOT").unwrap());
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story1.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story1", 0).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let world = packet.world_asset(&root).unwrap();
        let players = crate::declared_mesh_scene::prepare_players(&plan, &world.terrain);
        let projectiles = crate::declared_mesh_scene::prepare_projectiles(&plan, &world.terrain);
        let mut session = Session::new(421);
        let report = construct_acquired(&plan, &mut session);
        let pubs: Vec<_> = report
            .records
            .iter()
            .filter(|r| r.class == Some(53))
            .collect();
        assert!(
            !pubs.is_empty(),
            "the selected ordinary map must declare its pub"
        );
        for record in pubs {
            let id = *record.result.as_ref().unwrap();
            let actor = session.get(id).unwrap();
            let fields = actor.construction_fields.as_ref().unwrap();
            assert_eq!(session.declaration(record.key), Some(id));
            assert_eq!(actor.seed.storage.state(), 7);
            assert!(actor.seed.storage.data().is_none());
            assert!(session.specification(id).unwrap().needs.is_empty());
            assert!(session.state_resources(id).unwrap().needs().is_empty());
            assert_eq!(actor.channels, Some(fields.channels));
            assert!(session.list(1).contains(&id));
            assert!(session.actor_world_tick(id).is_err());
            let source = match record.key.scope {
                Scope::World => plan.world_entries[record.key.index].class_input().unwrap(),
                Scope::Mission => plan.entries[record.key.index].source.as_ref().unwrap(),
            };
            assert_eq!(fields.position, source.position);
            assert_eq!(fields.configuration[20], 7);
            assert_eq!(fields.configuration[12], 330_f32.to_bits());
            // Cold ownership must not relabel a stale initial shape as a live
            // pub collision, nor turn configured health into a shot callback.
            let key = (record.key.scope == Scope::World, record.key.index);
            assert!(!players.records.iter().any(|r| r.key == key));
            assert!(!projectiles.records.iter().any(|r| r.key == key));
        }
        let repeated = construct_acquired(&plan, &mut session);
        assert!(
            repeated
                .records
                .iter()
                .filter(|r| r.class == Some(53))
                .all(|r| r.result.is_err())
        );
    }
    #[test]
    #[ignore = "requires GIANTS_BUILDING_ROOT; The Wife cold actor identities/payloads/list ownership, not first primary/AI/audio/GPU readiness"]
    fn installed_wife_alert_actors_and_barracks_have_cold_owned_construction() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_BUILDING_ROOT").unwrap());
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story2.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story2", 1).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let mut session = Session::new(411);
        let report = construct_acquired(&plan, &mut session);
        let records = report
            .records
            .iter()
            .filter(|r| matches!(r.class, Some(215 | 1060 | 1226)))
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 8);
        assert_eq!(records.iter().filter(|r| r.class == Some(215)).count(), 6);
        for record in records {
            let id = record
                .result
                .as_ref()
                .unwrap_or_else(|e| panic!("{:?}: {e}", record.key));
            let actor = session.get(*id).unwrap();
            let fields = actor.construction_fields.as_ref().unwrap();
            let source = plan.entries[record.key.index].source.as_ref().unwrap();
            assert_eq!(record.key.scope, Scope::Mission);
            assert_eq!(fields.position, source.position);
            assert_eq!(
                fields.action,
                u32::from(source.mission_selector.unwrap_or(0))
            );
            assert!(session.list(1).contains(id));
            assert!(session.actor_world_tick(*id).is_err());
            match actor.class {
                215 => {
                    assert_eq!(actor.seed.storage.state(), 51);
                    let data = actor.seed.storage.data().unwrap();
                    assert_eq!(data.len(), 576);
                    assert!(data.iter().all(|b| *b == 0));
                }
                1060 | 1226 => {
                    assert_eq!(actor.seed.storage.state(), 98);
                    assert!(actor.seed.storage.data().is_none());
                }
                _ => unreachable!(),
            }
        }
        // Supplied alert requests over the actual constructed nonempty list.
        // These identities are test targets, not a fabricated player binding.
        let list = session.list(1);
        let rippers: Vec<_> = list
            .iter()
            .copied()
            .filter(|id| session.get(*id).unwrap().seed.storage.state() == 23)
            .collect();
        let team: Vec<_> = list
            .iter()
            .copied()
            .filter(|id| session.get(*id).unwrap().class == 215)
            .collect();
        let building = list
            .iter()
            .copied()
            .find(|id| session.get(*id).unwrap().class == 1060)
            .unwrap();
        assert_eq!(team.len(), 6);
        assert!(rippers.len() >= 2);
        let (first, second) = (rippers[0], rippers[1]);
        session
            .alert_team_from_building(building, 100_000., first)
            .unwrap();
        session
            .alert_rippers_from_building(building, 100_000., first)
            .unwrap();
        for id in team.iter().chain(&rippers) {
            assert_eq!(session.building_alert_target(*id).unwrap(), Some(first));
        }
        session
            .alert_team_from_building(building, 100_000., second)
            .unwrap();
        session
            .alert_rippers_from_building(building, 100_000., second)
            .unwrap();
        for id in &team {
            assert_eq!(session.building_alert_target(*id).unwrap(), Some(second));
            let actor = session.get(*id).unwrap();
            assert_eq!(
                actor.construction_fields.as_ref().unwrap().control_flags & 0x21,
                0x21
            );
            assert_eq!(actor.seed.storage.data().unwrap()[4..8], [0; 4]);
            assert!(session.actor_world_tick(*id).is_err());
        }
        for id in &rippers {
            assert_eq!(session.building_alert_target(*id).unwrap(), Some(first));
            assert!(session.state23_combat(*id).is_none());
            assert_eq!(
                session.get(*id).unwrap().seed.storage.data().unwrap()[12..16],
                [0; 4]
            );
        }
        assert_eq!(session.list(1), list);
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let stock = crate::building_barracks::InitialParameters::load(&globals).unwrap();
        let mut requested = Vec::new();
        for owner in list
            .iter()
            .copied()
            .filter(|id| matches!(session.get(*id).unwrap().class, 1060 | 1226))
            .collect::<Vec<_>>()
        {
            assert!(
                !session
                    .initialize_barracks(owner, stock, true, &mut |id, cue| {
                        requested.push((id, cue));
                        Ok(())
                    })
                    .unwrap()
            );
            assert!(session.barracks_state(owner).is_err());
            assert!(
                session
                    .initialize_barracks(owner, stock, false, &mut |id, cue| {
                        requested.push((id, cue));
                        Ok(())
                    })
                    .unwrap()
            );
            let state = session.barracks_state(owner).unwrap();
            let actor = session.get(owner).unwrap();
            let expected = if actor.class == 1060 {
                (0, stock.mini, 0x6bf)
            } else {
                (4, 12, 0x4db)
            };
            assert_eq!(
                (state.selector, state.remaining, requested.last().unwrap().1),
                expected
            );
            assert_eq!((state.phase, state.damage), (1, 0.));
            assert_eq!(actor.channels.unwrap()[0][1], 1_f32.to_bits());
            assert_eq!(actor.channels.unwrap()[0][8], 0x184);
            assert!(session.actor_world_tick(owner).is_err());
            assert!(
                session
                    .initialize_barracks(owner, stock, false, &mut |_, _| Err(
                        "must not replay".into()
                    ))
                    .is_err()
            );
        }
        assert_eq!(requested.len(), 2);
    }
}
