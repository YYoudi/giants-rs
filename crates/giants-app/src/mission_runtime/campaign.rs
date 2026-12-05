//! Owned ordinary Bevy mission objectives. This owner uses acquired PC
//! predicates and source records. Its completion boolean is transport state,
//! never a native combat flag. The separate process guard owner invalidates
//! knowledge when an unported completion/precheck writer is actually requested.
use giants_game::{
    mission_notice, mission_objectives,
    resident_states::{Id, Session},
};

pub(super) struct State {
    pub program: mission_objectives::Program,
    pub progress: mission_notice::State,
    pub completed: bool,
    pub queued: bool,
    /// Only actual predicate consumption grants this receipt. Later witnessed
    /// core retirement may retain it; mere disappearance never supplies credit.
    consumed_deaths: std::collections::BTreeMap<giants_game::declared_residents::Key, Id>,
    notice_catalog: Option<(std::path::PathBuf, String, giants_formats::gtext::Catalog)>,
}
impl State {
    pub fn prepare(
        packet: &giants_game::mission_loading::PreparedMission,
        plan: &giants_game::instances::Plan,
    ) -> Result<Self, String> {
        let loaded = mission_notice::Loaded::from_parsed(packet)?;
        let program = mission_objectives::Program::prepare(packet, plan)?;
        if loaded.scenario != program.scenario_index
            || loaded.required != program.required
            || loaded.prefix != program.prefix
        {
            return Err("objective program differs from its parsed counter owner".into());
        }
        Ok(Self {
            program,
            progress: mission_notice::State {
                counter: loaded.counter,
                ..Default::default()
            },
            completed: false,
            queued: false,
            consumed_deaths: Default::default(),
            notice_catalog: None,
        })
    }
    /// Maps without a Vimp collection component still own their ordinary
    /// objective predicates and real localized notice catalog.
    pub fn advance_without_collection(
        &mut self,
        session: &mut Session,
        player: Id,
        root: &std::path::Path,
        language: &str,
        now: f32,
    ) -> Result<(), String> {
        if self
            .notice_catalog
            .as_ref()
            .is_some_and(|(previous, locale, _)| previous != root || locale != language)
        {
            return Err("objective notice resources changed within the live mission".into());
        }
        if self.notice_catalog.is_none() {
            let catalog = giants_formats::gtext::Catalog::parse(
                &std::fs::read(root.join("Bin").join(format!("GText{language}.bin")))
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            self.notice_catalog = Some((root.to_owned(), language.to_owned(), catalog));
        }
        // Move the immutable catalog out during the mutable predicate step;
        // restore it even if a reached notice or live-owner check fails.
        let resources = self.notice_catalog.take().unwrap();
        let result = self.advance(session, player, &resources.2, now);
        self.notice_catalog = Some(resources);
        result
    }
    pub fn advance(
        &mut self,
        session: &mut Session,
        player: Id,
        catalog: &giants_formats::gtext::Catalog,
        now: f32,
    ) -> Result<(), String> {
        if self.completed {
            return Ok(());
        }
        let actor = session.get(player).ok_or("objective player absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("objective player fields absent")?;
        let input = mission_objectives::Player {
            state: actor.seed.storage.state(),
            position: fields.position,
            resource: session.mecc_meat(player)?,
        };
        let context = mission_notice::Context {
            prefix: &self.program.prefix,
            gates: mission_notice::Gates {
                suppress: [0; 3],
                time: 0.,
            },
        };
        for (key, target) in &mut self.program.targets {
            if let Some(request) = mission_objectives::proximity(
                target,
                Some(input),
                self.program.quota.unwrap_or(0),
                &mut self.progress,
                context,
            )? {
                session.post_mission_lookup(&request, catalog, now)?;
                println!(
                    "mission_objective_proximity ticket={} placement={} counter={} required={} carried={} source_predicate=true",
                    player.ticket(),
                    key.index,
                    self.progress.counter,
                    self.program.required,
                    input.resource
                );
            }
        }
        for (key, definition) in &mut self.program.passive_targets {
            let owner = session
                .declaration(*key)
                .ok_or("objective current proximity owner absent")?;
            if let Some(request) = session.check_passive_mission_proximity(
                owner,
                definition,
                input,
                &mut self.progress,
                context,
            )? {
                session.post_mission_lookup(&request, catalog, now)?;
                println!(
                    "mission_objective_proximity ticket={} placement={} counter={} required={} canonical_owner=true source_predicate=true",
                    player.ticket(),
                    key.index,
                    self.progress.counter,
                    self.program.required
                );
            }
        }
        for key in &self.program.death_targets {
            if let Some(previous) = self.consumed_deaths.get(key) {
                let live = session.declaration(*key) == Some(*previous)
                    && session.get(*previous).is_some();
                let retired = session.retired_declaration(*key) == Some(*previous);
                if !live && !retired {
                    return Err(
                        "consumed objective owner lost without matching retirement history".into(),
                    );
                }
                if session
                    .get(*previous)
                    .and_then(|a| a.construction_fields.as_ref())
                    .is_some_and(|f| f.response_flags & 15 != 0)
                {
                    return Err(
                        "consumed objective mark was rearmed without its source producer".into(),
                    );
                }
                continue;
            }
            let owner = session
                .declaration(*key)
                .ok_or("objective live death owner absent; disappearance is not credit")?;
            if let Some(request) =
                session.check_declared_mission_death(owner, &mut self.progress, context)?
            {
                self.consumed_deaths.insert(*key, owner);
                session.post_mission_lookup(&request, catalog, now)?;
                println!(
                    "mission_objective_death ticket={} placement={} counter={} required={} canonical_owner=true source_predicate=true",
                    player.ticket(),
                    key.index,
                    self.progress.counter,
                    self.program.required
                );
            }
        }
        if self.progress.counter as i32 >= self.program.required {
            self.completed = true;
            println!(
                "mission_objectives_completed ticket={} scenario={} counter={} required={} source_producers=true transition_pending=true",
                player.ticket(),
                self.program.scenario_index,
                self.progress.counter,
                self.program.required
            );
        }
        Ok(())
    }
}
