//! One process-owned gate for the actual host frontend camera. This does not
//! reconstruct the original nested menu callbacks, cinematic dialogs or ABI.
use super::Runtime;
use bevy::prelude::*;
use giants_game::dialog_stack;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Frontend,
}
pub(crate) struct Dialogs {
    stack: dialog_stack::State<Owner>,
    visible: Option<bool>,
    failure: Option<String>,
}
impl Dialogs {
    pub(crate) fn begin() -> Self {
        Self {
            stack: dialog_stack::State::start_process(),
            visible: None,
            failure: None,
        }
    }
    pub(crate) fn level(&self) -> Result<i32, String> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.visible.is_none() {
            return Err("frontend dialog has no observed UI owner".into());
        }
        self.stack.level()
    }
    fn set_frontend(&mut self, visible: bool, consumers: &mut Consumers<'_>) -> Result<(), String> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        self.stack.level()?;
        if self.visible == Some(visible) {
            return Ok(());
        }
        if visible {
            self.stack.push(Owner::Frontend, 0, consumers)?;
        } else if self.visible == Some(true) {
            self.stack.pop(Owner::Frontend, consumers)?;
        }
        self.visible = Some(visible);
        self.level().map(|_| ())
    }
}
impl giants_game::delphi_camera::DialogLevel for Dialogs {
    fn level(&self) -> Result<i32, String> {
        Dialogs::level(self)
    }
}
struct Consumers<'a> {
    clock: Option<&'a mut crate::process_clock::Clock>,
    input: Option<&'a mut giants_game::input_context::Process>,
}
impl dialog_stack::World for Consumers<'_> {
    fn warning(&mut self, warning: dialog_stack::Warning) -> Result<(), String> {
        Err(format!(
            "frontend dialog invariant requires unbound warning consumer: {warning:?}"
        ))
    }
    fn reset_clock(&mut self) -> Result<(), String> {
        self.clock
            .as_mut()
            .ok_or("dialog reset requires actual process clock")?
            .reset()
    }
    fn publish_context(&mut self, context: u32) -> Result<(), String> {
        self.input
            .as_mut()
            .ok_or("dialog context requires actual launch input owner")?
            .publish(context);
        Ok(())
    }
}
pub(super) fn sync(
    cameras: Query<&Camera, With<crate::frontend_scene::FrontendCamera>>,
    mut runtime: ResMut<Runtime>,
    mut reported: Local<bool>,
) {
    let mut cameras = cameras.iter();
    let Some(camera) = cameras.next() else {
        if let Some(dialogs) = runtime.dialogs.as_mut()
            && dialogs.visible.is_some()
        {
            dialogs
                .failure
                .get_or_insert_with(|| "observed frontend camera owner retired".into());
            if !*reported {
                error!("frontend_dialog_refused observed frontend camera owner retired");
                *reported = true;
            }
        }
        return;
    };
    if cameras.next().is_some() {
        if let Some(dialogs) = runtime.dialogs.as_mut() {
            dialogs.failure = Some("frontend camera owner ambiguous".into());
        }
        if !*reported {
            error!("frontend_dialog_refused multiple frontend camera owners");
            *reported = true;
        }
        return;
    }
    let Runtime {
        dialogs,
        clock,
        input_context,
        ..
    } = &mut *runtime;
    let previous = dialogs.as_ref().and_then(|dialogs| dialogs.visible);
    let result = dialogs
        .as_mut()
        .ok_or_else(|| "actual launch dialog owner absent".to_owned())
        .and_then(|dialogs| {
            dialogs.set_frontend(
                camera.is_active,
                &mut Consumers {
                    clock: clock.as_mut(),
                    input: input_context.as_mut(),
                },
            )
        });
    if result.is_ok() && previous != Some(camera.is_active) {
        let stamp = clock.as_ref().and_then(|clock| clock.current().ok());
        println!(
            "frontend_dialog_transition visible={} level={:?} clock_source={:?} clock_frame={:?} clock_revision={:?} context={:?}",
            camera.is_active,
            dialogs.as_ref().and_then(|dialogs| dialogs.level().ok()),
            stamp.map(|s| s.source),
            stamp.map(|s| s.frame),
            stamp.map(|s| s.revision),
            input_context.as_ref().map(|input| input.context())
        );
    }
    if let Err(error) = result
        && !*reported
    {
        error!("frontend_dialog_refused error={error}");
        *reported = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_or_ambiguous_frontend_cannot_be_read_as_an_empty_dialog_gate() {
        let mut configuration = crate::startup_configuration::Configuration::begin();
        let mut app = App::new();
        app.insert_resource(Runtime {
            dialogs: configuration.take_dialogs(),
            ..Default::default()
        })
        .add_systems(Update, sync);
        app.update();
        assert!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .is_err()
        );
        let camera = app
            .world_mut()
            .spawn((Camera::default(), crate::frontend_scene::FrontendCamera))
            .id();
        app.update();
        assert_eq!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .unwrap(),
            0
        );
        app.world_mut()
            .spawn((Camera::default(), crate::frontend_scene::FrontendCamera));
        app.update();
        assert!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .is_err()
        );
        app.world_mut().despawn(camera);
        app.update();
        assert!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .is_err()
        );
    }
    #[test]
    fn retired_observed_frontend_cannot_leave_a_stale_base_gate_or_heal_on_replacement() {
        let mut configuration = crate::startup_configuration::Configuration::begin();
        let mut app = App::new();
        app.insert_resource(Runtime {
            dialogs: configuration.take_dialogs(),
            ..Default::default()
        })
        .add_systems(Update, sync);
        let camera = app
            .world_mut()
            .spawn((
                Camera {
                    is_active: false,
                    ..Default::default()
                },
                crate::frontend_scene::FrontendCamera,
            ))
            .id();
        app.update();
        assert_eq!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .unwrap(),
            -1
        );
        app.world_mut().despawn(camera);
        app.update();
        assert!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .unwrap_err()
                .contains("retired")
        );
        app.world_mut().spawn((
            Camera {
                is_active: false,
                ..Default::default()
            },
            crate::frontend_scene::FrontendCamera,
        ));
        app.update();
        assert!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .is_err()
        );
    }
    #[test]
    fn actual_frontend_camera_transitions_reset_the_same_clock_and_character_owner() {
        let mut configuration = crate::startup_configuration::Configuration::begin();
        let mut app = App::new();
        app.insert_resource(Runtime {
            clock: configuration.take_clock(),
            dialogs: configuration.take_dialogs(),
            input_context: configuration.take_input_context(),
            ..Default::default()
        })
        .add_systems(Update, (crate::process_clock::update, sync).chain());
        let camera = app
            .world_mut()
            .spawn((Camera::default(), crate::frontend_scene::FrontendCamera))
            .id();
        app.update();
        {
            let mut runtime = app.world_mut().resource_mut::<Runtime>();
            assert_eq!(runtime.dialogs.as_ref().unwrap().level().unwrap(), 0);
            runtime.input_context.as_mut().unwrap().append(65);
        }
        app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = false;
        app.update();
        let after = app.world().resource::<Runtime>().clock_stamp().unwrap();
        {
            let runtime = app.world().resource::<Runtime>();
            assert_eq!(runtime.dialogs.as_ref().unwrap().level().unwrap(), -1);
            assert_eq!(
                runtime
                    .input_context
                    .as_ref()
                    .unwrap()
                    .snapshot()
                    .unwrap()
                    .count,
                0
            );
            assert_eq!(after.state.seconds, 0.025);
            assert_eq!(after.state.warmup, 0);
        }
        app.update();
        assert_eq!(
            app.world()
                .resource::<Runtime>()
                .clock_stamp()
                .unwrap()
                .revision,
            after.revision + 1
        );
        app.world_mut()
            .resource_scope(|world, mut runtime: Mut<Runtime>| {
                let mut queue = bevy::ecs::world::CommandQueue::default();
                super::super::clear(&mut runtime, &mut Commands::new(&mut queue, world));
                queue.apply(world);
            });
        app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = true;
        app.update();
        assert_eq!(
            app.world()
                .resource::<Runtime>()
                .dialogs
                .as_ref()
                .unwrap()
                .level()
                .unwrap(),
            0
        );
        assert_eq!(
            app.world()
                .resource::<Runtime>()
                .clock_stamp()
                .unwrap()
                .source,
            after.source
        );
    }
    #[test]
    fn missing_context_after_clock_reset_keeps_real_prefix_and_prevents_replay() {
        let mut dialogs = Dialogs::begin();
        let mut clock = crate::process_clock::Clock::begin();
        clock.sample().unwrap();
        dialogs
            .set_frontend(
                true,
                &mut Consumers {
                    clock: Some(&mut clock),
                    input: None,
                },
            )
            .unwrap();
        let before = clock.current().unwrap();
        assert!(
            dialogs
                .set_frontend(
                    false,
                    &mut Consumers {
                        clock: Some(&mut clock),
                        input: None
                    }
                )
                .is_err()
        );
        let after = clock.current().unwrap();
        assert_eq!(after.revision, before.revision + 1);
        assert_eq!(after.state.seconds, 0.025);
        assert_eq!(dialogs.stack.prefix().level, -1);
        assert!(dialogs.level().is_err());
        let mut input = giants_game::input_context::Process::start_process();
        assert!(
            dialogs
                .set_frontend(
                    false,
                    &mut Consumers {
                        clock: Some(&mut clock),
                        input: Some(&mut input)
                    }
                )
                .is_err()
        );
        assert_eq!(clock.current().unwrap().revision, after.revision);
    }
}
