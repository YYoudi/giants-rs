//! Ordinary mission shop overlay over the canonical shop and player owners.
//! The portable layout is not a claim of native GUI/entry-pose fidelity.
use crate::mission_runtime::{MissionOwned, Runtime, ShopEntry};
use bevy::{
    prelude::*,
    ui::{RelativeCursorPosition, UiGlobalTransform},
};

pub(crate) fn probe_icon() -> i32 {
    match std::env::var("GIANTS_MISSION_WEAPON_PROBE_ICON").as_deref() {
        Ok("3") => 3,
        Ok("5") | Err(_) => 5,
        Ok("8") => 8,
        Ok("0") => 0,
        Ok("64") => 64,
        _ => panic!("weapon input fixture supports declared stock icons 0/3/5/8/64"),
    }
}
#[derive(Resource, Default)]
pub(crate) struct State {
    ticket: Option<u64>,
    ready: bool,
    failed: bool,
    closing: bool,
    open: Option<ShopEntry>,
    view: Option<View>,
    catalog: Option<giants_formats::weapons::Catalog>,
    labels: std::collections::BTreeMap<i32, String>,
    displayed: [i32; 3],
    notice: String,
    owners: Vec<giants_game::resident_states::Id>,
    pub(crate) probe_complete: bool,
    /// Counted overlay openings of this ticket; the cancel control closes
    /// the first one before any click.
    pub(crate) probe_openings: u32,
}
struct View {
    camera: Entity,
    root: Entity,
    notice: Entity,
}
#[derive(Component)]
struct Choice(i32);
#[derive(Resource)]
struct Palette {
    panel: Color,
    row: Color,
    hover: Color,
    text: Color,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            panel: Color::srgba(0.025, 0.045, 0.06, 0.97),
            row: Color::srgb(0.10, 0.18, 0.20),
            hover: Color::srgb(0.22, 0.36, 0.29),
            text: Color::srgb(0.94, 0.94, 0.81),
        }
    }
}
impl State {
    pub(crate) fn probe_goal(&self, runtime: &Runtime, ticket: u64) -> Result<[f32; 3], String> {
        if self.ticket != Some(ticket) || !self.ready || self.failed {
            return Err("shop input fixture requires prepared actual owners".into());
        }
        runtime
            .weapon_shop_snapshot(ticket, *self.owners.first().ok_or("no declared mini-shop")?)
            .map(|s| s.anchor)
    }
    pub(crate) fn captures(&self, ticket: u64) -> bool {
        self.ticket == Some(ticket) && (self.closing || self.open.is_some())
    }
    pub(crate) fn observe_step(&mut self, runtime: &mut Runtime, ticket: u64, step: u64) {
        if self.ticket != Some(ticket) || !self.ready || self.failed || self.open.is_some() {
            return;
        }
        let result = (|| {
            runtime.advance_weapon_shops(ticket, step, 1. / 120.)?;
            runtime.weapon_shop_entries(ticket, step)
        })();
        match result {
            Ok(entries) => {
                for entry in entries {
                    if entry.allowed {
                        println!(
                            "mission_shop_crossing ticket={ticket} player={:?} shop={:?} step={} native_entry_pose_acknowledged=false",
                            entry.player, entry.shop, entry.step
                        );
                        self.displayed = [-1; 3];
                        self.notice = "Choose a weapon. Escape: return to mission.".into();
                        self.open = Some(entry);
                        self.probe_openings += 1;
                        break;
                    }
                    println!(
                        "mission_shop_context_denied ticket={ticket} shop={:?} step={step}",
                        entry.shop
                    );
                }
            }
            Err(error) => {
                self.failed = true;
                error!("mission_shop_entry_refused ticket={ticket} step={step} error={error}");
            }
        }
    }
}
pub struct Plugin;
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ShopUpdate;
impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<State>()
            .init_resource::<Palette>()
            .add_systems(
                PreUpdate,
                pointer_probe
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            )
            .add_systems(
                Update,
                update
                    .in_set(ShopUpdate)
                    .before(crate::mission_player::PlayerUpdate)
                    .before(crate::frontend_scene::input)
                    .run_if(crate::mecc_session::frontend_available),
            );
    }
}
fn release(world: &mut World, state: &mut State) {
    if let Some(view) = state.view.take() {
        world.despawn(view.root);
        world.despawn(view.camera);
        println!("mission_shop_overlay_released ticket={:?}", state.ticket);
    }
    state.open = None;
}
fn prepare(world: &mut World, state: &mut State, ticket: u64) -> Result<(), String> {
    let root = world
        .resource::<crate::frontend_scene::Scene>()
        .data_root()
        .to_owned();
    let catalog = giants_formats::weapons::parse_with_profile(
        &std::fs::read(root.join("Bin/weapondefs.bin")).map_err(|e| e.to_string())?,
        giants_formats::weapons::Profile::Debug,
    )
    .map_err(|e| e.to_string())?;
    let text = giants_formats::gtext::Catalog::parse(
        &std::fs::read(root.join("Bin/GTextEnglish.bin")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    state.labels = catalog
        .icons
        .iter()
        .filter_map(|(&id, icon)| {
            Some((
                id,
                std::str::from_utf8(text.get(icon.description.as_ref()?.as_bytes())?)
                    .ok()?
                    .to_owned(),
            ))
        })
        .collect();
    let ids = world
        .resource_mut::<Runtime>()
        .prepare_weapon_shops(ticket, &root)?;
    println!(
        "mission_shops_prepared ticket={ticket} declared={} source_stock=true",
        ids.len()
    );
    state.owners = ids;
    state.catalog = Some(catalog);
    state.ready = true;
    Ok(())
}
fn mount(world: &mut World, state: &mut State) -> Result<(), String> {
    let entry = state.open.as_ref().ok_or("shop request absent")?;
    let snapshot = world
        .resource::<Runtime>()
        .weapon_shop_snapshot(entry.ticket, entry.shop)?;
    let catalog = state.catalog.as_ref().ok_or("shop catalog absent")?;
    // Validate borrowed-source labels before allocating owned UI roots.
    let choices = snapshot
        .stock
        .mecc
        .iter()
        .filter(|slot| {
            matches!(slot.icon, 3 | 5 | 6 | 7 | 14 | 15 | 16 | 8 | 0 | 64)
                && matches!(
                    catalog.icons.get(&slot.icon).and_then(|i| i.shop.menu_type),
                    Some(1 | 2 | 5)
                )
                && catalog
                    .icons
                    .get(&slot.icon)
                    .is_some_and(|i| i.shop.give_ammo.is_some())
        })
        .map(|slot| {
            state
                .labels
                .get(&slot.icon)
                .cloned()
                .map(|name| (slot.icon, name))
                .ok_or_else(|| "shop source label absent".to_owned())
        })
        .collect::<Result<Vec<_>, String>>()?;
    let font = world
        .resource::<crate::frontend_scene::InspectionFont>()
        .0
        .clone();
    let (panel, row, text) = {
        let p = world.resource::<Palette>();
        (p.panel, p.row, p.text)
    };
    let camera = world
        .spawn((
            MissionOwned(entry.ticket),
            Camera2d,
            Camera {
                order: 102,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            Msaa::Off,
        ))
        .id();
    let root = world
        .spawn((
            MissionOwned(entry.ticket),
            UiTargetCamera(camera),
            Node {
                position_type: PositionType::Absolute,
                left: percent(15.),
                right: percent(15.),
                top: percent(12.),
                padding: UiRect::all(px(22.)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10.),
                ..default()
            },
            BackgroundColor(panel),
        ))
        .id();
    let spawn_text = |world: &mut World, parent: Entity, value: String, size: f32| {
        world
            .spawn((
                ChildOf(parent),
                Text::new(value),
                TextFont::from_font_size(FontSize::Px(size)).with_font(font.clone()),
                TextColor(text),
            ))
            .id()
    };
    spawn_text(world, root, "Mecc — Shop".into(), 28.);
    for (icon, name) in choices {
        let choice = world
            .spawn((
                ChildOf(root),
                Choice(icon),
                RelativeCursorPosition::default(),
                Node {
                    padding: UiRect::all(px(14.)),
                    min_height: px(48.),
                    ..default()
                },
                BackgroundColor(row),
            ))
            .id();
        spawn_text(world, choice, name, 22.);
    }
    let notice = spawn_text(world, root, state.notice.clone(), 18.);
    state.view = Some(View {
        camera,
        root,
        notice,
    });
    world.write_message(crate::mission_audio::Request {
        ticket: entry.ticket,
        event: crate::mission_audio::Event::Shop(0x673),
    });
    println!(
        "mission_shop_overlay_mounted ticket={} shop={:?} source_labels=true portable_layout=true",
        entry.ticket, entry.shop
    );
    // Declared stock only: an icon of another menu section is listed, not offered.
    println!(
        "mission_shop_stock ticket={} mecc={:?}",
        entry.ticket,
        snapshot
            .stock
            .mecc
            .iter()
            .map(|slot| (
                slot.icon,
                catalog.icons.get(&slot.icon).and_then(|i| i.shop.menu_type)
            ))
            .collect::<Vec<_>>()
    );
    Ok(())
}
fn update(world: &mut World) {
    world.resource_scope(|world, mut state: Mut<State>| {
        state.closing = false;
        let ticket = world.resource::<Runtime>().active_ticket();
        let phase = world.resource::<crate::frontend_scene::Scene>().flow.phase;
        if state.ticket != ticket {
            release(world,&mut state);
            *state = State {ticket,..default()};
        }
        if phase != giants_game::mission_loading::Phase::Gameplay {
            release(world,&mut state);
            return;
        }
        let Some(ticket)=ticket else{return};
        if !state.ready && !state.failed {
            // Other protagonists keep their independently acquired shop rules.
            if world.resource::<Runtime>().weapon_hud(ticket).is_err(){return;}
            if let Err(error)=prepare(world,&mut state,ticket) {
                state.failed=true; error!("mission_shop_prepare_refused ticket={ticket} error={error}");
            }
        }
        if state.open.is_none(){return;}
        for mut cursor in world.query::<&mut bevy::window::CursorOptions>().iter_mut(world) {
            cursor.visible=true; cursor.grab_mode=bevy::window::CursorGrabMode::None;
        }
        if state.view.is_none() {
            if let Err(error)=mount(world,&mut state) {
                state.failed=true; release(world,&mut state);
                error!("mission_shop_overlay_refused ticket={ticket} error={error}");
            }
            return;
        }
        if world.resource::<ButtonInput<KeyCode>>().just_pressed(KeyCode::Escape) {
            release(world,&mut state);
            state.closing = true;
            // Consume this overlay cancellation, not the mission cancellation.
            world.resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::Escape);
            return;
        }
        let clicked=world.resource::<ButtonInput<MouseButton>>().just_pressed(MouseButton::Left);
        let focused=world.query::<&Window>().iter(world).any(|w|w.focused);
        let (normal,hover)={let p=world.resource::<Palette>();(p.row,p.hover)};
        let mut selected=None;
        for (choice,cursor,mut background) in world.query::<(&Choice,&RelativeCursorPosition,&mut BackgroundColor)>().iter_mut(world) {
            let over=focused&&cursor.cursor_over();
            background.0=if over {hover}else{normal};
            if over&&clicked {selected=Some(choice.0);}
        }
        if let Some(icon)=selected {
            let shop=state.open.as_ref().unwrap().shop;
            let result=world.resource_mut::<Runtime>().weapon_shop_click(ticket,shop,icon,true,state.displayed,state.catalog.as_ref().unwrap());
            match result {
                Ok(click)=>{
                    if std::env::var("GIANTS_MISSION_SHOP_PROBE").as_deref() == Ok("1") && icon == probe_icon() && click.granted {
                        state.probe_complete = true;
                        println!("mission_shop_pointer_probe_completed ticket={ticket} actual_click=true granted=true os_input=false");
                    }
                    state.notice=if click.granted {"Inventory updated."}else{"No inventory change (stock, capacity or ammunition limit)."}.into();
                    if let Some(sound)=click.sound {
                        world.write_message(crate::mission_audio::Request{ticket,event:crate::mission_audio::Event::Shop(sound)});
                    }
                    println!("mission_shop_click ticket={ticket} shop={shop:?} icon={icon} granted={} effective={} sound={:?}",click.granted,click.effective_icon,click.sound);
                    match world.resource::<Runtime>().weapon_shop_items(ticket) {
                        Ok((slots,counts))=>println!("mission_shop_items ticket={ticket} slots={slots:?} grenade_mine_flare={counts:?}"),
                        Err(error)=>error!("mission_shop_items_absent ticket={ticket} error={error}"),
                    }
                }
                Err(error)=> {state.notice=error.clone();error!("mission_shop_click_refused ticket={ticket} error={error}");}
            }
            let notice=state.view.as_ref().unwrap().notice;
            world.get_mut::<Text>(notice).unwrap().0=state.notice.clone();
        }
    });
}

/// Explicit test input only. Uses the actual laid-out row and ordinary pointer
/// hit testing; it never invokes a transaction or writes inventory itself.
#[allow(clippy::too_many_arguments)]
fn pointer_probe(
    state: Res<State>,
    rows: Query<(&Choice, &ComputedNode, &UiGlobalTransform)>,
    mut windows: Query<&mut Window>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    equipment: Res<crate::mission_equipment::State>,
    mut sent: Local<Option<u64>>,
    mut frames: Local<u32>,
    mut after: Local<u32>,
    mut open_frames: Local<u32>,
) {
    if std::env::var("GIANTS_MISSION_SHOP_PROBE").as_deref() != Ok("1") {
        return;
    }
    *frames = frames.wrapping_add(1);
    let Some(entry) = state.open.as_ref().filter(|_| state.view.is_some()) else {
        *open_frames = 0;
        return;
    };
    *open_frames += 1;
    // Cancel control: close the first overlay with Escape before any click.
    if std::env::var("GIANTS_MISSION_SHOP_CANCEL_PROBE").as_deref() == Ok("1")
        && state.probe_openings == 1
    {
        if *open_frames == 40 {
            keys.press(KeyCode::Escape);
            keys.release(KeyCode::Escape);
            println!("mission_shop_cancel_supplied ticket={}", entry.ticket);
        }
        return;
    }
    if *sent == Some(entry.ticket) {
        mouse.release(MouseButton::Left);
        // Repeated-purchase control: click the bought row again through the
        // same pointer path, then close. The purchase rules decide the result.
        let repeat = std::env::var("GIANTS_MISSION_SHOP_REPEAT_PROBE").as_deref() == Ok("1")
            && state.probe_complete;
        if repeat {
            *after += 1;
            if *after == 90 {
                mouse.press(MouseButton::Left);
                println!(
                    "mission_shop_repeat_click_supplied ticket={} icon={}",
                    entry.ticket,
                    probe_icon()
                );
            } else if *after == 91 {
                mouse.release(MouseButton::Left);
            }
        }
        // Purchase-only control of an item no fire probe selects: leave the
        // overlay shortly after the granted click.
        let purchase_only = std::env::var("GIANTS_MISSION_WEAPON_FIRE_PROBE").as_deref() != Ok("1");
        if purchase_only && state.probe_complete {
            *after += 1;
            if *after == 120 {
                keys.press(KeyCode::Escape);
                keys.release(KeyCode::Escape);
                println!("mission_shop_purchase_only_exit ticket={}", entry.ticket);
            }
            return;
        }
        if state.probe_complete
            && equipment.ready_for_probe(entry.ticket)
            && std::env::var("GIANTS_MISSION_WEAPON_FIRE_PROBE").as_deref() == Ok("1")
            && (!repeat || *after >= 120)
        {
            keys.press(KeyCode::Escape);
            keys.release(KeyCode::Escape);
        }
        return;
    }
    let Some((_, node, transform)) = rows
        .iter()
        .find(|(choice, node, _)| choice.0 == probe_icon() && node.size().min_element() > 0.)
    else {
        // Fixture diagnostic only: the laid-out row has not appeared yet.
        if frames.is_multiple_of(300) {
            let mut icons: Vec<i32> = rows.iter().map(|(choice, _, _)| choice.0).collect();
            icons.sort_unstable();
            eprintln!(
                "mission_shop_pointer_rows ticket={} frames={} rows={} icons={icons:?} probe_icon={}",
                entry.ticket,
                *frames,
                rows.iter().count(),
                probe_icon()
            );
        }
        return;
    };
    let point = transform.affine().translation;
    for mut window in &mut windows {
        window.focused = true;
        let logical = point / window.scale_factor();
        window.set_cursor_position(Some(logical));
    }
    mouse.press(MouseButton::Left);
    *sent = Some(entry.ticket);
    println!(
        "mission_shop_pointer_probe ticket={} icon={} point={point:?} node_size={:?} focus_supplied=true os_input=false",
        entry.ticket,
        probe_icon(),
        node.size()
    );
}
