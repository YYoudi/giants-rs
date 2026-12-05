//! Ticket-owned composition of cold Kabuto actor fields, auxiliary links and
//! physics. Missing animation-cache/material/camera services are explicit pending work;
//! this group is not admitted to live gameplay.
use crate::{
    animation_channels::Blending,
    instances::Plan,
    kabuto_auxiliary::{Factory as Auxiliaries, Kind},
    kabuto_geometry::Geometry,
    kabuto_physics::{Physics, Refresh},
    kabuto_player::ColdFrame,
    kabuto_resources::Resources,
    resident_states::{Id, Session},
    specification,
};
use giants_formats::{
    global_data::GlobalData, mission::Mission, world::WorldConfig, world_bounds::Resolved,
};
use std::sync::Arc;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    ProjectionReset,
    AnimationCache,
    ProceduralMaterial,
    GeometryRegistration,
}
pub struct Group {
    pub owner: Id,
    pub first: Id,
    pub second: Id,
    pub effects: [Id; 8],
    pub final_effect: Id,
    /// Active dynamic auxiliary identity; marked actors can remain owned after
    /// this reference is cleared. No original pointer is stored in the payload.
    pub extra: Option<Id>,
    pub(crate) geometry_transition_failure: Option<String>,
    pub(crate) primary_started: bool,
    pub(crate) motion: crate::kabuto_motion_prefix::State,
    pub(crate) motion_history: Option<u64>,
    pub(crate) completed_frame: Option<crate::kabuto_frame::Completed>,
    pub(crate) motion_prefix_completed: Option<u64>,
    pub(crate) classification_completed: Option<u64>,
    pub(crate) object_contacts_completed: Option<u64>,
    pub(crate) object_contacts_entered: Option<u64>,
    pub(crate) model_motion_completed: Option<u64>,
    pub(crate) animation_gravity_entered: Option<u64>,
    pub(crate) animation_gravity_completed: Option<u64>,
    pub(crate) control_force_completed: Option<u64>,
    pub(crate) resource_phase_entered: Option<u64>,
    pub(crate) resource_phase_completed: Option<u64>,
    pub(crate) resource_phase_view: Option<crate::kabuto_resource_phase::View>,
    /// Typed current/held identities; raw pointer cells in the payload stay zero.
    pub(crate) reference_links: [Option<Id>; 3],
    pub(crate) reference_query: crate::kabuto_reference_frame::Phase,
    pub(crate) query_geometry: crate::kabuto_query_geometry::Phase,
    pub(crate) reaction: crate::kabuto_reaction_admission::Phase,
    pub(crate) charge: crate::kabuto_action_charge::Phase,
    pub(crate) action_policy: crate::kabuto_action_policy::Phase,
    pub(crate) held_reference_entered: Option<u64>,
    pub(crate) held_reference_running: bool,
    pub(crate) held_reference_completed: Option<u64>,
    pub(crate) held_reference_next: Option<crate::kabuto_held_reference::Next>,
    pub(crate) idle_continuation_entered: Option<u64>,
    pub(crate) idle_continuation_completed: Option<u64>,
    pub(crate) animation_commit_entered: Option<u64>,
    pub(crate) animation_commit_running: bool,
    pub(crate) animation_commit_completed: Option<u64>,
    pub(crate) animation_commit_current_frame: Option<i32>,
    pub(crate) primary_tail_links: crate::kabuto_primary_tail::Links<Id>,
    pub(crate) primary_tail_entered: Option<u64>,
    pub(crate) primary_tail_running: bool,
    pub(crate) primary_tail_completed: Option<u64>,
    pub(crate) action_select_entered: Option<u64>,
    pub(crate) action_select_running: bool,
    pub(crate) action_select_completed: Option<u64>,
    pub(crate) action_select_scratch: Option<crate::kabuto_action_select::Scratch>,
    pub(crate) action_select_next: Option<crate::kabuto_action_select::Next>,
    pub(crate) action_gate_completed: Option<u64>,
    pub(crate) action_gate_next: Option<crate::kabuto_action_select::Continuation>,
    pub(crate) contact: crate::kabuto_classification::Contact,
    pub declared_class: Arc<specification::Prepared>,
    pub geometry: Geometry,
    pub radius: f32,
    pub physics: Option<Physics>,
    /// Optional acquired cold definitions. Process/world reset scheduling is
    /// still part of Pending::AnimationCache, not acknowledged by this value.
    pub cold_animation_cache: Option<Arc<crate::kabuto_animation_cache::ColdCache>>,
    /// Optional CPU image. Material upload/routing remains pending.
    pub procedural_texture: Option<Arc<crate::kabuto_texture::Texture>>,
    pub geometry_registration: Option<crate::kabuto_geometry_registry::Handle>,
    pub(crate) cleaned_up: bool,
    pub pending: [Pending; 4],
}
impl std::fmt::Debug for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KabutoColdGroup")
            .field("owner", &self.owner)
            .field("first", &self.first)
            .field("second", &self.second)
            .field("effects", &self.effects)
            .field("final_effect", &self.final_effect)
            .field("pending", &self.pending)
            .finish_non_exhaustive()
    }
}
impl Group {
    /// Owned motion fields, including velocity after physical classification.
    /// Remaining primary/world scheduling is still separate.
    pub fn motion_prefix(&self) -> &crate::kabuto_motion_prefix::State {
        &self.motion
    }
    pub fn contact(&self) -> &crate::kabuto_classification::Contact {
        &self.contact
    }
    pub fn geometry_transition_failure(&self) -> Option<&str> {
        self.geometry_transition_failure.as_deref()
    }
    /// Custom cold cleanup only; the common owner state transition is separate.
    pub fn cleaned_up(&self) -> bool {
        self.cleaned_up
    }
}
pub struct Factory {
    resources: Resources,
    auxiliary: Auxiliaries,
    globals: Arc<GlobalData>,
    bounds: Resolved,
    animation_cache: Option<crate::kabuto_animation_cache::Lifecycle>,
    procedural_texture: Option<Arc<crate::kabuto_texture::Texture>>,
}
impl Factory {
    /// The actual mission owner's configuration; no synthetic effect defaults.
    pub fn contact_impact_parameters(
        &self,
    ) -> Result<crate::kabuto_step_impact::Parameters, String> {
        crate::kabuto_step_impact::Parameters::from_globals(&self.globals)
    }
    pub fn declared_start(&self) -> &crate::player_start::Declared {
        &self.resources.start
    }

    /// Stage the declared mission pose with the actual constructor's history.
    /// This is a source composition, not proof of native marker relocation or
    /// live primary admission. All initializer requirements remain pending.
    pub fn construct_declared(
        &self,
        session: &mut Session,
        blending: Blending,
        generation: u32,
    ) -> Result<Id, String> {
        let fields = self.resources.class_fields();
        self.construct(
            session,
            ColdFrame {
                position: self.resources.start.position,
                current: fields.current,
                previous: fields.previous,
                angles: self.resources.start.angles,
            },
            blending,
            generation,
        )
    }

    /// Publish typed tail relationships and the independently supplied transient
    /// binding slot. Their actual event producers/lifetime remain prerequisites.
    pub fn publish_primary_tail_links(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        links: crate::kabuto_primary_tail::Links<Id>,
        transient_slot: u32,
    ) -> Result<(), String> {
        session.publish_kabuto_tail_links(owner, &self.resources, number, links, transient_slot)
    }
    /// Actual owned post-selection component; consumes the retained commit or
    /// skipped counter. Held handoffs require their actual following caller
    /// and resolved selection before this component can run.
    pub fn advance_primary_tail(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl crate::kabuto_primary_tail::Services,
    ) -> Result<(), String> {
        session.advance_kabuto_primary_tail(owner, &self.resources, number, stamp, services)
    }
    /// Locomotion/idle selector only. Resolve its directed exit with
    /// `resolve_actions`; earlier admission and held continuation remain required.
    /// No primary or frame is completed.
    pub fn select_actions(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        scratch: &mut crate::kabuto_action_select::Scratch,
        world: &mut impl crate::kabuto_action_select::Services,
    ) -> Result<crate::kabuto_action_select::Next, String> {
        session.select_kabuto_actions(owner, &self.resources, number, scratch, world)
    }

    /// Resolve a completed locomotion/idle selection using its retained earlier
    /// resource slot. Held references and skipped commits remain distinct exits.
    pub fn resolve_actions(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_select::Continuation, String> {
        session.resolve_kabuto_actions(owner, &self.resources, number)
    }

    /// Consume the resolved request through the existing shared animation
    /// pipeline. This refuses held/skipped exits and completes no primary/frame.
    pub fn commit_resolved_actions(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        materials: Option<Arc<crate::mecc_contact_materials::Catalog>>,
        animation: &mut crate::actor_animation_phase::Services<'_>,
        world: &mut impl crate::kabuto_animation_commit::World,
    ) -> Result<crate::kabuto_animation_commit::View, String> {
        let selection = session.resolved_kabuto_selection(owner, &self.resources, number)?;
        session.commit_kabuto_animation(
            owner,
            &self.resources,
            number,
            crate::kabuto_animation_commit::Frame {
                selection,
                materials,
            },
            animation,
            world,
        )
    }

    /// Commit an already selected action/animation at its owning resource
    /// checkpoint. Selection policy and intervening primary order remain required.
    pub fn commit_animation_selection(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        frame: crate::kabuto_animation_commit::Frame,
        animation: &mut crate::actor_animation_phase::Services<'_>,
        world: &mut impl crate::kabuto_animation_commit::World,
    ) -> Result<crate::kabuto_animation_commit::View, String> {
        session.commit_kabuto_animation(owner, &self.resources, number, frame, animation, world)
    }

    /// Retained decision/counter sample from this owner's completed resource
    /// component, rather than a new read of its mutable animation channels.
    pub fn captured_held_reference_input(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_held_reference::Input, String> {
        session.captured_kabuto_held_input(owner, &self.resources, number)
    }

    /// Retain the actual caller locals at the completed resource checkpoint.
    /// This is not selector admission: intervening query/reaction/charge writes
    /// and their real providers must still execute in the native order.
    pub fn captured_resource_scratch(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_select::Scratch, String> {
        session.captured_kabuto_resource_scratch(owner, &self.resources, number)
    }

    /// Use the owning resource phase's retained caller sample. Later live
    /// channel/mode changes cannot replace these earlier decision/counter words.
    /// Intervening primary work and real backend services remain prerequisites;
    /// this bounded component does not acknowledge their execution.
    pub fn advance_captured_held_references(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        world: &mut impl crate::kabuto_held_reference::World,
    ) -> Result<crate::kabuto_held_reference::Next, String> {
        let input = self.captured_held_reference_input(session, owner, number)?;
        session.advance_kabuto_held_references(owner, &self.resources, number, input, world)
    }

    /// Execute the acquired following no-target caller policy, then resolve
    /// its real selection gate. A handoff alone never acknowledges a frame.
    pub fn continue_held_actions(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_select::Continuation, String> {
        session.continue_kabuto_held_actions(owner, &self.resources, number)
    }
    /// Same guarded caller, with actual shared random, terrain and sound owners.
    pub fn continue_held_actions_with_idle(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut crate::kabuto_idle_continuation::Services<'_>,
    ) -> Result<crate::kabuto_action_select::Continuation, String> {
        session.continue_kabuto_held_actions_with_idle(owner, &self.resources, number, services)
    }
    /// Ordered pending contact, with an explicit mutable hit consumer. The
    /// canonical target is cleared only after all required services succeed.
    pub fn continue_held_actions_with_hit(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        idle: &mut crate::kabuto_idle_continuation::Services<'_>,
        hit: &mut crate::kabuto_hit::PendingServices<'_>,
    ) -> Result<crate::kabuto_action_select::Continuation, String> {
        session.continue_kabuto_held_actions_with_hit(owner, &self.resources, number, idle, hit)
    }

    /// Publish an already selected reference and its acquired scale. Selection,
    /// capture policy and scale production remain caller prerequisites; this
    /// storage operation does not invent a target or acknowledge a primary.
    pub fn publish_reference(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        target: Option<Id>,
        scale: f32,
    ) -> Result<(), String> {
        session.publish_kabuto_reference(owner, &self.resources, number, target, scale)
    }
    pub fn advance_held_references(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        input: crate::kabuto_held_reference::Input,
        world: &mut impl crate::kabuto_held_reference::World,
    ) -> Result<crate::kabuto_held_reference::Next, String> {
        session.advance_kabuto_held_references(owner, &self.resources, number, input, world)
    }
    /// Read-only query after this owner's resource phase. The caller supplies
    /// its acquired ray and current world-bounds producer; no target is published.
    pub fn query_reference(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
        ray: crate::kabuto_reference_query::Ray,
        bounds: impl FnMut(&Session, Id) -> Result<([f32; 3], [f32; 3]), String>,
    ) -> Result<crate::kabuto_reference_query::Selection<Id>, String> {
        session.query_kabuto_reference(owner, &self.resources, number, ray, bounds)
    }
    /// Ordered query and retained-target publication on this actual owner/frame.
    /// Caller geometry and world services are required; no primary is completed.
    pub fn advance_reference_query(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        ray: crate::kabuto_reference_query::Ray,
        services: &mut impl crate::kabuto_reference_frame::Services,
    ) -> Result<crate::kabuto_reference_frame::View, String> {
        session.advance_kabuto_reference_query(owner, &self.resources, number, ray, services)
    }
    pub fn captured_query_frame(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_reference_frame::View, String> {
        session.captured_kabuto_query_frame(owner, &self.resources, number)
    }
    /// Final-effect scalar/transform publication after this frame's real query.
    /// The following mode, transition and reaction phases remain required.
    pub fn advance_query_feedback(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut impl crate::kabuto_query_feedback::Services,
    ) -> Result<crate::kabuto_query_feedback::View, String> {
        session.advance_kabuto_query_feedback(owner, &self.resources, number, services)
    }
    pub fn captured_query_feedback(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_query_feedback::View, String> {
        session.captured_kabuto_query_feedback(owner, &self.resources, number)
    }
    /// Mode, animation/effect transition and geometry-header publication on
    /// this actual query frame. World/animation services remain required.
    #[allow(clippy::too_many_arguments)]
    pub fn advance_query_geometry(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        extra: &crate::kabuto_auxiliary::ExtraFactory,
        frame: crate::kabuto_query_geometry::Frame<'_>,
        animation: &mut crate::actor_animation_phase::Services<'_>,
        services: &mut impl crate::kabuto_query_geometry::Services,
    ) -> Result<crate::kabuto_query_geometry::View, String> {
        session.advance_kabuto_query_geometry(
            owner,
            &self.resources,
            number,
            extra,
            frame,
            animation,
            services,
        )
    }
    pub fn captured_query_geometry(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_query_geometry::View, String> {
        session.captured_kabuto_query_geometry(owner, &self.resources, number)
    }
    /// Common reaction admission after the actual query/geometry continuation.
    /// Resource charge, following policies and selection remain separate.
    pub fn advance_reaction_admission(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut impl crate::kabuto_reaction_admission::Services,
    ) -> Result<crate::kabuto_reaction_admission::View, String> {
        session.advance_kabuto_reaction_admission(
            owner,
            &self.resources,
            &self.globals,
            number,
            services,
        )
    }
    pub fn captured_reaction_admission(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_reaction_admission::View, String> {
        session.captured_kabuto_reaction_admission(owner, &self.resources, number)
    }
    /// Consume the reaction's real directed selection, without acknowledging
    /// the resource-charge/policy/locomotion phases it skipped.
    pub fn resolve_reaction(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_select::Continuation, String> {
        session.resolve_kabuto_reaction(owner, &self.resources, number)
    }
    /// Resource-driven action prefix after actual common reaction admission.
    /// Following policies and selection remain separate continuations.
    pub fn advance_action_charge(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut impl crate::kabuto_action_charge::Services,
    ) -> Result<crate::kabuto_action_charge::View, String> {
        session.advance_kabuto_action_charge(owner, &self.resources, number, services)
    }
    pub fn captured_action_charge(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_charge::View, String> {
        session.captured_kabuto_action_charge(owner, &self.resources, number)
    }
    /// Ordinary following policy or the preceding charge's directed selection.
    /// Does not complete a selector, primary or initializer.
    pub fn advance_action_policy(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut impl crate::kabuto_action_policy::Services,
    ) -> Result<crate::kabuto_action_policy::View, String> {
        session.advance_kabuto_action_policy(
            owner,
            &self.resources,
            &self.globals,
            number,
            services,
        )
    }
    pub fn captured_action_policy(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_policy::View, String> {
        session.captured_kabuto_action_policy(owner, &self.resources, number)
    }
    /// Consume actual policy admission, preserving its latest caller values.
    pub fn select_admitted_actions(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut impl crate::kabuto_action_select::Services,
    ) -> Result<crate::kabuto_action_select::Next, String> {
        session.select_kabuto_admitted_actions(owner, &self.resources, number, services)
    }
    /// Resolve an actual directed policy/charge selection without pretending
    /// that the locomotion selector executed.
    pub fn resolve_action_policy(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_action_select::Continuation, String> {
        session.resolve_kabuto_action_policy(owner, &self.resources, number)
    }
    /// Run the required real tail after ordinary admission/selection/ANM, then
    /// seal this component frame. No initializer or full-world readiness follows.
    pub fn complete_frame(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        stamp: &mut crate::animation_epoch::Stamp,
        services: &mut impl crate::kabuto_primary_tail::Services,
    ) -> Result<crate::kabuto_frame::Completed, String> {
        session.complete_kabuto_frame(owner, &self.resources, number, stamp, services)
    }
    pub fn captured_completed_frame(
        &self,
        session: &Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_frame::Completed, String> {
        session.captured_kabuto_completed_frame(owner, &self.resources, number)
    }
    pub fn advance_resources(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        services: &mut impl crate::kabuto_resource_phase::Services,
    ) -> Result<crate::kabuto_resource_phase::View, String> {
        session.advance_kabuto_resources(owner, (&self.resources, &self.globals), number, services)
    }
    pub fn advance_control_force(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
    ) -> Result<crate::kabuto_control_force::View, String> {
        session.advance_kabuto_control_force(owner, (&self.resources, &self.globals), number)
    }
    pub fn advance_animation_gravity(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        frame: crate::kabuto_animation_gravity::Frame<'_>,
        services: &mut crate::actor_animation_phase::Services<'_>,
    ) -> Result<crate::kabuto_animation_gravity::View, String> {
        session.advance_kabuto_animation_gravity(owner, &self.resources, number, frame, services)
    }
    /// Same guarded phase, with the caller's real ordered event effects. The
    /// ordinary no-backend API retains its explicit unsupported boundaries.
    #[allow(clippy::too_many_arguments)]
    pub fn advance_animation_gravity_with_events(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        frame: crate::kabuto_animation_gravity::Frame<'_>,
        services: &mut crate::actor_animation_phase::Services<'_>,
        events: &mut dyn crate::animation_event_dispatch::Services,
    ) -> Result<crate::kabuto_animation_gravity::View, String> {
        session.advance_kabuto_animation_gravity_with_events(
            owner,
            &self.resources,
            number,
            frame,
            services,
            Some(events),
        )
    }
    /// Displacement-derived model rates after the owned additional contacts.
    /// Animation, force production and the primary remainder stay pending.
    pub fn advance_model_motion(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        global_seconds: f32,
        areas: &[crate::object_time::SlowArea],
    ) -> Result<crate::mecc_model_motion::Output, String> {
        session.advance_kabuto_model_motion(
            owner,
            (&self.resources, &self.globals),
            number,
            global_seconds,
            areas,
        )
    }
    /// Acquired additional contacts after actual physical classification. Action
    /// execution and scene membership remain explicit services, not readiness.
    pub fn advance_object_contacts(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        scene: crate::kabuto_object_contacts::Scene<'_>,
        execute: impl FnMut(
            &mut Session,
            crate::kabuto_contact::Request<u32>,
            &mut [crate::kabuto_object_contacts::Peer<u32>],
        ) -> Result<(), &'static str>,
        observe: impl FnMut(crate::kabuto_object_contacts::Event<u32>),
    ) -> Result<bool, String> {
        session.advance_kabuto_object_contacts(
            owner,
            (&self.resources, &self.globals),
            number,
            scene,
            execute,
            observe,
        )
    }
    /// Consume the actual owned motion prefix. Prepared scene and terrain
    /// services remain explicit; this does not finish a primary/world frame.
    pub fn advance_classification(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        scene: crate::kabuto_classification::Scene<'_>,
        ground: impl FnMut([f32; 2]) -> Result<crate::physical_ground::Ground, &'static str>,
    ) -> Result<(), String> {
        session.advance_kabuto_classification(
            owner,
            &self.resources,
            &self.bounds,
            number,
            scene,
            ground,
        )
    }
    pub fn advance_motion_prefix(
        &self,
        session: &mut Session,
        owner: Id,
        number: u64,
        frame: crate::kabuto_motion_prefix::Frame<'_>,
    ) -> Result<(), String> {
        session.advance_kabuto_motion_prefix(owner, &self.resources, number, frame)
    }
    /// Derive this owner's target from its actual state threshold. The source
    /// trigger producer, service routing and full primary remain separate.
    pub fn decide_growth(
        &self,
        session: &mut Session,
        owner: Id,
        context: &crate::kabuto_geometry_mode::NotificationContext<'_>,
        observe: impl FnMut(crate::kabuto_growth::DecisionEvent, crate::kabuto_growth::DecisionState),
    ) -> Result<bool, String> {
        session.decide_kabuto_growth(owner, &self.resources, context, observe)
    }

    /// Acquired size-pursuit subphase using this factory's actual class, global
    /// parameters and bounds. This does not choose a target or admit a player.
    pub fn advance_growth(
        &self,
        session: &mut Session,
        owner: Id,
        frame: crate::kabuto_growth::Frame<'_>,
    ) -> Result<crate::kabuto_growth::View, String> {
        session.advance_kabuto_growth(
            owner,
            &self.resources,
            &self.globals,
            self.bounds.clone(),
            frame,
        )
    }
    pub fn load(
        plan: &Plan,
        world: &WorldConfig,
        mission: &Mission,
        globals: Arc<GlobalData>,
    ) -> Result<Self, String> {
        let resources = Resources::load(plan, world, mission)?;
        if resources.specification.metadata.references.names.len() <= 10 {
            return Err("Kabuto parent reference10 unavailable".into());
        }
        Ok(Self {
            auxiliary: Auxiliaries::load(plan.resources())?,
            bounds: plan
                .resources()
                .collision_resource_bounds(1, Some(1))
                .map_err(|e| e.to_string())?,
            resources,
            globals,
            animation_cache: None,
            procedural_texture: None,
        })
    }
    /// Prepare cold data from an explicit external provider. Failure leaves
    /// this factory unchanged; no native process-global hook is manufactured.
    pub fn prepare_animation_definitions(
        &mut self,
        definitions: &crate::kabuto_animation_cache::Definitions,
    ) -> Result<(), String> {
        let mut cache = crate::kabuto_animation_cache::Lifecycle::new(definitions.clone());
        cache.initialize(self.resources.specification.clone())?;
        self.animation_cache = Some(cache);
        Ok(())
    }
    /// Explicit acquired reset phase; does not schedule world teardown.
    pub fn reset_animation_cache(&mut self) -> Result<(), String> {
        self.animation_cache
            .as_mut()
            .ok_or("Kabuto animation provider unavailable")?
            .reset();
        Ok(())
    }
    pub fn refresh_animation_cache(&mut self) -> Result<(), String> {
        self.animation_cache
            .as_mut()
            .ok_or("Kabuto animation provider unavailable")?
            .initialize(self.resources.specification.clone())?;
        Ok(())
    }
    /// Normal cold generation profile, with shared caller-owned RNG. Reusing
    /// the resource consumes no more draws. No GPU-resident bypass is implied.
    pub fn prepare_procedural_texture(
        &mut self,
        random: &mut crate::audio_parameters::Random,
    ) -> &Arc<crate::kabuto_texture::Texture> {
        self.procedural_texture
            .get_or_insert_with(|| Arc::new(crate::kabuto_texture::prepare(random)))
    }
    /// Register an already constructed, still cold mission player. This lets
    /// the App use its actual shared random stream after publishing the actor
    /// identity. CPU registration does not acknowledge material upload or
    /// primary admission. Prototype PS2 attribution remains unknown.
    pub fn register_geometry(
        &self,
        session: &mut Session,
        owner: Id,
        registry: &mut crate::kabuto_geometry_registry::Registry,
        random: &mut crate::audio_parameters::Random,
    ) -> Result<(), String> {
        let group = session.kabuto_group(owner).ok_or("Kabuto group absent")?;
        if group.primary_started
            || group.cleaned_up
            || !Arc::ptr_eq(&group.declared_class, &self.resources.specification)
            || session
                .get(owner)
                .is_none_or(|a| a.class != 1 || a.seed.storage.state() != 1)
        {
            return Err("Kabuto registration requires this factory's cold active owner".into());
        }
        let mut staged = registry.staged();
        let mut next_random = *random;
        let handle = staged.register(owner, &mut next_random)?;
        session.bind_kabuto_geometry_registry(owner, handle, staged.texture().unwrap().clone())?;
        *registry = staged;
        *random = next_random;
        Ok(())
    }
    /// Atomic CPU group publication for the acquired normal cold profile. This
    /// does not perform marker relocation or satisfy the returned pending services.
    pub fn construct(
        &self,
        session: &mut Session,
        frame: ColdFrame,
        blending: Blending,
        generation: u32,
    ) -> Result<Id, String> {
        if self
            .animation_cache
            .as_ref()
            .is_some_and(|c| !c.initialized())
        {
            return Err("Kabuto animation reset awaits refresh".into());
        }
        session.stage_kabuto_group(|s| self.build(s, frame, blending, generation))
    }
    /// Atomic actor/resource publication for the normal cold CPU profile. The
    /// caller owns the mission registry and shared RNG; no GPU admission follows.
    pub fn construct_registered(
        &self,
        session: &mut Session,
        frame: ColdFrame,
        blending: Blending,
        generation: u32,
        registry: &mut crate::kabuto_geometry_registry::Registry,
        random: &mut crate::audio_parameters::Random,
    ) -> Result<Id, String> {
        if self.procedural_texture.is_some()
            || self
                .animation_cache
                .as_ref()
                .is_some_and(|c| !c.initialized())
        {
            return Err(
                "Registered Kabuto requires registry-owned material and refreshed animation data"
                    .into(),
            );
        }
        let mut staged = registry.staged();
        let mut next_random = *random;
        let owner = session.stage_kabuto_group(|s| {
            let owner = self.build(s, frame, blending, generation)?;
            let handle = staged.register(owner, &mut next_random)?;
            s.bind_kabuto_geometry_registry(owner, handle, staged.texture().unwrap().clone())?;
            Ok(owner)
        })?;
        *registry = staged;
        *random = next_random;
        Ok(owner)
    }
    fn build(
        &self,
        s: &mut Session,
        frame: ColdFrame,
        blending: Blending,
        generation: u32,
    ) -> Result<Id, String> {
        let owner = self.resources.construct_ordinary(s)?;
        self.resources
            .initialize_player_fields(s, owner, frame, blending)?;
        let first = self.auxiliary.construct(s, Kind::First)?;
        s.bind_kabuto_attachment(owner, first, false)?;
        let second = self.auxiliary.construct(s, Kind::Second)?;
        s.bind_kabuto_attachment(owner, second, true)?;
        let mut effects = Vec::new();
        for _ in 0..8 {
            let id = self.auxiliary.construct(s, Kind::Effect)?;
            s.bind_kabuto_effect(owner, id)?;
            effects.push(id);
        }
        let final_effect = self.auxiliary.construct(s, Kind::FinalEffect)?;
        s.bind_kabuto_effect(owner, final_effect)?;
        let actor = s.get(owner).unwrap();
        let mut payload = actor.seed.storage.data().unwrap().to_vec();
        let put = |p: &mut [u8], at: usize, v: u32| p[at..at + 4].copy_from_slice(&v.to_le_bytes());
        // The acquired cold template supplies old164; later size preparation replaces it.
        let old164 = u32::from_le_bytes(payload[0x164..0x168].try_into().unwrap());
        for at in [
            4, 8, 0xc, 0x10, 0x14, 0x50, 0x54, 0x5c, 0x88, 0x8c, 0xc0, 0xc4, 0xcc, 0xd0, 0xe0,
            0x12c, 0x130, 0x138, 0x13c, 0x140,
        ] {
            put(&mut payload, at, 0);
        }
        for at in [0x78, 0x7c] {
            put(&mut payload, at, (-1f32).to_bits());
        }
        for at in [0x90, 0x98, 0x9c] {
            put(&mut payload, at, u32::MAX);
        }
        put(&mut payload, 0x84, 254);
        for at in [0xc8, 0xd4, 0x128, 0x134] {
            put(&mut payload, at, 1f32.to_bits());
        }
        put(&mut payload, 0xd8, 3);
        put(&mut payload, 0x160, old164);
        // Normal cold mode, not the unacquired special-size override profile.
        put(&mut payload, 0x158, 0);
        put(&mut payload, 0x15c, 0);
        // All native object/class/buffer pointers remain typed in Group instead.
        for at in [0x150, 0x154, 0x220, 0x314] {
            put(&mut payload, at, 0);
        }
        for i in 0..8 {
            put(&mut payload, 0x22c + i * 28, 0);
        }
        // The first size pass precedes geometry and the generation gate. The
        // physical refresh may repeat it, but an unchanged generation does not.
        let initial_size = crate::kabuto_size::prepare(
            actor.construction_fields.as_ref().unwrap(),
            &payload,
            0.,
            Some(crate::kabuto_size::Source {
                globals: &self.globals,
                class_scale: self.resources.class_fields().scale,
                bounds: self.bounds.clone(),
            }),
        )?;
        let geometry = crate::kabuto_geometry::prepare(32, 2, 4.)?;
        let mut payload = initial_size.payload;
        let mut flags = u32::from_le_bytes(payload[..4].try_into().unwrap());
        flags |= 1;
        put(&mut payload, 0, flags);
        let prepared = crate::kabuto_physics::prepare(
            &initial_size.fields,
            &payload,
            initial_size.radius,
            Refresh {
                generation,
                present: false,
                globals: &self.globals,
                size: Some(crate::kabuto_size::Source {
                    globals: &self.globals,
                    class_scale: self.resources.class_fields().scale,
                    bounds: self.bounds.clone(),
                }),
            },
        )?;
        if [0x50usize, 0x88, 0x320, 0x324]
            .iter()
            .any(|at| u32::from_le_bytes(prepared.payload[*at..*at + 4].try_into().unwrap()) != 0)
        {
            return Err("cold Kabuto tail relationships require acquired empty cells".into());
        }
        let group = Group {
            owner,
            first,
            second,
            effects: effects.try_into().unwrap(),
            final_effect,
            extra: None,
            geometry_transition_failure: None,
            primary_started: false,
            motion: crate::kabuto_motion_prefix::State::default(),
            motion_history: None,
            completed_frame: None,
            motion_prefix_completed: None,
            classification_completed: None,
            object_contacts_completed: None,
            object_contacts_entered: None,
            model_motion_completed: None,
            animation_gravity_entered: None,
            animation_gravity_completed: None,
            control_force_completed: None,
            resource_phase_entered: None,
            resource_phase_completed: None,
            resource_phase_view: None,
            reference_links: [None; 3],
            reference_query: crate::kabuto_reference_frame::Phase::default(),
            query_geometry: crate::kabuto_query_geometry::Phase::cold(),
            reaction: crate::kabuto_reaction_admission::Phase::default(),
            charge: crate::kabuto_action_charge::Phase::default(),
            action_policy: crate::kabuto_action_policy::Phase::default(),
            held_reference_entered: None,
            held_reference_running: false,
            held_reference_completed: None,
            held_reference_next: None,
            idle_continuation_entered: None,
            idle_continuation_completed: None,
            animation_commit_entered: None,
            animation_commit_running: false,
            animation_commit_completed: None,
            animation_commit_current_frame: None,
            primary_tail_links: crate::kabuto_primary_tail::Links {
                transient: None,
                interaction: None,
                progress: [None; 2],
            },
            primary_tail_entered: None,
            primary_tail_running: false,
            primary_tail_completed: None,
            action_select_entered: None,
            action_select_running: false,
            action_select_completed: None,
            action_select_scratch: None,
            action_select_next: None,
            action_gate_completed: None,
            action_gate_next: None,
            contact: Default::default(),
            declared_class: self.resources.specification.clone(),
            geometry,
            radius: prepared.radius,
            physics: prepared.physics,
            cold_animation_cache: self
                .animation_cache
                .as_ref()
                .and_then(|c| c.cached())
                .cloned(),
            procedural_texture: self.procedural_texture.clone(),
            geometry_registration: None,
            cleaned_up: false,
            pending: [
                Pending::ProjectionReset,
                Pending::AnimationCache,
                Pending::ProceduralMaterial,
                Pending::GeometryRegistration,
            ],
        };
        s.finish_kabuto_group(owner, prepared.fields, prepared.payload, group)?;
        Ok(owner)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_ROOT with user-supplied data; no window or sound"]
    fn source_kabuto_group_composes_fields_links_and_physics_atomically() {
        let root = std::path::PathBuf::from(std::env::var("GIANTS_KABUTO_ROOT").unwrap());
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
        let globals = Arc::new(
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap(),
        );
        let mut factory = Factory::load(
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
            globals.clone(),
        )
        .unwrap();
        let frame = ColdFrame {
            position: [1., 2., 3.],
            current: [4., 5., 6.],
            previous: [7., 8., 9.],
            angles: [0., 40., 0.],
        };
        let mut session = Session::new(946);
        let sentinel = factory.resources.construct_ordinary(&mut session).unwrap();
        let counts = session.counts();
        let lists = (0..15).map(|i| session.list(i)).collect::<Vec<_>>();
        let mut invalid = GlobalData {
            words: globals.words.clone(),
            array_words: globals.array_words.clone(),
        };
        invalid.words[0x6b8 / 4] = 0;
        let bad = Factory::load(
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
            Arc::new(invalid),
        )
        .unwrap();
        assert!(
            bad.construct(&mut session, frame, Blending::Enabled, 1)
                .is_err()
        );
        assert_eq!(session.counts(), counts);
        assert_eq!((0..15).map(|i| session.list(i)).collect::<Vec<_>>(), lists);
        assert!(session.get(sentinel).is_some());
        let owner = factory
            .construct(&mut session, frame, Blending::Enabled, 1)
            .unwrap();
        assert_eq!(session.counts().residents, 13);
        let group = session.kabuto_group(owner).unwrap();
        assert_eq!(group.owner, owner);
        assert!(group.physics.is_some());
        assert_eq!(group.geometry.vertices.len(), 65);
        assert_eq!(group.geometry.indices.len(), 288);
        assert_eq!(group.pending.len(), 4);
        assert!(Arc::ptr_eq(
            &group.declared_class,
            session.specification(owner).unwrap()
        ));
        for id in [group.first, group.second] {
            let actor = session.get(id).unwrap();
            let a = actor.attachment.unwrap();
            assert_eq!(a.parent, owner);
            assert_eq!(a.child_reference, 0);
            assert_eq!(a.parent_reference, 10);
        }
        for id in group.effects.into_iter().chain([group.final_effect]) {
            let a = session.get(id).unwrap();
            assert_eq!(a.seed.storage.state(), 0);
            assert!(a.seed.storage.data().is_none());
            assert!(session.kabuto_initial_effect_cache(owner, id).is_some());
            assert!(session.current_reference_matrices(id).is_err());
        }
        assert!(session.mecc_physical_cycle(owner).is_err());
        let before = session.counts();
        assert!(
            factory
                .construct(&mut session, frame, Blending::Enabled, 1)
                .is_err()
        );
        assert_eq!(session.counts(), before);
        session.clear();
        assert_eq!(session.counts().residents, 0);
        assert_eq!(session.state_resource_counts(), (0, 0));
        assert_eq!(session.actor_field_counts(), (0, 0, 0));
        assert!(session.kabuto_group(owner).is_none());
        let next = factory
            .construct(&mut session, frame, Blending::Disabled, 0)
            .unwrap();
        assert_ne!(next, owner);
        let group = session.kabuto_group(next).unwrap();
        assert!(group.physics.is_none());
        let expected = (f64::from(factory.resources.class_fields().scale)
            * f64::from(globals.scalar(0x10c4).unwrap())) as f32;
        assert_eq!(
            session
                .get(next)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .scale,
            expected
        );
        assert!(group.radius.is_finite());
        assert_eq!(session.counts().residents, 12);
        session.clear();
        assert_eq!(session.actor_field_counts(), (0, 0, 0));
        let executable = std::env::var_os("GIANTS_KABUTO_EXECUTABLE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("Giants.exe"));
        let definitions = crate::kabuto_animation_cache::Definitions::read(&executable).unwrap();
        factory.prepare_animation_definitions(&definitions).unwrap();
        let owner = factory
            .construct(&mut session, frame, Blending::Enabled, 1)
            .unwrap();
        let group = session.kabuto_group(owner).unwrap();
        let cache = group.cold_animation_cache.as_ref().unwrap();
        assert!(Arc::ptr_eq(cache.specification(), &group.declared_class));
        assert_eq!(cache.entries().len(), 62);
        assert_eq!(
            cache.entries().iter().filter(|e| e.node.is_some()).count(),
            61
        );
        // Cold data does not acknowledge process/world reset scheduling.
        assert!(group.pending.contains(&Pending::AnimationCache));
        let weak = Arc::downgrade(cache);
        factory.refresh_animation_cache().unwrap();
        assert!(Arc::ptr_eq(
            factory.animation_cache.as_ref().unwrap().cached().unwrap(),
            group.cold_animation_cache.as_ref().unwrap()
        ));
        session.clear();
        assert!(weak.upgrade().is_some()); // The resource factory still owns it.
        factory.reset_animation_cache().unwrap();
        let counts = session.counts();
        assert!(
            factory
                .construct(&mut session, frame, Blending::Enabled, 1)
                .is_err()
        );
        assert_eq!(session.counts(), counts);
        // Reset preserves the prior snapshot until a successful refresh.
        assert!(weak.upgrade().is_some());
        factory.refresh_animation_cache().unwrap();
        assert!(weak.upgrade().is_none());
        let mut random = crate::audio_parameters::Random(37);
        let mut expected = random;
        for _ in 0..crate::kabuto_texture::WIDTH {
            expected.next_15();
        }
        let texture = Arc::downgrade(factory.prepare_procedural_texture(&mut random));
        assert_eq!(random.0, expected.0);
        assert!(Arc::ptr_eq(
            &texture.upgrade().unwrap(),
            factory.prepare_procedural_texture(&mut random)
        ));
        assert_eq!(random.0, expected.0);
        let owner = factory
            .construct(&mut session, frame, Blending::Enabled, 1)
            .unwrap();
        let weak = Arc::downgrade(
            session
                .kabuto_group(owner)
                .unwrap()
                .cold_animation_cache
                .as_ref()
                .unwrap(),
        );
        let group = session.kabuto_group(owner).unwrap();
        assert!(Arc::ptr_eq(
            group.procedural_texture.as_ref().unwrap(),
            &texture.upgrade().unwrap()
        ));
        assert!(group.pending.contains(&Pending::ProceduralMaterial));
        session.clear();
        drop(factory);
        assert!(weak.upgrade().is_none());
        assert!(texture.upgrade().is_none());
        let factory = Factory::load(
            &plan,
            packet.world.as_ref().unwrap(),
            packet.mission.as_ref().unwrap(),
            globals,
        )
        .unwrap();
        let mut registry = crate::kabuto_geometry_registry::Registry::new(946);
        let mut wrong_ticket = crate::kabuto_geometry_registry::Registry::new(947);
        let mut random = crate::audio_parameters::Random(1);
        let counts = session.counts();
        assert!(
            factory
                .construct_registered(
                    &mut session,
                    frame,
                    Blending::Enabled,
                    1,
                    &mut wrong_ticket,
                    &mut random
                )
                .is_err()
        );
        assert_eq!(session.counts(), counts);
        assert_eq!(random.0, 1);
        assert!(wrong_ticket.is_empty());
        let owner = factory
            .construct_registered(
                &mut session,
                frame,
                Blending::Enabled,
                1,
                &mut registry,
                &mut random,
            )
            .unwrap();
        let group = session.kabuto_group(owner).unwrap();
        let handle = group.geometry_registration.as_ref().unwrap().clone();
        let image = Arc::downgrade(group.procedural_texture.as_ref().unwrap());
        let counts = session.counts();
        let lists = (0..15).map(|i| session.list(i)).collect::<Vec<_>>();
        let mut wrong_scope = crate::kabuto_geometry_registry::Registry::new(946);
        assert!(
            session
                .cleanup_registered_kabuto(owner, &mut wrong_scope)
                .is_err()
        );
        assert!(!session.kabuto_group(owner).unwrap().cleaned_up());
        let cleanup = session
            .cleanup_registered_kabuto(owner, &mut registry)
            .unwrap();
        assert_eq!(cleanup.marked.len(), 11);
        assert!(cleanup.material_retired);
        assert!(registry.is_empty());
        assert!(image.upgrade().is_none());
        assert_eq!(session.counts(), counts);
        assert_eq!((0..15).map(|i| session.list(i)).collect::<Vec<_>>(), lists);
        for id in cleanup.marked {
            assert_ne!(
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
        }
        assert_eq!(session.get(owner).unwrap().seed.storage.state(), 1);
        assert!(session.kabuto_group(owner).unwrap().cleaned_up());
        assert!(
            session
                .kabuto_group(owner)
                .unwrap()
                .geometry
                .vertices
                .is_empty()
        );
        assert!(
            session
                .cleanup_registered_kabuto(owner, &mut registry)
                .is_err()
        );
        let mut expected = crate::audio_parameters::Random(1);
        for _ in 0..128 {
            expected.next_15();
        }
        assert_eq!(random.0, expected.0);
        session.clear();
        let owner = factory
            .construct_registered(
                &mut session,
                frame,
                Blending::Enabled,
                1,
                &mut registry,
                &mut random,
            )
            .unwrap();
        assert!(registry.owner(&handle).is_err());
        for _ in 0..128 {
            expected.next_15();
        }
        assert_eq!(random.0, expected.0);
        session
            .cleanup_registered_kabuto(owner, &mut registry)
            .unwrap();
        session.clear();
    }
}
