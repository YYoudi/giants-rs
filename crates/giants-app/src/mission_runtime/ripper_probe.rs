//! Read-only input-diagnostic view of the same ordinary draw submissions.
use super::*;
pub(crate) struct RipperInputSnapshot {
    pub target_attack_range: Option<f32>,
    pub grab_point: Option<[f32; 3]>,
    pub player_center: Option<[f32; 3]>,
    pub player_vertical_speed: Option<f32>,
    pub player_held: bool,
    pub held_source: Option<giants_game::resident_states::Id>,
    pub target_health: Option<(f32, f32)>,
    pub player_throw: Option<(giants_game::resident_states::Id, u64)>,
    pub target: Option<[f32; 3]>,
    pub target_actor: Option<giants_game::resident_states::Id>,
    pub target_position: Option<[f32; 3]>,
    pub target_mode: Option<u32>,
    pub failed_shot: Option<giants_game::resident_states::Id>,
    pub floor_height: f32,
    pub target_has_launch: bool,
    pub projectile_source: Option<giants_game::resident_states::Id>,
    pub flight_revision: u64,
    pub projectile: Option<[f32; 3]>,
    pub impact: Option<([f32; 3], u64)>,
    /// Absent before the actual partial-controller owner is published.
    pub mecc_damage: Option<f32>,
    pub mecc_remaining: Option<f32>,
    pub mecc_limit: Option<f32>,
    pub player_death: Option<(giants_game::resident_states::Id, u64, bool)>,
    pub quarantine_step: Option<u64>,
    pub pistol_hit: Option<(giants_game::resident_states::Id, u32, u64)>,
    pub pistol_target_health: Option<(f32, f32)>,
    pub pistol_target_active: bool,
    pub blood_quads: usize,
    pub unsupported_lethal: Option<(giants_game::resident_states::Id, u32, u64, Option<u64>)>,
    pub death: Option<(giants_game::resident_states::Id, u64, bool, bool, bool)>,
    pub health_item: Option<(giants_game::resident_states::Id, [f32; 3])>,
    pub health_collected: Option<(giants_game::resident_states::Id, u64)>,
}
impl Runtime {
    /// Read-only threat selection for exclusive supplied mission-objective pilots.
    /// Corpse/retired/quarantined owners never become successful combat inputs.
    pub(crate) fn mission_probe_threat(
        &mut self,
        ticket: u64,
        position: [f32; 3],
    ) -> Result<Option<(giants_game::resident_states::Id, [f32; 3])>, String> {
        let draws = self.npc_draws(ticket)?;
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("building defense ticket absent")?;
        let component = active
            .payload
            .rippers
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref();
        Ok(draws
            .into_iter()
            .filter_map(|draw| {
                let NpcDrawOwner::Actor(id) = draw.id else {
                    return None;
                };
                if !matches!(draw.class, 73 | 230)
                    || component.is_none_or(|c| c.actor_quarantined(id))
                    || !active
                        .resident_states
                        .state23_combat(id)
                        .is_some_and(|s| s.limit > 0. && s.damage < s.limit)
                    || !active
                        .resident_states
                        .actor_world_flags(id)
                        .is_ok_and(|f| f & 0x8000 == 0)
                {
                    return None;
                }
                let distance = (draw.center[0] - position[0])
                    .hypot(draw.center[1] - position[1])
                    .hypot(draw.center[2] - position[2]);
                (distance < 250.).then_some((id, draw.center, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(id, center, _)| (id, center)))
    }
    pub(crate) fn ripper_input_snapshot(
        &mut self,
        ticket: u64,
        position: [f32; 3],
        target_class: Option<i32>,
        target_action: Option<u32>,
    ) -> Result<RipperInputSnapshot, String> {
        let draws = self.npc_draws(ticket)?;
        let component = self
            .active
            .as_ref()
            .and_then(|a| a.payload.rippers.as_ref().ok()?.as_ref());
        let target = draws
            .iter()
            .filter(|d| matches!(d.class, 73 | 230))
            .filter(|d| target_class.is_none_or(|class| d.class == class))
            .filter(|d| {
                target_action.is_none_or(|action| match d.id {
                    NpcDrawOwner::Actor(id) => self.active.as_ref().is_some_and(|active| {
                        active.ticket == ticket
                            && active.resident_states.get(id).is_some_and(|actor| {
                                actor
                                    .construction_fields
                                    .as_ref()
                                    .is_some_and(|f| f.action == action)
                            })
                    }),
                    _ => false,
                })
            })
            .filter(|d| match d.id {
                NpcDrawOwner::Actor(id) => component.is_some_and(|c| !c.actor_quarantined(id)),
                _ => false,
            })
            .min_by(|a, b| {
                let distance = |p: [f32; 3]| (p[0] - position[0]).hypot(p[1] - position[1]);
                distance(a.center).total_cmp(&distance(b.center))
            });
        let target_actor = target.and_then(|d| match d.id {
            NpcDrawOwner::Actor(id) => Some(id),
            _ => None,
        });
        let target = target.map(|d| d.center);
        let active = self
            .active
            .as_ref()
            .filter(|active| active.ticket == ticket)
            .ok_or("Ripper probe ticket absent")?;
        let session = &active.resident_states;
        let world = active.payload.world.as_ref().map_err(Clone::clone)?;
        let terrain = giants_game::terrain_queries::StaticTerrainQuery::new(
            &world.terrain,
            1. / world.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let floor_height = terrain.sample([position[0], position[1]])?.height;
        let projectile = draws
            .iter()
            .filter_map(|d| {
                let NpcDrawOwner::Actor(id) = d.id else {
                    return None;
                };
                session
                    .enemy_projectile(id)
                    .and_then(|p| p.launch.as_ref())
                    .map(|p| (d.frame, d.center, p.source))
            })
            .max_by_key(|v| v.0);
        let flight_revision = projectile.map_or(0, |v| v.0);
        let health = active
            .controlled_mecc_owner
            .map(|owner| session.mecc_health(owner))
            .transpose()?;
        let pistol = component.and_then(|c| c.pistol_hit_snapshot());
        let pickup = component.map(|c| c.health_for_probe(session, position));
        let pistol_hit = pistol.map(|(id, serial, step, _)| (id, serial, step));
        Ok(RipperInputSnapshot {
            target_attack_range: component
                .map(|c| c.variant_attack_range_for_probe())
                .transpose()?,
            grab_point: target_actor.and_then(|id| session.current_reference_point(id, 0).ok()),
            player_center: component
                .and_then(|c| c.player_contact_for_probe())
                .map(|p| std::array::from_fn(|i| (p.bounds.min[i] + p.bounds.max[i]) * 0.5)),
            player_vertical_speed: component
                .and_then(|c| c.player_contact_for_probe())
                .and_then(|p| session.controlled_mecc_motion(p.owner, p.step).ok())
                .map(|m| m.frame.velocity[2]),
            player_held: active
                .controlled_mecc_owner
                .is_some_and(|id| session.ripper_held_player(id).is_some()),
            held_source: active
                .controlled_mecc_owner
                .and_then(|id| session.ripper_held_player(id)),
            target_health: target_actor
                .and_then(|id| session.state23_combat(id).map(|s| (s.damage, s.limit))),
            player_throw: active
                .controlled_mecc_owner
                .and_then(|id| session.ripper_player_throw(id)),
            player_death: active
                .controlled_mecc_owner
                .and_then(|id| session.controlled_mecc_death(id)),
            failed_shot: session.list(0).into_iter().find(|&id| {
                session.enemy_projectile(id).is_some_and(|meta| {
                    meta.phase == giants_game::enemy_projectile::Phase::Failed
                        && meta.failure.is_some()
                        && meta
                            .launch
                            .as_ref()
                            .is_some_and(|launch| Some(launch.source) == target_actor)
                })
            }),
            health_item: pickup.as_ref().and_then(|h| h.0),
            health_collected: pickup.as_ref().and_then(|h| h.1),
            death: component
                .and_then(|c| c.death_snapshot())
                .map(|(id, _, step)| {
                    let retired = component.is_some_and(|c| c.corpse_retired(id));
                    (
                        id,
                        step,
                        retired || session.actor_world_flags(id).is_ok_and(|f| f & 0x8000 != 0),
                        component.is_some_and(|c| c.actor_quarantined(id)),
                        retired,
                    )
                }),
            unsupported_lethal: component.and_then(|c| c.unsupported_lethal_snapshot()),
            pistol_hit,
            pistol_target_health: pistol_hit
                .and_then(|(id, _, _)| session.state23_combat(id).map(|s| (s.damage, s.limit))),
            pistol_target_active: pistol.is_some_and(|(_, _, _, active)| active),
            blood_quads: self.npc_blood_quads(ticket).len(),
            quarantine_step: active
                .payload
                .rippers
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref())
                .and_then(|r| r.quarantine_step()),
            target,
            target_actor,
            target_position: target_actor.and_then(|id| {
                session
                    .get(id)?
                    .construction_fields
                    .as_ref()
                    .map(|f| f.position)
            }),
            target_mode: target_actor.and_then(|id| session.state23_combat(id).map(|s| s.mode)),
            floor_height,
            target_has_launch: target_actor.is_some_and(|target| {
                session.list(0).into_iter().any(|id| {
                    session
                        .enemy_projectile(id)
                        .and_then(|p| p.launch.as_ref())
                        .is_some_and(|launch| launch.source == target)
                })
            }),
            projectile_source: projectile.map(|v| v.2),
            flight_revision,
            projectile: projectile.map(|v| v.1),
            mecc_damage: health.map(|h| h.damage),
            mecc_remaining: health.map(|h| h.remaining()),
            mecc_limit: health.map(|h| h.limit),
            impact: self
                .active
                .as_ref()
                .and_then(|a| a.payload.rippers.as_ref().ok()?.as_ref()?.impact_snapshot()),
        })
    }
}
