//! Actual source resources and shared Session allocation for the bounded impact
//! birth. The source world subset owns callback/ANM/retirement; drawing and
//! ordinary gameplay admission remain required. Prototype PS2 correspondence is unknown.
use super::{Center, Parameters, child_angles};
use crate::{
    actor_fields::Fields,
    arithmetic::Precision,
    model_registry::StateBinding,
    object_lists::DirectFlags,
    resident_states::{Construction, Id, Session},
    scene_resources::SceneResources,
    specification, state_resources,
    state_storage::{Profile, Seed},
};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Metadata {
    Center(Center),
    Child {
        parent: Id,
        transparency: f32,
        specification_flags: u32,
    },
}
struct Template {
    class: i32,
    seed: Seed,
    bindings: Vec<StateBinding>,
    flags: DirectFlags,
    fields: Fields,
    specification: Arc<specification::Prepared>,
    states: Arc<state_resources::Prepared>,
}
impl Template {
    fn load(r: &SceneResources, class: i32) -> Result<Self, String> {
        let p = r
            .classes
            .models
            .first_program(class)
            .ok_or("Kabuto impact class absent")?
            .program
            .as_ref()
            .map_err(Clone::clone)?;
        let seed = Seed::from_program_for(p, Profile::Debug, Precision::Double53)?;
        let specification = Arc::new(specification::Prepared::load_registered(r, class)?);
        let states = Arc::new(state_resources::Prepared::load(r, class, Profile::Debug)?);
        let bindings = r.class_state_bindings_for(class, Profile::Debug)?;
        let fields = Fields::load(r, class, &specification)?;
        if seed.storage.state() != 63
            || seed.storage.data().is_some()
            || !seed.diagnostics.is_empty()
            || !specification.needs.is_empty()
            || !states.needs().is_empty()
            || !bindings.is_empty()
            || fields.channels[0][0] != 1
            || fields.channels[1..].iter().any(|c| c[0] != 254)
            || specification
                .metadata
                .events
                .iter()
                .any(|t| !t.events.is_empty())
            || !specification.corrections.is_empty()
            || specification.metadata.references.names.len() != if class == 672 { 6 } else { 0 }
        {
            return Err(
                "Kabuto impact resources outside acquired eventless state63 profile".into(),
            );
        }
        Ok(Self {
            class,
            seed,
            bindings,
            flags: DirectFlags::project(class, p),
            fields,
            specification,
            states,
        })
    }
    fn input(&self) -> Construction<'_> {
        Construction {
            class: self.class,
            seed: &self.seed,
            bindings: &self.bindings,
            flags: self.flags,
            specification: self.specification.clone(),
            state_resources: self.states.clone(),
            fields: self.fields.instantiate(),
        }
    }
}
pub struct Factory {
    parameters: Parameters,
    center: Template,
    child: Template,
    child_flags: u32,
}
#[derive(Debug)]
pub struct Family {
    pub center: Id,
    pub children: [Id; 6],
}
/// A failed owned service retains real earlier allocations. It establishes no
/// parity with an original allocation exception and must not be replayed.
#[derive(Debug)]
pub struct Failure {
    pub created: Vec<Id>,
    pub error: String,
}
impl Factory {
    pub fn load(
        r: &SceneResources,
        g: &giants_formats::global_data::GlobalData,
    ) -> Result<Self, String> {
        Self::with_parameters(r, Parameters::from_globals(g)?)
    }
    pub fn with_parameters(r: &SceneResources, parameters: Parameters) -> Result<Self, String> {
        let child = Template::load(r, 671)?;
        Ok(Self {
            parameters,
            center: Template::load(r, 672)?,
            child_flags: child.specification.metadata.flags,
            child,
        })
    }
    pub fn parameters(&self) -> Parameters {
        self.parameters
    }
    /// Ordered source birth, without supplying a callback, device or readiness.
    /// Initial ANM consumes the actual shared world epoch, including force flags.
    pub fn construct(
        &mut self,
        session: &mut Session,
        position: [f32; 3],
        amount: f32,
        epoch: &mut crate::animation_epoch::Stamp,
    ) -> Result<Family, Failure> {
        let mut created = Vec::new();
        let result = (|| -> Result<Family, String> {
            if !position.into_iter().chain([amount]).all(f32::is_finite) || amount <= 0. {
                return Err(
                    "Kabuto impact birth requires finite position and positive amount".into(),
                );
            }
            let center = session.construct_kabuto_step_impact(self.center.input())?;
            created.push(center);
            let initial = (f64::from(self.parameters.sizes[0]) * f64::from(amount)) as f32;
            session.place_kabuto_step_impact(center, position, initial, None)?;
            // The common class671/672 constructor clears header transparency.
            let state = self.parameters.birth(amount, 0.)?;
            session.bind_kabuto_step_impact(center, Metadata::Center(state))?;
            session.advance_kabuto_step_impact_animation(center, 0., epoch)?;
            session.prepare_actor_affine(center)?;
            let mut children = Vec::with_capacity(6);
            for index in 0..6 {
                let child = session.construct_kabuto_step_impact(self.child.input())?;
                created.push(child);
                let position = session.current_reference_point(center, index)?;
                let angles = child_angles(index as u8, self.child.fields.angles)?;
                session.place_kabuto_step_impact(child, position, state.scale, Some(angles))?;
                self.child_flags |= 4;
                session.bind_kabuto_step_impact(
                    child,
                    Metadata::Child {
                        parent: center,
                        transparency: 0.,
                        specification_flags: self.child_flags,
                    },
                )?;
                children.push(child);
            }
            Ok(Family {
                center,
                children: children
                    .try_into()
                    .map_err(|_| "Kabuto impact family incomplete")?,
            })
        })();
        result.map_err(|error| Failure { created, error })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires supplied installation and private original-PC full impact birth receipt; no event/world/render admission"]
    fn source_kabuto_impact_birth_uses_actual_resources_and_matches_original() {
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
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let mut factory = Factory::load(plan.resources(), &globals).unwrap();
        let text = std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_IMPACT_BIRTH").unwrap())
            .unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
        );
        let words = |l: &str| {
            l.split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect::<Vec<_>>()
        };
        let input = words(lines.next().unwrap());
        assert_eq!(input.len(), 6);
        let mut epoch = crate::animation_epoch::Stamp(input[4]);
        let mut session = Session::new(1998);
        let empty = session.counts();
        let family = factory
            .construct(
                &mut session,
                std::array::from_fn(|i| f32::from_bits(input[i + 1])),
                f32::from_bits(input[0]),
                &mut epoch,
            )
            .unwrap();
        assert_eq!(
            session.incoming_actor_references(family.center).unwrap(),
            family.children
        );
        for (index, id) in std::iter::once(family.center)
            .chain(family.children)
            .enumerate()
        {
            let expected = words(lines.next().unwrap());
            assert_eq!(expected.len(), 51);
            let actor = session.get(id).unwrap();
            let fields = actor.construction_fields.as_ref().unwrap();
            assert!(actor.seed.storage.data().is_none());
            let (parent, flags, alpha, coeff) = match session.kabuto_step_impact(id).unwrap() {
                Metadata::Center(s) => (
                    0,
                    factory.center.specification.metadata.flags,
                    s.transparency,
                    [s.decay, s.amplitude],
                ),
                Metadata::Child {
                    parent,
                    transparency,
                    specification_flags,
                } => {
                    assert_eq!(*parent, family.center);
                    (1, *specification_flags, *transparency, [0.; 2])
                }
            };
            let actual = vec![
                actor.class as u32,
                u32::from(actor.seed.storage.state()),
                parent,
                flags,
            ];
            let actual = actual
                .into_iter()
                .chain(
                    fields
                        .position
                        .into_iter()
                        .chain(fields.angles)
                        .chain([fields.scale, alpha])
                        .chain(coeff)
                        .map(f32::to_bits),
                )
                .chain(fields.channels.into_iter().flatten())
                .chain([actor.mecc_animation_stamp])
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "birth actor {index}");
        }
        assert!(lines.next().is_none());
        assert_eq!(epoch.0, input[5]);
        session.clear();
        assert_eq!(session.counts(), empty);
        assert_eq!(session.actor_field_counts(), (0, 0, 0));
        assert_eq!(session.state_resource_counts(), (0, 0));
    }
}
