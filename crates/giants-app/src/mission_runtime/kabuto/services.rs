//! Offline source world clock and ordered query bindings. Unsupported world
//! effects refuse at their actual boundary; no successful empty marker/audio.
use super::world::World;
mod hit;
use giants_game::{
    kabuto_reference_frame as query, kabuto_resource_phase as resource,
    resident_states::{Id, Session},
};
pub(in crate::mission_runtime) type OwnerSound<'a> = dyn FnMut(&Session, Id, giants_game::kabuto_action_select::Sound, u32) -> Result<(), String>
    + 'a;

pub(super) struct Offline<'a> {
    pub world: &'a mut World,
    pub terrain: &'a giants_formats::gti::Terrain,
    pub camera: giants_game::first_person::Camera,
    pub owner: Id,
    pub seconds: f32,
    pub areas: &'a [giants_game::object_time_precision::Area],
    pub global_request: bool,
    pub protocol_error: Option<String>,
    pub sound: &'a mut OwnerSound<'a>,
    pub receiver: &'a mut giants_game::kabuto_hit::Receiver<'a>,
}

pub(super) struct Policy<'a, 'b> {
    pub services: &'a mut Offline<'b>,
    pub effects: &'a mut Option<giants_game::kabuto_step_impact::Factory>,
    pub parameters: giants_game::kabuto_step_impact::Parameters,
    pub resources: &'a giants_game::scene_resources::SceneResources,
    pub epoch: &'a mut giants_game::animation_epoch::Stamp,
    pub random: &'a mut giants_game::audio_parameters::Random,
    pub hit_context: &'a Result<giants_game::hit_routing::Context, String>,
}
impl Policy<'_, '_> {
    pub(super) fn pending_hit(
        &mut self,
        session: &mut Session,
        view: giants_game::kabuto_attack_pending::View,
    ) -> Result<(), String> {
        hit::pending(self, session, view)
    }
}
impl giants_game::kabuto_action_policy::Services for Policy<'_, '_> {
    fn attack_local_bounds(&mut self, session: &Session, target: Id) -> Result<[f32; 6], String> {
        self.services.check(session, self.services.owner)?;
        self.services.world.local_resource_bounds(session, target)
    }
    fn attack_random(&mut self, session: &Session, owner: Id) -> Result<u32, String> {
        self.services.check(session, owner)?;
        // Same main-executable source stream already passed to ANM and the
        // following selector. Audio-backend random state stays separate.
        Ok((self.random.next_15() * 100) >> 15)
    }
    fn attack_bounds(
        &mut self,
        session: &Session,
        target: Id,
    ) -> Result<giants_game::kabuto_reference_target::Bounds, String> {
        self.services.check(session, self.services.owner)?;
        self.services.world.bounds(session, target)
    }
    fn recovery_impact(
        &mut self,
        session: &mut Session,
        owner: Id,
        position: [f32; 3],
        amount: f32,
    ) -> Result<(), String> {
        self.services.check(session, owner)?;
        if self.effects.is_none() {
            *self.effects = Some(giants_game::kabuto_step_impact::Factory::with_parameters(
                self.resources,
                self.parameters,
            )?);
        }
        self.effects
            .as_mut()
            .unwrap()
            .construct(session, position, amount, self.epoch)
            .map_err(|failure| failure.error)?;
        self.services.check(session, owner)
    }
    fn sound(
        &mut self,
        session: &mut Session,
        owner: Id,
        kind: giants_game::kabuto_action_select::Sound,
        cue: u32,
    ) -> Result<(), String> {
        giants_game::kabuto_action_policy::Services::sound(self.services, session, owner, kind, cue)
    }
    fn network(&mut self, session: &Session, owner: Id) -> Result<resource::Network, String> {
        giants_game::kabuto_action_policy::Services::network(self.services, session, owner)
    }
    fn notify(
        &mut self,
        session: &mut Session,
        owner: Id,
        kind: giants_game::kabuto_action_select::Sound,
        alias: giants_game::kabuto_action_select::PacketWord,
        packet: &mut u32,
    ) -> Result<(), String> {
        giants_game::kabuto_action_policy::Services::notify(
            self.services,
            session,
            owner,
            kind,
            alias,
            packet,
        )
    }
}
pub(super) fn idle(
    services: &mut Offline<'_>,
    random: &mut giants_game::audio_parameters::Random,
    terrain: &giants_formats::gti::Terrain,
    session: &Session,
    owner: Id,
    request: giants_game::kabuto_idle_continuation::Request,
) -> Result<giants_game::kabuto_idle_continuation::Response, String> {
    use giants_game::kabuto_idle_continuation::{Request, Response};
    services.check(session, owner)?;
    match request {
        Request::Random(upper) if matches!(upper, 5 | 100) => {
            Ok(Response::Random((random.next_15() * upper) >> 15))
        }
        Request::Sound(cue) => {
            (services.sound)(
                session,
                owner,
                giants_game::kabuto_action_select::Sound::Start,
                cue,
            )?;
            Ok(Response::Done)
        }
        Request::SessionMode => Ok(Response::SessionMode(0)), // Actual offline source runtime, same as the selector.
        Request::Ground(point) => {
            let query = giants_game::terrain_queries::StaticTerrainQuery::new(
                terrain,
                1. / terrain.spacing,
                giants_game::arithmetic::Precision::Double53,
            )?;
            Ok(Response::Height(query.sample([point[0], point[1]])?.height))
        }
        Request::TargetBounds(target) => {
            let bounds = services.world.bounds(session, target)?;
            Ok(Response::Bounds([
                bounds.lower[0],
                bounds.lower[1],
                bounds.lower[2],
                bounds.upper[0],
                bounds.upper[1],
                bounds.upper[2],
            ]))
        }
        _ => Err("Kabuto idle request outside acquired service profile".into()),
    }
}
impl giants_game::kabuto_held_reference::World for Offline<'_> {
    fn session_mode(&self, session: &Session) -> Result<u32, String> {
        self.check(session, self.owner).map(|()| 0)
    }
    fn network<'a>(
        &'a self,
        session: &Session,
        source: Id,
    ) -> Result<giants_game::kabuto_geometry_mode::NotificationContext<'a>, String> {
        self.check(session, source)?;
        Ok(giants_game::kabuto_geometry_mode::NotificationContext {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: session
                .get(source)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .dispatch_context,
        })
    }
    fn owner_word(&self, session: &Session, actor: Id) -> Result<u32, String> {
        session
            .get(actor)
            .and_then(|a| a.construction_fields.as_ref())
            .map(|f| f.dispatch_context)
            .ok_or("Kabuto reference ownership fields absent or foreign".into())
    }
    fn execute(
        &mut self,
        _: &mut Session,
        _: Id,
        request: giants_game::kabuto_held_reference::Request,
    ) -> Result<giants_game::kabuto_held_reference::Response, String> {
        Err(format!(
            "Kabuto held-reference world service not connected: {request:?}"
        ))
    }
}
impl giants_game::kabuto_query_feedback::Services for Offline<'_> {
    fn target_transform(
        &mut self,
        session: &Session,
        target: Id,
        factor: f32,
    ) -> Result<giants_game::actor_affine::Cache, String> {
        self.check(session, self.owner)?;
        session.kabuto_target_feedback_transform(target, factor)
    }
}
impl giants_game::kabuto_query_geometry::Services for Offline<'_> {
    fn notify(&mut self, _: &Session, _: Id, _: giants_game::kabuto_geometry_mode::Notification) {
        self.protocol_error = Some("Kabuto offline geometry attempted network transport".into());
    }
    fn sound(
        &mut self,
        _: &Session,
        _: giants_game::kabuto_geometry_transition::Sound,
    ) -> Result<(), String> {
        Err("Kabuto geometry owner-sound service not connected".into())
    }
    fn controlled(&mut self, session: &Session) -> Result<Option<Id>, String> {
        self.check(session, self.owner).map(|_| Some(self.owner))
    }
    fn camera(
        &mut self,
        _: &Session,
        _: Id,
    ) -> Result<giants_game::kabuto_geometry_state::Camera, String> {
        Err("Kabuto selected geometry viewport service not connected".into())
    }
    fn attachment(&mut self, _: &Session, _: Id) -> Result<[f32; 3], String> {
        Err("Kabuto remote geometry attachment service not connected".into())
    }
    fn bounds(
        &mut self,
        session: &Session,
        target: Id,
    ) -> Result<giants_game::kabuto_reference_target::Bounds, String> {
        self.world.bounds(session, target)
    }
}
impl giants_game::kabuto_reaction_admission::Services for Offline<'_> {
    fn jump_surface(
        &mut self,
        session: &Session,
        owner: Id,
        point: [f32; 3],
    ) -> Result<[f32; 4], String> {
        self.check(session, owner)?;
        Ok(giants_game::terrain_queries::StaticTerrainQuery::new(
            self.terrain,
            1. / self.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?
        .sample([point[0], point[1]])?
        .plane)
    }
    fn jump_target(
        &mut self,
        session: &Session,
        owner: Id,
    ) -> Result<giants_game::mecc_aim::TerrainTrace, String> {
        self.check(session, owner)?;
        let query = giants_game::terrain_queries::StaticTerrainQuery::new(
            self.terrain,
            1. / self.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?;
        giants_game::kabuto_jump_destination::stationary(&query, self.camera)
    }
    fn jump_height(
        &mut self,
        session: &Session,
        owner: Id,
        point: [f32; 3],
    ) -> Result<f32, String> {
        self.check(session, owner)?;
        Ok(giants_game::terrain_queries::StaticTerrainQuery::new(
            self.terrain,
            1. / self.terrain.spacing,
            giants_game::arithmetic::Precision::Double53,
        )?
        .sample([point[0], point[1]])?
        .height)
    }
    fn start_sound(&mut self, session: &mut Session, owner: Id, cue: u32) -> Result<(), String> {
        self.check(session, owner)?;
        (self.sound)(
            session,
            owner,
            giants_game::kabuto_action_select::Sound::Start,
            cue,
        )
    }
    fn global_request(&mut self, session: &Session) -> Result<bool, String> {
        self.check(session, self.owner).map(|_| self.global_request)
    }
    fn stop_sound(&mut self, session: &mut Session, owner: Id, sound: u32) -> Result<(), String> {
        self.check(session, owner)?;
        (self.sound)(
            session,
            owner,
            giants_game::kabuto_action_select::Sound::Stop,
            sound,
        )
    }
    fn network(&mut self, session: &Session, owner: Id) -> Result<resource::Network, String> {
        resource::Services::network(self, session, owner)
    }
    fn notify_stop_sound(&mut self, _: &mut Session, _: Id, _: &mut u32) -> Result<(), String> {
        Err("Kabuto offline reaction attempted network transport".into())
    }
    fn clock(&mut self, session: &Session, owner: Id) -> Result<resource::Clock, String> {
        Offline::clock(self, session, owner)
    }
}
impl giants_game::kabuto_action_charge::Services for Offline<'_> {
    fn target_status(
        &mut self,
        session: &mut Session,
        owner: Id,
        target: Option<Id>,
        kind: u32,
    ) -> Result<bool, String> {
        self.check(session, owner)?;
        session.kabuto_target_status(owner, target, kind)
    }
    fn random_two(&mut self, _: &mut Session, _: Id) -> Result<u32, String> {
        Err("Kabuto charge random owner not connected".into())
    }
    fn mark_target(&mut self, _: &mut Session, _: Id) -> Result<(), String> {
        Err("Kabuto charge target marker not connected".into())
    }
}
impl giants_game::kabuto_action_policy::Services for Offline<'_> {
    fn sound(
        &mut self,
        session: &mut Session,
        owner: Id,
        kind: giants_game::kabuto_action_select::Sound,
        sound: u32,
    ) -> Result<(), String> {
        self.check(session, owner)?;
        (self.sound)(session, owner, kind, sound)
    }
    fn network(&mut self, session: &Session, owner: Id) -> Result<resource::Network, String> {
        resource::Services::network(self, session, owner)
    }
    fn notify(
        &mut self,
        _: &mut Session,
        _: Id,
        _: giants_game::kabuto_action_select::Sound,
        _: giants_game::kabuto_action_select::PacketWord,
        _: &mut u32,
    ) -> Result<(), String> {
        Err("Kabuto offline policy attempted network transport".into())
    }
}
impl Offline<'_> {
    fn check(&self, session: &Session, owner: Id) -> Result<(), String> {
        if owner != self.owner
            || !self.seconds.is_finite()
            || self.seconds < 0.
            || session
                .get(owner)
                .is_none_or(|a| a.class != 1 || a.seed.storage.state() != 1)
            || session.kabuto_group(owner).is_none_or(|g| g.cleaned_up())
        {
            return Err("Kabuto offline clock owner or interval invalid".into());
        }
        Ok(())
    }
    fn clock(&self, session: &Session, owner: Id) -> Result<resource::Clock, String> {
        self.check(session, owner)?;
        Ok(resource::Clock {
            global_seconds: self.seconds,
            areas: self.areas.to_vec(),
        })
    }
}
impl resource::Services for Offline<'_> {
    fn local_owner(&mut self, session: &Session, owner: Id) -> Result<bool, String> {
        self.check(session, owner).map(|_| true)
    }
    fn timer(&mut self, _: &Session) -> Result<f32, String> {
        Err("Kabuto death/restart timer owner not connected".into())
    }
    fn global_seconds(&mut self, session: &Session) -> Result<f32, String> {
        self.check(session, self.owner).map(|_| self.seconds)
    }
    fn store_timer(&mut self, _: &Session, _: f32) -> Result<(), String> {
        Err("Kabuto death/restart timer owner not connected".into())
    }
    fn mode(&mut self, session: &Session) -> Result<u32, String> {
        self.check(session, self.owner).map(|_| 0)
    }
    fn clock(&mut self, session: &Session, owner: Id) -> Result<resource::Clock, String> {
        Offline::clock(self, session, owner)
    }
    fn network(&mut self, session: &Session, owner: Id) -> Result<resource::Network, String> {
        self.check(session, owner)?;
        // This source runtime has no multiplayer connection. The peer/owner
        // words are unconsumed by the acquired offline eligibility branch.
        Ok(resource::Network {
            session_mode: 0,
            peer_ids: vec![],
            local_peer: 0,
            owner_word: 0,
        })
    }
    fn execute(&mut self, _: &mut Session, _: Id, _: resource::Request) -> Result<(), String> {
        Err("Kabuto resource sound/reinitialization service not connected".into())
    }
}
impl query::Services for Offline<'_> {
    fn bounds(
        &mut self,
        session: &Session,
        target: Id,
    ) -> Result<giants_game::kabuto_reference_target::Bounds, String> {
        self.world.bounds(session, target)
    }
    fn clock(&mut self, session: &Session, owner: Id) -> Result<query::Clock, String> {
        Offline::clock(self, session, owner)
    }
    fn announce(&mut self, session: &mut Session, owner: Id) -> Result<(), String> {
        self.check(session, owner)?;
        session.announce_kabuto_target_selection(owner)
    }
    fn reset_marker(&mut self, session: &mut Session, owner: Id) -> Result<(), String> {
        self.check(session, owner)?;
        session.restart_kabuto_target_feedback(owner)
    }
    fn parent(&mut self, session: &Session, target: Id) -> Result<Option<Id>, String> {
        Ok(session
            .get(target)
            .ok_or("Kabuto target retired")?
            .attachment
            .map(|a| a.parent))
    }
    fn geometry(&mut self, _: &Session, _: Id) -> Result<query::Geometry, String> {
        Err("Kabuto retained-reference orientation geometry not connected".into())
    }
}

/// Selection borrows the same mission RNG after the preceding ANM pass.
/// No second seed or per-frame reset is introduced.
pub(super) struct Selector<'a, 'b> {
    pub services: &'a mut Offline<'b>,
    pub random: &'a mut giants_game::audio_parameters::Random,
}
impl giants_game::kabuto_action_select::Services for Selector<'_, '_> {
    fn other_reference_present(&self, session: &Session, owner: Id) -> Result<bool, String> {
        self.services.check(session, owner)?;
        let payload = session
            .get(owner)
            .unwrap()
            .seed
            .storage
            .data()
            .ok_or("Kabuto payload absent")?;
        // The acquired cold constructor clears this distinct relationship. No
        // typed nonempty producer is connected; never confuse it with first.
        if payload[8..12] != [0; 4] {
            return Err("Kabuto nonempty selector relationship requires typed producer".into());
        }
        Ok(false)
    }
    fn definition_slot(&self, session: &Session, owner: Id, key: u32) -> Result<u32, String> {
        self.services.check(session, owner)?;
        session
            .kabuto_group(owner)
            .and_then(|g| g.cold_animation_cache.as_ref())
            .and_then(|c| c.entries().get(key as usize))
            .map(|e| u32::from(e.definition.animation))
            .ok_or_else(|| "Kabuto actual cold definition absent".into())
    }
    fn random(&mut self, session: &Session, owner: Id, upper: u32) -> Result<u32, String> {
        self.services.check(session, owner)?;
        if ![3, 100].contains(&upper) {
            return Err("Kabuto selector draw outside acquired range".into());
        }
        Ok((self.random.next_15() * upper) >> 15)
    }
    fn sound(
        &mut self,
        session: &mut Session,
        owner: Id,
        kind: giants_game::kabuto_action_select::Sound,
        sound: u32,
    ) -> Result<(), String> {
        giants_game::kabuto_action_policy::Services::sound(
            self.services,
            session,
            owner,
            kind,
            sound,
        )
    }
    fn network<'a>(
        &'a self,
        session: &Session,
        owner: Id,
    ) -> Result<giants_game::kabuto_geometry_mode::NotificationContext<'a>, String> {
        self.services.check(session, owner)?;
        Ok(giants_game::kabuto_geometry_mode::NotificationContext {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: 0,
        })
    }
    fn notify(
        &mut self,
        _: &mut Session,
        _: Id,
        _: giants_game::kabuto_action_select::Sound,
        _: giants_game::kabuto_action_select::PacketWord,
        _: &mut u32,
    ) -> Result<(), String> {
        Err("Kabuto offline selector attempted network transport".into())
    }
}
impl giants_game::kabuto_animation_commit::World for Offline<'_> {
    fn network<'a>(
        &'a self,
        session: &Session,
        owner: Id,
    ) -> Result<giants_game::kabuto_geometry_mode::NotificationContext<'a>, String> {
        self.check(session, owner)?;
        Ok(giants_game::kabuto_geometry_mode::NotificationContext {
            session_mode: 0,
            peer_ids: &[],
            local_peer: 0,
            owner_word: 0,
        })
    }
    fn notify(
        &mut self,
        _: &mut Session,
        _: Id,
        _: giants_game::animation_channels::Request,
    ) -> Result<(), String> {
        Err("Kabuto offline ANM commit attempted network transport".into())
    }
}

/// Concrete tail state: loaded widget flags and the retained common camera.
/// Unsupported authored-camera and target actions still refuse lazily.
pub(super) struct Tail<'a, 'b> {
    pub services: &'a mut Offline<'b>,
    pub camera: &'a mut super::Camera,
    pub widgets: &'a mut giants_game::kabuto_widgets::State,
    pub ranges: &'a giants_game::kabuto_primary_tail::CameraRanges,
}
impl giants_game::kabuto_primary_tail::Services for Tail<'_, '_> {
    fn controlled(&self, session: &Session) -> Result<Option<Id>, String> {
        self.services.check(session, self.services.owner)?;
        Ok(Some(self.services.owner))
    }
    fn camera_ranges(&self) -> &giants_game::kabuto_primary_tail::CameraRanges {
        self.ranges
    }
    fn camera_aspect(&self) -> Result<f32, String> {
        Ok(1920. / 1080.)
    }
    fn request_camera_reference(&mut self, _: &mut Session, _: Id, _: i32) -> Result<(), String> {
        Err("Kabuto authored camera reference producer not connected".into())
    }
    fn set_camera_pose(
        &mut self,
        _: &mut Session,
        _: Id,
        _: giants_game::authored_camera_reference::Output,
    ) -> Result<(), String> {
        Err("Kabuto sampled authored camera consumer not connected".into())
    }
    fn clear_camera(&mut self, session: &mut Session, owner: Id) -> Result<(), String> {
        self.services.check(session, owner)?;
        if self.camera.owner != owner {
            return Err("Kabuto camera clear owner changed".into());
        }
        self.camera.clear_reference_request();
        Ok(())
    }
    fn widget(
        &mut self,
        session: &mut Session,
        owner: Id,
        id: u32,
        value: u32,
    ) -> Result<(), String> {
        self.services.check(session, owner)?;
        self.widgets.set(id, value)
    }
    fn target_status(
        &mut self,
        _: &mut Session,
        _: Id,
        _: Option<Id>,
        _: u32,
    ) -> Result<u32, String> {
        Err("Kabuto tail target status producer not connected".into())
    }
    fn start_sound(&mut self, session: &mut Session, owner: Id, sound: u32) -> Result<(), String> {
        giants_game::kabuto_action_policy::Services::sound(
            self.services,
            session,
            owner,
            giants_game::kabuto_action_select::Sound::Start,
            sound,
        )
    }
    fn network<'a>(
        &'a self,
        session: &Session,
        owner: Id,
    ) -> Result<giants_game::kabuto_geometry_mode::NotificationContext<'a>, String> {
        giants_game::kabuto_animation_commit::World::network(self.services, session, owner)
    }
    fn notify_sound(&mut self, _: &mut Session, _: Id, _: &mut u32) -> Result<(), String> {
        Err("Kabuto offline tail attempted sound transport".into())
    }
    fn publish_position_allowed(&mut self, _: &mut Session, _: Id) -> Result<bool, String> {
        Err("Kabuto online position admission not connected".into())
    }
    fn position_clock_word(&self) -> Result<u32, String> {
        Err("Kabuto online position clock not connected".into())
    }
    fn notify_position(
        &mut self,
        _: &mut Session,
        _: Id,
        _: [u32; 5],
        _: u32,
    ) -> Result<(), String> {
        Err("Kabuto offline tail attempted position transport".into())
    }
}

/// Current source event effects. The first owner sound uses the same mounted
/// common audio service as the rest of the driver, without a playback receipt.
/// Prototype PS2 FootDust remains an unknown route, not a graphics attribution.
type Contact<'a> = dyn FnMut(
        &mut Session,
        giants_game::animation_event_dispatch::Actor<'_>,
        u32,
        f32,
        &mut giants_game::animation_epoch::Stamp,
    ) -> Result<(), String>
    + 'a;
pub(crate) struct AnimationEvents<'a> {
    pub owner: Id,
    pub primary: &'a mut dyn FnMut(Id, u32) -> Result<(), String>,
    pub profile: &'a giants_game::kabuto_step_draw::Profile,
    pub draw: &'a mut dyn FnMut(giants_game::kabuto_step_draw::Packet) -> Result<(), String>,
    pub contact: &'a mut Contact<'a>,
}
impl giants_game::animation_event_dispatch::Services for AnimationEvents<'_> {
    fn execute(
        &mut self,
        actor: giants_game::animation_event_dispatch::Actor<'_>,
        request: giants_game::animation_event_dispatch::Request,
    ) -> Result<(), String> {
        if actor.owner != self.owner
            || actor.fields.class != 1
            || actor.fields.object_flags & 0x8000 != 0
        {
            return Err("Kabuto animation event requires its current controlled actor".into());
        }
        match request {
            giants_game::animation_event_dispatch::Request::Primary(sound) => {
                (self.primary)(actor.owner, sound)
            }
            giants_game::animation_event_dispatch::Request::ContactBegin(alternate) => {
                let reference = actor
                    .references
                    .get(5 + usize::from(alternate))
                    .ok_or("Kabuto foot event reference is absent")?;
                let world = actor.affine.ok_or("Kabuto foot event affine is absent")?;
                let packet = self
                    .profile
                    .prepare(world, *reference, actor.fields.scale)?;
                (self.draw)(packet)
            }
            request => Err(format!(
                "Kabuto animation event world service not connected: {request:?}"
            )),
        }
    }
    fn execute_in_session(
        &mut self,
        session: &mut Session,
        actor: giants_game::animation_event_dispatch::Actor<'_>,
        request: giants_game::animation_event_dispatch::Request,
        epoch: &mut giants_game::animation_epoch::Stamp,
    ) -> Result<(), String> {
        if actor.owner != self.owner
            || actor.fields.class != 1
            || actor.fields.object_flags & 0x8000 != 0
            || session.get(actor.owner).is_none_or(|a| a.class != 1)
        {
            return Err("Kabuto event requires actual current owner/session".into());
        }
        match request {
            giants_game::animation_event_dispatch::Request::ContactFinish { kind, scalar } => {
                (self.contact)(session, actor, kind, scalar, epoch)
            }
            request => self.execute(actor, request),
        }
    }
    fn contact_scalar(&mut self, _: Id) -> Result<f32, String> {
        Err("Kabuto event contact scalar must be sampled from current actor".into())
    }
}
