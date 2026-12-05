//! Delphi's pre-world display-header preparation, before physical/copy work.
//! This borrows the actual source and its already owned alternate specification;
//! it creates no actor or payload copy and acknowledges no post-world rendering.
//! Prototype PS2 attribution for this PC preparation/gate remains unknown.
use crate::{
    actor_fields::Fields,
    animation_channels::Channels,
    first_person::Display,
    mecc_subjective::PreWorldCamera,
    resident_states::{Id, Session},
    specification::Prepared,
    state_storage::Profile,
};
use std::sync::Arc;
#[cfg(test)]
#[path = "delphi_display_tests.rs"]
mod tests;

pub struct Header {
    /// The original source still owns its mutable payload and reference store.
    pub source: Id,
    pub fields: Fields,
    pub specification: Arc<Prepared>,
}

pub struct State {
    number: u64,
    initial_channels: Channels,
    active: bool,
    header: Option<Header>,
    failure: Option<String>,
}
/// A borrowed display producer for the enclosing physical/copy stage. The
/// consumer still checks its own frame number before reading the gate.
pub struct Current<'a> {
    pub state: &'a State,
    pub camera_owner: Option<Id>,
}
impl State {
    /// Persistent channel words come from the enclosing display lifecycle.
    /// Neither cold native startup nor a level reset is inferred here.
    pub fn new(channels: Channels) -> Self {
        Self {
            number: 0,
            initial_channels: channels,
            active: false,
            header: None,
            failure: None,
        }
    }
    /// Retained snapshot only: inactive preparation preserves the old header.
    /// Its presence does not establish a current source or rendered actor.
    pub fn header(&self) -> Option<&Header> {
        self.header.as_ref()
    }
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
    /// Storage for the actual post-world consumer. Access does not acknowledge
    /// an animation, primary, placement or render service. Its channel writes
    /// are preserved by the next preparation, as the native shared header is.
    pub fn fields_mut(&mut self, number: u64) -> Result<&mut Fields, String> {
        if number == 0 || self.number != number || !self.active || self.failure.is_some() {
            return Err("display fields require this frame's active preparation".into());
        }
        Ok(&mut self.header.as_mut().unwrap().fields)
    }
    /// The gate reads the current camera owner independently of the header's
    /// source. Selected view mode alone never publishes display activity.
    pub fn display(&self, camera_owner: Option<Id>) -> Display<Id> {
        Display {
            camera_owner,
            active: self.active,
        }
    }
    /// Physical/copy consumers require this frame's completed preparation.
    pub fn gate(&self, number: u64, camera_owner: Option<Id>, object: Id) -> Result<bool, String> {
        if number == 0 || self.number != number || self.failure.is_some() {
            return Err("display gate requires this frame's completed preparation".into());
        }
        Ok(self.display(camera_owner).owns(&object))
    }
    pub fn prepare(
        &mut self,
        number: u64,
        session: &Session,
        camera: PreWorldCamera<'_>,
    ) -> Result<Display<Id>, String> {
        if self.failure.is_some() || self.number.checked_add(1) != Some(number) {
            return Err("Delphi display preparation is failed, skipped or replayed".into());
        }
        self.number = number;
        // The acquired entry clears activity even before owner/model checks.
        self.active = false;
        let result = self.prepare_inner(session, &camera);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result?;
        Ok(self.display(Some(camera.owner)))
    }
    fn prepare_inner(
        &mut self,
        session: &Session,
        camera: &PreWorldCamera<'_>,
    ) -> Result<(), String> {
        let actor = session
            .get(camera.owner)
            .ok_or("display source absent or foreign")?;
        if actor.class != 3
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 3
            || session.delphi_special(camera.owner).is_none()
        {
            return Err(
                "display preparation requires an initialized owned debug Delphi source".into(),
            );
        }
        if session
            .delphi_physical(camera.owner)
            .is_some_and(|frame| frame.failure.is_some())
        {
            return Err("display source is quarantined after a failed physical frame".into());
        }
        session
            .specification(camera.owner)
            .ok_or("display source specification absent")?;
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("display source fields absent")?;
        let controlled_class = camera
            .controlled
            .map(|id| {
                session
                    .get(id)
                    .map(|actor| actor.class)
                    .ok_or("display controlled owner absent or foreign")
            })
            .transpose()?;
        if !camera
            .modes
            .display_eligible(camera.forced, camera.profile, controlled_class)?
        {
            return Ok(());
        }
        let specification = session
            .state_resources(camera.owner)
            .ok_or("display source state resources absent")?
            .specification(0xfb4)?;
        if specification.class != actor.class || !specification.needs.is_empty() {
            return Err("Delphi display specification differs from its owned source".into());
        }
        let mut copied = fields.clone();
        copied.channels = self
            .header
            .as_ref()
            .map_or(self.initial_channels, |h| h.fields.channels);
        self.header = Some(Header {
            source: camera.owner,
            fields: copied,
            specification: Arc::clone(specification),
        });
        self.active = true;
        // The Delphi branch ends here. It does not prepare the separate Mecc
        // subjective header, select animations or run a source primary.
        Ok(())
    }
}
