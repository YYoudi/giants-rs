//! Pre-physical pending selection over the actual common list and owned
//! eligibility readers. Prototype PS2 attribution remains unknown. Viewport,
//! selection remain required world services. Scalar and cached bounds default
//! to the acquired Ripper primary and completed resident environment owners.
use super::*;
use crate::{delphi_pending_target as pending, volume_queries::Bounds};

#[derive(Clone, Copy)]
pub struct Input {
    pub number: u64,
    pub viewport_origin: [f32; 3],
    pub viewport_forward: [f32; 3],
    pub parameters: pending::Parameters,
    pub half: f32,
    pub threshold: f32,
}
/// Each callback reads its actual owner at the reached phase. These are not
/// default values, freshly computed collider bounds or gameplay acknowledgments.
pub trait World {
    fn selected_player(&mut self, session: &Session) -> Result<Option<Id>, String>;
    /// Read the independent scalar retained by the acquired Ripper primary.
    /// Never substitute its class speed, rendered opacity or a missing owner's
    /// constructor default. Other actor families require their own real owner.
    fn threshold_value(&mut self, session: &Session, target: Id) -> Result<f32, String> {
        session.delphi_readiness_header(target)?;
        session.ordinary_frame_actor(target)?;
        let primary = session.ripper_primary(target)?;
        if primary.failure().is_some() {
            return Err("Delphi pending scalar owner failed".into());
        }
        Ok(primary.state().parameter_184)
    }
    /// Read the retained output of the explicit environment geometry phase.
    /// Never refresh geometry during selection. Missing, stale or unfinished
    /// owners remain errors; other actor families require their own real owner.
    fn current_bounds(&mut self, session: &Session, target: Id) -> Result<Bounds, String> {
        let fields = session.actor_environment(target)?.geometry_fields();
        Ok(Bounds {
            min: fields.bounds[..3].try_into().unwrap(),
            max: fields.bounds[3..].try_into().unwrap(),
        })
    }
}
struct Services<'a, W> {
    session: &'a Session,
    owner: Id,
    number: u64,
    world: &'a mut W,
}
impl<W: World> pending::SelectionServices<Id> for Services<'_, W> {
    fn eligible(&mut self, target: Id) -> Result<Option<pending::Eligible>, String> {
        if !self.session.delphi_prephysical_target_eligible(
            self.owner,
            self.number,
            target,
            || self.world.selected_player(self.session),
        )? {
            return Ok(None);
        }
        // Only the Ripper family has an acquired environment-bounds owner.
        // An undriven resident of another family is not a pending candidate;
        // this is a reported limitation, not a measured bounds value.
        if self.session.cold_declared_resident(target)
            && !self
                .session
                .get(target)
                .is_some_and(|a| matches!(a.class, 73 | 230))
        {
            return Ok(None);
        }
        let header = self.session.delphi_readiness_header(target)?;
        Ok(Some(pending::Eligible {
            flags: header.flags,
            personality: header.personality,
        }))
    }
    fn threshold_value(&mut self, target: Id) -> Result<f32, String> {
        self.world.threshold_value(self.session, target)
    }
    fn current_bounds(&mut self, target: Id) -> Result<Bounds, String> {
        self.world.current_bounds(self.session, target)
    }
}
impl Session {
    /// Only the running local caller can search. Its actual common-list order,
    /// current owner position and preceding facing are retained. The borrowed
    /// Session cannot mutate during this acquired read-only selection profile.
    /// A required provider failure propagates to the enclosing caller unchanged.
    pub fn query_delphi_prephysical_pending_target(
        &self,
        owner: Id,
        input: Input,
        world: &mut impl World,
    ) -> Result<Option<Id>, String> {
        self.check_delphi_prephysical_owner(owner, input.number)?;
        let (_, column) = self.delphi_prephysical_target_basis(owner, input.number)?;
        let fields = self
            .get(owner)
            .and_then(|a| a.construction_fields.as_ref())
            .ok_or("Delphi pending owner fields absent")?;
        pending::query_with(
            pending::Input {
                owner_position: fields.position,
                owner_second_column: column,
                viewport_origin: input.viewport_origin,
                viewport_forward: input.viewport_forward,
                parameters: input.parameters,
                half: input.half,
                threshold: input.threshold,
            },
            &self.list(0),
            &mut Services {
                session: self,
                owner,
                number: input.number,
                world,
            },
        )
    }
}
