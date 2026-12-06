//! Owned linked-target readiness and proxy writes. Prototype PS2 attribution
//! remains unknown. This does not acknowledge physical, render or world phases.
use super::*;
use crate::{delphi_target_proxy as proxy, delphi_target_readiness as linked};

pub struct Input<'a> {
    pub number: u64,
    pub globals: &'a giants_formats::global_data::GlobalData,
    pub exponent: f64,
    pub half: f32,
}
pub trait World {
    /// Actual selected player, independently of camera ownership.
    fn selected_player(&mut self, session: &Session) -> Result<Option<Id>, String>;
    /// Acquired state1 final-effect relationship. Unowned families stay errors.
    fn replacement(&mut self, session: &Session, target: Id) -> Result<Id, String> {
        let header = session.delphi_readiness_header(target)?;
        let actor = session.get(target).unwrap();
        if header.state != 1 || !actor.kabuto_player_fields {
            return Err("Delphi linked state1 relationship owner unacquired".into());
        }
        let group = session
            .kabuto_group(target)
            .ok_or("Delphi linked Kabuto group absent")?;
        let effect = group.final_effect;
        // The helper does not repeat eligibility after replacement. A marked
        // but still owned effect retains its position until actual retirement.
        if effect.ticket() != target.ticket() || session.get(effect).is_none() {
            return Err("Delphi linked final effect absent or foreign".into());
        }
        Ok(effect)
    }
    /// Reuse the shared current header/radius owner used by Kabuto feedback.
    /// Missing geometry or physical-block flags never becomes a guessed shape.
    fn shape(&mut self, session: &Session, target: Id) -> Result<proxy::Shape, String> {
        let fields = session.current_target_feedback_fields(target)?;
        Ok(proxy::Shape {
            position: fields.position,
            height: fields.height,
            scale: fields.scale,
            radius: fields.radius,
            physical_flags: fields.physical_flags,
        })
    }
}
struct Services<'a, 'b, W> {
    session: &'a mut Session,
    owner: Id,
    number: u64,
    template: &'b proxy::Template,
    world: &'a mut W,
}
impl<W: World> linked::Services<Id, Id> for Services<'_, '_, W> {
    fn position(&mut self, target: Id) -> Result<[f32; 3], String> {
        Ok(self.session.delphi_readiness_header(target)?.position)
    }
    fn candidate(&mut self, _: Id) -> Result<linked::Candidate, String> {
        Err("Delphi owned linked reader requires lazy eligibility".into())
    }
    fn replacement(&mut self, target: Id) -> Result<Id, String> {
        self.world.replacement(self.session, target)
    }
    fn construct_proxy(&mut self) -> Result<Id, String> {
        self.template.construct(self.session)
    }
    fn proxy_flags(&mut self, id: Id) -> Result<u32, String> {
        self.session.delphi_target_proxy_flags(id)
    }
    fn write_proxy_flags(&mut self, id: Id, flags: u32) -> Result<(), String> {
        self.session.write_delphi_target_proxy_flags(id, flags)
    }
    fn write_proxy_matrix(
        &mut self,
        id: Id,
        matrix: crate::procedural_aim::Matrix,
    ) -> Result<(), String> {
        self.session.write_delphi_target_proxy_matrix(id, matrix)
    }
    fn shape(&mut self, target: Id) -> Result<proxy::Shape, String> {
        self.world.shape(self.session, target)
    }
}
impl<W: World> Services<'_, '_, W> {
    fn eligible(&mut self, target: Id) -> Result<Option<linked::Header>, String> {
        if !self.session.delphi_prephysical_target_eligible(
            self.owner,
            self.number,
            target,
            || self.world.selected_player(self.session),
        )? {
            return Ok(None);
        }
        Ok(Some(self.session.delphi_readiness_header(target)?))
    }
}
impl Session {
    /// Only the running local caller can publish this relationship. Current
    /// owner position/reserve and preceding facing are read from their owners.
    /// Caller state and actual constructor/flag/matrix effects survive errors.
    pub fn complete_delphi_prephysical_linked_target(
        &mut self,
        owner: Id,
        input: Input<'_>,
        state: &mut linked::Linked<Id, Id>,
        template: &proxy::Template,
        world: &mut impl World,
    ) -> Result<(), String> {
        let actor = self.check_delphi_prephysical_owner(owner, input.number)?;
        let owner_position = actor
            .construction_fields
            .as_ref()
            .ok_or("Delphi linked owner fields absent")?
            .position;
        let body = actor
            .seed
            .storage
            .data()
            .ok_or("Delphi linked reserve owner absent")?;
        let reserve = f32::from_bits(crate::delphi_physical::word(body, 0x28));
        linked::complete_with(
            state,
            linked::OwnerInput {
                owner_position,
                reserve,
                parameters: linked::Parameters::from_globals(input.globals, input.exponent)?,
                half: input.half,
            },
            &mut Services {
                session: self,
                owner,
                number: input.number,
                template,
                world,
            },
            |services, target| services.eligible(target),
        )
    }
}
