//! Initial admitted state0 surfaces. Their acquired PC descriptor has no shot
//! callback; the dispatcher leaves the actor unchanged. Prototype PS2 `hurt_object` is an
//! unknown navigation route, not an attributed callback or imported layout.
//! Observation never enables collisions, changes geometry or supplies health.
use giants_game::{
    actor_fields::Fields, declared_mesh_scene::Prepared, instances::Plan,
    mecc_collision_candidates::Object,
};
use std::collections::BTreeMap;

struct Surface {
    enemy: Option<((bool, usize), Fields)>,
    enemy_hits: u64,
    class: i32,
    state: u32,
    fields: Object,
    triangles: Vec<[[f32; 3]; 3]>,
    player: Option<(Vec<u32>, Vec<u32>)>,
    position: [f32; 3],
    configured_health: u32,
    contacts: u64,
    hits: u32,
    serial: Option<u32>,
}
pub(super) struct Surfaces(BTreeMap<u32, Surface>);

fn object_words(o: &Object) -> Vec<u32> {
    [
        o.id,
        o.object_flags,
        o.collision_flags,
        u32::from(o.has_model),
        o.parent,
    ]
    .into_iter()
    .chain(
        o.bounds
            .min
            .into_iter()
            .chain(o.bounds.max)
            .map(f32::to_bits),
    )
    .collect()
}
fn triangle_words(triangles: &[[[f32; 3]; 3]]) -> Vec<u32> {
    triangles
        .iter()
        .flatten()
        .flatten()
        .copied()
        .map(f32::to_bits)
        .collect()
}
fn player_words(o: &giants_game::player_world_collision::Object) -> Vec<u32> {
    std::iter::once(o.response_flags)
        .chain(o.triangles.iter().flat_map(|t| {
            [t.part, t.ordinal]
                .into_iter()
                .chain(t.vertices.into_iter().flatten().map(f32::to_bits))
        }))
        .collect()
}
impl Surfaces {
    fn enemy_surface(&self, key: (bool, usize)) -> Result<Option<&Surface>, String> {
        let mut matches = self
            .0
            .values()
            .filter(|s| s.enemy.as_ref().is_some_and(|(k, _)| *k == key));
        let Some(surface) = matches.next() else {
            return Ok(None);
        };
        if matches.next().is_some() || surface.state != 0 {
            return Err("state0 impact identity is ambiguous or has another descriptor".into());
        }
        Ok(Some(surface))
    }
    pub(super) fn enemy_target(
        &self,
        key: (bool, usize),
    ) -> Result<Option<giants_game::enemy_projectile::DeclaredTarget>, String> {
        Ok(self
            .enemy_surface(key)?
            .map(|s| giants_game::enemy_projectile::DeclaredTarget {
                fields: s.enemy.as_ref().unwrap().1.clone(),
                health: None,
            }))
    }
    pub(super) fn note_enemy_hit(
        &mut self,
        ticket: u64,
        request: giants_game::enemy_projectile::DeclaredImpact,
    ) -> Result<bool, String> {
        if self.enemy_surface(request.target)?.is_none() {
            return Ok(false);
        }
        let surface = self
            .0
            .values_mut()
            .find(|s| s.enemy.as_ref().is_some_and(|(k, _)| *k == request.target))
            .unwrap();
        // The acquired state0 descriptor has no shot callback. The common
        // dispatcher still marks a positive state6 source after that dispatch.
        // Record this actual request without a health store, FX or pistol serial.
        surface.enemy_hits += 1;
        println!(
            "mission_no_shot_enemy_contact ticket={ticket} source={:?} target={:?} class={} state=0 count={} descriptor_callback_absent=true health_changed=false geometry_changed=false",
            request.source, request.target, surface.class, surface.enemy_hits
        );
        Ok(true)
    }
    pub(super) fn prepare(plan: &Plan, player: &Prepared, projectile: &Prepared) -> Self {
        let source = plan.resources();
        let mut surfaces = BTreeMap::new();
        for (record, object) in projectile.records.iter().zip(&projectile.objects) {
            if record.instance.state != 0 {
                continue;
            }
            let fields = (|| {
                let spec =
                    giants_game::specification::Prepared::load_registered(source, record.class)?;
                Fields::load(source, record.class, &spec)
            })();
            let mut fields = match fields {
                Ok(fields) => fields,
                Err(reason) => {
                    println!(
                        "mission_building_no_shot_need class={} reason={reason:?}",
                        record.class
                    );
                    continue;
                }
            };
            fields.position = record.instance.fields.current;
            fields.current = record.instance.fields.current;
            fields.previous = record.instance.fields.previous;
            fields.angles = record.instance.fields.angles;
            fields.scale = record.instance.fields.scale;
            fields.object_flags = record.instance.fields.object_flags;
            fields.response_flags = record.instance.fields.response_flags;
            fields.configuration[14] = record.instance.fields.collision_flags;
            let physical = player
                .player_objects
                .iter()
                .find(|p| p.fields.id == object.fields.id);
            surfaces.insert(
                object.fields.id,
                Surface {
                    enemy: Some((record.key, fields.clone())),
                    enemy_hits: 0,
                    class: record.class,
                    state: 0,
                    fields: object.fields,
                    triangles: object.triangles.clone(),
                    player: physical.map(|p| (object_words(&p.fields), player_words(p))),
                    position: record.instance.fields.current,
                    configured_health: fields.configuration[12],
                    contacts: 0,
                    hits: 0,
                    serial: None,
                },
            );
        }
        println!(
            "mission_building_no_shot_prepared surfaces={} source_state=0 health_is_damage_policy=false",
            surfaces.len()
        );
        Self(surfaces)
    }
    pub(super) fn physical(&self, id: u32) -> bool {
        self.0.get(&id).is_some_and(|s| s.player.is_some())
    }
    pub(super) fn publish_pub(&mut self, frame: &super::ordinary::Frame) {
        let p = &frame.player;
        let surface = self.0.entry(p.fields.id).or_insert_with(|| Surface {
            enemy: None,
            enemy_hits: 0,
            class: 53,
            state: 7,
            fields: p.fields,
            triangles: vec![],
            player: None,
            position: frame.pose.position,
            configured_health: frame.configured_health,
            contacts: 0,
            hits: 0,
            serial: None,
        });
        // A live pub is a distinct state7 owner, outside this state0 proof.
        surface.enemy = None;
        surface.fields = p.fields;
        surface.triangles = p.triangles.iter().map(|t| t.vertices).collect();
        surface.player = Some((object_words(&p.fields), player_words(p)));
        surface.position = frame.pose.position;
    }
    pub(super) fn contacts(&self, id: u32) -> u64 {
        self.0.get(&id).map_or(0, |s| s.contacts)
    }
    pub(super) fn hits(&self, id: u32) -> u32 {
        self.0.get(&id).map_or(0, |s| s.hits)
    }
    pub(super) fn note_contact(&mut self, id: u32, support: bool) {
        if let Some(s) = self.0.get_mut(&id) {
            s.contacts += 1;
            if s.contacts == 1 {
                println!(
                    "mission_building_player_contact object={id} class={} actual_narrow_phase=true source_no_shot=true kind={}",
                    s.class,
                    if support { "floor-support" } else { "blocking" }
                );
            }
        }
    }
    pub(super) fn note_hit(
        &mut self,
        ticket: u64,
        hit: &giants_game::mecc_pistol::WorldHit,
    ) -> bool {
        let Some(s) = self.0.get_mut(&hit.object) else {
            return false;
        };
        if s.serial != Some(hit.serial) {
            s.serial = Some(hit.serial);
            s.hits += 1;
            println!(
                "mission_building_no_shot_hit ticket={ticket} object={} class={} serial={} hits={} source_state={} callback_present=false configured_health_bits={} damage_store=false geometry_update=false source_retirement=false",
                hit.object, s.class, hit.serial, s.hits, s.state, s.configured_health
            );
        }
        true
    }
    pub(super) fn target(
        &self,
        position: [f32; 3],
        selected: Option<u32>,
    ) -> Option<(u32, [f32; 3])> {
        let selected_class = std::env::var("GIANTS_MISSION_BUILDING_CLASS")
            .ok()
            .and_then(|s| s.parse::<i32>().ok());
        let (&id, s) = if let Some(id) = selected {
            self.0.get_key_value(&id)?
        } else {
            self.0
                .iter()
                .filter(|(_, s)| selected_class.is_none_or(|c| c == s.class))
                .min_by(|(_, a), (_, b)| {
                    let d = |s: &Surface| {
                        (s.position[0] - position[0]).hypot(s.position[1] - position[1])
                    };
                    d(a).total_cmp(&d(b))
                })?
        };
        let point = s
            .triangles
            .iter()
            .map(|t| {
                std::array::from_fn::<_, 3, _>(|i| {
                    ((f64::from(t[0][i]) + f64::from(t[1][i])) + f64::from(t[2][i])) as f32 / 3.
                })
            })
            .max_by(|a, b| a[2].total_cmp(&b[2]))?;
        Some((id, point))
    }
    pub(super) fn verify(
        &self,
        id: u32,
        players: &[giants_game::player_world_collision::Object],
        projectiles: &[giants_game::projectile_world::Object],
    ) -> Result<(), String> {
        let s = self.0.get(&id).ok_or("no-shot source surface absent")?;
        let p = projectiles
            .iter()
            .find(|p| p.id == id)
            .ok_or("no-shot projectile identity absent")?;
        if p.active != s.fields.object_flags
            || p.parent != s.fields.parent
            || p.personality != s.fields.collision_flags
            || p.mesh.id != id
            || p.bounds.min.map(f32::to_bits) != s.fields.bounds.min.map(f32::to_bits)
            || p.bounds.max.map(f32::to_bits) != s.fields.bounds.max.map(f32::to_bits)
            || p.mesh.static_world_triangles().map(triangle_words)
                != Some(triangle_words(&s.triangles))
        {
            return Err("no-shot projectile geometry or admission changed".into());
        }
        if let Some((fields, triangles)) = &s.player {
            let player = players
                .iter()
                .find(|p| p.fields.id == id)
                .ok_or("no-shot player identity absent")?;
            if &object_words(&player.fields) != fields || &player_words(player) != triangles {
                return Err("no-shot player geometry or admission changed".into());
            }
        } else if players.iter().any(|p| p.fields.id == id) {
            return Err("no-shot surface gained an unowned player mesh".into());
        }
        if s.hits < 3 {
            return Err("no-shot probe needs three actual distinct projectile hits".into());
        }
        Ok(())
    }
}
