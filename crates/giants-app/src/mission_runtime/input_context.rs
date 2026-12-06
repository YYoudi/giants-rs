//! Actual portable character-message boundary. Held buttons and the frontend's
//! editable text remain their existing owners; no native device equivalence.
use super::Runtime;
use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
};
pub(super) fn install_owner(world: &mut World) -> Result<(), String> {
    if world.resource::<Runtime>().input_context.is_some() {
        return Err("input context already has its launch owner".into());
    }
    let input = world
        .get_resource_mut::<crate::startup_configuration::Configuration>()
        .and_then(|mut configuration| configuration.take_input_context());
    world.resource_mut::<Runtime>().input_context = input;
    Ok(())
}
pub(super) fn collect(mut events: MessageReader<KeyboardInput>, mut runtime: ResMut<Runtime>) {
    for event in events
        .read()
        .filter(|event| event.state == ButtonState::Pressed)
    {
        let Some(input) = runtime.input_context.as_mut() else {
            continue;
        };
        if event.key_code == KeyCode::Backspace {
            input.append(8);
        } else if let Some(text) = &event.text {
            if text.is_ascii() {
                for byte in text.bytes() {
                    input.append(i32::from(byte));
                }
            } else {
                input.require_unbound_text_translation();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(code: KeyCode, text: Option<&str>, state: ButtonState) -> KeyboardInput {
        KeyboardInput {
            key_code: code,
            logical_key: bevy::input::keyboard::Key::Unidentified(
                bevy::input::keyboard::NativeKey::Unidentified,
            ),
            state,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        }
    }
    #[test]
    fn real_message_boundary_keeps_one_launch_owner_and_separate_held_buttons() {
        let mut app = App::new();
        app.init_resource::<Runtime>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(crate::startup_configuration::Configuration::begin())
            .add_message::<KeyboardInput>()
            .add_systems(Update, collect);
        install_owner(app.world_mut()).unwrap();
        assert!(
            app.world_mut()
                .resource_mut::<crate::startup_configuration::Configuration>()
                .take_input_context()
                .is_none()
        );
        assert!(install_owner(app.world_mut()).is_err());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        app.world_mut()
            .write_message(event(KeyCode::KeyA, Some("ab"), ButtonState::Pressed));
        app.world_mut()
            .write_message(event(KeyCode::KeyA, Some("discard"), ButtonState::Released));
        app.world_mut().write_message(event(
            KeyCode::Backspace,
            Some("\u{8}"),
            ButtonState::Pressed,
        ));
        app.update();
        {
            let mut runtime = app.world_mut().resource_mut::<Runtime>();
            let input = runtime.input_context.as_mut().unwrap();
            assert_eq!(input.snapshot().unwrap().count, 3);
            assert_eq!(&input.snapshot().unwrap().characters[..3], b"ab\x08");
            input.publish(7);
            assert_eq!(input.context(), 7);
            assert_eq!(input.snapshot().unwrap().count, 0);
        }
        assert!(
            app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::KeyW)
        );
        app.world_mut()
            .write_message(event(KeyCode::KeyA, Some("\u{e9}"), ButtonState::Pressed));
        app.update();
        assert!(
            app.world()
                .resource::<Runtime>()
                .input_context
                .as_ref()
                .unwrap()
                .snapshot()
                .is_err()
        );
        app.world_mut()
            .resource_scope(|world, mut runtime: Mut<Runtime>| {
                let mut queue = bevy::ecs::world::CommandQueue::default();
                super::super::clear(&mut runtime, &mut Commands::new(&mut queue, world));
                queue.apply(world);
            });
        let mut runtime = app.world_mut().resource_mut::<Runtime>();
        let input = runtime.input_context.as_mut().unwrap();
        assert!(input.snapshot().is_err());
        assert_eq!(input.context(), 7);
        input.publish(0);
        assert_eq!(input.snapshot().unwrap().pending_word, 1);
    }
    #[test]
    fn absent_startup_stays_absent_instead_of_building_a_new_history() {
        let mut app = App::new();
        app.init_resource::<Runtime>()
            .add_message::<KeyboardInput>()
            .add_systems(Update, collect);
        install_owner(app.world_mut()).unwrap();
        app.world_mut()
            .write_message(event(KeyCode::KeyA, Some("a"), ButtonState::Pressed));
        app.update();
        assert!(app.world().resource::<Runtime>().input_context.is_none());
    }
}
