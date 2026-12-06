//! Canonical Session storage for acquired attached and detached timed effects.
//! No world admission, stock policy or default physical/retirement provider.
use super::*;
use crate::{
    effect_actor::Placement,
    procedural_aim::Matrix,
    timed_effect_object::{Body, Boundary, Runtime, Step, Timed},
};
use giants_formats::effect_image::Image;
mod draw;
mod ground;
mod immediate;
mod preparation;
pub use preparation::{
    Header as OrdinaryHeader, Input as Preparation, Services as PreparationServices,
    SourceInput as SourcePreparation,
};
#[derive(Clone, Copy, PartialEq)]
enum PositionedParticle {
    Smoke,
    Mixed,
    Vertical,
    /// Persistent paired child released with its source parent; no timer.
    AttachedMixed,
}

#[derive(Debug)]
pub(super) struct Metadata {
    origin: crate::attached_effect_context::Id,
    placement: Placement<Parent>,
    render_flags: u32,
    matrix: Matrix,
    runtime: Runtime,
    physical: PhysicalHeader,
    motion_done: bool,
    gravity_done: bool,
    ground_started: bool,
    particle_contact_done: bool,
    fixed_emission_done: bool,
    reference_emission_done: bool,
    ordinary: OrdinaryHeader,
    cinematic_scope: Option<CinematicScope>,
    immediate: Option<crate::attached_effect_context::Immediate<Parent>>,
}
/// A virtual Flick support must never be registered as an ordinary actor.
#[derive(Clone, Copy, Debug)]
enum Parent {
    Actor(Id),
    Cinematic(CinematicSupport),
}
impl Metadata {
    pub(super) fn callback_pending(&self) -> bool {
        !self.runtime.idle() || self.ordinary.preparing()
    }
    pub(super) fn cinematic_scope(&self) -> Option<CinematicScope> {
        self.cinematic_scope
    }
    pub(super) fn cinematic_support(&self) -> Option<CinematicSupport> {
        match self.placement {
            Placement::Attached {
                recipient: Parent::Cinematic(support),
                ..
            } => Some(support),
            _ => None,
        }
    }
}
/// Dynamic header words cleared by ordinary allocation, distinct from the
/// inline physical payload. Environment/world producers remain prerequisites.
#[derive(Clone, Debug)]
pub struct PhysicalHeader {
    pub velocity: [f32; 3],
    pub previous_velocity: [f32; 3],
    pub plane: [f32; 4],
}
impl PhysicalHeader {
    fn allocated() -> Self {
        Self {
            velocity: [0.; 3],
            previous_velocity: [0.; 3],
            plane: [0.; 4],
        }
    }
}
/// Services execute with the actual actor still in the canonical Session map.
/// A callback prefix is already published; errors retain it and forbid replay.
pub trait Services {
    /// `seconds` is the callback's sample. A physical provider retains its own
    /// acquired clock queries; equal samples in a fixture do not merge clocks.
    fn physical(&mut self, session: &mut Session, actor: Id, seconds: f32) -> Result<(), String>;
    /// Runs after the actual affine has been published, before ANM.
    fn gravity(&mut self, session: &mut Session, actor: Id) -> Result<(), String>;
    fn particle_contact(&mut self, _: &mut Session, _: Id) -> Result<(), String> {
        Err("particle requires its actual post-gravity ground-contact force owner".into())
    }
    fn ground_contact(
        &mut self,
        _: &mut Session,
        _: Id,
        _: &Image,
        _: &crate::effect_ground_emission::Source,
    ) -> Result<(), String> {
        Err("ground effect requires its real contact and child services".into())
    }
    fn reference_emission(&mut self, _: &mut Session, _: Id, _: f32) -> Result<(), String> {
        Err("actual paired-reference context consumer unavailable".into())
    }
    fn fixed_emission(&mut self, _: &mut Session, _: Id, _: f32) -> Result<(), String> {
        Err("fixed emission requires its actual owned channel/context consumer".into())
    }
    fn retire(
        &mut self,
        session: &mut Session,
        actor: Id,
        source: &Image,
        binding: Option<&crate::effect_scene::RetirementBinding>,
    ) -> Result<(), String>;
}
fn borrow<'a>(
    actor: &'a mut Resident,
    references: &'a mut crate::actor_references::Owned,
) -> Result<(&'a mut Runtime, Body<'a, Parent>), String> {
    let metadata = actor
        .timed_effect
        .as_mut()
        .ok_or("timed Session ownership absent")?;
    let parent_matches = match metadata.placement {
        Placement::Attached {
            recipient: Parent::Actor(parent),
            ..
        } => actor.presentation_parent == Some(parent) && metadata.cinematic_scope.is_none(),
        Placement::Attached {
            recipient: Parent::Cinematic(support),
            ..
        } => actor.presentation_parent.is_none() && metadata.cinematic_scope == Some(support.scope),
        Placement::Position(_) => actor.presentation_parent.is_none(),
    };
    if !parent_matches || actor.attachment.is_some() {
        return Err("timed canonical parent relationship changed".into());
    }
    Ok((
        &mut metadata.runtime,
        Body {
            velocity: Some(&mut metadata.physical.velocity),
            fields: actor
                .construction_fields
                .as_mut()
                .ok_or("timed Session fields absent")?,
            seed: &mut actor.seed,
            matrix: &mut metadata.matrix,
            channels: Some(
                actor
                    .channels
                    .as_mut()
                    .ok_or("timed Session channels absent")?,
            ),
            references,
            placement: metadata.placement,
            render_flags: metadata.render_flags,
            immediate_pending: metadata.immediate.is_some(),
        },
    ))
}
impl Session {
    /// Stage the acquired attached profile without native stock admission.
    pub(crate) fn adopt_timed_attached(&mut self, owned: Timed<Id>) -> Result<Id, String> {
        if !matches!(owned.initial.placement, Placement::Attached { .. }) {
            return Err("timed attached constructor requires actual parent binding".into());
        }
        self.adopt_timed(owned)
    }
    /// Stage the acquired positional profile. Caller Session selection and
    /// physical/environment/stock services remain explicit world prerequisites.
    pub(crate) fn adopt_timed_positioned(&mut self, owned: Timed<Id>) -> Result<Id, String> {
        if !matches!(owned.initial.placement, Placement::Position(_)) {
            return Err("timed positional constructor requires actual source position".into());
        }
        self.adopt_timed(owned)
    }
    fn adopt_timed(&mut self, owned: Timed<Id>) -> Result<Id, String> {
        self.adopt_timed_bound(owned.map_parent(Parent::Actor), None)
    }
    /// Transfer an actual unadvanced source-marked body, retaining its virtual
    /// support identity. This does not supply stock admission or a world tick.
    pub fn adopt_cinematic_timed(&mut self, owned: Timed<CinematicSupport>) -> Result<Id, String> {
        let Placement::Attached { recipient, tag, .. } = owned.initial.placement else {
            return Err("cinematic timed body requires its actual virtual support".into());
        };
        if recipient.scope.ticket != self.ticket
            || tag != u32::MAX
            || owned.initial.render_flags != 0x1000
        {
            return Err("cinematic timed body outside its source owner/mark profile".into());
        }
        self.adopt_timed_bound(owned.map_parent(Parent::Cinematic), Some(recipient.scope))
    }
    /// A retirement child keeps the actual source scope while its placement is
    /// positional. Its canonical body does not acquire a fictional actor parent.
    pub fn adopt_cinematic_timed_positioned<K>(
        &mut self,
        owned: Timed<K>,
        scope: CinematicScope,
    ) -> Result<Id, String> {
        if owned.immediate.is_some()
            || scope.ticket != self.ticket
            || !matches!(owned.initial.placement, Placement::Position(_))
            || owned.initial.render_flags != 0x1000
        {
            return Err("cinematic positional body outside its source owner/mark profile".into());
        }
        self.adopt_timed_bound(
            owned.map_parent(|_| unreachable!("validated positional body has no recipient")),
            Some(scope),
        )
    }
    fn adopt_timed_bound(
        &mut self,
        mut owned: Timed<Parent>,
        cinematic_scope: Option<CinematicScope>,
    ) -> Result<Id, String> {
        let parent = match owned.initial.placement {
            Placement::Attached {
                recipient: Parent::Actor(recipient),
                ..
            } => {
                self.get(recipient)
                    .ok_or("timed constructor parent absent or foreign")?;
                Some(recipient)
            }
            Placement::Attached {
                recipient: Parent::Cinematic(support),
                ..
            } => {
                if support.scope.ticket != self.ticket {
                    return Err("timed virtual support belongs to a foreign Session".into());
                }
                None
            }
            Placement::Position(_) => None,
        };
        if owned.runtime.epoch != 0
            || owned.references.sampled()
            || owned.runtime.failure.is_some()
            || !owned.runtime.idle()
            || owned.initial.fields.control_flags & 0x20 == 0
        {
            return Err("timed Session construction requires an unadvanced owner".into());
        }
        // Guard the same actual source fields/payload before any list publication.
        if let Some(binding) = owned.immediate {
            let Parent::Actor(parent) = binding.parent else {
                return Err("ordinary particle needs a real canonical parent".into());
            };
            let parent = self
                .get(parent)
                .and_then(|a| a.timed_effect.as_ref())
                .ok_or("immediate particle parent absent, foreign or not owned")?;
            if parent.runtime.failure.is_some() {
                return Err("immediate particle parent is quarantined".into());
            }
        }
        owned.runtime.preflight(&Body {
            velocity: owned.velocity.as_mut(),
            fields: &mut owned.initial.fields,
            seed: &mut owned.initial.seed,
            matrix: &mut owned.initial.matrix,
            channels: None,
            references: &mut owned.references,
            placement: owned.initial.placement,
            render_flags: owned.initial.render_flags,
            immediate_pending: owned.immediate.is_some(),
        })?;
        let Timed {
            immediate,
            velocity,
            initial,
            runtime,
            references,
        } = owned;
        let flags = DirectFlags {
            active: initial.fields.object_flags,
            personality: initial.fields.configuration[14],
        };
        let mut staged = Session::new(self.ticket);
        staged.next = self.next;
        let id = staged.register_with_mask(
            initial.fields.class,
            &initial.seed,
            &runtime.bindings,
            flags,
            runtime.constructor_mask,
        )?;
        staged
            .specifications
            .insert(id.serial, OwnedSpecification(references));
        staged.bind_state_resources(id, runtime.states.clone())?;
        let channels = initial.fields.channels;
        staged.bind_actor_fields(id, initial.fields)?;
        let actor = staged.residents.get_mut(&id.serial).unwrap();
        // Replace the staging registration's seed with the original owned
        // payload allocation. Nothing else retains a live state copy.
        actor.seed = initial.seed;
        actor.channels = Some(channels);
        actor.presentation_parent = parent;
        actor.acquired_construction = true;
        if parent.is_none() {
            actor.affine_cache = Some(OwnedAffine {
                value: crate::actor_affine::Cache {
                    flags: initial.matrix.flags,
                    matrix: initial.matrix.values,
                },
                pose: affine_pose_words(actor.construction_fields.as_ref().unwrap()),
                external_orientation: true,
            });
        }
        actor.timed_effect = Some(Metadata {
            origin: initial.origin,
            placement: initial.placement,
            render_flags: initial.render_flags,
            matrix: initial.matrix,
            runtime,
            physical: PhysicalHeader {
                velocity: velocity.unwrap_or([0.; 3]),
                ..PhysicalHeader::allocated()
            },
            motion_done: false,
            gravity_done: false,
            ground_started: false,
            particle_contact_done: false,
            fixed_emission_done: false,
            reference_emission_done: false,
            ordinary: OrdinaryHeader::allocated(),
            cinematic_scope,
            immediate,
        });
        self.publish_staged(staged, id)
    }
    /// Last affine cache an attachment support published. The source binds an
    /// attached effect to the parent's prepared cache even when the parent's
    /// later primary motion has already moved its pose words.
    pub(crate) fn timed_attached_cache(
        &self,
        id: Id,
    ) -> Result<(crate::actor_affine::Cache, f32), String> {
        let actor = self.get(id).ok_or("attached support absent or foreign")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("attached support fields absent")?;
        let cache = actor
            .affine_cache
            .as_ref()
            .ok_or("attached support affine not prepared")?;
        Ok((cache.value, fields.scale))
    }
    /// Actual persistent attachment of an ordinary timed body: its parent and
    /// the parent/child reference indices. This is ownership, not a pose.
    pub(crate) fn timed_attached_binding(&self, id: Id) -> Option<(Id, u32, u32)> {
        match self.get(id)?.timed_effect.as_ref()?.placement {
            Placement::Attached {
                recipient: Parent::Actor(parent),
                tag,
                reference,
                ..
            } => Some((parent, tag, reference)),
            _ => None,
        }
    }
    /// Whether any timed body still names this actor as its attachment parent.
    pub(crate) fn has_timed_attached_children(&self, id: Id) -> bool {
        self.residents.values().any(|other| {
            other.timed_effect.as_ref().is_some_and(|timed| {
                timed.immediate.is_some_and(
                    |binding| matches!(binding.parent, Parent::Actor(parent) if parent == id),
                ) || matches!(
                    timed.placement,
                    Placement::Attached {
                        recipient: Parent::Actor(parent),
                        ..
                    } if parent == id
                )
            })
        })
    }
    pub fn timed_effect_origin(&self, id: Id) -> Option<crate::attached_effect_context::Id> {
        Some(self.get(id)?.timed_effect.as_ref()?.origin)
    }
    pub fn cinematic_timed_support(&self, id: Id) -> Option<CinematicSupport> {
        self.get(id)?.timed_effect.as_ref()?.cinematic_support()
    }
    pub fn cinematic_timed_scope(&self, id: Id) -> Option<CinematicScope> {
        self.get(id)?.timed_effect.as_ref()?.cinematic_scope()
    }
    pub fn timed_effect_failure(&self, id: Id) -> Option<&str> {
        self.get(id)?
            .timed_effect
            .as_ref()?
            .runtime
            .failure
            .as_deref()
    }
    /// Canonical physical-header velocity shared by the owned timed profiles.
    pub fn timed_effect_velocity(&self, id: Id) -> Option<[f32; 3]> {
        Some(self.get(id)?.timed_effect.as_ref()?.physical.velocity)
    }
    /// Mutate only at the pending integration boundary, never from a viewer copy.
    pub fn timed_effect_velocity_mut(&mut self, id: Id) -> Result<&mut [f32; 3], String> {
        let metadata = self
            .residents
            .get_mut(&id.serial)
            .filter(|_| id.ticket == self.ticket)
            .and_then(|actor| actor.timed_effect.as_mut())
            .ok_or("timed velocity actor absent or foreign")?;
        if !metadata.runtime.awaiting_physical() {
            return Err("timed velocity integration is not pending".into());
        }
        Ok(&mut metadata.physical.velocity)
    }
    pub fn timed_effect_fade(&self, id: Id) -> Option<[f32; 4]> {
        Some(self.get(id)?.timed_effect.as_ref()?.runtime.fade)
    }
    /// Current canonical parameters only; a renderer must consume this owner.
    pub fn timed_effect_uv_offset(&self, id: Id) -> Option<[f32; 2]> {
        let actor = self.get(id)?;
        actor.timed_effect.as_ref()?.runtime.render.uv(&actor.seed)
    }
    pub fn timed_effect_vertical_fade(&self, id: Id) -> Option<[f32; 2]> {
        Some(
            self.get(id)?
                .timed_effect
                .as_ref()?
                .runtime
                .render
                .fade()?
                .values,
        )
    }
    pub fn timed_effect_render_flags(&self, id: Id) -> Option<u32> {
        Some(self.get(id)?.timed_effect.as_ref()?.render_flags)
    }
    pub fn timed_effect_vertical(&self, id: Id) -> Option<crate::vertical_fade::Playback> {
        self.get(id)?
            .timed_effect
            .as_ref()?
            .runtime
            .render
            .fade()
            .copied()
    }
    pub fn timed_effect_hidden(&self, id: Id) -> Option<bool> {
        Some(self.get(id)?.timed_effect.as_ref()?.runtime.hidden)
    }
    pub fn timed_effect_transparency(&self, id: Id) -> Option<f32> {
        Some(self.get(id)?.timed_effect.as_ref()?.runtime.transparency)
    }
    pub fn timed_effect_matrix(&self, id: Id) -> Option<Matrix> {
        Some(self.get(id)?.timed_effect.as_ref()?.matrix)
    }
    pub fn timed_effect_physical_header(&self, id: Id) -> Option<&PhysicalHeader> {
        Some(&self.get(id)?.timed_effect.as_ref()?.physical)
    }
    /// Required motion boundary over the actual owned header and inline block.
    /// The caller supplies the independently resolved physical clock sample.
    pub fn advance_timed_effect_motion(&mut self, id: Id, seconds: f64) -> Result<(), String> {
        let m = self
            .get(id)
            .and_then(|a| a.timed_effect.as_ref())
            .ok_or("timed physical header absent")?;
        if m.motion_done {
            return Err("timed owned motion already consumed".into());
        }
        let header = m.physical.clone();
        let (seed, fields) = self.timed_effect_physical_fields(id)?;
        let p = crate::effect_actor::physical_data(seed)?;
        let p: [f32; 15] = std::array::from_fn(|i| {
            f32::from_bits(u32::from_le_bytes(p[i * 4..i * 4 + 4].try_into().unwrap()))
        });
        let motion = crate::mecc_motion::integrate_with_time(
            crate::mecc_motion::Motion {
                position: fields.position,
                velocity: header.velocity,
                previous_velocity: header.previous_velocity,
                force: [p[6], p[7], p[8]],
                mass: p[2],
                speed_limit: p[10],
                force_time_limit: p[11],
                stored_dt: p[5],
            },
            seconds,
            false,
            false,
            crate::arithmetic::Precision::Double53,
        )?;
        fields.position = motion.position;
        let data = seed.storage.data_mut().unwrap();
        data[0xb4..0xb8].copy_from_slice(&motion.stored_dt.to_le_bytes());
        data[0xcc..0xd0].copy_from_slice(&motion.force_time_limit.to_le_bytes());
        for (i, v) in motion.force.into_iter().enumerate() {
            data[0xb8 + i * 4..0xbc + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        let header = &mut self
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .timed_effect
            .as_mut()
            .unwrap()
            .physical;
        header.velocity = motion.velocity;
        header.previous_velocity = motion.previous_velocity;
        self.residents
            .get_mut(&id.serial)
            .unwrap()
            .timed_effect
            .as_mut()
            .unwrap()
            .motion_done = true;
        Ok(())
    }
    /// Gravity follows the affine store and uses the retained physical header.
    /// No contact/terrain update or world admission is supplied by this method.
    pub fn apply_timed_effect_gravity(&mut self, id: Id) -> Result<(), String> {
        let actor = self
            .get(id)
            .ok_or("timed gravity actor absent or foreign")?;
        let m = actor
            .timed_effect
            .as_ref()
            .ok_or("timed gravity metadata absent")?;
        if !m.runtime.awaiting_gravity()
            || !m.motion_done
            || m.gravity_done
            || actor
                .construction_fields
                .as_ref()
                .is_none_or(|f| f.control_flags & 0x80 == 0)
        {
            return Err("timed gravity service is not pending".into());
        }
        let header = m.physical.clone();
        let actor = self.residents.get_mut(&id.serial).unwrap();
        let p = crate::effect_actor::physical_data(&actor.seed)?;
        let words: [u32; 15] =
            std::array::from_fn(|i| u32::from_le_bytes(p[i * 4..i * 4 + 4].try_into().unwrap()));
        let p = words.map(f32::from_bits);
        let gravity = crate::mecc_gravity::apply(
            crate::mecc_gravity::Input {
                force: [p[6], p[7], p[8]],
                velocity: header.velocity,
                normal: [header.plane[0], header.plane[1], header.plane[2]],
                gravity_mass: p[1],
                mass: p[2],
                friction_limit: p[12],
                damping_xy: p[13],
                damping_z: p[14],
                force_time_limit: p[11],
                object_flags: actor.construction_fields.as_ref().unwrap().object_flags,
                physics_flags: words[0],
                project_contact: true,
            },
            crate::arithmetic::Precision::Double53,
        )?;
        actor.timed_effect.as_mut().unwrap().gravity_done = true;
        let data = actor.seed.storage.data_mut().unwrap();
        data[0xcc..0xd0].copy_from_slice(&gravity.force_time_limit.to_le_bytes());
        for (i, v) in gravity.force.into_iter().enumerate() {
            data[0xb8 + i * 4..0xbc + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        Ok(())
    }
    /// The physical provider can mutate the actual inline fields/payload only
    /// at its pending boundary; this is not a general readiness override.
    pub fn timed_effect_physical_fields(
        &mut self,
        id: Id,
    ) -> Result<(&mut Seed, &mut crate::actor_fields::Fields), String> {
        self.get(id)
            .ok_or("timed physical actor absent or foreign")?;
        let actor = self.residents.get_mut(&id.serial).unwrap();
        let metadata = actor
            .timed_effect
            .as_ref()
            .ok_or("timed physical ownership absent")?;
        if !metadata.runtime.awaiting_physical()
            || actor
                .construction_fields
                .as_ref()
                .is_none_or(|f| f.control_flags & 0x80 == 0)
        {
            return Err("timed physical service is not pending".into());
        }
        Ok((&mut actor.seed, actor.construction_fields.as_mut().unwrap()))
    }
    pub fn smoke_particle_ids(&self) -> Vec<Id> {
        self.list(0)
            .into_iter()
            .filter(|id| {
                self.get(*id)
                    .and_then(|a| a.timed_effect.as_ref())
                    .is_some_and(|m| m.runtime.smoke_particle())
            })
            .collect()
    }
    /// Canonical smoke descendants and completed positional impact births use
    /// the same source class867 material/geometry consumer, with distinct owners.
    pub fn particle_draw_ids(&self) -> Vec<Id> {
        self.list(0)
            .into_iter()
            .filter(|id| {
                self.get(*id).is_some_and(|a| {
                    a.timed_effect.as_ref().is_some_and(|m| {
                        m.runtime.smoke_particle()
                            || ((m.runtime.mixed_draw() || m.runtime.vertical_particle())
                                && m.cinematic_scope.is_none())
                    }) || a.positional_impact.as_ref().is_some_and(|m| m.complete)
                })
            })
            .collect()
    }
    pub fn particle_draw_state(
        &self,
        id: Id,
    ) -> Result<Option<crate::smoke_particle_draw::State>, String> {
        if self.get(id).is_some_and(|a| a.positional_impact.is_some()) {
            self.positional_impact_draw_state(id)
        } else if self
            .get(id)
            .and_then(|a| a.timed_effect.as_ref())
            .is_some_and(|m| m.runtime.vertical_particle())
        {
            self.vertical_particle_draw_state(id)
        } else if self
            .get(id)
            .and_then(|a| a.timed_effect.as_ref())
            .is_some_and(|m| m.runtime.mixed_draw())
        {
            self.mixed_particle_draw_state(id)
        } else {
            self.smoke_particle_draw_state(id)
        }
    }
    /// The acquired common and separate state78 effect passes have distinct
    /// flag gates. Outer visibility/model selection remain caller prerequisites.
    pub fn smoke_particle_draw_state(
        &self,
        id: Id,
    ) -> Result<Option<crate::smoke_particle_draw::State>, String> {
        let actor = self.get(id).ok_or("smoke draw actor absent or foreign")?;
        let m = actor
            .timed_effect
            .as_ref()
            .ok_or("smoke draw ownership absent")?;
        if !m.runtime.smoke_particle()
            || !matches!(m.placement, Placement::Position(_))
            || !self.list(0).contains(&id)
        {
            return Err("smoke draw outside acquired canonical profile".into());
        }
        if m.runtime.failure.is_some() || !m.runtime.idle() {
            return Err("smoke draw callback pending or quarantined".into());
        }
        let f = actor
            .construction_fields
            .as_ref()
            .ok_or("smoke draw header absent")?;
        if actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 78
            || actor
                .seed
                .storage
                .data()
                .is_none_or(|data| data.len() != 268)
            || f.class != actor.class
        {
            return Err("smoke draw header/payload profile changed".into());
        }
        let world = u8::from(f.object_flags & 0x4000c080 == 0);
        let effect = u8::from(f.object_flags & 0x8000 == 0 && m.render_flags & 0x1000 != 0);
        let passes = world + effect;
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
    /// Destroy only a completed expired smoke child whose actual origin retired.
    /// This is a cleanup-phase operation, not a common-world traversal.
    pub fn destroy_expired_smoke_particle(
        &mut self,
        id: Id,
        contexts: &crate::attached_effect_context::Pool<Id>,
    ) -> Result<crate::timed_effect_object::Destruction, String> {
        self.destroy_expired_positioned_particle(id, contexts, PositionedParticle::Smoke)
    }
    /// Scoped expiry cleanup for acquired mixed bodies. This is not the global
    /// native dead-object/parent-propagation walk. Pending dependents refuse.
    pub fn destroy_expired_mixed_particle(
        &mut self,
        id: Id,
        contexts: &crate::attached_effect_context::Pool<Id>,
    ) -> Result<crate::timed_effect_object::Destruction, String> {
        self.destroy_expired_positioned_particle(id, contexts, PositionedParticle::Mixed)
    }
    /// Independent ordinary vertical particle after its real callback expiry
    /// and origin retirement. Common pointer/list/resource guards remain active.
    pub fn destroy_expired_vertical_particle(
        &mut self,
        id: Id,
        contexts: &crate::attached_effect_context::Pool<Id>,
    ) -> Result<crate::timed_effect_object::Destruction, String> {
        self.destroy_expired_positioned_particle(id, contexts, PositionedParticle::Vertical)
    }
    /// Teardown of a persistent paired child whose source parent is being
    /// released. The body owns no timer; the composing owner retires the parent.
    /// Its retired origin, idle callback and independent cleanup profile are
    /// still required, as for an expired particle.
    pub fn destroy_attached_mixed_particle(
        &mut self,
        id: Id,
        contexts: &crate::attached_effect_context::Pool<Id>,
    ) -> Result<crate::timed_effect_object::Destruction, String> {
        self.destroy_expired_positioned_particle(id, contexts, PositionedParticle::AttachedMixed)
    }
    fn destroy_expired_positioned_particle(
        &mut self,
        id: Id,
        contexts: &crate::attached_effect_context::Pool<Id>,
        kind: PositionedParticle,
    ) -> Result<crate::timed_effect_object::Destruction, String> {
        let attached = kind == PositionedParticle::AttachedMixed;
        let actor = self
            .get(id)
            .ok_or("expired particle actor absent or foreign")?;
        let m = actor
            .timed_effect
            .as_ref()
            .ok_or("expired particle ownership absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("expired particle header absent")?;
        let data = actor
            .seed
            .storage
            .data()
            .ok_or("expired particle payload absent")?;
        let lists = self
            .links
            .memberships(id.serial)
            .into_iter()
            .map(|(_, list)| list)
            .collect::<Vec<_>>();
        let expected = (0..14)
            .rev()
            .filter(|bit| m.runtime.constructor_mask & (1 << bit) != 0)
            .map(|bit| bit + 1)
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        if self.common_walk_running
            || self.common_walk_failure.is_some()
            || !(match kind {
                PositionedParticle::Smoke => m.runtime.expired_smoke(),
                PositionedParticle::Mixed => m.runtime.expired_mixed(),
                PositionedParticle::Vertical => m.runtime.expired_vertical(),
                PositionedParticle::AttachedMixed => false,
            })
            || m.cinematic_scope.is_some()
            || m.immediate.is_some()
            || m.ordinary.preparing()
            || m.ordinary.footprint.is_some()
            || if attached {
                !matches!(m.placement, Placement::Attached { .. })
            } else {
                !matches!(m.placement, Placement::Position(_))
            }
            || !contexts.retired(m.origin)
            || !contexts.uses_image(&m.runtime.source)
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 78
            || data.len() != 268
            || data[0xf8..0x10c].iter().any(|v| *v != 0)
            || !attached && fields.object_flags & 0x8000 == 0
            || fields.control_flags & 0x20 != 0
            || fields.configuration[14] & 0x20 != 0
            || fields.shadow.is_some()
            || fields.action != 0
            || actor.attachment.is_some()
            // An attached body keeps its source parent as presentation parent.
            || !attached && actor.presentation_parent.is_some()
            || lists != expected
            || !self.specifications.contains_key(&id.serial)
            || !self.state_resources.contains_key(&id.serial)
            || self.declarations.values().any(|declared| *declared == id)
            || self.residents.values().any(|other| {
                other.presentation_parent == Some(id)
                    || other
                        .attachment
                        .is_some_and(|attachment| attachment.parent == id)
                    || other.timed_effect.as_ref().is_some_and(|timed|
                        timed.immediate.is_some_and(|binding|
                            matches!(binding.parent, Parent::Actor(parent) if parent==id))
                        || matches!(timed.placement,Placement::Attached {recipient:Parent::Actor(parent),..} if parent==id))
            })
        {
            return Err("particle destruction requires completed expiry, retired origin and acquired independent cleanup profile".into());
        }
        let result = crate::timed_effect_object::Destruction {
            origin: m.origin,
            payload_bytes: data.len(),
            registrations: lists.len(),
        };
        // Recheck all immutable callback/payload guards before any ownership leaves.
        {
            let actor = self.residents.get_mut(&id.serial).unwrap();
            let references = &mut self.specifications.get_mut(&id.serial).unwrap().0;
            let (runtime, body) = borrow(actor, references)?;
            runtime.preflight(&body)?;
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        // The raw optional blocks are absent. The acquired fade allocation is
        // typed Rust ownership; drop it before the inline payload, as in the
        // state78 destructor. Mesh/specification and registration owners follow.
        drop(actor.timed_effect.take());
        actor
            .seed
            .storage
            .transition_with(0, |_, _| Ok(()))
            .expect("checked expired particle teardown into empty storage is infallible");
        self.specifications.remove(&id.serial);
        self.state_resources.remove(&id.serial);
        let removed = self.links.remove_object(id.serial);
        debug_assert_eq!(removed, result.registrations);
        self.residents.remove(&id.serial);
        Ok(result)
    }
    /// Complete acquired detached smoke callback using the common actual header,
    /// motion, affine and gravity owners. Clock producers remain caller-owned.
    /// The physical clock is required only if this callback reaches integration.
    pub fn advance_smoke_particle(
        &mut self,
        id: Id,
        seconds: f32,
        physical_seconds: Option<f64>,
        stamp: &mut crate::animation_epoch::Stamp,
    ) -> Result<Step, String> {
        let m = self
            .get(id)
            .and_then(|a| a.timed_effect.as_ref())
            .ok_or("smoke particle owner absent or foreign")?;
        if !m.runtime.smoke_particle() || !matches!(m.placement, Placement::Position(_)) {
            return Err("callback outside acquired detached smoke particle".into());
        }
        struct Source {
            physical_seconds: Option<f64>,
        }
        impl Services for Source {
            fn physical(&mut self, session: &mut Session, id: Id, _: f32) -> Result<(), String> {
                session.advance_timed_effect_motion(
                    id,
                    self.physical_seconds
                        .ok_or("smoke physical clock producer absent")?,
                )
            }
            fn gravity(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
                session.apply_timed_effect_gravity(id)
            }
            fn retire(
                &mut self,
                _: &mut Session,
                _: Id,
                _: &Image,
                binding: Option<&crate::effect_scene::RetirementBinding>,
            ) -> Result<(), String> {
                // This complete source frame has no retirement program. The
                // native callback marks it dead without requesting another effect.
                if binding.is_some() {
                    Err("smoke retirement program outside acquired frame".into())
                } else {
                    Ok(())
                }
            }
        }
        self.advance_timed_effect(id, seconds, stamp, &mut Source { physical_seconds })
    }
    /// Supplied object-local time and shared ANM stamp, not a world scheduler.
    /// The actor remains visible to the required real service and nested calls
    /// refuse while its callback is pending. No service is replayed after error.
    /// Execute only the current callback's real position-only fixed channel.
    /// A failed context consumer retains the source clock prefix and quarantines
    /// this owner; neither a retry nor an acknowledgement-only service may pass.
    pub fn emit_timed_fixed(
        &mut self,
        id: Id,
        seconds: f32,
        mut emit: impl FnMut(
            &mut Session,
            &crate::mecc_smoke_effect::Emission,
            [f32; 3],
        ) -> Result<(), String>,
    ) -> Result<(), String> {
        let actor = self.get(id).ok_or("fixed emitter absent or foreign")?;
        let position = actor
            .construction_fields
            .as_ref()
            .ok_or("fixed emitter fields absent")?
            .position;
        let m = actor
            .timed_effect
            .as_ref()
            .ok_or("fixed emitter owner absent")?;
        if m.fixed_emission_done || !m.runtime.fixed_emission_pending() {
            return Err("fixed channel is not pending or was already consumed".into());
        }
        let m = self
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .timed_effect
            .as_mut()
            .unwrap();
        m.fixed_emission_done = true;
        let mut fixed = m.runtime.fixed_emission.take().unwrap();
        let result = fixed.clock.emit_with(seconds, position, |point| {
            emit(self, &fixed.registration, point)
        });
        let result = result.map_err(|error| match error {
            crate::effect_emission::Error::Clock(error) => error.to_owned(),
            crate::effect_emission::Error::Consumer(error) => error,
        });
        let m = self
            .residents
            .get_mut(&id.serial)
            .ok_or("fixed emitter removed during context consumer")?
            .timed_effect
            .as_mut()
            .ok_or("fixed emitter ownership removed")?;
        m.runtime.fixed_emission = Some(fixed);
        if let Err(error) = &result {
            m.runtime.failure = Some(error.clone());
        }
        result
    }
    /// Execute only the current source56 bank inside its pending canonical
    /// callback. Required consumer calls precede the next channel's RNG draws.
    pub fn emit_timed_references(
        &mut self,
        id: Id,
        seconds: f32,
        random: &mut crate::audio_parameters::Random,
        mut consume: impl FnMut(
            &mut Session,
            &Image,
            &crate::effect_scene::EmissionConfiguration,
            crate::effect_reference_emission::Selected,
            &mut crate::audio_parameters::Random,
        ) -> Result<(), String>,
    ) -> Result<(), String> {
        let m = self
            .get(id)
            .and_then(|a| a.timed_effect.as_ref())
            .ok_or("reference emitter absent or foreign")?;
        if m.reference_emission_done || !m.runtime.reference_emission_pending() {
            return Err("reference bank is not pending or was already consumed".into());
        }
        let source = m.runtime.source.clone();
        let m = self
            .residents
            .get_mut(&id.serial)
            .unwrap()
            .timed_effect
            .as_mut()
            .unwrap();
        m.reference_emission_done = true;
        let mut bank = m
            .runtime
            .reference_emission
            .take()
            .ok_or("reference bank owner absent")?;
        let result = bank.emit(seconds, random, |_, configuration, selected, random| {
            consume(self, &source, configuration, selected, random)
        });
        self.residents
            .get_mut(&id.serial)
            .and_then(|a| a.timed_effect.as_mut())
            .ok_or("reference emitter removed during its consumer")?
            .runtime
            .reference_emission = Some(bank);
        result
    }
    pub fn advance_timed_effect(
        &mut self,
        id: Id,
        seconds: f32,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl Services,
    ) -> Result<Step, String> {
        if self.cinematic_timed_scope(id).is_some() {
            return Err("cinematic timed callback needs its current virtual support".into());
        }
        self.advance_timed_effect_bound(id, seconds, stamp, services)
    }
    fn advance_timed_effect_bound(
        &mut self,
        id: Id,
        seconds: f32,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl Services,
    ) -> Result<Step, String> {
        self.get(id).ok_or("timed actor absent or foreign")?;
        let boundary = {
            let actor = self.residents.get_mut(&id.serial).unwrap();
            let references = &mut self
                .specifications
                .get_mut(&id.serial)
                .ok_or("timed references absent")?
                .0;
            let (runtime, mut body) = borrow(actor, references)?;
            let boundary = runtime.begin(&mut body, seconds)?;
            if boundary != Boundary::Inactive {
                let m = actor.timed_effect.as_mut().unwrap();
                m.motion_done = false;
                m.gravity_done = false;
                m.ground_started = false;
                m.particle_contact_done = false;
                m.fixed_emission_done = false;
                m.reference_emission_done = false;
            }
            boundary
        };
        if boundary == Boundary::Inactive {
            return Ok(Step::Inactive);
        }
        let mut result = match boundary {
            Boundary::Physical => services.physical(self, id, seconds),
            Boundary::Retirement => {
                let m = self.get(id).unwrap().timed_effect.as_ref().unwrap();
                let source = m.runtime.source.clone();
                let binding = m.runtime.retirement.clone();
                services.retire(self, id, &source, binding.as_ref())
            }
            Boundary::Animation => Ok(()),
            Boundary::Inactive => unreachable!(),
        };
        if boundary == Boundary::Physical {
            let actor = self
                .residents
                .get_mut(&id.serial)
                .ok_or("timed actor removed during motion service")?;
            let references = &mut self
                .specifications
                .get_mut(&id.serial)
                .ok_or("timed references removed during motion service")?
                .0;
            let (runtime, mut body) = borrow(actor, references)?;
            result = runtime.finish_motion(&mut body, result);
            self.refresh_timed_cache(id)?;
            if result.is_ok() {
                result = services.gravity(self, id);
            }
            if result.is_ok()
                && self
                    .get(id)
                    .unwrap()
                    .timed_effect
                    .as_ref()
                    .unwrap()
                    .runtime
                    .particle_contact
            {
                result = services.particle_contact(self, id);
            }
            if result.is_ok() {
                let metadata = self.get(id).unwrap().timed_effect.as_ref().unwrap();
                let ground = metadata
                    .runtime
                    .ground
                    .as_ref()
                    .map(|ground| (ground.clone(), metadata.runtime.source.clone()));
                if let Some((ground, source)) = ground {
                    result = services.ground_contact(self, id, &source, &ground);
                }
            }
        }
        if result.is_ok()
            && self
                .get(id)
                .unwrap()
                .timed_effect
                .as_ref()
                .is_some_and(|m| {
                    m.runtime.fixed_emission.is_some() || m.runtime.reference_emission.is_some()
                })
        {
            let needed = {
                let actor = self.residents.get_mut(&id.serial).unwrap();
                let references = &mut self.specifications.get_mut(&id.serial).unwrap().0;
                let (runtime, mut body) = borrow(actor, references)?;
                runtime.prepare_shape(&mut body, seconds)
            };
            result = match needed {
                Ok(true) => {
                    self.refresh_timed_cache(id)?;
                    let reference = self
                        .get(id)
                        .unwrap()
                        .timed_effect
                        .as_ref()
                        .unwrap()
                        .runtime
                        .reference_emission
                        .is_some();
                    let response = if reference {
                        services.reference_emission(self, id, seconds)
                    } else {
                        services.fixed_emission(self, id, seconds)
                    };
                    if response.is_ok()
                        && !self
                            .get(id)
                            .ok_or("emitter removed during service")?
                            .timed_effect
                            .as_ref()
                            .is_some_and(|m| {
                                if reference {
                                    m.reference_emission_done
                                } else {
                                    m.fixed_emission_done
                                }
                            })
                    {
                        Err(if reference {
                            "reference emission consumer did not execute its owned bank"
                        } else {
                            "fixed emission consumer did not execute its owned channel"
                        }
                        .into())
                    } else {
                        response
                    }
                }
                Ok(false) => Ok(()),
                Err(error) => Err(error),
            };
        }
        self.get(id)
            .ok_or("timed actor removed during required service")?;
        let actor = self.residents.get_mut(&id.serial).unwrap();
        let references = &mut self
            .specifications
            .get_mut(&id.serial)
            .ok_or("timed references removed during service")?
            .0;
        let (runtime, mut body) = borrow(actor, references)?;
        let next = runtime.finish(&mut body, seconds, stamp, result);
        // Preserve even a late reference failure's actual acquired stamp.
        self.refresh_timed_cache(id)?;
        next
    }
    fn refresh_timed_cache(&mut self, id: Id) -> Result<(), String> {
        let actor = self
            .residents
            .get_mut(&id.serial)
            .ok_or("timed actor removed during callback")?;
        let metadata = actor
            .timed_effect
            .as_ref()
            .ok_or("timed metadata removed during callback")?;
        actor.mecc_animation_stamp = metadata.runtime.epoch;
        // Only an actual callback matrix write refreshes the derived cache.
        // A physical move without that writer leaves the old pose token stale.
        // Completed matrix stores also survive a later ANM/reference failure.
        if metadata.runtime.matrix_written && matches!(metadata.placement, Placement::Position(_)) {
            actor.affine_cache = Some(OwnedAffine {
                value: crate::actor_affine::Cache {
                    flags: metadata.matrix.flags,
                    matrix: metadata.matrix.values,
                },
                pose: affine_pose_words(actor.construction_fields.as_ref().unwrap()),
                external_orientation: true,
            });
        }
        Ok(())
    }
    /// Shared bounded ordinary preparation: callback/retirement precedes the
    /// actual parent binding even when the actor becomes marked this pass.
    pub fn prepare_timed_attached(
        &mut self,
        id: Id,
        support: Matrix,
        support_scale: f32,
        seconds: f32,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl Services,
    ) -> Result<Step, String> {
        if self.cinematic_timed_scope(id).is_some() {
            return Err("ordinary timed preparation cannot bind a virtual Flick support".into());
        }
        self.prepare_timed_parented_bound(id, support, support_scale, seconds, stamp, services)
    }
    /// Reuse the acquired parented callback on the actual canonical body. The
    /// matrix belongs to this exact source support; its native source scale is
    /// one. No ordinary parent ID, epoch, world admission or RNG is fabricated.
    pub fn prepare_cinematic_timed(
        &mut self,
        id: Id,
        support: CinematicSupport,
        matrix: Matrix,
        seconds: f32,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl Services,
    ) -> Result<Step, String> {
        if support.scope.ticket != self.ticket || self.cinematic_timed_support(id) != Some(support)
        {
            return Err("cinematic timed preparation has a stale or foreign support".into());
        }
        self.prepare_timed_parented_bound(id, matrix, 1., seconds, stamp, services)
    }
    fn prepare_timed_parented_bound(
        &mut self,
        id: Id,
        support: Matrix,
        support_scale: f32,
        seconds: f32,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl Services,
    ) -> Result<Step, String> {
        self.get(id)
            .ok_or("timed parented actor absent or foreign")?;
        {
            let actor = self.residents.get_mut(&id.serial).unwrap();
            let references = &mut self
                .specifications
                .get_mut(&id.serial)
                .ok_or("timed parented references absent")?
                .0;
            let (runtime, mut body) = borrow(actor, references)?;
            if !runtime.begin_parented(&mut body, support, support_scale, seconds)? {
                return Ok(Step::Inactive);
            }
        }
        let next = self.advance_timed_effect_bound(id, seconds, stamp, services)?;
        let actor = self
            .residents
            .get_mut(&id.serial)
            .ok_or("timed actor removed during preparation")?;
        let references = &mut self
            .specifications
            .get_mut(&id.serial)
            .ok_or("timed preparation references absent")?
            .0;
        let (runtime, mut body) = borrow(actor, references)?;
        runtime.finish_parented(&mut body, support, support_scale, seconds)?;
        let metadata = actor.timed_effect.as_ref().unwrap();
        actor.affine_cache = Some(OwnedAffine {
            value: crate::actor_affine::Cache {
                flags: metadata.matrix.flags,
                matrix: metadata.matrix.values,
            },
            pose: affine_pose_words(actor.construction_fields.as_ref().unwrap()),
            external_orientation: true,
        });
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        animation_epoch::Stamp,
        attached_effect_context::{Creation, Pool},
        audio_parameters::Random,
        effect_actor::Template,
        scene_resources::SceneResources,
    };
    type PhaseControls = Arc<std::collections::BTreeMap<(u32, u32, u32, u32), Vec<u32>>>;
    #[test]
    #[ignore = "Requires GIANTS_NPC_ROOT and GIANTS_RIPPER_BIND_CONTROLS; actual source constructors/first callbacks/shared lock, no ordinary world/contact/render admission"]
    fn canonical_immediate_particles_keep_source_random_order_and_actual_temporary_binding() {
        struct Required;
        impl Services for Required {
            fn physical(&mut self, _: &mut Session, _: Id, _: f32) -> Result<(), String> {
                Err("required actual physical service unavailable".into())
            }
            fn gravity(&mut self, _: &mut Session, _: Id) -> Result<(), String> {
                Err("required actual gravity service unavailable".into())
            }
            fn retire(
                &mut self,
                _: &mut Session,
                _: Id,
                _: &Image,
                _: Option<&crate::effect_scene::RetirementBinding>,
            ) -> Result<(), String> {
                Err("required actual retirement unavailable".into())
            }
        }
        fn words(session: &Session, id: Id) -> Vec<u32> {
            let actor = session.get(id).unwrap();
            let f = actor.construction_fields.as_ref().unwrap();
            let m = actor.timed_effect.as_ref().unwrap();
            let d = actor.seed.storage.data().unwrap();
            let word = |at| u32::from_le_bytes(d[at..at + 4].try_into().unwrap());
            let mut out = vec![
                actor.class as u32,
                f.object_flags,
                f.response_flags,
                f.control_flags,
                m.render_flags,
                f.scale.to_bits(),
                m.runtime.transparency.to_bits(),
            ];
            out.extend(
                f.position
                    .into_iter()
                    .chain(f.current)
                    .chain(f.previous)
                    .chain(f.angles)
                    .map(f32::to_bits),
            );
            out.push(m.matrix.flags);
            out.extend(m.matrix.values.map(f32::to_bits));
            out.extend([4, 8, 0x10, 0x14].map(word));
            out.extend(m.runtime.fade.map(f32::to_bits));
            out.extend((0xa0..0xdc).step_by(4).map(word));
            out
        }
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        let image = Arc::new(
            resources
                .classes
                .models
                .effects
                .last()
                .unwrap()
                .image
                .clone(),
        );
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_BIND_CONTROLS").unwrap())
                .unwrap();
        let mut controls =
            std::collections::BTreeMap::<String, std::collections::BTreeMap<usize, Vec<u32>>>::new(
            );
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let name = parts.next().unwrap().to_owned();
            let row = parts.map(|v| v.parse().unwrap()).collect::<Vec<u32>>();
            assert_eq!(row.len(), 183);
            controls
                .entry(name)
                .or_default()
                .insert(row[0] as usize, row);
        }
        let mut checked = 0;
        let motion_controls = std::env::var_os("GIANTS_RIPPER_PARTICLE_MOTION_CONTROLS")
            .map(|path| std::fs::read_to_string(path).unwrap())
            .map(|text| {
                text.lines()
                    .map(|line| {
                        let mut parts = line.split_whitespace();
                        let name = parts.next().unwrap().to_owned();
                        let ordinal = parts.next().unwrap().parse::<usize>().unwrap();
                        let frame = parts.next().unwrap().parse::<usize>().unwrap();
                        let words = parts.map(|v| v.parse::<u32>().unwrap()).collect::<Vec<_>>();
                        assert_eq!(words.len(), 70);
                        ((name, ordinal, frame), words)
                    })
                    .collect::<std::collections::BTreeMap<_, _>>()
            });
        let terrain_bytes = std::fs::read(root.join("Bin/w_Story2.gzp")).unwrap();
        let mut terrain = giants_formats::gti::parse(
            &giants_formats::gzp::Archive::parse(&terrain_bytes)
                .unwrap()
                .read("Story2.gti")
                .unwrap(),
        )
        .unwrap();
        // Same supplied static/no-ripple terrain preparation as the PC fixture.
        for tag in &mut terrain.tags {
            if *tag == 7 {
                *tag = 4;
            }
        }
        for (case, (name, expected)) in controls.into_iter().enumerate() {
            let mut session = Session::new(800 + case as u64);
            let mut pool = Pool::<Id>::new(session.ticket(), Some(image.clone()));
            let mut random = Random(17);
            let request = crate::enemy_projectile::impact_effect(
                u32::from(name == "fx_ripper_large_explode"),
                [1.25, -2.5, 3.75],
            )
            .unwrap();
            assert_eq!(request.name, name);
            let (Creation::Prepared(origin), _) = pool
                .prepare_enemy_projectile_impact_invariant(&request, &mut random)
                .unwrap()
            else {
                panic!()
            };
            let source = pool.get(origin).unwrap().program.as_ref().unwrap().clone();
            let mut owners = Vec::new();
            let mut children = Vec::new();
            let mut at = 0;
            while source.records[at].opcode != 0x0b {
                let record = &source.records[at];
                assert_eq!(record.opcode, 3);
                let body = crate::timed_effect_object::Timed::mixed_root_object(
                    &resources,
                    origin,
                    pool.get(origin).unwrap(),
                    record.offset,
                    &mut random,
                )
                .unwrap();
                let parent = session.adopt_timed_positioned(body).unwrap();
                owners.push(parent);
                at += 2;
                while source.records[at].opcode != 7 {
                    let r = &source.records[at];
                    if r.opcode == 0x10 {
                        let end = r.bytes[5..].iter().position(|v| *v == 0).unwrap() + 5;
                        let label = std::str::from_utf8(&r.bytes[5..end]).unwrap();
                        let offset = image.find(label).unwrap().1.offset;
                        let binding = crate::attached_effect_context::Immediate {
                            parent,
                            reference: u32::from_le_bytes(r.bytes[1..5].try_into().unwrap()),
                            own_reference: u32::from_le_bytes(
                                r.bytes[end + 1..end + 5].try_into().unwrap(),
                            ),
                        };
                        let actor = session.get(parent).unwrap();
                        let f = actor.construction_fields.as_ref().unwrap();
                        let (Creation::Prepared(child_origin), _) = pool
                            .prepare_immediate_offset_invariant(
                                offset,
                                crate::attached_effect_context::ImmediateInput {
                                    binding,
                                    position: f.position,
                                    object_flags: f.object_flags,
                                    render_flags: session
                                        .timed_effect_render_flags(parent)
                                        .unwrap(),
                                },
                                &mut random,
                            )
                            .unwrap()
                        else {
                            panic!()
                        };
                        let expected = &expected[&owners.len()];
                        assert_eq!(random.0, expected[1], "actual child constructor RNG entry");
                        assert_eq!(
                            (binding.reference, binding.own_reference),
                            (expected[2], expected[3])
                        );
                        let body = crate::timed_effect_object::Timed::immediate_particle_object(
                            &resources,
                            child_origin,
                            pool.get(child_origin).unwrap(),
                            &mut random,
                        )
                        .unwrap();
                        let child = session.adopt_timed_positioned(body).unwrap();
                        pool.release_prepared(child_origin).unwrap();
                        assert_eq!(session.timed_effect_immediate_binding(child), Some(binding));
                        assert_eq!(&words(&session, child), &expected[6..65]);
                        let data = session.get(child).unwrap().seed.storage.data().unwrap();
                        assert_eq!(
                            u32::from_le_bytes(data[0x1c..0x20].try_into().unwrap()),
                            expected[4]
                        );
                        children.push((child, owners.len()));
                        owners.push(child);
                    }
                    at += 1;
                }
                at += 1;
            }
            assert_eq!(
                random.0,
                expected.values().next().unwrap()[5],
                "complete source first-phase RNG"
            );
            let mut stamp = Stamp::default();
            for &id in &owners {
                assert_eq!(
                    session
                        .advance_timed_effect(id, 0.01, &mut stamp, &mut Required)
                        .unwrap(),
                    Step::FirstFrame
                );
            }
            for (child, ordinal) in children {
                let expected = &expected[&ordinal];
                assert_eq!(&words(&session, child), &expected[65..124]);
                assert!(
                    session
                        .advance_timed_effect(child, 0.01, &mut stamp, &mut Required)
                        .unwrap_err()
                        .contains("one-shot placement")
                );
                session.bind_immediate_timed(child).unwrap();
                assert!(session.timed_effect_immediate_binding(child).is_none());
                assert_eq!(
                    &words(&session, child),
                    &expected[124..],
                    "actual one-shot lock {name} child{ordinal}"
                );
                assert!(session.bind_immediate_timed(child).is_err());
                assert!(session.timed_effect_failure(child).is_none());
                if let Some(controls) = &motion_controls {
                    let mut world = crate::cinematic_timed::world::World::new(
                        &terrain,
                        &[],
                        &[],
                        &[],
                        0.01,
                        &[],
                    )
                    .unwrap();
                    for frame in 0..3 {
                        session
                            .advance_timed_effect(child, 0.01, &mut stamp, &mut world)
                            .unwrap();
                        let mut got = words(&session, child);
                        let m = session.get(child).unwrap().timed_effect.as_ref().unwrap();
                        got.extend(
                            m.physical
                                .velocity
                                .into_iter()
                                .chain(m.physical.previous_velocity)
                                .chain([m.ordinary.floor])
                                .chain(m.physical.plane)
                                .map(f32::to_bits),
                        );
                        assert_eq!(
                            &got,
                            &controls[&(name.clone(), ordinal, frame)],
                            "actual physical callback {name} child{ordinal} frame{frame}"
                        );
                        assert!(session.apply_timed_particle_contact(child).is_err());
                    }
                    assert_eq!(world.calls.motion, 3);
                    assert_eq!(world.calls.gravity, 3);
                    assert!(world.calls.callback_ground_queries >= 3);
                    checked += 1;
                    continue;
                }
                assert!(
                    session
                        .advance_timed_effect(child, 0.01, &mut stamp, &mut Required)
                        .unwrap_err()
                        .contains("physical service unavailable")
                );
                assert!(session.timed_effect_failure(child).is_some());
                assert!(
                    session
                        .advance_timed_effect(child, 0.01, &mut stamp, &mut Required)
                        .is_err()
                );
                checked += 1;
            }
            assert!(
                pool.get(origin).is_some(),
                "a constructor fixture cannot consume the mixed wait/context"
            );
        }
        assert_eq!(checked, 32);
    }
    #[test]
    #[ignore = "Requires GIANTS_NPC_ROOT and GIANTS_RIPPER_ROOT_CONTROLS; original root birth snapshots and observed per-constructor RNG inputs, no whole VM/child/wait/world/render admission"]
    fn canonical_mixed_roots_match_original_birth_fields_and_random_prefixes() {
        struct Required;
        impl Services for Required {
            fn physical(&mut self, _: &mut Session, _: Id, _: f32) -> Result<(), String> {
                Err("first root callback must not request physical integration".into())
            }
            fn gravity(&mut self, _: &mut Session, _: Id) -> Result<(), String> {
                Err("first root callback must not request gravity".into())
            }
            fn retire(
                &mut self,
                _: &mut Session,
                _: Id,
                _: &Image,
                _: Option<&crate::effect_scene::RetirementBinding>,
            ) -> Result<(), String> {
                Err("first root callback must not request retirement".into())
            }
        }
        fn words(session: &Session, id: Id) -> Vec<u32> {
            let actor = session.get(id).unwrap();
            let fields = actor.construction_fields.as_ref().unwrap();
            let metadata = actor.timed_effect.as_ref().unwrap();
            let data = actor.seed.storage.data().unwrap();
            let word = |at| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
            let mut got = vec![
                actor.class as u32,
                fields.object_flags,
                fields.response_flags,
                fields.control_flags,
                metadata.render_flags,
                fields.scale.to_bits(),
                metadata.runtime.transparency.to_bits(),
            ];
            got.extend(
                fields
                    .position
                    .into_iter()
                    .chain(fields.current)
                    .chain(fields.previous)
                    .chain(fields.angles)
                    .map(f32::to_bits),
            );
            got.push(metadata.matrix.flags);
            got.extend(metadata.matrix.values.map(f32::to_bits));
            got.extend([4, 8, 0x10, 0x14].map(word));
            got.extend(metadata.runtime.fade.map(f32::to_bits));
            got.extend((0xa0..0xdc).step_by(4).map(word));
            got
        }
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        let image = Arc::new(
            resources
                .classes
                .models
                .effects
                .last()
                .unwrap()
                .image
                .clone(),
        );
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_ROOT_CONTROLS").unwrap())
                .unwrap();
        let mut count = 0;
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let name = parts.next().unwrap();
            let expected = parts.map(|v| v.parse::<u32>().unwrap()).collect::<Vec<_>>();
            let mut session = Session::new(600 + count);
            let mut pool = Pool::<Id>::new(session.ticket(), Some(image.clone()));
            let (Creation::Prepared(origin), _) = pool
                .prepare_positional_invariant(name, [1.25, -2.5, 3.75], &mut Random(17))
                .unwrap()
            else {
                panic!()
            };
            let context = pool.get(origin).unwrap();
            let offset = context
                .program
                .as_ref()
                .unwrap()
                .records
                .iter()
                .find(|r| {
                    r.opcode == 3
                        && u32::from_le_bytes(r.bytes[1..5].try_into().unwrap()) == expected[0]
                })
                .unwrap()
                .offset;
            // Observed at the real PC constructor boundary after preceding
            // children. This fixture does not replace their mandatory VM work.
            let mut random = Random(expected[1]);
            let owned = crate::timed_effect_object::Timed::mixed_root_object(
                &resources,
                origin,
                context,
                offset,
                &mut random,
            )
            .unwrap();
            let id = session.adopt_timed_positioned(owned).unwrap();
            let got = words(&session, id);
            assert_eq!(
                &got,
                &expected[3..62],
                "source root {name} class {}",
                expected[0]
            );
            assert_eq!(
                random.0, expected[2],
                "real source root RNG suffix {name} class {}",
                expected[0]
            );
            assert_eq!(session.timed_effect_hidden(id), Some(expected[0] == 817));
            assert!(session.timed_effect_failure(id).is_none());
            assert_eq!(
                session
                    .advance_timed_effect(
                        id,
                        f32::from_bits(expected[62]),
                        &mut Stamp::default(),
                        &mut Required
                    )
                    .unwrap(),
                Step::FirstFrame
            );
            assert_eq!(
                &words(&session, id),
                &expected[63..],
                "original first root callback class {}",
                expected[0]
            );
            assert!(
                pool.get(origin).is_some(),
                "a constructed root cannot acknowledge its shared context"
            );
            count += 1;
        }
        assert_eq!(count, 12);
    }
    #[test]
    #[ignore = "Requires GIANTS_NPC_ROOT and GIANTS_RIPPER_RENDER_CONTROLS; original direct callback controls, supplied clocks/resources, no raster or whole mixed-program execution"]
    fn canonical_ripper_scroll_fade_matches_original_callbacks_and_keeps_retirement_failure() {
        struct Required;
        impl Services for Required {
            fn physical(&mut self, _: &mut Session, _: Id, _: f32) -> Result<(), String> {
                Err("unexpected physical service in nonphysical scroll/fade profile".into())
            }
            fn gravity(&mut self, _: &mut Session, _: Id) -> Result<(), String> {
                Err("unexpected gravity service in nonphysical scroll/fade profile".into())
            }
            fn retire(
                &mut self,
                _: &mut Session,
                _: Id,
                _: &Image,
                _: Option<&crate::effect_scene::RetirementBinding>,
            ) -> Result<(), String> {
                Err("required real retirement consumer deliberately unavailable".into())
            }
        }
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let resources = SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        let image = Arc::new(
            resources
                .classes
                .models
                .effects
                .last()
                .unwrap()
                .image
                .clone(),
        );
        let controls =
            std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_RENDER_CONTROLS").unwrap())
                .unwrap();
        let mut grouped = std::collections::BTreeMap::<u32, Vec<(String, Vec<u32>)>>::new();
        for line in controls.lines() {
            let mut parts = line.split_whitespace();
            let name = parts.next().unwrap().to_owned();
            let words = parts.map(|p| p.parse().unwrap()).collect::<Vec<u32>>();
            assert_eq!(words.len(), 17);
            grouped.entry(words[0]).or_default().push((name, words));
        }
        assert_eq!(grouped.len(), 4);
        let mut callbacks = 0;
        for (case, rows) in grouped {
            let mut session = Session::new(100 + u64::from(case));
            let mut pool = Pool::<Id>::new(session.ticket(), Some(image.clone()));
            let mut random = Random(17);
            let (Creation::Prepared(origin), _) = pool
                .prepare_positional_invariant(&rows[0].0, [1.25, -2.5, 3.75], &mut random)
                .unwrap()
            else {
                panic!()
            };
            assert_eq!(
                random.0, rows[0].1[16],
                "original complete null-object preparation"
            );
            let context = pool.get(origin).unwrap();
            let program = context.program.as_ref().unwrap();
            let offset = program
                .records
                .iter()
                .find(|r| {
                    r.opcode == 3 && i32::from_le_bytes(r.bytes[1..5].try_into().unwrap()) == 965
                })
                .unwrap()
                .offset;
            assert!(
                crate::timed_effect_object::Timed::scrolling_vertical_object(
                    &resources, origin, context, 0
                )
                .is_err()
            );
            let owned = crate::timed_effect_object::Timed::scrolling_vertical_object(
                &resources, origin, context, offset,
            )
            .unwrap();
            let id = session.adopt_timed_positioned(owned).unwrap();
            assert!(
                pool.get(origin).is_some(),
                "one body does not finish its mixed context"
            );
            assert!(
                Session::new(200 + u64::from(case))
                    .timed_effect_uv_offset(id)
                    .is_none()
            );
            let mut stamp = Stamp::default();
            let mut terminal = false;
            for (_, expected) in rows {
                let result = session.advance_timed_effect(
                    id,
                    f32::from_bits(expected[2]),
                    &mut stamp,
                    &mut Required,
                );
                if expected[3] != 0 {
                    assert!(result.unwrap_err().contains("deliberately unavailable"));
                    terminal = true;
                } else {
                    result.unwrap();
                }
                let actor = session.get(id).unwrap();
                let fields = actor.construction_fields.as_ref().unwrap();
                let metadata = actor.timed_effect.as_ref().unwrap();
                let fade = metadata.runtime.render.fade().unwrap();
                let data = actor.seed.storage.data().unwrap();
                let got = [
                    fields.control_flags,
                    u32::from_le_bytes(data[8..12].try_into().unwrap()),
                    session.timed_effect_uv_offset(id).unwrap()[0].to_bits(),
                    session.timed_effect_uv_offset(id).unwrap()[1].to_bits(),
                    fade.elapsed.to_bits(),
                    fade.values[0].to_bits(),
                    fade.values[1].to_bits(),
                    u32::from(fade.active),
                    fields.scale.to_bits(),
                    session.timed_effect_transparency(id).unwrap().to_bits(),
                    fields.response_flags,
                    metadata.render_flags,
                ];
                assert_eq!(
                    &got,
                    &expected[4..16],
                    "native case {case} callback {}",
                    expected[1]
                );
                callbacks += 1;
            }
            assert!(terminal);
            assert!(session.timed_effect_failure(id).is_some());
            assert_eq!(
                session
                    .get(id)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .object_flags
                    & 0x8000,
                0
            );
            assert!(
                session
                    .advance_timed_effect(id, 0.01, &mut stamp, &mut Required)
                    .is_err()
            );
        }
        assert!(callbacks > 100);
    }
    struct TerrainProvider<'a> {
        effects: Provider,
        terrain: &'a giants_formats::gti::Terrain,
        queries: u32,
        releases: u32,
        fail_platform: bool,
    }
    impl Services for TerrainProvider<'_> {
        fn physical(
            &mut self,
            session: &mut Session,
            actor: Id,
            seconds: f32,
        ) -> Result<(), String> {
            self.effects.physical(session, actor, seconds)
        }
        fn gravity(&mut self, session: &mut Session, actor: Id) -> Result<(), String> {
            self.effects.gravity(session, actor)
        }
        fn retire(
            &mut self,
            session: &mut Session,
            actor: Id,
            source: &Image,
            binding: Option<&crate::effect_scene::RetirementBinding>,
        ) -> Result<(), String> {
            self.effects.retire(session, actor, source, binding)
        }
    }
    impl PreparationServices for TerrainProvider<'_> {
        fn release_footprint(
            &mut self,
            session: &Session,
            actor: Id,
            footprint: Option<u32>,
        ) -> Result<(), String> {
            assert!(session.get(actor).is_some());
            assert_eq!(footprint, None);
            self.releases += 1;
            Ok(())
        }
        fn environment(
            &mut self,
            session: &Session,
            actor: Id,
            input: crate::actor_environment::Input,
        ) -> Result<crate::actor_environment::Output, crate::actor_environment::Failure> {
            assert_eq!(
                session
                    .get(actor)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .position,
                input.fields.current
            );
            let terrain = self.terrain;
            let q = crate::terrain_queries::StaticTerrainQuery::new(
                terrain,
                1. / terrain.spacing,
                crate::arithmetic::Precision::Double53,
            )
            .unwrap();
            let fail_platform = self.fail_platform;
            crate::actor_environment::resolve_retaining(
                input,
                &[],
                |xy| {
                    self.queries += 1;
                    crate::physical_ground::Ground::from_sample(q.sample(xy)?, terrain.width)
                },
                |point| {
                    if fail_platform {
                        return Err("declared late platform failure");
                    }
                    crate::platform_queries::sample_prepared(
                        point,
                        &[],
                        crate::arithmetic::Precision::Double53,
                    )
                },
                |_| panic!("physical fixture must retain its own clock queries"),
            )
        }
    }
    struct Provider {
        pool: Pool<Id>,
        random: Random,
        retirements: usize,
        fail: bool,
        positions: Vec<[f32; 3]>,
        child: Option<crate::attached_effect_context::Id>,
        physical_calls: usize,
        physical_fail: bool,
        gravity_fail: bool,
        phase_controls: Option<PhaseControls>,
        phase_key: [u32; 3],
    }
    impl Provider {
        fn assert_phase(&self, session: &Session, id: Id, phase: u32) {
            let Some(controls) = &self.phase_controls else {
                return;
            };
            let actor = session.get(id).unwrap();
            let f = actor.construction_fields.as_ref().unwrap();
            let m = actor.timed_effect.as_ref().unwrap();
            let mut got = Vec::new();
            got.extend(f.position.map(f32::to_bits));
            got.push(f.scale.to_bits());
            got.extend(f.angles.map(f32::to_bits));
            got.extend([f.object_flags, f.response_flags, f.control_flags]);
            got.extend(f.current.map(f32::to_bits));
            got.extend(f.previous.map(f32::to_bits));
            got.extend(m.physical.velocity.map(f32::to_bits));
            got.extend(m.physical.previous_velocity.map(f32::to_bits));
            got.extend(m.physical.plane.map(f32::to_bits));
            got.push(m.matrix.flags);
            got.extend(m.matrix.values.map(f32::to_bits));
            got.extend(
                crate::effect_actor::physical_data(&actor.seed)
                    .unwrap()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|w| u32::from_le_bytes(*w)),
            );
            let [case, kind, step] = self.phase_key;
            assert_eq!(
                &got,
                controls.get(&(case, kind, step, phase)).unwrap(),
                "native intermediate case {case} child {kind} step {step} phase {phase}"
            );
        }
    }
    impl Services for Provider {
        fn physical(&mut self, session: &mut Session, id: Id, dt: f32) -> Result<(), String> {
            self.assert_phase(session, id, 0);
            session.advance_timed_effect_motion(id, f64::from(dt))?;
            self.assert_phase(session, id, 1);
            assert!(
                session
                    .advance_timed_effect_motion(id, f64::from(dt))
                    .is_err()
            );
            self.physical_calls += 1;
            if self.physical_fail {
                Err("declared failure after actual physical writes".into())
            } else {
                Ok(())
            }
        }
        fn gravity(&mut self, session: &mut Session, id: Id) -> Result<(), String> {
            assert!(session.actor_current_affine(id).is_ok());
            assert!(session.timed_effect_physical_fields(id).is_err());
            self.assert_phase(session, id, 2);
            session.apply_timed_effect_gravity(id)?;
            self.assert_phase(session, id, 3);
            assert!(session.apply_timed_effect_gravity(id).is_err());
            if self.gravity_fail {
                Err("declared failure after actual gravity writes".into())
            } else {
                Ok(())
            }
        }
        fn retire(
            &mut self,
            session: &mut Session,
            id: Id,
            source: &Image,
            binding: Option<&crate::effect_scene::RetirementBinding>,
        ) -> Result<(), String> {
            let actor = session
                .get(id)
                .ok_or("canonical actor disappeared at retirement")?;
            let fields = actor.construction_fields.as_ref().unwrap();
            assert_eq!(fields.object_flags & 0x8000, 0);
            let bytes = actor.seed.storage.data().unwrap();
            assert!(
                f32::from_le_bytes(bytes[8..12].try_into().unwrap())
                    >= f32::from_le_bytes(bytes[4..8].try_into().unwrap())
            );
            let m = actor.timed_effect.as_ref().unwrap();
            assert!(source.same_image(&m.runtime.source));
            self.positions.push(fields.position);
            self.retirements += 1;
            if let Some(binding) = binding {
                let (creation, _) = self.pool.prepare_retirement_offset_invariant(
                    Some(binding.program_offset),
                    fields.position,
                    fields.object_flags,
                    m.render_flags,
                    &mut self.random,
                )?;
                let Creation::Prepared(child) = creation else {
                    return Err("child context absent".into());
                };
                self.child = Some(child);
            }
            // The actor is still registered and its pending callback cannot
            // recursively emit again. No provider invocation should occur.
            if let Some(scope) = session.cinematic_timed_scope(id) {
                assert!(session.cancel_cinematic_scope(scope).is_err());
                assert!(session.get(id).is_some());
            }
            assert!(
                session
                    .advance_timed_effect(id, 0., &mut Stamp::default(), self)
                    .is_err()
            );
            if self.fail {
                Err("declared failure after real child request".into())
            } else {
                Ok(())
            }
        }
    }
    fn parent(session: &mut Session, resources: &SceneResources) -> Id {
        // Real class/body/state owners. Motion and support pose remain supplied.
        let template = Template::load(resources, 829).unwrap();
        let fields = template.fields.instantiate();
        let id = session
            .register(
                829,
                &template.seed,
                &template.bindings,
                DirectFlags {
                    active: fields.object_flags,
                    personality: fields.configuration[14],
                },
            )
            .unwrap();
        session
            .bind_specification(id, template.specification)
            .unwrap();
        session.bind_state_resources(id, template.states).unwrap();
        session.bind_actor_fields(id, fields).unwrap();
        id
    }
    fn start(resources: &SceneResources, ticket: u64, seed: u32) -> (Session, Id, Provider) {
        let mut session = Session::new(ticket);
        let parent = parent(&mut session, resources);
        let image = Arc::new(
            resources
                .classes
                .models
                .effects
                .last()
                .unwrap()
                .image
                .clone(),
        );
        let mut service = Provider {
            pool: Pool::new(ticket + 200_000, Some(image)),
            random: Random(seed),
            retirements: 0,
            fail: false,
            positions: vec![],
            child: None,
            physical_calls: 0,
            physical_fail: false,
            gravity_fail: false,
            phase_controls: None,
            phase_key: [0; 3],
        };
        let (creation, _) = service
            .pool
            .prepare_cinematic_timed("fx_shotgun_flk", parent, 0, u32::MAX, &mut service.random)
            .unwrap();
        let Creation::Prepared(origin) = creation else {
            panic!("source absent")
        };
        let before = service.random.0;
        let mut foreign = Session::new(ticket + 100_000);
        assert!(
            service
                .pool
                .activate_timed_attached(origin, &mut foreign, resources, &mut service.random)
                .is_err()
        );
        assert!(service.pool.get(origin).is_some());
        assert_eq!(service.random.0, before);
        assert_eq!(foreign.counts(), Counts::default());
        let id = service
            .pool
            .activate_timed_attached(origin, &mut session, resources, &mut service.random)
            .unwrap();
        assert!(service.pool.get(origin).is_none());
        assert_eq!(session.timed_effect_origin(id), Some(origin));
        let after = service.random.0;
        let counts = session.counts();
        assert!(
            service
                .pool
                .activate_timed_attached(origin, &mut session, resources, &mut service.random)
                .is_err()
        );
        assert_eq!(service.random.0, after);
        assert_eq!(session.counts(), counts);
        assert!(session.list(0).contains(&id));
        for list in 1..8 {
            assert!(!session.list(list).contains(&id));
        }
        (session, id, service)
    }
    fn projection(session: &Session, id: Id) -> Vec<u32> {
        let actor = session.get(id).unwrap();
        let f = actor.construction_fields.as_ref().unwrap();
        let m = actor.timed_effect.as_ref().unwrap();
        let mut got = f.configuration.to_vec();
        got.push(f.class as u32);
        got.extend(f.position.map(f32::to_bits));
        got.extend(f.current.map(f32::to_bits));
        got.extend(f.previous.map(f32::to_bits));
        got.push(f.scale.to_bits());
        got.extend(f.angles.map(f32::to_bits));
        got.extend([
            f.object_flags,
            f.response_flags,
            f.control_flags,
            m.render_flags,
        ]);
        got.extend(m.runtime.fade.map(f32::to_bits));
        got.push(m.runtime.transparency.to_bits());
        got.push(
            m.runtime
                .retirement
                .as_ref()
                .map_or(0, |r| r.program_offset),
        );
        got.extend(
            actor
                .seed
                .storage
                .data()
                .unwrap()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|v| u32::from_le_bytes(*v)),
        );
        got.extend(actor.channels.unwrap().iter().flatten());
        got.push(m.matrix.flags);
        got.extend(m.matrix.values.map(f32::to_bits));
        got
    }
    #[test]
    #[ignore = "Requires GIANTS_FLICK_ROOT; silent source-support ownership and callback checks, no world admission"]
    fn source_timed_virtual_support_is_not_an_ordinary_parent() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_FLICK_ROOT").unwrap());
        let world = crate::world_source::resolve(&root, "Story4").unwrap();
        let resources = SceneResources::load(&root, &world.catalog, "English").unwrap();
        let (mut session, ordinary, mut service) = start(&resources, 4201, 19);
        let scope = CinematicScope {
            ticket: 4201,
            director: 3,
            generation: 7,
        };
        let support = CinematicSupport { scope, slot: 1 };
        let mut pool = Pool::from_active_resources(4201, &resources);
        let (created, _) = pool
            .prepare_cinematic_timed("fx_shotgun_flk", support, 0, u32::MAX, &mut service.random)
            .unwrap();
        let Creation::Prepared(origin) = created else {
            panic!("source context absent")
        };
        let owned = Timed::attached(
            &resources,
            origin,
            pool.get(origin).unwrap(),
            &mut service.random,
        )
        .unwrap();
        let payload = owned.initial.seed.storage.data().unwrap().as_ptr();
        let id = session.adopt_cinematic_timed(owned).unwrap();
        pool.release_prepared(origin).unwrap();
        assert_eq!(
            session
                .get(id)
                .unwrap()
                .seed
                .storage
                .data()
                .unwrap()
                .as_ptr(),
            payload
        );
        assert_eq!(session.get(id).unwrap().presentation_parent, None);
        assert_eq!(session.cinematic_timed_support(id), Some(support));
        assert!(session.get(ordinary).is_some());
        let peer_scope = CinematicScope {
            generation: 9,
            ..scope
        };
        let peer_support = CinematicSupport {
            scope: peer_scope,
            ..support
        };
        let (created, _) = pool
            .prepare_cinematic_timed(
                "fx_shotgun_flk",
                peer_support,
                0,
                u32::MAX,
                &mut service.random,
            )
            .unwrap();
        let Creation::Prepared(peer_origin) = created else {
            panic!("peer context absent")
        };
        let seed = service.random.0;
        let mut foreign = Session::new(4202);
        assert!(
            pool.activate_cinematic_timed_attached(
                peer_origin,
                &mut foreign,
                &resources,
                &mut service.random,
            )
            .is_err()
        );
        assert_eq!(foreign.counts(), Counts::default());
        assert_eq!(service.random.0, seed);
        assert!(pool.get(peer_origin).is_some());
        let peer = pool
            .activate_cinematic_timed_attached(
                peer_origin,
                &mut session,
                &resources,
                &mut service.random,
            )
            .unwrap();
        assert!(pool.get(peer_origin).is_none());
        assert_eq!(session.cinematic_timed_support(peer), Some(peer_support));
        let before = projection(&session, id);
        let mut stamp = Stamp::default();
        assert!(
            session
                .advance_timed_effect(id, 0.01, &mut stamp, &mut service)
                .is_err()
        );
        assert!(
            session
                .prepare_timed_attached(id, Matrix::identity(), 1., 0.01, &mut stamp, &mut service,)
                .is_err()
        );
        for wrong in [
            CinematicSupport { slot: 2, ..support },
            CinematicSupport {
                scope: CinematicScope {
                    ticket: 4202,
                    ..scope
                },
                ..support
            },
            CinematicSupport {
                scope: CinematicScope {
                    director: 4,
                    ..scope
                },
                ..support
            },
            CinematicSupport {
                scope: CinematicScope {
                    generation: 8,
                    ..scope
                },
                ..support
            },
        ] {
            assert!(
                session
                    .prepare_cinematic_timed(
                        id,
                        wrong,
                        Matrix::identity(),
                        0.01,
                        &mut stamp,
                        &mut service,
                    )
                    .is_err()
            );
            assert_eq!(projection(&session, id), before);
            assert_eq!(stamp.0, 0);
        }
        let mut matrix = Matrix::identity();
        matrix.values[3] = 11.;
        matrix.values[7] = -7.;
        matrix.values[11] = 23.;
        for _ in 0..2 {
            session
                .prepare_cinematic_timed(id, support, matrix, 0.01, &mut stamp, &mut service)
                .unwrap();
        }
        assert!(stamp.0 > 0);
        session
            .prepare_cinematic_timed(id, support, matrix, 0.1, &mut stamp, &mut service)
            .unwrap();
        assert_eq!(service.retirements, 1);
        let origin = service.child.unwrap();
        let mut foreign = Session::new(4202);
        assert!(
            service
                .pool
                .activate_cinematic_timed_positioned(origin, scope, &mut foreign, &resources,)
                .is_err()
        );
        assert_eq!(foreign.counts(), Counts::default());
        assert!(service.pool.get(origin).is_some());
        let child = service
            .pool
            .activate_cinematic_timed_positioned(origin, scope, &mut session, &resources)
            .unwrap();
        assert!(service.pool.get(origin).is_none());
        assert_eq!(session.timed_effect_origin(child), Some(origin));
        assert_eq!(session.cinematic_timed_scope(child), Some(scope));
        assert_eq!(session.cinematic_timed_support(child), None);
        assert_eq!(session.get(child).unwrap().presentation_parent, None);
        assert!(
            session
                .advance_timed_effect(child, 0., &mut stamp, &mut service)
                .is_err()
        );
        assert_eq!(session.get(id).unwrap().presentation_parent, None);
        assert_eq!(session.cinematic_timed_support(id), Some(support));
        assert_eq!(
            session
                .cancel_cinematic_scope(CinematicScope {
                    generation: 8,
                    ..scope
                })
                .unwrap(),
            0
        );
        let retired_before = service.retirements;
        assert_eq!(session.cancel_cinematic_scope(scope).unwrap(), 2);
        assert!(session.get(id).is_none());
        assert!(session.get(child).is_none());
        assert!(session.get(ordinary).is_some());
        assert_eq!(service.retirements, retired_before);
        assert_eq!(session.cancel_cinematic_scope(scope).unwrap(), 0);
        assert!(session.get(peer).is_some());
        assert_eq!(session.cancel_cinematic_scope(peer_scope).unwrap(), 1);
        assert!(session.get(peer).is_none());
    }

    #[test]
    #[ignore = "Requires installed data and private original-PC ordinary preparation controls; silent, no world admission"]
    fn source_timed_positioned_preparation_uses_owned_header_and_terrain() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_FLICK_ROOT").unwrap());
        let world = crate::world_source::resolve(&root, "Story4").unwrap();
        let resources = SceneResources::load(&root, &world.catalog, "English").unwrap();
        let manifest =
            std::fs::read_to_string(std::env::var_os("GIANTS_FLICK_TIMED_TERRAINS").unwrap())
                .unwrap();
        let terrains: Vec<_> = manifest
            .lines()
            .map(|line| {
                let (archive, member) = line.split_once('\t').unwrap();
                let bytes = std::fs::read(archive).unwrap();
                let bytes = giants_formats::gzp::Archive::parse(&bytes)
                    .unwrap()
                    .read(member)
                    .unwrap();
                let mut terrain = giants_formats::gti::parse(&bytes).unwrap();
                // Acquired static prepared-grid boundary; dynamic ripples and real
                // mission mesh/platform populations remain separate prerequisites.
                for tag in &mut terrain.tags {
                    if *tag == 7 {
                        *tag = 4;
                    }
                }
                terrain
            })
            .collect();
        let rows: Vec<Vec<u32>> = std::fs::read_to_string(
            std::env::var_os("GIANTS_FLICK_TIMED_PREPARATION_CONTROLS").unwrap(),
        )
        .unwrap()
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|w| w.parse().unwrap())
                .collect()
        })
        .collect();
        assert_eq!(terrains.len(), 16);
        assert_eq!(rows.len(), 1152);
        let mut total = 0;
        let mut total_queries = 0;
        // First pass compares entire owned continuations, not injected native
        // entries. Second pass discriminates retention/quarantine after contact.
        for failure_pass in [false, true] {
            let mut current = None;
            let mut run: Option<(Session, Id, TerrainProvider<'_>, Stamp)> = None;
            for e in &rows {
                assert_eq!(e.len(), 208);
                if failure_pass && e[0] != 0 {
                    break;
                }
                if current != Some(e[0]) {
                    if let Some((mut session, _, services, _)) = run.take() {
                        assert_eq!(services.effects.retirements, 2);
                        let removed = session.clear();
                        assert_eq!(removed.residents, 3);
                        assert_eq!(session.counts(), Counts::default());
                    }
                    let (session, id, effects) = start(&resources, 8000 + u64::from(e[0]), e[4]);
                    run = Some((
                        session,
                        id,
                        TerrainProvider {
                            effects,
                            terrain: &terrains[e[1] as usize],
                            queries: 0,
                            releases: 0,
                            fail_platform: false,
                        },
                        Stamp(0xfffffff0),
                    ));
                    current = Some(e[0]);
                }
                let (session, id, services, stamp) = run.as_mut().unwrap();
                if e[2] == 1 && e[3] == 0 {
                    let origin = services.effects.child.take().unwrap();
                    *id = services
                        .effects
                        .pool
                        .activate_timed_positioned(origin, session, &resources)
                        .unwrap();
                }
                let query_before = services.queries;
                let result = if e[2] == 0 {
                    let mut support = Matrix::identity();
                    for i in 0..3 {
                        support.values[i * 4 + 3] = f32::from_bits(e[7 + i]);
                    }
                    session.prepare_timed_attached(
                        *id,
                        support,
                        1.,
                        f32::from_bits(e[5]),
                        stamp,
                        services,
                    )
                } else {
                    services.fail_platform = failure_pass && e[3] == 2;
                    let context = session
                        .get(*id)
                        .unwrap()
                        .construction_fields
                        .as_ref()
                        .unwrap()
                        .dispatch_context;
                    session.prepare_timed_positioned(
                        *id,
                        Preparation {
                            seconds: f32::from_bits(e[5]),
                            finalization_time: crate::actor_finalization::Time {
                                global_seconds: f32::from_bits(e[5]),
                                context,
                                areas: &[],
                            },
                            physical_argument_word: e[6],
                        },
                        stamp,
                        services,
                    )
                };
                if failure_pass && e[2] == 1 && e[3] == 2 {
                    assert!(
                        result
                            .unwrap_err()
                            .contains("declared late platform failure")
                    );
                    let actor = session.get(*id).unwrap();
                    assert!(session.timed_effect_failure(*id).is_some());
                    assert!(session.actor_current_affine(*id).is_err());
                    let h = session.timed_effect_physical_header(*id).unwrap();
                    assert_eq!(h.plane.map(f32::to_bits), e[199..203]);
                    let bytes = actor.seed.storage.data().unwrap();
                    assert_eq!(
                        u32::from_le_bytes(bytes[0xa0..0xa4].try_into().unwrap()),
                        e[104]
                    );
                    assert_eq!(
                        u32::from_le_bytes(bytes[0xc0..0xc4].try_into().unwrap()),
                        e[112]
                    );
                    let before = (
                        services.queries,
                        services.releases,
                        services.effects.physical_calls,
                    );
                    let context = actor.construction_fields.as_ref().unwrap().dispatch_context;
                    assert!(
                        session
                            .prepare_timed_positioned(
                                *id,
                                Preparation {
                                    seconds: 0.,
                                    finalization_time: crate::actor_finalization::Time {
                                        global_seconds: 0.,
                                        context,
                                        areas: &[]
                                    },
                                    physical_argument_word: e[6]
                                },
                                stamp,
                                services
                            )
                            .is_err()
                    );
                    assert_eq!(
                        before,
                        (
                            services.queries,
                            services.releases,
                            services.effects.physical_calls
                        )
                    );
                    session.clear();
                    break;
                }
                result.unwrap();
                let got = projection(session, *id);
                assert_eq!(got.len(), 174);
                for (i, (a, b)) in got.iter().zip(&e[10..184]).enumerate() {
                    assert_eq!(
                        a, b,
                        "case {} child {} step {} projection word {i}",
                        e[0], e[2], e[3]
                    );
                }
                let h = session.timed_effect_ordinary_header(*id).unwrap();
                let p = session.timed_effect_physical_header(*id).unwrap();
                let mut dynamic = h
                    .model_rates
                    .into_iter()
                    .chain(h.previous_model_rates)
                    .chain(p.velocity)
                    .chain(p.previous_velocity)
                    .chain([h.floor])
                    .chain(p.plane)
                    .chain([h.radius])
                    .map(f32::to_bits)
                    .collect::<Vec<_>>();
                dynamic.extend([h.footprint.unwrap_or(0), h.hit, h.support]);
                assert_eq!(
                    &dynamic,
                    &e[184..207],
                    "case {} child {} step {} dynamic header",
                    e[0],
                    e[2],
                    e[3]
                );
                assert_eq!(services.queries - query_before, e[207]);
                if !failure_pass {
                    total += 1;
                    total_queries += services.queries - query_before;
                }
            }
            if let Some((mut session, _, services, _)) = run {
                if !failure_pass {
                    assert_eq!(services.effects.retirements, 2);
                }
                session.clear();
                assert_eq!(session.counts(), Counts::default());
            }
        }
        assert_eq!(total, 1152);
        assert_eq!(total_queries, 902);
        eprintln!(
            "owned ordinary preparation states={total} selected_words={} ground_queries={total_queries}; supplied clocks/caller word/support; empty mesh/platform populations",
            total * 197
        );
    }
    #[test]
    #[ignore = "Requires GIANTS_FLICK_ROOT; silent canonical ownership and optional original-PC controls"]
    fn source_timed_session_preserves_canonical_state_and_quarantines_services() {
        let root = std::path::PathBuf::from(
            std::env::var_os("GIANTS_FLICK_ROOT").expect("GIANTS_FLICK_ROOT"),
        );
        let world = crate::world_source::resolve(&root, "Story4").unwrap();
        let resources = SceneResources::load(&root, &world.catalog, "English").unwrap();
        let (mut session, id, mut service) = start(&resources, 710, 7);
        let payload = session
            .get(id)
            .unwrap()
            .seed
            .storage
            .data()
            .unwrap()
            .as_ptr();
        let mut stamp = Stamp(u32::MAX - 1);
        assert_eq!(
            session
                .prepare_timed_attached(id, Matrix::identity(), 1., 0., &mut stamp, &mut service)
                .unwrap(),
            Step::FirstFrame
        );
        assert_ne!(session.get(id).unwrap().mecc_animation_stamp, 0);
        assert!(!session.current_reference_matrices(id).unwrap().is_empty());
        let before = session
            .get(id)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position;
        let mut support = Matrix::identity();
        support.values[3] = 97.;
        let bytes = session.get(id).unwrap().seed.storage.data().unwrap();
        let life = f32::from_le_bytes(bytes[4..8].try_into().unwrap());
        service.fail = true;
        assert!(
            session
                .prepare_timed_attached(id, support, 1., life * 2., &mut stamp, &mut service)
                .is_err()
        );
        assert_eq!(service.positions, [before]);
        assert_eq!(service.retirements, 1);
        assert!(service.pool.get(service.child.unwrap()).is_some());
        assert!(session.timed_effect_failure(id).is_some());
        assert_eq!(
            session
                .get(id)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .position,
            before
        );
        assert_eq!(
            session
                .get(id)
                .unwrap()
                .seed
                .storage
                .data()
                .unwrap()
                .as_ptr(),
            payload
        );
        assert!(
            session
                .advance_timed_effect(id, 0., &mut stamp, &mut service)
                .is_err()
        );
        assert_eq!(service.retirements, 1);
        assert!(session.timed_effect_physical_fields(id).is_err());
        let mut foreign = Session::new(711);
        assert!(
            foreign
                .advance_timed_effect(id, 0., &mut stamp, &mut service)
                .is_err()
        );
        // The real retirement context stages a detached actor in the same
        // canonical registry. A late physical failure retains its actual bytes
        // and leaves the previous affine token stale; it cannot replay.
        let origin = service.child.take().unwrap();
        let child = service
            .pool
            .activate_timed_positioned(origin, &mut session, &resources)
            .unwrap();
        assert!(service.pool.get(origin).is_none());
        assert!(
            service
                .pool
                .activate_timed_positioned(origin, &mut session, &resources)
                .is_err()
        );
        assert_eq!(session.get(child).unwrap().constructor_mask, 0);
        assert!(session.actor_current_affine(child).is_ok());
        assert_eq!(
            session
                .advance_timed_effect(child, 0., &mut stamp, &mut service)
                .unwrap(),
            Step::FirstFrame
        );
        service.physical_fail = true;
        assert!(
            session
                .advance_timed_effect(child, 0.01, &mut stamp, &mut service)
                .is_err()
        );
        assert_eq!(service.physical_calls, 1);
        assert!(session.timed_effect_failure(child).is_some());
        assert_eq!(
            &session.get(child).unwrap().seed.storage.data().unwrap()[0xb4..0xb8],
            &0.01f32.to_le_bytes()
        );
        assert!(session.actor_current_affine(child).is_err());
        assert!(
            session
                .advance_timed_effect(child, 0., &mut stamp, &mut service)
                .is_err()
        );
        assert_eq!(service.physical_calls, 1);
        let removed = session.clear();
        assert_eq!(removed.residents, 3);
        assert_eq!(session.counts().residents, 0);
        assert_eq!(session.specification_count(), 0);
        assert!(
            session
                .advance_timed_effect(id, 0., &mut stamp, &mut service)
                .is_err()
        );
        // Re-entry on the same Session keeps stale actor identities invalid.
        let next_parent = parent(&mut session, &resources);
        let (created, _) = service
            .pool
            .prepare_cinematic_timed(
                "fx_shotgun_flk",
                next_parent,
                0,
                u32::MAX,
                &mut service.random,
            )
            .unwrap();
        let Creation::Prepared(origin) = created else {
            panic!("second source absent")
        };
        let next = service
            .pool
            .activate_timed_attached(origin, &mut session, &resources, &mut service.random)
            .unwrap();
        assert_ne!(id, next);
        assert!(session.get(id).is_none());
        service.fail = false;
        assert_eq!(
            session
                .prepare_timed_attached(next, Matrix::identity(), 1., 0., &mut stamp, &mut service)
                .unwrap(),
            Step::FirstFrame
        );
        let bytes = session.get(next).unwrap().seed.storage.data().unwrap();
        let life = f32::from_le_bytes(bytes[4..8].try_into().unwrap());
        session
            .prepare_timed_attached(
                next,
                Matrix::identity(),
                1.,
                life * 2.,
                &mut stamp,
                &mut service,
            )
            .unwrap();
        let child = service
            .pool
            .activate_timed_positioned(service.child.take().unwrap(), &mut session, &resources)
            .unwrap();
        session
            .advance_timed_effect(child, 0., &mut stamp, &mut service)
            .unwrap();
        service.physical_fail = false;
        // Deliberate unsupported ANM input after a successful physical service.
        // The completed size/matrix store must survive the later refusal.
        session
            .residents
            .get_mut(&child.serial)
            .unwrap()
            .channels
            .as_mut()
            .unwrap()[0][0] = 255;
        assert!(
            session
                .advance_timed_effect(child, 0.01, &mut stamp, &mut service)
                .is_err()
        );
        assert!(session.timed_effect_failure(child).is_some());
        assert!(session.actor_current_affine(child).is_ok());
        assert!(session.current_reference_matrices(child).is_err());
        assert_eq!(session.clear().residents, 3);
        assert_eq!(session.counts(), Counts::default());
        // A late gravity failure retains both the preceding affine store and
        // actual force stores. Neither motion nor gravity can be replayed.
        let (mut late, parent_id, mut provider) = start(&resources, 730, 1);
        late.prepare_timed_attached(
            parent_id,
            Matrix::identity(),
            1.,
            0.,
            &mut stamp,
            &mut provider,
        )
        .unwrap();
        let lifetime = f32::from_bits(u32::from_le_bytes(
            late.get(parent_id).unwrap().seed.storage.data().unwrap()[4..8]
                .try_into()
                .unwrap(),
        ));
        late.prepare_timed_attached(
            parent_id,
            Matrix::identity(),
            1.,
            lifetime * 2.,
            &mut stamp,
            &mut provider,
        )
        .unwrap();
        let origin = provider.child.take().unwrap();
        let child = provider
            .pool
            .activate_timed_positioned(origin, &mut late, &resources)
            .unwrap();
        assert_eq!(
            late.timed_effect_physical_header(child).unwrap().velocity,
            [0.; 3]
        );
        late.advance_timed_effect(child, 0., &mut stamp, &mut provider)
            .unwrap();
        provider.gravity_fail = true;
        assert!(
            late.advance_timed_effect(child, 0.01, &mut stamp, &mut provider)
                .is_err()
        );
        assert!(late.actor_current_affine(child).is_ok());
        assert!(
            late.timed_effect_failure(child)
                .unwrap()
                .contains("gravity")
        );
        let payload = late
            .get(child)
            .unwrap()
            .seed
            .storage
            .data()
            .unwrap()
            .to_vec();
        assert!(
            late.advance_timed_effect(child, 0.01, &mut stamp, &mut provider)
                .is_err()
        );
        assert!(late.advance_timed_effect_motion(child, 0.01).is_err());
        assert!(late.apply_timed_effect_gravity(child).is_err());
        assert_eq!(
            late.get(child).unwrap().seed.storage.data().unwrap(),
            payload
        );
        late.clear();
        assert_eq!(late.counts(), Counts::default());
        let header_controls = std::env::var_os("GIANTS_FLICK_TIMED_HEADER_CONTROLS").map(|path| {
            std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .map(|line| {
                    let words = line
                        .split_whitespace()
                        .map(str::parse::<u32>)
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap();
                    assert_eq!(words.len(), 9);
                    ((words[0], words[1], words[2]), words[3..].to_vec())
                })
                .collect::<std::collections::BTreeMap<_, _>>()
        });
        let phase_controls: Option<PhaseControls> =
            std::env::var_os("GIANTS_FLICK_TIMED_PHASE_CONTROLS").map(|path| {
                Arc::new(
                    std::fs::read_to_string(path)
                        .unwrap()
                        .lines()
                        .map(|line| {
                            let w = line
                                .split_whitespace()
                                .map(str::parse::<u32>)
                                .collect::<Result<Vec<_>, _>>()
                                .unwrap();
                            assert_eq!(w.len(), 62);
                            ((w[0], w[1], w[2], w[3]), w[4..].to_vec())
                        })
                        .collect(),
                )
            });
        // Exact previously acquired original-PC rows; they are never committed.
        if let Some(path) = std::env::var_os("GIANTS_FLICK_TIMED_PARENT_CONTROLS") {
            let text = std::fs::read_to_string(path).unwrap();
            let mut current = None;
            let mut run: Option<(Session, Id, Provider)> = None;
            let mut total = 0;
            let mut words = 0;
            let mut stamp = Stamp(0xfffffff0);
            for line in text.lines() {
                let e = line
                    .split('\t')
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap();
                if current != Some(e[0]) {
                    if let Some((session, _, services)) = run.take() {
                        assert_eq!(services.physical_calls, 3);
                        assert_eq!(services.retirements, 2);
                        assert_eq!(session.counts().residents, 3);
                    }
                    run = Some(start(&resources, 1000 + u64::from(e[0]), e[3]));
                    current = Some(e[0]);
                }
                let (session, id, services) = run.as_mut().unwrap();
                if e[1] == 1 && e[2] == 0 {
                    let origin = services.child.take().unwrap();
                    *id = services
                        .pool
                        .activate_timed_positioned(origin, session, &resources)
                        .unwrap();
                    assert_eq!(session.get(*id).unwrap().constructor_mask, 0);
                }
                services.phase_controls = phase_controls.clone();
                services.phase_key = [e[0], e[1], e[2]];
                let seed = services.random.0;
                let step = if e[1] == 0 {
                    let mut support = Matrix::identity();
                    support.values[3] = f32::from_bits(e[7]);
                    support.values[7] = f32::from_bits(e[8]);
                    support.values[11] = f32::from_bits(e[9]);
                    session.prepare_timed_attached(
                        *id,
                        support,
                        1.,
                        f32::from_bits(e[4]),
                        &mut stamp,
                        services,
                    )
                } else {
                    session.advance_timed_effect(*id, f32::from_bits(e[4]), &mut stamp, services)
                }
                .unwrap();
                assert_eq!(services.random.0, seed);
                assert_eq!(
                    step,
                    if e[2] == 0 {
                        Step::FirstFrame
                    } else if (e[1] == 0 && e[2] == 3) || (e[1] == 1 && e[2] == 4) {
                        Step::Marked
                    } else {
                        Step::Updated
                    }
                );
                if let Some(controls) = &header_controls {
                    let h = session.timed_effect_physical_header(*id).unwrap();
                    let got = h
                        .velocity
                        .into_iter()
                        .chain(h.previous_velocity)
                        .map(f32::to_bits)
                        .collect::<Vec<_>>();
                    assert_eq!(
                        &got,
                        controls.get(&(e[0], e[1], e[2])).unwrap(),
                        "native physical header case {} child {} step {}",
                        e[0],
                        e[1],
                        e[2]
                    );
                }
                let got = projection(session, *id);
                assert_eq!(got.len(), e.len() - 33);
                for (i, (a, b)) in got.iter().zip(&e[33..]).enumerate() {
                    assert_eq!(a, b, "case {} step {} word {i}", e[0], e[2]);
                }
                if step == Step::Marked {
                    assert_eq!(services.retirements, if e[1] == 0 { 1 } else { 2 });
                    assert_eq!(
                        session
                            .advance_timed_effect(*id, 0., &mut stamp, services)
                            .unwrap(),
                        Step::Inactive
                    );
                }
                if e[1] == 1 && e[2] == 0 {
                    // Retained original ordinary post-preparation boundary;
                    // this fixture does not acquire its terrain producer.
                    let actor = session.residents.get_mut(&id.serial).unwrap();
                    let fields = actor.construction_fields.as_mut().unwrap();
                    fields.position = std::array::from_fn(|i| f32::from_bits(e[7 + i]));
                    fields.current = std::array::from_fn(|i| f32::from_bits(e[10 + i]));
                    fields.previous = std::array::from_fn(|i| f32::from_bits(e[13 + i]));
                    fields.object_flags ^= e[5];
                    let matrix = Matrix {
                        flags: e[16],
                        values: std::array::from_fn(|i| f32::from_bits(e[17 + i])),
                    };
                    actor.timed_effect.as_mut().unwrap().matrix = matrix;
                    actor.affine_cache = Some(OwnedAffine {
                        value: crate::actor_affine::Cache {
                            flags: matrix.flags,
                            matrix: matrix.values,
                        },
                        pose: affine_pose_words(fields),
                        external_orientation: true,
                    });
                }
                if e[1] == 1 && step == Step::Updated {
                    assert!(session.actor_current_affine(*id).is_ok());
                }
                words += got.len();
                total += 1;
            }
            let (session, _, services) = run.unwrap();
            assert_eq!(services.physical_calls, 3);
            assert_eq!(services.retirements, 2);
            assert_eq!(session.counts().residents, 3);
            assert_eq!(total, 288);
            assert_eq!(words, 50112);
            if let Some(controls) = &phase_controls {
                assert_eq!(controls.len(), 384);
                eprintln!(
                    "native intermediate phases={} words={}",
                    controls.len(),
                    controls.len() * 58
                );
            }
            eprintln!(
                "canonical states={total} selected_words={words}; parent preparation and supplied-postpreparation detached callbacks"
            );
        }
    }
    #[test]
    #[ignore = "Requires GIANTS_MECC_WORLD_ROOT; actual expired smoke cleanup, peer/weak owners, origin generations and refusal prefixes; no renderer"]
    fn source_mecc_expired_smoke_particle_releases_only_owned_resources() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_MECC_WORLD_ROOT").unwrap());
        let resources =
            crate::scene_resources::SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        for name in [
            "fx_mecc_smoke_lite",
            "fx_mecc_smoke_medium",
            "fx_mecc_smoke_heavy",
        ] {
            let offset = resources
                .classes
                .models
                .effects
                .iter()
                .find_map(|e| e.image.find(name).map(|(_, entry)| entry.offset))
                .unwrap();
            let mut pool =
                crate::attached_effect_context::Pool::<Id>::from_active_resources(950, &resources);
            let mut session = Session::new(951);
            let mut random = crate::audio_parameters::Random(42);
            let (creation, _) = pool
                .prepare_retirement_offset_invariant(
                    Some(offset),
                    [17., -24., 30.],
                    0,
                    0,
                    &mut random,
                )
                .unwrap();
            let crate::attached_effect_context::Creation::Prepared(origin) = creation else {
                panic!("missing child")
            };
            let actor = pool
                .activate_smoke_particle(origin, &mut session, &resources, &mut random)
                .unwrap();
            let class = session.get(actor).unwrap().class;
            // A supplied cold shared-class peer; no ordinary state78 admission.
            let t = crate::effect_actor::Template::load(&resources, class).unwrap();
            let peer = session
                .construct_prechecked(
                    Construction {
                        class,
                        seed: &t.seed,
                        bindings: &t.bindings,
                        flags: DirectFlags {
                            active: t.fields.object_flags,
                            personality: t.fields.configuration[14],
                        },
                        specification: t.specification,
                        state_resources: t.states,
                        fields: t.fields.instantiate(),
                    },
                    &[],
                    None,
                )
                .unwrap();
            let peer_data = session
                .get(peer)
                .unwrap()
                .seed
                .storage
                .data()
                .unwrap()
                .to_vec();
            let peer_flags = session
                .get(peer)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .object_flags;
            let weak_spec = Arc::downgrade(session.specification(actor).unwrap());
            let weak_state = Arc::downgrade(session.state_resources(actor).unwrap());
            let initial = session.counts();
            assert!(
                session
                    .destroy_expired_smoke_particle(actor, &pool)
                    .is_err()
            );
            assert_eq!(session.counts().payload_bytes, initial.payload_bytes);
            let mut stamp = crate::animation_epoch::Stamp(0);
            session
                .advance_smoke_particle(actor, 0.01, None, &mut stamp)
                .unwrap();
            for dt in [0.01, 0.05, 0.2] {
                session
                    .advance_smoke_particle(actor, dt, Some(f64::from(dt)), &mut stamp)
                    .unwrap();
            }
            session
                .advance_smoke_particle(actor, 10., None, &mut stamp)
                .unwrap();
            let foreign =
                crate::attached_effect_context::Pool::from_active_resources(952, &resources);
            assert!(
                session
                    .destroy_expired_smoke_particle(actor, &foreign)
                    .is_err()
            );
            let mut walk = session.new_common_walk(4).unwrap();
            session
                .walk_common(&mut walk, &mut |live, _| {
                    assert!(live.destroy_expired_smoke_particle(actor, &pool).is_err());
                    Ok(crate::object_list_walk::Flow::Stop)
                })
                .unwrap();
            session
                .residents
                .get_mut(&peer.serial)
                .unwrap()
                .presentation_parent = Some(actor);
            assert!(
                session
                    .destroy_expired_smoke_particle(actor, &pool)
                    .is_err()
            );
            session
                .residents
                .get_mut(&peer.serial)
                .unwrap()
                .presentation_parent = None;
            session
                .residents
                .get_mut(&actor.serial)
                .unwrap()
                .seed
                .storage
                .data_mut()
                .unwrap()[0xf8] = 1;
            assert!(
                session
                    .destroy_expired_smoke_particle(actor, &pool)
                    .is_err()
            );
            session
                .residents
                .get_mut(&actor.serial)
                .unwrap()
                .seed
                .storage
                .data_mut()
                .unwrap()[0xf8] = 0;
            assert!(weak_spec.upgrade().is_some() && weak_state.upgrade().is_some());
            let (creation, _) = pool
                .prepare_retirement_offset_invariant(Some(offset), [0.; 3], 0, 0, &mut random)
                .unwrap();
            let crate::attached_effect_context::Creation::Prepared(newer) = creation else {
                panic!("missing new request")
            };
            assert_ne!(newer, origin);
            let saved = random;
            let before = session.counts();
            let report = session
                .destroy_expired_smoke_particle(actor, &pool)
                .unwrap();
            assert_eq!(report.origin, origin);
            assert_eq!(report.payload_bytes, 268);
            assert_eq!(report.registrations, 1);
            assert_eq!(session.counts().residents + 1, before.residents);
            assert_eq!(
                session.counts().payload_bytes + report.payload_bytes,
                before.payload_bytes
            );
            assert_eq!(
                session.counts().registrations + report.registrations,
                before.registrations
            );
            assert!(weak_spec.upgrade().is_none() && weak_state.upgrade().is_none());
            assert!(session.get(actor).is_none() && session.specification(actor).is_none());
            assert!(session.state_resources(actor).is_none());
            assert!((0..15).all(|list| !session.list(list).contains(&actor)));
            assert!(
                session
                    .destroy_expired_smoke_particle(actor, &pool)
                    .is_err()
            );
            assert_eq!(
                session.get(peer).unwrap().seed.storage.data().unwrap(),
                peer_data
            );
            assert_eq!(
                session
                    .get(peer)
                    .unwrap()
                    .construction_fields
                    .as_ref()
                    .unwrap()
                    .object_flags,
                peer_flags
            );
            assert!(
                session.specification(peer).is_some() && session.state_resources(peer).is_some()
            );
            assert!(pool.get(newer).is_some());
            assert_eq!(random.0, saved.0);
        }
    }
    #[test]
    #[ignore = "Requires GIANTS_MECC_WORLD_ROOT; actual smoke draw identity, two-pass admission and failed/expired refusal, no graphics"]
    fn source_mecc_smoke_draw_preserves_identity_and_pass_multiplicity() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_MECC_WORLD_ROOT").unwrap());
        let r =
            crate::scene_resources::SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        let offset = r
            .classes
            .models
            .effects
            .iter()
            .find_map(|e| e.image.find("fx_mecc_smoke_lite").map(|(_, v)| v.offset))
            .unwrap();
        let mut pool = crate::attached_effect_context::Pool::<Id>::from_active_resources(980, &r);
        let mut session = Session::new(981);
        let mut random = crate::audio_parameters::Random(42);
        let mut create = |session: &mut Session| {
            let (c, _) = pool
                .prepare_retirement_offset_invariant(
                    Some(offset),
                    [17., -24., 30.],
                    0,
                    0x1000,
                    &mut random,
                )
                .unwrap();
            let crate::attached_effect_context::Creation::Prepared(c) = c else {
                panic!("child absent")
            };
            pool.activate_smoke_particle(c, session, &r, &mut random)
                .unwrap()
        };
        let actor = create(&mut session);
        let peer = create(&mut session);
        assert_eq!(
            session
                .smoke_particle_draw_state(actor)
                .unwrap()
                .unwrap()
                .passes,
            1
        );
        let geometry = crate::smoke_particle_draw::Geometry::load(&r, &session, actor, 0).unwrap();
        let view = Matrix::identity().values;
        assert!(geometry.frame(&mut session, peer, view).is_err());
        let mut stamp = crate::animation_epoch::Stamp(0);
        session
            .advance_smoke_particle(actor, 0.01, None, &mut stamp)
            .unwrap();
        assert_eq!(
            geometry
                .frame(&mut session, actor, view)
                .unwrap()
                .unwrap()
                .passes,
            2
        );
        session
            .residents
            .get_mut(&actor.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .object_flags |= 0x4000;
        assert_eq!(
            geometry
                .frame(&mut session, actor, view)
                .unwrap()
                .unwrap()
                .passes,
            1
        );
        session
            .residents
            .get_mut(&actor.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap()
            .object_flags &= !0x4000;
        assert!(
            session
                .advance_smoke_particle(actor, 0.1, None, &mut stamp)
                .is_err()
        );
        assert!(geometry.frame(&mut session, actor, view).is_err());
        session
            .advance_smoke_particle(peer, 0.01, None, &mut stamp)
            .unwrap();
        session
            .advance_smoke_particle(peer, 10., None, &mut stamp)
            .unwrap();
        assert!(session.smoke_particle_draw_state(peer).unwrap().is_none());
    }
}
