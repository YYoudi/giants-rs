//! Acquired common unlit draw inputs for canonical mixed bodies. Prototype PS2
//! `object_render` is an unknown search route; body creation is not draw readiness.
use super::*;
impl Session {
    pub(crate) fn is_vertical_particle(&self, id: Id) -> bool {
        self.get(id)
            .and_then(|a| a.timed_effect.as_ref())
            .is_some_and(|m| {
                m.runtime.vertical_particle()
                    && m.cinematic_scope.is_none()
                    && matches!(m.placement, Placement::Position(_))
            })
    }
    pub fn mixed_particle_draw_state(
        &self,
        id: Id,
    ) -> Result<Option<crate::smoke_particle_draw::State>, String> {
        self.canonical_particle_draw_state(id, false)
    }
    /// Completed ordinary detached vertical callback, using the same actual
    /// header, route gates and preparation guards as the mixed draw consumer.
    pub fn vertical_particle_draw_state(
        &self,
        id: Id,
    ) -> Result<Option<crate::smoke_particle_draw::State>, String> {
        self.canonical_particle_draw_state(id, true)
    }
    fn canonical_particle_draw_state(
        &self,
        id: Id,
        vertical: bool,
    ) -> Result<Option<crate::smoke_particle_draw::State>, String> {
        let actor = self.get(id).ok_or("mixed draw actor absent or foreign")?;
        let m = actor
            .timed_effect
            .as_ref()
            .ok_or("mixed draw owner absent")?;
        let attached = !vertical && matches!(m.placement, Placement::Attached { .. });
        if !(if vertical {
            m.runtime.vertical_particle()
        } else {
            m.runtime.mixed_draw()
        }) || m.cinematic_scope.is_some()
        {
            return Err("mixed draw outside acquired ordinary canonical profile".into());
        }
        // A persistent paired child (source3, no opcode24 operand) is bound by
        // the same attachment writer as the cinematic attached objects; its
        // world matrix is that acquired parent-reference binding. A source24
        // birth keeps its zero mask and owns no draw.
        if attached {
            if matches!(
                m.placement,
                Placement::Attached {
                    opaque: Some(_),
                    ..
                }
            ) {
                return Ok(None);
            }
        } else if !matches!(m.placement, Placement::Position(_)) {
            return Err("mixed draw outside acquired ordinary canonical profile".into());
        }
        if m.runtime.failure.is_some() || !m.runtime.idle() || m.ordinary.preparing() {
            return Err("mixed draw callback/preparation pending or quarantined".into());
        }
        let f = actor
            .construction_fields
            .as_ref()
            .ok_or("mixed draw fields absent")?;
        let prepared = if attached {
            actor.affine_cache.is_some()
        } else {
            m.ordinary.prepared
        };
        if !prepared || m.immediate.is_some() || m.runtime.hidden {
            return Ok(None);
        }
        if !f.scale.is_finite()
            || f.scale <= 0.
            || actor.seed.storage.state() != 78
            || f.class != actor.class
            || !self.list(0).contains(&id)
        {
            return Err("mixed draw header/registration changed".into());
        }
        let routes = crate::draw_routes::admit(78, f.object_flags, m.render_flags);
        let passes = u8::from(routes.ordinary) + u8::from(routes.effect);
        if passes == 0 {
            return Ok(None);
        }
        Ok(Some(crate::smoke_particle_draw::State {
            class: actor.class,
            passes,
            world: m.matrix,
            personality: f.configuration[14],
            position: f.position,
            scale: f.scale,
            angle: f.angles[0],
            transparency: m.runtime.transparency,
            epoch: m.runtime.epoch,
        }))
    }
}
