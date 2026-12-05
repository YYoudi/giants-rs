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
    phase: Phase,
    ranged_declarations: Vec<Key>,
    saved_heading: f32,
    borrowed: bool,
    completed_primary: Option<u64>,
    /// PC state23 body+2c, distinct from body+40's group index.
    parameter: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Pose,
    Decision,
}
#[derive(Clone, Debug)]
pub struct SourcePath {
    pub root: Id,
    pub speed: f32,
    pub period_ticks: i32,
    pub members: Vec<Id>,
    pub parameter: f32,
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
            parameter: resource.parameter,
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
        if matches!(actor.class, 73 | 230) {
            actor.state23_animation_counter = words.unwrap_or([0; 3])[0] as i32;
        }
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
        let saved_heading = f32::from_bits(header.words[2]);
        let parameter = f32::from_le_bytes(
            actor
                .seed
                .storage
                .data()
                .and_then(|data| data.get(0x2c..0x30))
                .ok_or("path parameter storage absent")?
                .try_into()
                .unwrap(),
        );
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
            phase: Phase::Idle,
            saved_heading,
            borrowed: false,
            completed_primary: None,
            parameter,
            ranged_declarations: plan
                .world_entries
                .iter()
                .enumerate()
                .filter(|(_, s)| matches!(s.declaration.object_type, 590 | 592 | 593 | 1002 | 1003))
                .map(|(index, _)| Key {
                    scope: Scope::World,
                    index,
                })
                .chain(
                    plan.entries
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| {
                            matches!(s.serialized.object_type, 590 | 592 | 593 | 1002 | 1003)
                        })
                        .map(|(index, _)| Key {
                            scope: Scope::Mission,
                            index,
                        }),
                )
                .collect(),
        });
        Ok(())
    }

    /// Execute action1's acquired mode0/20 prefix and source-owned pose step.
    /// A true result requires the real secondary, ANM and affine consumers
    /// inside this primary; it is not permission to skip those phases.
    pub fn update_ripper_source_path(
        &mut self,
        id: Id,
        mut input: crate::ripper_primary_turn::FrameInput<'_, Id>,
        parameters: crate::ripper_primary_turn::PathParameters,
        time: crate::resident_motion::Time<'_>,
        ground: &crate::terrain_queries::StaticTerrainQuery<'_>,
        random: &mut crate::audio_parameters::Random,
    ) -> Result<bool, String> {
        let resource = self
            .get(id)
            .and_then(|a| a.ripper_path.as_ref())
            .ok_or("source path is not prepared")?
            .clone();
        if resource.phase != Phase::Idle || self.get(resource.root).is_none() {
            return Err("source path owner/phase is unavailable".into());
        }
        let start = self.state23_snapshot(id)?.mode;
        let actor = self.get(id).unwrap();
        let fields = actor.construction_fields.as_ref().unwrap();
        input.context.delta = crate::object_time::seconds(
            time.seconds,
            Some(crate::object_time::Sample {
                owner: fields.dispatch_context,
                position: fields.position,
            }),
            None,
            time.areas,
        );
        let mut context = crate::ripper_primary_turn::OwnedPathContext {
            parameters,
            saved_heading: resource.saved_heading,
            counter: actor.state23_animation_counter,
            target_position: self
                .state23_snapshot(id)?
                .retaliation
                .map(|target| {
                    self.ripper_target_fields(target)
                        .map(|f| f.position)
                        .ok_or("path aiming target owner absent")
                })
                .transpose()?,
            force_attack_clip: false,
        };
        let outcome = self.update_ripper_owned_primary(
            id,
            input,
            random,
            &mut (),
            |_, machine, input, random, _| machine.advance_path_prefix(input, &mut context, random),
        )?;
        if outcome == crate::ripper_primary_turn::Outcome::Skipped {
            return Ok(false);
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor.state23_animation_counter = context.counter;
        if context.force_attack_clip {
            crate::animation_channels::select_primary(
                actor.channels.as_mut().unwrap(),
                crate::animation_channels::Request {
                    slot: 50,
                    flags: 0x20,
                    speed_source: 0,
                    reference_speed: 0.,
                    blend_seconds: f32::from_bits(0x3e2aaaab),
                },
                crate::animation_channels::Blending::Disabled,
            )?;
        }
        if start == 0 {
            let actor = self.residents.get_mut(&id.serial).unwrap();
            let combat = actor.state23_combat.as_mut().unwrap();
            if combat.group.is_some() {
                return Err("fresh path already has a body24 relation".into());
            }
            combat.group = Some(resource.root);
            actor.ripper_path.as_mut().unwrap().borrowed = true;
            return Ok(false);
        }
        if start != 20 {
            return Ok(false);
        }
        let actor = self.get(id).unwrap();
        let header = actor.construction_fields.as_ref().unwrap();
        let combat = self.state23_snapshot(id)?;
        if combat.group != Some(resource.root) {
            return Err("path body24 alias differs from the acquired root".into());
        }
        let seconds = crate::object_time::seconds(
            time.seconds,
            Some(crate::object_time::Sample {
                owner: header.dispatch_context,
                position: header.position,
            }),
            None,
            time.areas,
        );
        let parameter =
            (seconds * f64::from(resource.speed) + f64::from(resource.parameter)) as f32;
        let mut position = resource.curve.position(parameter)?;
        position[2] = ground.sample([position[0], position[1]])?.height;
        let heading = if header.current[..2] == position[..2] {
            header.angles[0]
        } else {
            crate::actor_volume::heading(header.current, position)
        };
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor
            .ordinary_motion
            .as_mut()
            .unwrap()
            .consume_source_path_pose()?;
        let header = actor.construction_fields.as_mut().unwrap();
        header.position = position;
        header.angles[0] = heading;
        header.object_flags |= 0x40;
        let combat = actor.state23_combat.as_mut().unwrap();
        combat.position = position;
        combat.flags = header.object_flags;
        actor.ripper_path.as_mut().unwrap().parameter = parameter;
        actor.ripper_primary.as_mut().unwrap().accept_owned_motion(
            position,
            heading,
            header.object_flags,
            header.configuration[14],
        );
        actor.finalization.as_mut().unwrap().phase =
            crate::resident_finalization::Phase::MotionFinished;
        actor.ripper_path.as_mut().unwrap().phase = Phase::Pose;
        Ok(true)
    }

    /// Actual affine writer after the in-primary secondary and ANM calls. The
    /// path bypasses physical/environment finalization; none is acknowledged.
    pub fn finish_ripper_source_path_affine(&mut self, id: Id) -> Result<(), String> {
        let actor = self.ordinary_frame_actor(id)?;
        if !actor.world_tick_running
            || !actor.ripper_animation_consumed
            || actor.ripper_animation_failed
            || actor.state23_animation_failed
            || actor.state23_animation_running
            || actor
                .ripper_path
                .as_ref()
                .is_none_or(|p| p.phase != Phase::Pose)
            || self.actor_finalization(id)?.phase()
                != crate::resident_finalization::Phase::MotionFinished
        {
            return Err(
                "source path affine requires its actual completed secondary/ANM pose".into(),
            );
        }
        let header = actor.construction_fields.as_ref().unwrap();
        let (flags, value) = crate::actor_affine::update(
            crate::uncached_pose::Pose {
                position: header.position,
                angles: header.angles,
                scale: header.scale,
            },
            header.object_flags,
            actor.affine_cache.as_ref().map(|c| c.value),
            crate::arithmetic::Precision::Double53,
        )?;
        let actor = self.residents.get_mut(&id.serial).unwrap();
        let header = actor.construction_fields.as_mut().unwrap();
        header.object_flags = flags;
        actor.affine_cache = Some(OwnedAffine {
            value,
            pose: affine_pose_words(header),
            external_orientation: false,
        });
        let finalization = actor.finalization.as_mut().unwrap();
        finalization.state.fields.current = header.position;
        finalization.state.fields.previous = header.current;
        finalization.state.fields.angles = header.angles;
        finalization.state.fields.object_flags = flags;
        finalization.state.fields.response_flags = header.response_flags;
        finalization.state.fields.collision_flags = header.configuration[14];
        finalization.state.affine = Some(value);
        finalization.phase = crate::resident_finalization::Phase::Idle;
        actor.ripper_path.as_mut().unwrap().phase = Phase::Decision;
        Ok(())
    }

    /// Actual source root.FC consumer for secondary mode20. A supplied model
    /// speed is never adopted in place of the borrowed path marker.
    pub(super) fn ripper_path_secondary_speed(&self, id: Id) -> Result<f32, String> {
        let actor = self.get(id).ok_or("path secondary actor absent")?;
        let resource = actor
            .ripper_path
            .as_ref()
            .ok_or("path secondary resource absent")?;
        let combat = self.state23_snapshot(id)?;
        if combat.group != Some(resource.root)
            || self.get(resource.root).is_none()
            || actor.construction_fields.as_ref().unwrap().action != 1
            || combat.mode != 20
        {
            return Err(
                "path secondary requires its canonical action1/mode20 borrowed root".into(),
            );
        }
        Ok(resource.speed)
    }

    /// State23 borrows this root; it does not own/destroy the marker group.
    /// The witness comes from its actual mode0 lookup, never a matching ID alone.
    pub(super) fn ripper_borrowed_path_root(&self, id: Id, root: Id) -> bool {
        self.get(id)
            .and_then(|a| a.ripper_path.as_ref())
            .is_some_and(|p| {
                p.borrowed
                    && p.root == root
                    && p.phase == Phase::Idle
                    && self.get(root).is_some_and(|a| {
                        a.class == 1052
                            && a.seed.storage.state() == 96
                            && a.ripper_path_declaration
                                .as_ref()
                                .is_some_and(|d| d.index == 0)
                    })
            })
    }

    fn select_path_ranged_target(&self, id: Id, range: f32) -> Result<Option<Id>, String> {
        let actor = self.get(id).ok_or("path ranged source absent")?;
        let resource = actor
            .ripper_path
            .as_ref()
            .ok_or("path ranged resource absent")?;
        let mut candidates = Vec::new();
        for id in self.list(1) {
            let actor = self.get(id).ok_or("path ranged list owner absent")?;
            if matches!(actor.class, 590 | 592 | 593 | 1002 | 1003) {
                candidates.push((id, None));
            }
        }
        for &key in &resource.ranged_declarations {
            if self.declaration(key).is_some() || self.retired_declaration(key).is_some() {
                continue;
            }
            let view = self.house_target(key)?;
            if view.publication.additional_list_one {
                candidates.push((view.id, Some(view)));
            }
        }
        // Actual target registration order of this partial runtime. The full
        // native allocated-list order, including dynamic houses, is unverified.
        candidates.sort_by_key(|(id, _)| std::cmp::Reverse(id.serial));
        let source_position = actor.construction_fields.as_ref().unwrap().position;
        let mut best = (f64::from(range) * f64::from(range)) as f32;
        let mut selected = None;
        for (candidate, view) in candidates {
            let (active, position, health) = if let Some(view) = view {
                let p = &view.publication;
                (
                    p.fields.object_flags,
                    p.fields.position,
                    Some([p.health.damage, p.health.limit]),
                )
            } else {
                let peer = self.radial_actor(candidate)?;
                (peer.active, peer.position, peer.health)
            };
            if active & 0x4000c000 != 0 {
                continue;
            }
            let [damage, limit] =
                health.ok_or("path ranged recipient has no owned header health")?;
            if !position
                .into_iter()
                .chain([damage, limit])
                .all(f32::is_finite)
            {
                return Err("path ranged recipient outside finite profile".into());
            }
            if damage >= limit {
                continue;
            }
            let d: [f64; 3] =
                std::array::from_fn(|i| f64::from(position[i]) - f64::from(source_position[i]));
            let distance = (d[0] * d[0] + d[1] * d[1]) + d[2] * d[2];
            if distance <= f64::from(best) {
                selected = Some(candidate);
                best = distance as f32;
            }
        }
        Ok(selected)
    }

    /// Ordered perception after the actual path secondary/ANM/affine. This is
    /// separate from the path prefix and never advances the retained prefix twice.
    pub fn finish_ripper_source_path_decision(
        &mut self,
        id: Id,
        input: crate::ripper_primary_turn::FrameInput<'_, Id>,
        parameters: crate::ripper_primary_turn::PathParameters,
        time: crate::resident_motion::Time<'_>,
        random: &mut crate::audio_parameters::Random,
    ) -> Result<(), String> {
        let retry = parameters.retry;
        self.validate_perception_frame(input.frame)?;
        let actor = self.ordinary_frame_actor(id)?;
        if !actor.world_tick_running
            || actor
                .ripper_path
                .as_ref()
                .is_none_or(|p| p.phase != Phase::Decision)
            || self.actor_finalization(id)?.phase() != crate::resident_finalization::Phase::Idle
        {
            return Err("path decision requires its completed in-primary affine".into());
        }
        let header = actor.construction_fields.as_ref().unwrap();
        let mut state = self.ripper_primary(id)?.state().clone();
        state.entry.flags = header.object_flags;
        state.steering.flags = header.object_flags;
        state.primary = actor.channels.unwrap()[0];
        state.retaliation = input.frame.select(crate::ripper_perception::Query {
            position: header.position,
            retained_timer: state.entry.retained_timer,
            range: input.range,
            previous: self.state23_snapshot(id)?.retaliation,
        })?;
        if state.retaliation.is_some() {
            state.entry.action = 0;
            state.entry.mode = if actor.class == 230 { 64 } else { 33 };
        } else {
            let seconds = crate::object_time::seconds(
                time.seconds,
                Some(crate::object_time::Sample {
                    owner: header.dispatch_context,
                    position: header.position,
                }),
                None,
                time.areas,
            );
            let remaining = f64::from(state.timer) - seconds;
            state.timer = remaining as f32;
            if remaining <= 0. {
                state.retaliation = self.select_path_ranged_target(id, parameters.ranged_range)?;
                if state.retaliation.is_some() {
                    state.entry.mode = 22;
                    let heading = header.angles[0];
                    self.residents
                        .get_mut(&id.serial)
                        .unwrap()
                        .ripper_path
                        .as_mut()
                        .unwrap()
                        .saved_heading = heading;
                } else {
                    state.timer = ((f64::from(retry[1]) - f64::from(retry[0]))
                        * f64::from(random.next_15())
                        / 32768.
                        + f64::from(retry[0])) as f32;
                }
            }
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor
            .ripper_primary
            .as_mut()
            .unwrap()
            .refresh_owned_frame(state.clone())?;
        let header = actor.construction_fields.as_mut().unwrap();
        header.action = state.entry.action;
        let combat = actor.state23_combat.as_mut().unwrap();
        combat.mode = state.entry.mode;
        combat.action = state.entry.action;
        combat.flags = header.object_flags;
        combat.timer = state.timer;
        combat.retaliation = state.retaliation;
        actor.ripper_path.as_mut().unwrap().phase = Phase::Idle;
        actor.ripper_path.as_mut().unwrap().completed_primary = Some(actor.ripper_primary_epoch);
        Ok(())
    }

    /// Validate the actual UpdatedByPrimary route after Tick ran its cleanup.
    /// No ordinary physical/environment finalization is asserted by this proof.
    pub fn check_completed_ripper_source_path_frame(&self, id: Id) -> Result<(), String> {
        let actor = self.ordinary_frame_actor(id)?;
        let frame = self.actor_finalization(id)?;
        let fields = actor.construction_fields.as_ref().unwrap();
        if actor.world_tick_running
            || actor.ripper_primary_running
            || actor
                .world_tick
                .as_ref()
                .is_none_or(|t| t.phase() != crate::actor_world_tick::Phase::Finished)
            || actor.ripper_path.as_ref().is_none_or(|p| {
                !p.borrowed
                    || p.phase != Phase::Idle
                    || p.completed_primary != Some(actor.ripper_primary_epoch)
            })
            || frame.phase() != crate::resident_finalization::Phase::Idle
            || frame.state().fields.current.map(f32::to_bits) != fields.position.map(f32::to_bits)
            || fields.object_flags & 0x40 == 0
            || !actor.ripper_animation_consumed
            || actor.ripper_animation_failed
            || actor.ripper_animation_epoch.is_none()
            || actor.state23_animation_failed
        {
            return Err(
                "source path frame lacks its actual current primary/ANM/affine/cleanup witness"
                    .into(),
            );
        }
        self.actor_current_affine(id)?;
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
            let source_parameter = u32::from_le_bytes(
                session.get(id).unwrap().seed.storage.data().unwrap()[0x2c..0x30]
                    .try_into()
                    .unwrap(),
            );
            assert_eq!(path.parameter.to_bits(), source_parameter);
            assert_eq!(path.period_ticks, 636000);
            assert_eq!(path.members.len(), 9);
            assert!(path.members.contains(&path.root));
            assert!(!session.ripper_borrowed_path_root(id, path.root));
            assert!(
                session
                    .check_completed_ripper_source_path_frame(id)
                    .is_err()
            );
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
