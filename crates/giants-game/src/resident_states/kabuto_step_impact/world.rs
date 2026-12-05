use super::*;
use crate::kabuto_step_impact::{Parameters, Parent, WorldFrame as Frame, WorldReport as Report};

struct Adapter<'a, 'b> {
    frame: Frame<'a>,
    parameters: Parameters,
    epoch: &'b mut crate::animation_epoch::Stamp,
}

fn seconds(session: &Session, id: Id, frame: Frame<'_>) -> Result<f64, String> {
    let f = session
        .get(id)
        .and_then(|a| a.construction_fields.as_ref())
        .ok_or("impact clock owner absent")?;
    let areas: Vec<_> = frame
        .areas
        .iter()
        .map(|a| crate::object_time_precision::Area {
            radius_squared: a.radius_squared,
            multiplier: a.factor,
            owner_id: a.source_owner,
            center: [a.center[0], a.center[1]],
        })
        .collect();
    crate::object_time_precision::seconds(
        frame.global_seconds,
        Some(crate::object_time_precision::Actor {
            owner_id: f.dispatch_context,
            position: [f.position[0], f.position[1]],
        }),
        None,
        &areas,
        crate::arithmetic::Precision::Double53,
    )
    .map_err(str::to_owned)
}
impl ActorWorldServices for Adapter<'_, '_> {
    fn controlled_actor(&self) -> Option<Id> {
        Some(self.frame.controlled)
    }
    fn primary(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        let f = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        // These source constructors clear commands/rates; state63 writes none.
        let gate = crate::actor_primary_gate::enter(
            f.object_flags,
            f.configuration[14],
            [0; 8],
            [0; 4],
            [0; 4],
        );
        session
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .configuration[14] = gate.binding_flags;
        if !gate.invoke {
            return Ok(());
        }
        match session
            .kabuto_step_impact(id)
            .cloned()
            .ok_or("impact callback metadata absent")?
        {
            Metadata::Center(mut state) => {
                let dt = seconds(session, id, self.frame)?;
                let result=self.parameters.advance(&mut state,dt,|prefix| {
                    session.publish_impact_center(id,*prefix)?;
                    // The native callback scans the actual common list, not a
                    // cached child array. Preserve registration visit order.
                    for child in session.list(0) {
                        if matches!(session.kabuto_step_impact(child),Some(Metadata::Child {parent,..}) if *parent==id) {
                            session.mark_impact(child)?;
                        }
                    }
                    session.mark_impact(id)
                });
                session.publish_impact_center(id, state)?;
                result
            }
            Metadata::Child {
                parent,
                mut transparency,
                ..
            } => {
                let p = session
                    .get(parent)
                    .ok_or("impact callback parent absent/foreign")?;
                let f = p
                    .construction_fields
                    .as_ref()
                    .ok_or("impact parent fields absent")?;
                let Some(Metadata::Center(state)) = &p.kabuto_step_impact else {
                    return Err("impact parent is not its acquired center".into());
                };
                let p = Parent {
                    scale: f.scale,
                    transparency: state.transparency,
                    marked: f.object_flags & 0x8000 != 0,
                };
                let mut scale = session
                    .get(id)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .scale;
                let result = crate::kabuto_step_impact::follow(
                    &mut scale,
                    &mut transparency,
                    Some(p),
                    || session.mark_impact(id),
                );
                let a = session.residents.get_mut(&id.serial).unwrap();
                a.construction_fields.as_mut().unwrap().scale = scale;
                if let Some(Metadata::Child {
                    transparency: alpha,
                    ..
                }) = &mut a.kabuto_step_impact
                {
                    *alpha = transparency;
                }
                result
            }
        }
    }
    fn secondary(&mut self, _: &mut Session, _: Id) -> Result<(), String> {
        // Acquired state63 has a literal null secondary dispatch entry.
        Ok(())
    }
    fn object_time(&mut self, session: &Session, id: Id) -> Result<f32, String> {
        Ok(seconds(session, id, self.frame)? as f32)
    }
    fn animation(&mut self, session: &mut Session, id: Id, seconds: f32) -> Result<(), String> {
        session.advance_kabuto_step_impact_animation(id, seconds, self.epoch)
    }
    fn finalization(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
        let a = session.get(id).unwrap();
        let f = a.construction_fields.as_ref().unwrap();
        let mut state = a.kabuto_step_world.as_ref().unwrap().finalization.clone();
        state.fields.current = f.position;
        state.fields.previous = f.current;
        state.fields.scale = f.scale;
        state.fields.angles = f.angles;
        state.fields.object_flags = f.object_flags;
        state.fields.response_flags = f.response_flags;
        state.fields.collision_flags = f.configuration[14];
        state.fields.animation_slot = f.channels[0][0];
        state.affine = a.affine_cache.as_ref().map(|c| c.value);
        struct SpatialGuard;
        impl crate::actor_finalization::Services for SpatialGuard {
            fn release_footprint(&mut self, id: Option<u32>) -> Result<(), String> {
                if id.is_none() {
                    Ok(())
                } else {
                    Err("impact acquired empty-footprint profile changed".into())
                }
            }
            fn environment(
                &mut self,
                _: &mut crate::actor_finalization::State,
            ) -> Result<(), String> {
                Err("impact no-ground-contact branch requires its actual producer".into())
            }
        }
        let result = crate::actor_finalization::finalize(
            state,
            crate::actor_finalization::Time {
                global_seconds: self.frame.global_seconds,
                context: f.dispatch_context,
                areas: self.frame.areas,
            },
            &mut SpatialGuard,
        );
        let (state, error) = match result {
            Ok(s) => (s, None),
            Err(e) => (*e.state, Some(e.message)),
        };
        let a = session.residents.get_mut(&id.serial).unwrap();
        let f = a.construction_fields.as_mut().unwrap();
        f.position = state.fields.current;
        f.current = state.fields.previous;
        f.angles = state.fields.angles;
        f.object_flags = state.fields.object_flags;
        f.response_flags = state.fields.response_flags;
        f.configuration[14] = state.fields.collision_flags;
        if error.is_none() {
            let value = state.affine.ok_or("impact finalization affine absent")?;
            a.affine_cache = Some(OwnedAffine {
                value,
                pose: affine_pose_words(f),
                external_orientation: false,
            });
        }
        a.kabuto_step_world.as_mut().unwrap().finalization = state;
        error.map_or(Ok(()), Err)
    }
}
impl Session {
    /// Presentation must consume an actually finished current world callback.
    /// An older report, an unfinished birth or a quarantined callback cannot
    /// publish a pose. Retired objects have no remaining draw identity.
    pub fn kabuto_step_impact_draw(
        &self,
        id: Id,
        number: u64,
    ) -> Result<Option<crate::kabuto_step_impact::DrawState>, String> {
        let a = self.get(id).ok_or("impact draw owner absent/foreign")?;
        let state = a
            .kabuto_step_world
            .as_ref()
            .ok_or("impact draw world owner absent")?;
        if state.number != Some(number)
            || state.failure.is_some()
            || a.world_tick_running
            || a.world_tick
                .as_ref()
                .is_none_or(|t| t.phase() != crate::actor_world_tick::Phase::Finished)
        {
            return Err("impact draw requires its current completed world callback".into());
        }
        let fields = a
            .construction_fields
            .as_ref()
            .ok_or("impact draw fields absent")?;
        if fields.object_flags & 0x4000c080 != 0 {
            return Ok(None);
        }
        let spec = self
            .specification(id)
            .ok_or("impact draw specification absent")?;
        let (transparency, specification_flags) = match a.kabuto_step_impact.as_ref() {
            Some(Metadata::Center(center)) if a.class == 672 => {
                (center.transparency, spec.metadata.flags)
            }
            Some(Metadata::Child {
                transparency,
                specification_flags,
                ..
            }) if a.class == 671 => (*transparency, *specification_flags),
            _ => return Err("impact draw metadata class mismatch".into()),
        };
        Ok(Some(crate::kabuto_step_impact::DrawState {
            class: a.class,
            number,
            epoch: a.mecc_animation_stamp,
            matrix: self.actor_current_affine(id)?.matrix,
            personality: fields.configuration[14],
            position: fields.position,
            scale: fields.scale,
            angle: fields.angles[0],
            transparency,
            specification_flags,
        }))
    }

    fn mark_impact(&mut self, id: Id) -> Result<(), String> {
        let a = self
            .residents
            .get_mut(&id.serial)
            .filter(|a| {
                id.ticket == self.ticket
                    && a.kabuto_step_impact.is_some()
                    && a.seed.storage.state() == 63
            })
            .ok_or("impact mark owner absent/foreign")?;
        a.construction_fields
            .as_mut()
            .ok_or("impact mark fields absent")?
            .object_flags |= 0x8000;
        Ok(())
    }
    fn publish_impact_center(
        &mut self,
        id: Id,
        state: crate::kabuto_step_impact::Center,
    ) -> Result<(), String> {
        let a = self
            .residents
            .get_mut(&id.serial)
            .ok_or("impact center removed during callback")?;
        let Some(Metadata::Center(old)) = &mut a.kabuto_step_impact else {
            return Err("impact center metadata changed".into());
        };
        *old = state;
        let f = a.construction_fields.as_mut().unwrap();
        f.shadow_reciprocal = state.age;
        f.scale = state.scale;
        Ok(())
    }
    fn advance_impact_node(
        &mut self,
        id: Id,
        frame: Frame<'_>,
        parameters: Parameters,
        epoch: &mut crate::animation_epoch::Stamp,
    ) -> Result<crate::actor_world_tick::Outcome, String> {
        let a = self.get(id).ok_or("impact world owner absent/foreign")?;
        let f = a
            .construction_fields
            .as_ref()
            .ok_or("impact world fields absent")?;
        let w = a
            .kabuto_step_world
            .as_ref()
            .ok_or("impact world state absent")?;
        if w.failure.is_some()
            || a.world_tick_running
            || w.number
                .is_some_and(|last| last.checked_add(1) != Some(frame.number))
            || a.world_tick
                .as_ref()
                .is_some_and(|t| t.phase() != crate::actor_world_tick::Phase::Finished)
            || f.configuration[20] != 63
            || !matches!(a.class, 671 | 672)
            || a.attachment.is_some()
            || a.presentation_parent.is_some()
            || f.object_flags & 0x10010 != 0x10
            || a.channels != Some(f.channels)
            || w.finalization.footprint.is_some()
        {
            return Err("impact world needs unconsumed acquired source frame and ownership".into());
        }
        let advance_history = w.number.is_some() && f.object_flags & 0xc000 == 0;
        let a = self.residents.get_mut(&id.serial).unwrap();
        if advance_history {
            a.construction_fields
                .as_mut()
                .unwrap()
                .advance_position_history();
        }
        a.kabuto_step_world.as_mut().unwrap().number = Some(frame.number);
        a.world_tick_running = true;
        let mut tick = crate::actor_world_tick::Tick::new();
        let result = tick.run(&mut ActorWorldAdapter {
            session: self,
            source: id,
            services: &mut Adapter {
                frame,
                parameters,
                epoch,
            },
        });
        let a = self
            .residents
            .get_mut(&id.serial)
            .ok_or("impact world callback removed its owner")?;
        a.world_tick_running = false;
        a.world_tick = Some(tick);
        if let Err(e) = &result {
            a.kabuto_step_world.as_mut().unwrap().failure = Some(e.clone());
        }
        result
    }
    /// Only this owned subset is executed; other common actors keep their real
    /// independent providers. The post-callback successor reader is shared.
    pub fn advance_kabuto_step_impact_world(
        &mut self,
        parameters: Parameters,
        frame: Frame<'_>,
        epoch: &mut crate::animation_epoch::Stamp,
    ) -> Result<Report, String> {
        if self.get(frame.controlled).is_none()
            || frame.number == u64::MAX
            || !frame.global_seconds.is_finite()
            || frame.global_seconds < 0.
        {
            return Err("impact world requires actual controlling actor/frame/clock".into());
        }
        let mut walk = self.new_common_walk(
            self.residents
                .len()
                .checked_add(1)
                .ok_or("impact world host budget overflow")?,
        )?;
        let mut report = Report {
            ticket: self.ticket,
            number: frame.number,
            updated: vec![],
            marked: vec![],
        };
        self.walk_common(&mut walk, &mut |s, id| {
            if s.kabuto_step_impact(id).is_some() {
                let outcome = s.advance_impact_node(id, frame, parameters, epoch)?;
                if outcome == crate::actor_world_tick::Outcome::WorldAborted {
                    return Err("impact world lost actual controlling actor".into());
                }
                if outcome != crate::actor_world_tick::Outcome::Inactive {
                    report.updated.push(id);
                }
                if s.actor_world_flags(id)? & 0x8000 != 0 {
                    report.marked.push(id);
                }
            }
            Ok(crate::object_list_walk::Flow::Continue)
        })?;
        Ok(report)
    }
    /// Deferred stateless teardown after successful callbacks. All external
    /// references and whole-batch ownership are checked before any removal.
    /// Ticket-owned model buffers/classes remain shared; GPU mirroring is separate.
    pub fn cleanup_kabuto_step_impacts(&mut self, report: &Report) -> Result<Vec<Id>, String> {
        if report.ticket != self.ticket {
            return Err("impact retirement report belongs to another ticket".into());
        }
        let batch: std::collections::BTreeSet<_> = report.marked.iter().copied().collect();
        for &id in &batch {
            let a = self
                .get(id)
                .ok_or("impact retirement actor absent/foreign")?;
            if a.kabuto_step_impact.is_none()
                || a.seed.storage.state() != 63
                || a.seed.storage.data().is_some()
                || !a.acquired_construction
                || a.construction_fields
                    .as_ref()
                    .is_none_or(|f| f.object_flags & 0x8000 == 0)
                || a.kabuto_step_world.as_ref().is_none_or(|w| {
                    w.number != Some(report.number)
                        || w.failure.is_some()
                        || w.finalization.footprint.is_some()
                })
                || a.world_tick_running
                || a.world_tick
                    .as_ref()
                    .is_none_or(|t| t.phase() != crate::actor_world_tick::Phase::Finished)
                || a.attachment.is_some()
                || a.presentation_parent.is_some()
                || self.declarations.values().any(|v| *v == id)
                || self
                    .incoming_actor_references(id)?
                    .iter()
                    .any(|source| !batch.contains(source))
            {
                return Err("impact retirement has unresolved ownership/reference/service".into());
            }
        }
        let mut retired = Vec::with_capacity(batch.len());
        for id in self
            .list(0)
            .into_iter()
            .rev()
            .filter(|id| batch.contains(id))
        {
            if !self.incoming_actor_references(id)?.is_empty() {
                return Err("impact retirement must release actual children before center".into());
            }
            self.links.remove_object(id.serial);
            self.specifications.remove(&id.serial);
            self.state_resources.remove(&id.serial);
            self.residents.remove(&id.serial);
            retired.push(id);
        }
        Ok(retired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires installation and private original-PC birth/world receipts; subset scheduling only, no ordinary input or rendering"]
    fn source_kabuto_impact_world_matches_original_and_retires_owned_family() {
        use crate::kabuto_step_impact::Factory;
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
        let source = crate::world_source::resolve(&root, "Kstory1").unwrap();
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
            u32::MAX,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Kstory1", 0).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let globals = std::sync::Arc::new(
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap(),
        );
        let mut factory = Factory::load(plan.resources(), &globals).unwrap();
        let player = crate::kabuto_initial::Factory::load(
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
            globals,
        )
        .unwrap();
        let mut session = Session::new(1998);
        let controlled = player
            .construct_declared(
                &mut session,
                crate::animation_channels::Blending::Enabled,
                1,
            )
            .unwrap();
        let before = session.counts();
        let words = |line: &str| {
            line.split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>()
        };
        let birth =
            std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_IMPACT_BIRTH").unwrap())
                .unwrap();
        let input = words(birth.lines().nth(1).unwrap());
        let mut epoch = crate::animation_epoch::Stamp(input[4]);
        let family = factory
            .construct(
                &mut session,
                std::array::from_fn(|i| f32::from_bits(input[i + 1])),
                f32::from_bits(input[0]),
                &mut epoch,
            )
            .unwrap();
        let ids: Vec<_> = std::iter::once(family.center)
            .chain(family.children)
            .collect();
        let text = std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_IMPACT_WORLD").unwrap())
            .unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
        );
        let mut last = None;
        for number in 1..=50 {
            let header = words(lines.next().unwrap());
            assert_eq!(header.len(), 3);
            assert_eq!(header[0], number);
            let report = session
                .advance_kabuto_step_impact_world(
                    factory.parameters(),
                    Frame {
                        number: u64::from(number),
                        global_seconds: f32::from_bits(header[1]),
                        areas: &[],
                        controlled,
                    },
                    &mut epoch,
                )
                .unwrap();
            assert_eq!(epoch.0, header[2], "world epoch frame {number}");
            for (index, id) in ids.iter().copied().enumerate() {
                let expected = words(lines.next().unwrap());
                assert_eq!(expected.len(), 67);
                let a = session.get(id).unwrap();
                let f = a.construction_fields.as_ref().unwrap();
                let alpha = match session.kabuto_step_impact(id).unwrap() {
                    Metadata::Center(s) => s.transparency,
                    Metadata::Child { transparency, .. } => *transparency,
                };
                let affine = a.affine_cache.as_ref().map(|c| c.value);
                // Children that have never run retain their actual empty cache;
                // after the first callback every actor has a current affine.
                let affine = affine.expect("first world pass must prepare affine");
                let actual = [
                    f.object_flags,
                    f.shadow_reciprocal.to_bits(),
                    f.scale.to_bits(),
                    alpha.to_bits(),
                ]
                .into_iter()
                .chain(
                    f.position
                        .into_iter()
                        .chain(f.current)
                        .chain(f.previous)
                        .map(f32::to_bits),
                )
                .chain(f.channels.into_iter().flatten())
                .chain([a.mecc_animation_stamp, affine.flags])
                .chain(affine.matrix.map(f32::to_bits))
                .collect::<Vec<_>>();
                assert_eq!(actual, expected, "frame {number} actor {index}");
            }
            if number <= 40 {
                assert!(report.marked.is_empty());
            } else {
                assert_eq!(report.marked, ids);
            }
            last = Some(report);
        }
        assert!(lines.next().is_none());
        let report = last.unwrap();
        assert!(
            session
                .advance_kabuto_step_impact_world(
                    factory.parameters(),
                    Frame {
                        number: report.number,
                        global_seconds: 0.1,
                        areas: &[],
                        controlled,
                    },
                    &mut epoch
                )
                .is_err()
        );
        // A live outside owner protects the whole family from partial teardown.
        // This intentionally invalid relationship is a negative test only.
        session
            .residents
            .get_mut(&controlled.serial)
            .unwrap()
            .presentation_parent = Some(family.center);
        let held = session.counts();
        assert!(session.cleanup_kabuto_step_impacts(&report).is_err());
        assert_eq!(session.counts(), held);
        session
            .residents
            .get_mut(&controlled.serial)
            .unwrap()
            .presentation_parent = None;
        let retired = session.cleanup_kabuto_step_impacts(&report).unwrap();
        assert_eq!(retired, ids.iter().copied().rev().collect::<Vec<_>>());
        assert!(ids.into_iter().all(|id| session.get(id).is_none()));
        assert_eq!(session.counts(), before);
        assert!(session.get(controlled).is_some());
        assert!(session.cleanup_kabuto_step_impacts(&report).is_err());
    }
}
