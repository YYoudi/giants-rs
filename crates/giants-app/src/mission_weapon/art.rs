//! Supplied HUD artwork and portable layout. Native layout/targeting remains
//! separate; a loaded texture never supplies a target or inventory item.
use super::*;
use std::collections::BTreeMap;

const NAMES: &[&str] = &[
    "st_xhair_off.tga",
    "st_xhair_range.tga",
    "st_xhair_lock.tga",
    "st_mec_weapon.tga",
    "st_mec_machine.tga",
    "st_mec_launcher.tga",
    "st_mec_sniper.tga",
    "st_mec_mortar.tga",
    "st_ml_homing.tga",
    "st_ml_proximity.tga",
    "st_infinity.tga",
];
pub(super) struct Artwork {
    textures: BTreeMap<String, Handle<Image>>,
    labels: BTreeMap<i32, String>,
}
pub(super) struct Slot {
    frame: Entity,
    icon: Entity,
    amount: Entity,
    infinity: Entity,
    name: Entity,
}
pub(super) struct View {
    pub root: Entity,
    pub crosshair: Entity,
    pub lock: Entity,
    pub range: Entity,
    slots: [Slot; 4],
}
/// One of the source HUD callback's three mutually exclusive reticle states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reticle {
    Neutral,
    Lock,
    Range,
}
impl Reticle {
    /// State-2 visibility rule of the original callback: a target in range
    /// shows the lock image, otherwise near terrain shows the range image,
    /// otherwise the neutral one. The source's hide bit is not yet bound.
    pub fn state(target: bool, terrain: bool) -> Self {
        if target {
            Self::Lock
        } else if terrain {
            Self::Range
        } else {
            Self::Neutral
        }
    }
}
impl Artwork {
    pub fn load(world: &mut World) -> Result<Self, String> {
        let root = world.resource::<crate::frontend_scene::Scene>().data_root();
        let source = giants_game::menu_art::Art::load(root, NAMES)?;
        // The common frontend currently loads the supplied English table too.
        // Preserve actual labels rather than showing internal icon identifiers.
        let text = giants_formats::gtext::Catalog::parse(
            &std::fs::read(root.join("Bin/GTextEnglish.bin")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let catalog = giants_formats::weapons::parse_with_profile(
            &std::fs::read(root.join("Bin/weapondefs.bin")).map_err(|e| e.to_string())?,
            giants_formats::weapons::Profile::Debug,
        )
        .map_err(|e| e.to_string())?;
        let labels = catalog
            .icons
            .iter()
            .filter_map(|(&id, icon)| {
                let bytes = text.get(icon.description.as_ref()?.as_bytes())?;
                Some((id, std::str::from_utf8(bytes).ok()?.to_owned()))
            })
            .collect();
        let mut textures = BTreeMap::new();
        for (name, source) in source.into_textures() {
            let mut image = Image::new(
                bevy::render::render_resource::Extent3d {
                    width: source.width,
                    height: source.height,
                    depth_or_array_layers: 1,
                },
                bevy::render::render_resource::TextureDimension::D2,
                source.rgba,
                bevy::render::render_resource::TextureFormat::Rgba8Unorm,
                RenderAssetUsages::default(),
            );
            image.sampler = bevy::image::ImageSampler::nearest();
            textures.insert(name, world.resource_mut::<Assets<Image>>().add(image));
        }
        Ok(Self { textures, labels })
    }
    fn image(&self, name: &str) -> ImageNode {
        ImageNode::new(self.textures[name].clone())
    }
    pub fn texture_count(&self) -> usize {
        self.textures.len()
    }
    pub fn release(self, world: &mut World) {
        let mut images = world.resource_mut::<Assets<Image>>();
        for image in self.textures.into_values() {
            images.remove(image.id());
            assert!(!images.contains(image.id()));
        }
    }
    pub fn mount(
        &self,
        world: &mut World,
        ticket: u64,
        camera: Entity,
        font: Handle<Font>,
    ) -> View {
        use crate::mission_runtime::MissionOwned;
        let root = world
            .spawn((
                MissionOwned(ticket),
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(24.),
                    bottom: px(24.),
                    flex_direction: FlexDirection::Row,
                    column_gap: px(6.),
                    ..default()
                },
            ))
            .id();
        let slots = std::array::from_fn(|index| {
            let frame = world
                .spawn((
                    ChildOf(root),
                    self.image("st_mec_weapon.tga"),
                    Node {
                        width: px(72.),
                        height: px(72.),
                        ..default()
                    },
                ))
                .id();
            let icon = world
                .spawn((
                    ChildOf(frame),
                    self.image("st_mec_machine.tga"),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(4.),
                        top: px(1.),
                        width: px(62.),
                        height: px(55.),
                        display: Display::None,
                        ..default()
                    },
                ))
                .id();
            world.spawn((
                ChildOf(frame),
                Text::new(format!("{}", index + 1)),
                TextFont::from_font_size(FontSize::Px(14.)).with_font(font.clone()),
                TextColor(Color::WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(5.),
                    top: px(3.),
                    ..default()
                },
            ));
            let amount = world
                .spawn((
                    ChildOf(frame),
                    Text::new("-"),
                    TextFont::from_font_size(FontSize::Px(16.)).with_font(font.clone()),
                    TextColor(Color::WHITE),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(5.),
                        bottom: px(3.),
                        ..default()
                    },
                ))
                .id();
            let infinity = world
                .spawn((
                    ChildOf(frame),
                    self.image("st_infinity.tga"),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(5.),
                        bottom: px(5.),
                        width: px(24.),
                        height: px(12.),
                        display: Display::None,
                        ..default()
                    },
                ))
                .id();
            let name = world
                .spawn((
                    ChildOf(frame),
                    Text::new(""),
                    TextFont::from_font_size(FontSize::Px(12.)).with_font(font.clone()),
                    TextColor(Color::WHITE),
                    TextLayout::justify(Justify::Center),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(4.),
                        top: px(27.),
                        width: px(64.),
                        ..default()
                    },
                ))
                .id();
            Slot {
                frame,
                icon,
                amount,
                infinity,
                name,
            }
        });
        let crosshair = world
            .spawn((
                MissionOwned(ticket),
                UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50.),
                    top: percent(50.),
                    width: px(64.),
                    height: px(64.),
                    margin: UiRect {
                        left: px(-32.),
                        top: px(-32.),
                        ..default()
                    },
                    ..default()
                },
            ))
            .id();
        // The source neutral corner is reused around the center. This portable
        // composition is not a claim about native pixel placement or animation.
        for corner in 0..4 {
            world.spawn((
                ChildOf(crosshair),
                self.image("st_xhair_off.tga"),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(64.),
                    height: px(64.),
                    ..default()
                },
                UiTransform {
                    rotation: Rot2::radians(corner as f32 * std::f32::consts::FRAC_PI_2),
                    ..default()
                },
            ));
        }
        // The supplied lock and range images are 32-pixel quarters; the same
        // four-corner composition is scaled to the neutral reticle's box.
        let mut state = |texture: &'static str| {
            let root = world
                .spawn((
                    MissionOwned(ticket),
                    UiTargetCamera(camera),
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50.),
                        top: percent(50.),
                        width: px(64.),
                        height: px(64.),
                        margin: UiRect {
                            left: px(-32.),
                            top: px(-32.),
                            ..default()
                        },
                        ..default()
                    },
                    Visibility::Hidden,
                ))
                .id();
            for corner in 0..4 {
                world.spawn((
                    ChildOf(root),
                    self.image(texture),
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(64.),
                        height: px(64.),
                        ..default()
                    },
                    UiTransform {
                        rotation: Rot2::radians(corner as f32 * std::f32::consts::FRAC_PI_2),
                        ..default()
                    },
                ));
            }
            root
        };
        let lock = state("st_xhair_lock.tga");
        let range = state("st_xhair_range.tga");
        View {
            root,
            crosshair,
            lock,
            range,
            slots,
        }
    }
    pub fn write_reticle(&self, world: &mut World, view: &View, state: Reticle) {
        let mut shown = |entity: Entity, visible: bool| {
            *world.get_mut::<Visibility>(entity).unwrap() = if visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        };
        shown(view.crosshair, state == Reticle::Neutral);
        shown(view.lock, state == Reticle::Lock);
        shown(view.range, state == Reticle::Range);
    }
    pub fn write_inventory(
        &self,
        world: &mut World,
        view: &View,
        hud: &crate::mission_runtime::WeaponHud,
        label: Entity,
    ) {
        world.get_mut::<Text>(label).unwrap().0 = self
            .labels
            .get(&hud.slots.icons[hud.slots.selected])
            .cloned()
            .unwrap_or_else(|| "Weapon".into());
        for (index, slot) in view.slots.iter().enumerate() {
            let id = hud.slots.icons[index];
            let selected = hud.slots.selected == index;
            world.get_mut::<ImageNode>(slot.frame).unwrap().color =
                Color::WHITE.with_alpha(if selected { 1. } else { 0.45 });
            let texture = match id {
                3 | 14 => Some("st_mec_launcher.tga"),
                5 => Some("st_mec_machine.tga"),
                6 => Some("st_mec_sniper.tga"),
                7 => Some("st_mec_mortar.tga"),
                15 => Some("st_ml_homing.tga"),
                16 => Some("st_ml_proximity.tga"),
                _ => None,
            };
            world.get_mut::<Node>(slot.icon).unwrap().display = if texture.is_some() {
                Display::Flex
            } else {
                Display::None
            };
            if let Some(texture) = texture {
                world.get_mut::<ImageNode>(slot.icon).unwrap().image =
                    self.textures[texture].clone();
            }
            world.get_mut::<Text>(slot.name).unwrap().0 = if id >= 0 && texture.is_none() {
                self.labels
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| "Weapon".into())
            } else {
                String::new()
            };
            world.get_mut::<Text>(slot.amount).unwrap().0 = if id < 0 {
                "-".into()
            } else if id == 1 {
                String::new()
            } else {
                hud.amounts[index].to_string()
            };
            world.get_mut::<Node>(slot.infinity).unwrap().display = if id == 1 {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Reticle;
    #[test]
    fn reticle_follows_the_source_state_two_visibility_rule() {
        assert_eq!(Reticle::state(false, false), Reticle::Neutral);
        assert_eq!(Reticle::state(true, false), Reticle::Lock);
        assert_eq!(Reticle::state(true, true), Reticle::Lock);
        assert_eq!(Reticle::state(false, true), Reticle::Range);
    }
}
