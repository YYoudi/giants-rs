//! Source-owned class1052 static curves for Ripper action1. Cold declaration
//! ownership and curve construction do not acknowledge an actor/world frame.
//! Prototype PS2 `marker_create_path` / `ripper_spline_move` are navigation
//! candidates only; PC debug-1.1 0x0047a730/0x0047b100/0x004d61f0 stay distinct.
use super::*;
use crate::{
    declared_residents::{Key, Scope},
    ripper_path_curve::{Curve, Point},
};

#[derive(Clone, Debug)]
pub(super) struct Declaration {
    index: u32,
    words: [u32; 3],
}
#[derive(Clone, Debug)]
pub(super) struct Resource {
    pub root: Id,
    pub speed: f32,
    pub curve: Curve,
    pub members: Vec<Id>,
}
#[derive(Clone, Debug)]
pub struct SourcePath {
    pub root: Id,
    pub speed: f32,
    pub period_ticks: i32,
    pub members: Vec<Id>,
}
impl Session {
    /// Resource inspection only: this says nothing about a primary callback,
    /// motion, animation, frame completion or ordinary gameplay availability.
    pub fn ripper_source_path(&self, id: Id) -> Result<SourcePath, String> {
        let resource = self
            .get(id)
            .and_then(|a| a.ripper_path.as_ref())
            .ok_or("source path is not owned by this actor")?;
        Ok(SourcePath {
            root: resource.root,
            speed: resource.speed,
            period_ticks: resource.curve.period_ticks(),
            members: resource.members.clone(),
        })
    }
    pub(crate) fn retain_ripper_path_declaration(
        &mut self,
        key: Key,
        id: Id,
        index: Option<u32>,
        words: Option<[u32; 3]>,
    ) -> Result<(), String> {
        if self.declaration(key) != Some(id) {
            return Err("path header requires its actual source declaration".into());
        }
        let actor = self
            .residents
            .get_mut(&id.serial)
            .ok_or("path actor absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("path fields absent")?;
        if actor.ripper_path_declaration.is_some()
            || !actor.acquired_construction
            || actor.seed.storage.profile() != Profile::Debug
            || !((actor.class == 1052 && actor.seed.storage.state() == 96)
                || (matches!(actor.class, 73 | 230)
                    && actor.seed.storage.state() == 23
                    && fields.action == 1
                    && index.is_none()))
        {
            return Err("path header outside acquired cold marker/action1 profile".into());
        }
        // Native cold construction establishes these zeros. Retain the source
        // words, including signed zero/NaN, before any consumer interprets them.
        actor.ripper_path_declaration = Some(Declaration {
            index: index.unwrap_or(0),
            words: words.unwrap_or([0; 3]),
        });
        Ok(())
    }

    /// Resolve a source path independently of the live Ripper callback subset.
    /// Missing/refused eligible declarations
    /// invalidate the lookup; a partial scene never establishes native absence.
    pub fn prepare_ripper_source_path(
        &mut self,
        id: Id,
        plan: &crate::instances::Plan,
    ) -> Result<(), String> {
        let actor = self.ordinary_frame_actor(id)?;
        let fields = actor.construction_fields.as_ref().unwrap();
        if fields.action != 1 || actor.ripper_path.is_some() {
            return Err("source path requires an unprepared authored action1 Ripper".into());
        }
        let header = actor
            .ripper_path_declaration
            .as_ref()
            .ok_or("Ripper path header absent")?;
        let label = f32::from_bits(header.words[1]);
        if !label.is_finite() || label < 0. || f64::from(label) >= 2147483648. {
            return Err("Ripper path label outside acquired signed profile".into());
        }
        let group = label.trunc() as u32;
        let declarations = plan
            .world_entries
            .iter()
            .enumerate()
            .map(|(index, source)| {
                (
                    Key {
                        scope: Scope::World,
                        index,
                    },
                    source.declaration.object_type,
                    source.declaration.selector.map(u32::from).unwrap_or(0),
                )
            })
            .chain(plan.entries.iter().enumerate().map(|(index, source)| {
                (
                    Key {
                        scope: Scope::Mission,
                        index,
                    },
                    source.serialized.object_type,
                    source
                        .source
                        .as_ref()
                        .ok()
                        .and_then(|s| s.mission_selector)
                        .map(u32::from)
                        .unwrap_or(0),
                )
            }));
        let mut points = Vec::new();
        let mut members = Vec::new();
        let mut root = None;
        for (key, class, action) in declarations {
            if class != 1052 || action != group {
                continue;
            }
            let point_id = self
                .declaration(key)
                .ok_or("declared path point was not constructed; lookup incomplete")?;
            let point_actor = self
                .get(point_id)
                .ok_or("declared path point owner absent")?;
            let fields = point_actor
                .construction_fields
                .as_ref()
                .ok_or("path point fields absent")?;
            let header = point_actor
                .ripper_path_declaration
                .as_ref()
                .ok_or("path point header absent")?;
            if point_actor.class != 1052
                || point_actor.seed.storage.state() != 96
                || fields.action != group
            {
                return Err(
                    "declared path point identity/action differs from its owned constructor".into(),
                );
            }
            // The Ripper root search does not apply the builder's personality
            // filter. Preserve that difference rather than silently dropping it.
            if header.index == 0
                && root
                    .replace((point_id, f32::from_bits(header.words[2])))
                    .is_some()
            {
                return Err("source path has ambiguous roots".into());
            }
            if fields.object_flags & 0x8000 != 0
                || fields.configuration[14] & 0x28000000 != 0x28000000
            {
                continue;
            }
            if header.index >= 100 {
                continue;
            }
            let data = point_actor
                .seed
                .storage
                .data()
                .ok_or("path point storage absent")?;
            let word = |at| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
            // This acquired static profile has no runtime-created references,
            // adjustment angles or class1098 auxiliary geometry. Raw cached
            // distance at +50 is not evidence that a curve has been built.
            if data.len() != 96
                || !point_actor.seed.unresolved.is_empty()
                || (0..96)
                    .step_by(4)
                    .any(|at| !matches!(at, 16 | 20 | 56 | 80) && word(at) != 0)
            {
                return Err("path point requires unacquired reference/adjustment producer".into());
            }
            let (incoming_weight, outgoing_weight) = if word(56) == 0 {
                (1., 1.)
            } else {
                (f32::from_bits(word(16)), f32::from_bits(word(20)))
            };
            points.push(Point {
                index: header.index as u8,
                position: fields.position,
                incoming_weight,
                outgoing_weight,
            });
            members.push(point_id);
        }
        // No root in this source census is not a certified absence in the full
        // native allocated world. Keep the affected Ripper explicitly refused.
        let (root, speed) = root.ok_or("Ripper source path root unavailable")?;
        if !speed.is_finite() || speed < 0. {
            return Err("path speed outside acquired profile".into());
        }
        let curve = Curve::build(&points)?;
        self.residents.get_mut(&id.serial).unwrap().ripper_path = Some(Resource {
            root,
            speed,
            curve,
            members,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires GIANTS_NPC_ROOT; actual declared cold points and owned curve, no primary/motion/frame/rendering acceptance"]
    fn installed_story1_ripper_path_keeps_declared_owners_and_rejects_missing_points() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin/w_Story1.bin")).unwrap(),
            0,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Story1", 0).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        for ticket in [1181, 1183] {
            let mut session = Session::new(ticket);
            let report = crate::declared_residents::construct_acquired(&plan, &mut session);
            let id = report
                .records
                .iter()
                .filter_map(|r| r.result.as_ref().ok())
                .copied()
                .find(|&id| {
                    let a = session.get(id).unwrap();
                    a.class == 230
                        && a.construction_fields.as_ref().unwrap().action == 1
                        && a.ripper_path_declaration.as_ref().unwrap().words[1] == 9f32.to_bits()
                })
                .unwrap();
            let before = session
                .get(id)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .clone();
            session.prepare_ripper_source_path(id, &plan).unwrap();
            let path = session.ripper_source_path(id).unwrap();
            assert_eq!(path.speed, 15.);
            assert_eq!(path.period_ticks, 636000);
            assert_eq!(path.members.len(), 9);
            assert!(path.members.contains(&path.root));
            assert!(path.members.iter().all(|member| {
                let actor = session.get(*member).unwrap();
                session.list(0).contains(member)
                    && actor.constructor_mask == 0
                    && session.actor_world_tick(*member).is_err()
            }));
            for &member in &path.members {
                assert!(
                    session
                        .incoming_actor_references(member)
                        .unwrap()
                        .contains(&id)
                );
            }
            let after = session
                .get(id)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap();
            assert_eq!(
                (after.action, after.position, after.channels),
                (before.action, before.position, before.channels)
            );
            assert!(session.actor_world_tick(id).is_err());
            assert!(session.prepare_ripper_source_path(id, &plan).is_err());
            // A missing eligible source point cannot become a successful
            // truncated curve or the native no-root action0 fallback.
            let key = *session
                .declarations
                .iter()
                .find(|(_, value)| **value == path.members[1])
                .unwrap()
                .0;
            session.declarations.remove(&key);
            session.residents.get_mut(&id.serial).unwrap().ripper_path = None;
            assert!(session.prepare_ripper_source_path(id, &plan).is_err());
            assert!(session.ripper_source_path(id).is_err());
            session.clear();
            assert!(session.get(path.root).is_none());
            assert!(session.ripper_source_path(id).is_err());
        }
    }
}
