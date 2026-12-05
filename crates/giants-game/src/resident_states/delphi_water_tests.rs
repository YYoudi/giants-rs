use super::*;

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT/EXECUTABLE; supplied falling pose/flat ground and request sinks, no world FX tick/GPU/device claim"]
fn source_delphi_splash_failure_keeps_context_random_prefix_and_refuses_replay() {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_DELPHI_ROOT").unwrap());
    let executable =
        std::path::PathBuf::from(std::env::var_os("GIANTS_DELPHI_EXECUTABLE").unwrap());
    let source =
        crate::scene_resources::SceneResources::load(&root, "w_Rstory1.bin", "English").unwrap();
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let weapons = giants_formats::weapons::parse_with_profile(
        &std::fs::read(root.join("Bin/weapondefs.bin")).unwrap(),
        giants_formats::weapons::Profile::Debug,
    )
    .unwrap();
    let factory = crate::delphi_special::Factory::load(&source, &globals, &weapons).unwrap();
    struct Requests {
        fail_effect: bool,
        effects: u32,
        sounds: u32,
        context: Option<crate::attached_effect_context::Id>,
    }
    impl crate::delphi_water::SplashWorld for Requests {
        fn register(
            &mut self,
            _: &mut Session,
            contexts: &mut crate::attached_effect_context::Pool<Id>,
            random: &mut crate::audio_parameters::Random,
            request: crate::delphi_water::Splash,
        ) -> Result<(), String> {
            self.effects += 1;
            if self.fail_effect {
                return Err("declared effect refusal".into());
            }
            let (creation, _) = contexts.prepare_positional(
                crate::delphi_water::Splash::EFFECT,
                request.position,
                crate::effect_initialization::Selection {
                    active_objects: 22,
                    quality: 1.,
                    lite_distance: 10000.,
                    camera: [0.; 3],
                    recipient_position: request.position,
                },
                random,
            )?;
            let crate::attached_effect_context::Creation::Prepared(id) = creation else {
                return Err("source context absent".into());
            };
            self.context = Some(id);
            Ok(())
        }
        fn sound(&mut self, _: Id, cue: u32) -> Result<(), String> {
            assert_eq!(cue, 0x6df); // Native source-program pass then one selection draw, seed1.
            self.sounds += 1;
            Err("declared sound refusal".into())
        }
    }
    for (ticket, fail_effect) in [(1291, true), (1292, false)] {
        let mut session = Session::new(ticket);
        let owner = factory
            .construct_player_fields(
                &mut session,
                crate::delphi_player::ColdFrame {
                    position: [0., 0., 30.],
                    current: [0., 0., 30.],
                    previous: [0., 0., 30.],
                    angles: [0.; 3],
                },
                crate::animation_channels::Blending::Disabled,
            )
            .unwrap()
            .owner;
        session.initialize_delphi_physics(owner, &globals).unwrap();
        let materials = std::sync::Arc::new(
            crate::mecc_contact_materials::Catalog::from_prepared(&[], Default::default()).unwrap(),
        );
        let resources = crate::delphi_physical::Resources::load_locomotion(
            &source,
            session.specification(owner).unwrap().clone(),
            materials,
            &executable,
        )
        .unwrap()
        .with_swimming(
            crate::delphi_animation_definitions::Definitions::read(&executable)
                .unwrap()
                .sword_swimming()
                .unwrap(),
        )
        .unwrap()
        .with_water_requests()
        .unwrap();
        session.prepare_delphi_physical(owner, resources).unwrap();
        let mut contexts =
            crate::attached_effect_context::Pool::from_active_resources(ticket, &source);
        let mut random = crate::audio_parameters::Random(1);
        let mut stamp = crate::animation_epoch::Stamp::default();
        let mut requests = Requests {
            fail_effect,
            effects: 0,
            sounds: 0,
            context: None,
        };
        let mut stop_requests = vec![];
        let mut refused = None;
        for number in 1..=128 {
            let result = session.advance_delphi_water(
                owner,
                crate::delphi_physical::Environment {
                    number,
                    actor_key: 1,
                    globals: &globals,
                    global_seconds: 1. / 60.,
                    areas: &[],
                    commands: [0; 8],
                    launch_blocked: false,
                    objects: &[],
                },
                None,
                crate::delphi_water::Context {
                    controls: None,
                    reset: crate::delphi_dry_reset::Context {
                        view_mode: None,
                        stop_sound: &mut |cue| {
                            stop_requests.push(cue);
                            Ok(())
                        },
                    },
                    splash: &mut requests,
                },
                |_| {
                    Ok(crate::physical_ground::Ground {
                        plane: [0., 0., 1., 80.],
                        height: -80.,
                        key: [12, 0],
                    })
                },
                &mut crate::actor_animation_phase::Services {
                    contexts: &mut contexts,
                    random: &mut random,
                    stamp: &mut stamp,
                    blending: crate::animation_channels::Blending::Disabled,
                },
            );
            if let Err(error) = result {
                if refused.is_some() {
                    assert!(error.contains("failed or is not contiguous"), "{error}");
                    break;
                }
                assert!(
                    error.contains(if fail_effect {
                        "declared effect refusal"
                    } else {
                        "declared sound refusal"
                    }),
                    "{error}"
                );
                refused = Some(number);
            }
        }
        assert!(refused.is_some());
        assert_eq!(
            (requests.effects, requests.sounds),
            (1, u32::from(!fail_effect))
        );
        assert_eq!(random.0, if fail_effect { 1 } else { 0x3d6c1037 });
        if let Some(id) = requests.context {
            assert_eq!(contexts.get(id).unwrap().position(), Some([0.; 3]));
        }
        let failed = session.delphi_physical(owner).unwrap();
        assert!(failed.failure.is_some());
        assert_eq!(failed.number, refused.unwrap() - 1);
        session.clear();
        assert_eq!(session.counts().residents, 0);
    }
}
