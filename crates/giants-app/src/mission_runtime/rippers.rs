//! Declared Ripper component owners for ordinary missions. Construction/binding
//! alone acknowledges no AI, current pose, combat or rendered availability.
use giants_game::{
    declared_residents::{Key, Report, Scope},
    instances::Plan,
    resident_states::{Id, Session},
};
pub(super) mod combat;
mod contacts;
mod death;
pub(in crate::mission_runtime) use death::WorldFrame as DeathWorldFrame;
mod draw;
mod health;
mod hurt;
mod kabuto;
pub(super) use hurt::Hit as PistolHit;
mod impacts;
pub(super) mod live;
mod projectiles;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Declaration {
    key: Key,
    class: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Owner {
    declaration: Declaration,
    id: Id,
}
pub(super) struct State {
    expected: Vec<Declaration>,
    bound: Option<(u64, Vec<Owner>)>,
    preparation: Option<Result<(), String>>,
    globals: giants_formats::global_data::GlobalData,
    image: std::sync::Arc<giants_formats::effect_image::Image>,
    contexts: Option<giants_game::attached_effect_context::Pool<Id>>,
    effects: Option<impacts::Effects>,
    driver: live::Driver,
    geometry: draw::Geometry,
    sounds: Vec<crate::mission_audio::Event>,
    blood: giants_game::blood_particles::Pool,
    last_pistol_hit: Option<(Id, u32, u64)>,
    last_unsupported_lethal: Option<(Id, u32, u64)>,
    health_factory: Result<giants_game::ripper_health_drop::Factory, String>,
    health_definition: Result<giants_game::ripper_health_drop::PickupDefinition, String>,
    notice_catalog: Result<giants_formats::gtext::Catalog, String>,
    health: health::Items,
    death_effects: Vec<death::Effect>,
    last_death: Option<(Id, u32, u64)>,
    marker_factory: giants_game::primary_surface_marker::Factory<'static>,
    projectile_factory: giants_game::primary_enemy_fire::Factory<'static>,
    controlled_contact_resources: Option<giants_game::controlled_mecc_contacts::Resources>,
    controlled_contact: Option<giants_game::controlled_mecc_contacts::Snapshot>,
    projectile_scene: Option<(
        u64,
        giants_game::enemy_projectile_scene::Registry,
        Result<Vec<giants_game::actor_contacts::Snapshot>, String>,
    )>,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) struct View {
    pub class73: usize,
    pub class230: usize,
}
impl State {
    pub(super) fn variant_attack_range_for_probe(&self) -> Result<f32, String> {
        self.globals.scalar(0x118).map_err(|e| e.to_string())
    }
    /// Nearest live dropped health item, and the first collection if any.
    pub(in crate::mission_runtime) fn health_for_probe(
        &self,
        session: &Session,
        from: [f32; 3],
    ) -> (
        Option<(Id, [f32; 3])>,
        Option<(giants_game::resident_states::Id, u64)>,
    ) {
        let item = session
            .list(0)
            .into_iter()
            .filter(|&id| session.ripper_health_drop(id).is_some())
            .filter_map(|id| {
                let fields = session.get(id)?.construction_fields.as_ref()?;
                (fields.object_flags & 0x8000 == 0).then(|| (id, fields.position))
            })
            .min_by(|a, b| {
                (a.1[0] - from[0])
                    .hypot(a.1[1] - from[1])
                    .total_cmp(&(b.1[0] - from[0]).hypot(b.1[1] - from[1]))
            });
        (item, self.health.collected)
    }
    pub(super) fn player_contact_for_probe(
        &self,
    ) -> Option<&giants_game::controlled_mecc_contacts::Snapshot> {
        self.controlled_contact.as_ref()
    }
    pub(in crate::mission_runtime) fn retain_sounds(
        &mut self,
        events: Vec<crate::mission_audio::Event>,
    ) {
        self.sounds.extend(events);
    }
    pub(in crate::mission_runtime) fn controlled_death_delay(&self) -> Result<f32, String> {
        self.globals.scalar(0x8f4).map_err(|e| e.to_string())
    }
    pub(super) fn prepare(root: &std::path::Path, plan: &Plan) -> Result<Option<Self>, String> {
        let mut expected = Vec::new();
        for (index, entry) in plan.world_entries.iter().enumerate() {
            if matches!(entry.declaration.object_type, 73 | 230) {
                let source = entry.class_input()?;
                expected.push(Declaration {
                    key: Key {
                        scope: Scope::World,
                        index,
                    },
                    class: source.class,
                });
            }
        }
        for (index, entry) in plan.entries.iter().enumerate() {
            if matches!(entry.serialized.object_type, 73 | 230) {
                let source = entry.source.as_ref().map_err(Clone::clone)?;
                expected.push(Declaration {
                    key: Key {
                        scope: Scope::Mission,
                        index,
                    },
                    class: source.class,
                });
            }
        }
        if expected.is_empty() {
            return Ok(None);
        }
        if expected.iter().any(|d| !matches!(d.class, 73 | 230)) {
            return Err("Ripper declaration resolves to a different source class".into());
        }
        let globals = giants_formats::global_data::parse(
            &std::fs::read(root.join("Bin/GData.gbn")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let models = &plan.resources().classes.models;
        let mut image: Option<&giants_formats::effect_image::Image> = None;
        for class in expected
            .iter()
            .map(|d| d.class)
            .collect::<std::collections::BTreeSet<_>>()
        {
            let selected = models
                .first_selection(class)
                .ok_or("Ripper class selection absent")?
                .as_ref()
                .map_err(Clone::clone)?;
            let definition = models
                .specs
                .get(&selected.spec_id)
                .and_then(|s| s.first())
                .ok_or("Ripper specification absent")?;
            let captured = models.specification_effects(definition)?;
            if image.is_some_and(|prior| !std::ptr::eq(prior, captured)) {
                return Err("Ripper classes have different captured effect images".into());
            }
            image = Some(captured);
        }
        let blood = giants_game::blood_particles::Pool::new(
            giants_game::blood_particles::Configuration::from_globals(&globals)?,
        )?;
        let health_factory =
            giants_game::ripper_health_drop::Factory::load(plan.resources(), &globals);
        Ok(Some(Self {
            expected,
            bound: None,
            preparation: None,
            globals,
            image: std::sync::Arc::new(image.unwrap().clone()),
            contexts: None,
            effects: None,
            driver: Default::default(),
            geometry: Default::default(),
            sounds: vec![],
            blood,
            last_pistol_hit: None,
            last_unsupported_lethal: None,
            health_factory,
            health_definition: giants_formats::weapons::parse_with_profile(
                &std::fs::read(root.join("Bin/weapondefs.bin")).map_err(|e| e.to_string())?,
                giants_formats::weapons::Profile::Debug,
            )
            .map_err(|e| e.to_string())
            .and_then(|catalog| giants_game::ripper_health_drop::PickupDefinition::load(&catalog)),
            notice_catalog: std::fs::read(root.join("Bin/GTextEnglish.bin"))
                .map_err(|e| e.to_string())
                .and_then(|data| {
                    giants_formats::gtext::Catalog::parse(&data).map_err(|e| e.to_string())
                }),
            health: Default::default(),
            death_effects: vec![],
            last_death: None,
            controlled_contact_resources: None,
            controlled_contact: None,
            projectile_scene: None,
            projectile_factory: giants_game::primary_enemy_fire::Factory::shared(
                plan.resources().clone(),
            ),
            marker_factory: giants_game::primary_surface_marker::Factory::shared(
                plan.resources().clone(),
            ),
        }))
    }
    /// Prepare the real terrain/geometry and cold motion owners before a frame
    /// starts. This advances no history, primary, animation or clock, and does
    /// not acknowledge an active NPC or a completed renderable pose.
    pub(super) fn initialize(
        &mut self,
        session: &mut Session,
        ticket: u64,
        plan: &Plan,
        world: &giants_game::WorldAsset,
    ) -> Result<(), String> {
        self.view(session, ticket)?;
        if self.preparation.is_some() {
            return Err(
                "Ripper resource initialization already attempted; fresh entry required".into(),
            );
        }
        let result: Result<(), String> = (|| {
            let resources = plan.resources();
            self.effects = Some(impacts::Effects::load(ticket, plan, world)?);
            let terrain = giants_game::terrain_queries::StaticTerrainQuery::new(
                &world.terrain,
                1. / world.terrain.spacing,
                giants_game::arithmetic::Precision::Double53,
            )?;
            for owner in &self.bound.as_ref().unwrap().1 {
                session.prepare_actor_affine(owner.id)?;
                session.prepare_actor_environment(owner.id, resources, &terrain)?;
                session.prepare_actor_finalization(owner.id)?;
                session.prepare_actor_motion(owner.id)?;
                if session
                    .get(owner.id)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .action
                    == 1
                    && let Err(error) = session.prepare_ripper_source_path(owner.id, plan)
                {
                    eprintln!(
                        "mission_ripper_path_refused ticket={ticket} owner={:?} error={error} frame_acknowledged=false",
                        owner.id
                    );
                    self.driver.quarantine_actor(owner.id, 0, error);
                }
            }
            Ok(())
        })();
        // A late error may already have prepared preceding owners. Keep that
        // state, report failure and prohibit whole-component replay.
        self.preparation = Some(result.clone());
        if result.is_ok() {
            self.contexts = Some(giants_game::attached_effect_context::Pool::new(
                ticket,
                Some(self.image.clone()),
            ));
        }
        result
    }
    fn check(session: &Session, ticket: u64, owner: Owner) -> Result<(), String> {
        let actor = session
            .get(owner.id)
            .ok_or("Ripper declaration owner absent or foreign")?;
        if owner.id.ticket() != ticket
            || session.declaration(owner.declaration.key) != Some(owner.id)
            || actor.class != owner.declaration.class
            || actor.seed.storage.profile() != giants_game::state_storage::Profile::Debug
            || actor.seed.storage.state() != 23
            || actor
                .seed
                .storage
                .data()
                .is_none_or(|data| data.len() != 88)
            || actor
                .construction_fields
                .as_ref()
                .is_none_or(|f| f.class != owner.declaration.class)
            || session
                .specification(owner.id)
                .is_none_or(|s| s.class != owner.declaration.class || !s.needs.is_empty())
            || session
                .state_resources(owner.id)
                .is_none_or(|s| !s.needs().is_empty())
        {
            return Err("Ripper binding differs from the canonical declared constructor".into());
        }
        Ok(())
    }
    pub(super) fn bind(
        &mut self,
        ticket: u64,
        report: &Report,
        session: &Session,
    ) -> Result<View, String> {
        if self.bound.is_some() {
            return Err(
                "Ripper component already bound; re-entry requires fresh preparation".into(),
            );
        }
        let owners = self
            .expected
            .iter()
            .map(|&declaration| {
                let mut records = report.records.iter().filter(|r| r.key == declaration.key);
                let record = records
                    .next()
                    .ok_or("Ripper declaration construction missing")?;
                if records.next().is_some() || record.class != Some(declaration.class) {
                    return Err("Ripper construction report identity is ambiguous".into());
                }
                let owner = Owner {
                    declaration,
                    id: *record.result.as_ref().map_err(Clone::clone)?,
                };
                Self::check(session, ticket, owner)?;
                Ok(owner)
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.bound = Some((ticket, owners));
        self.view(session, ticket)
    }
    pub(super) fn view(&self, session: &Session, ticket: u64) -> Result<View, String> {
        let (bound_ticket, owners) = self.bound.as_ref().ok_or("Ripper declarations not bound")?;
        if *bound_ticket != ticket {
            return Err("Ripper component ticket differs".into());
        }
        for &owner in owners {
            if self.driver.retired.contains(&owner.id) {
                if session.get(owner.id).is_some()
                    || session.declaration(owner.declaration.key).is_some()
                    || session.retired_declaration(owner.declaration.key) != Some(owner.id)
                {
                    return Err("retired Ripper declaration lost its historical identity".into());
                }
            } else {
                Self::check(session, ticket, owner)?;
            }
        }
        Ok(View {
            class73: owners
                .iter()
                .filter(|o| o.declaration.class == 73 && !self.driver.retired.contains(&o.id))
                .count(),
            class230: owners
                .iter()
                .filter(|o| o.declaration.class == 230 && !self.driver.retired.contains(&o.id))
                .count(),
        })
    }
}

#[cfg(test)]
mod tests;
