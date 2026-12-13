//! Ordinary-path providers of the acquired local target caller. Terrain,
//! candidate geometry, eligibility, the pending search and the linked helper
//! run on the actual Session, mission terrain and scene resources.
use super::*;
use giants_game::{
    delphi_local_target as target, delphi_target_owned, delphi_target_scan,
    resident_states::{
        DelphiLinkedInput, DelphiLinkedWorld, DelphiPendingInput, DelphiPendingWorld,
    },
};

/// Pinned-build literals of the pending search: its compared bound and the
/// normalization tolerance used by the acquired callers.
const PENDING_BOUND: f32 = 1.;
const NORMALIZATION: f32 = 1e-4;
/// Acquired dash sequence: start, continuous loop and release cues.
pub(super) const DASH_CUES: [u32; 3] = [0x33e, 0x33d, 0x33c];

/// Immutable inputs of one owner frame's local target phase.
pub(super) struct Inputs<'a> {
    pub owner: ActorId,
    pub seconds: f32,
    pub globals: &'a giants_formats::global_data::GlobalData,
    pub query: &'a giants_game::terrain_queries::StaticTerrainQuery<'a>,
    pub resources: &'a giants_game::scene_resources::SceneResources,
    pub definitions: &'a giants_game::projectile_definition::DebugDefinitions,
    pub template: &'a giants_game::delphi_target_proxy::Template,
    pub pending: giants_game::delphi_pending_target::Parameters,
    pub exponent: f64,
    pub half: f32,
    pub modes: &'a giants_game::camera_mode::State,
    pub camera: &'a giants_game::camera_override::State<ActorId>,
    /// Actual preceding camera publication.
    pub published: Published,
    /// Actual selected identity, independently of camera ownership.
    pub selected: ActorId,
    pub item_word: &'a giants_game::spell_access::Process,
}
/// Viewport origin/basis, published camera and target fallback of the actual
/// preceding camera publication.
#[derive(Clone, Copy)]
pub(super) struct Published {
    /// Authored camera of an ordinary output; a forced view publishes none.
    pub camera: Option<giants_game::first_person::Camera>,
    pub viewport_origin: [f32; 3],
    pub viewport_forward: [f32; 3],
    /// Camera-point branch of an ordinary output, or a forced view's own origin
    /// and third axis. There is no default.
    pub fallback: Option<[f32; 3]>,
}

/// The enclosing world's actual selected player.
struct Selected(ActorId);
/// Delegation to the acquired default scalar owner (a prepared primary).
struct DefaultOwner;
impl DelphiPendingWorld for DefaultOwner {
    fn selected_player(
        &mut self,
        _: &giants_game::resident_states::Session,
    ) -> Result<Option<ActorId>, String> {
        Ok(None)
    }
}
impl DelphiPendingWorld for Selected {
    fn selected_player(
        &mut self,
        _: &giants_game::resident_states::Session,
    ) -> Result<Option<ActorId>, String> {
        Ok(Some(self.0))
    }
    /// An acquired Ripper without a prepared primary keeps its constructor's
    /// scalar; every other case stays with the required owner.
    fn threshold_value(
        &mut self,
        session: &giants_game::resident_states::Session,
        target: ActorId,
    ) -> Result<f32, String> {
        match session.delphi_pending_constructor_scalar(target)? {
            Some(value) => Ok(value),
            None => DefaultOwner.threshold_value(session, target),
        }
    }
}
impl DelphiLinkedWorld for Selected {
    fn selected_player(
        &mut self,
        _: &giants_game::resident_states::Session,
    ) -> Result<Option<ActorId>, String> {
        Ok(Some(self.0))
    }
}

pub(super) struct Bound<'a> {
    session: &'a mut giants_game::resident_states::Session,
    inputs: &'a Inputs<'a>,
}
impl giants_game::resident_states::DelphiLocalTargetProviders for Inputs<'_> {
    type Bound<'a>
        = Bound<'a>
    where
        Self: 'a;
    fn bind<'a>(
        &'a mut self,
        session: &'a mut giants_game::resident_states::Session,
        _: ActorId,
        _: u64,
    ) -> Result<Bound<'a>, String> {
        Ok(Bound {
            session,
            inputs: self,
        })
    }
}
impl Bound<'_> {
    fn number(&self) -> Result<u64, String> {
        Ok(self
            .session
            .delphi_local_target(self.inputs.owner)
            .ok_or("Delphi local caller absent")?
            .number)
    }
    /// Fresh selector snapshot for one of the caller's independent reads.
    fn view(&self) -> Result<delphi_target_scan::View, String> {
        let published = &self.inputs.published;
        // The held route never reads the authored camera; a forced
        // publication has none.
        let camera = published
            .camera
            .unwrap_or(giants_game::first_person::Camera {
                position: [0.; 3],
                angles: [0.; 3],
            });
        let view = delphi_target_scan::View::from_shared(
            self.inputs.modes,
            self.inputs.camera,
            camera,
            published.viewport_origin,
            published.viewport_forward,
        )?;
        if view.uses_viewport() && published.camera.is_none() {
            return Err("Delphi viewport target route lacks the published authored camera".into());
        }
        Ok(view)
    }
    fn fields(&self, id: ActorId) -> Result<&giants_game::actor_fields::Fields, String> {
        self.session
            .get(id)
            .and_then(|actor| actor.construction_fields.as_ref())
            .ok_or_else(|| "Delphi target candidate fields absent".to_owned())
    }
}
impl target::World<ActorId, ActorId> for Bound<'_> {
    fn seconds(&mut self) -> Result<f64, String> {
        Ok(f64::from(self.inputs.seconds))
    }
    fn hide_proxy(&mut self, proxy: ActorId) -> Result<(), String> {
        self.session.hide_delphi_target_proxy(proxy)
    }
    fn projectile_range(&mut self, definition: i32) -> Result<f32, String> {
        let entry = self
            .inputs
            .definitions
            .entries
            .get(&definition)
            .ok_or("Delphi spell range declaration absent")?;
        let value = f32::from_bits(entry.word(0x2c)?);
        if !value.is_finite() {
            return Err("Delphi spell range outside finite source profile".into());
        }
        Ok(value)
    }
    fn viewport_route(&mut self) -> Result<bool, String> {
        Ok(self.view()?.uses_viewport())
    }
    fn terrain(
        &mut self,
        viewport: bool,
        range: f32,
        point: &mut [f32; 3],
    ) -> Result<target::Terrain, String> {
        // The held route reads the held weapon's ray cache. No held-object
        // owner runs in this profile, so that route publishes no point and
        // no candidate; nothing is substituted for the missing cache.
        if !viewport {
            return Ok(target::Terrain {
                hit: false,
                distance: range,
            });
        }
        let input = delphi_target_scan::PrephysicalTerrainInput {
            owner: self.inputs.owner,
            number: self.number()?,
            normalization_threshold: NORMALIZATION,
            range,
        };
        self.session
            .trace_delphi_prephysical_terrain(input, self.view()?, self.inputs.query, point)
    }
    fn query(
        &mut self,
        viewport: bool,
        distance: f32,
        point: &mut [f32; 3],
    ) -> Result<Option<ActorId>, String> {
        let number = self.number()?;
        if !viewport {
            return Ok(None);
        }
        let input = delphi_target_owned::Input {
            owner: self.inputs.owner,
            number,
            normalization_threshold: NORMALIZATION,
            range: distance,
            vertex_epoch: u32::try_from(number).map_err(|_| "Delphi vertex epoch exhausted")?,
            force_vertices: false,
        };
        let output = if viewport {
            let view = self.view()?;
            if !view.uses_viewport() {
                return Err("Delphi candidate query lost its viewport route".into());
            }
            self.session
                .query_delphi_prephysical_viewport_target(self.inputs.resources, input, view)?
                .1
        } else {
            self.session
                .query_delphi_prephysical_held_target(self.inputs.resources, input)?
                .1
        };
        *point = output.point;
        Ok(output.target)
    }
    fn eligible(&mut self, id: ActorId) -> Result<bool, String> {
        self.session.delphi_prephysical_target_eligible(
            self.inputs.owner,
            self.number()?,
            id,
            // The actual current player owns selection, not the camera holder.
            || Ok(Some(self.inputs.selected)),
        )
    }
    fn personality(&mut self, id: ActorId) -> Result<u32, String> {
        Ok(self.fields(id)?.configuration[14])
    }
    fn camera_fallback(&mut self) -> Result<[f32; 3], String> {
        self.inputs
            .published
            .fallback
            .ok_or_else(|| "Delphi target view lacks a camera fallback point".to_owned())
    }
    fn pending(&mut self) -> Result<Option<ActorId>, String> {
        let published = &self.inputs.published;
        self.session.query_delphi_prephysical_pending_target(
            self.inputs.owner,
            DelphiPendingInput {
                number: self.number()?,
                viewport_origin: published.viewport_origin,
                viewport_forward: published.viewport_forward,
                parameters: self.inputs.pending,
                half: self.inputs.half,
                threshold: PENDING_BOUND,
            },
            &mut Selected(self.inputs.selected),
        )
    }
    fn item_eligible(&mut self, selected: i32) -> Result<bool, String> {
        // The running item process owns the shared override word.
        let word = self.inputs.item_word.word()?;
        self.session.delphi_prephysical_item_eligible(
            self.inputs.owner,
            self.number()?,
            selected,
            || Ok(word),
        )
    }
    fn item_available(
        &mut self,
        selected: i32,
        _: [f32; 3],
        _: &mut Option<ActorId>,
    ) -> Result<u32, String> {
        self.session.delphi_prephysical_item_availability(
            self.inputs.owner,
            self.number()?,
            selected,
        )
    }
    fn linked(
        &mut self,
        state: &mut giants_game::delphi_target_readiness::Linked<ActorId, ActorId>,
    ) -> Result<(), String> {
        self.session.complete_delphi_prephysical_linked_target(
            self.inputs.owner,
            DelphiLinkedInput {
                number: self.number()?,
                globals: self.inputs.globals,
                exponent: self.inputs.exponent,
                half: self.inputs.half,
            },
            state,
            self.inputs.template,
            &mut Selected(self.inputs.selected),
        )
    }
    fn physics_blocks_action(&mut self) -> Result<bool, String> {
        let number = self.number()?;
        self.session
            .delphi_prephysical_physics_blocks_action(self.inputs.owner, number)
    }
    fn busy(&mut self) -> Result<bool, String> {
        let number = self.number()?;
        self.session
            .delphi_prephysical_busy(self.inputs.owner, number)
    }
    fn class(&mut self, id: ActorId) -> Result<i32, String> {
        Ok(self
            .session
            .get(id)
            .ok_or("Delphi target candidate absent")?
            .class)
    }
    fn flags(&mut self, id: ActorId) -> Result<u32, String> {
        Ok(self.fields(id)?.object_flags)
    }
    fn highlight_in_range(
        &mut self,
        highlighted: ActorId,
        selected: i32,
        kind: i32,
    ) -> Result<bool, String> {
        let owner = self.fields(self.inputs.owner)?.position;
        let candidate = self.fields(highlighted)?.position;
        // Melee reach of the sword selection, otherwise the selected
        // definition's range, as in the acquired caller's two branches.
        let reach = if selected < 1 {
            self.inputs
                .globals
                .scalar(0xaf0)
                .map_err(|e| e.to_string())?
        } else {
            let id = match kind {
                0x2c => 0x2b,
                0x2d => 0x16,
                0x2e => 0x15,
                0x2f | 0x30 => 0x17,
                _ => return Err("Delphi highlighted target has an unacquired range branch".into()),
            };
            self.projectile_range(id)?
        };
        let squared = owner
            .into_iter()
            .zip(candidate)
            .map(|(a, b)| (f64::from(a) - f64::from(b)).powi(2))
            .sum::<f64>();
        Ok(squared < f64::from(reach) * f64::from(reach))
    }
}
