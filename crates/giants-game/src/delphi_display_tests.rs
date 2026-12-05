use super::*;

fn setup(ticket: u64) -> (Session, Id, Id) {
    let root = std::path::PathBuf::from(
        std::env::var_os("GIANTS_DELPHI_ROOT").expect("GIANTS_DELPHI_ROOT"),
    );
    let r =
        crate::scene_resources::SceneResources::load(&root, "w_Rstory1.bin", "English").unwrap();
    let globals =
        giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
            .unwrap();
    let weapons = giants_formats::weapons::parse_with_profile(
        &std::fs::read(root.join("Bin/weapondefs.bin")).unwrap(),
        giants_formats::weapons::Profile::Debug,
    )
    .unwrap();
    let factory = crate::delphi_special::Factory::load(&r, &globals, &weapons).unwrap();
    let mut session = Session::new(ticket);
    let owner = factory
        .construct(
            &mut session,
            crate::delphi_special::Pose {
                position: [0., 0., 30.],
                angles: [0.; 3],
                scale: 1.,
            },
        )
        .unwrap();
    let group = factory.initialize(&mut session, owner).unwrap();
    (session, owner, group.held)
}

#[test]
#[ignore = "Requires GIANTS_DELPHI_ROOT; real owned alternate resources with supplied camera/channel lifecycle, no display rendering"]
fn source_delphi_display_owns_alternate_snapshot_without_mutating_source() {
    let (session, owner, held) = setup(1921);
    let root = session.get(owner).unwrap();
    let fields = root.construction_fields.as_ref().unwrap().clone();
    let payload = root.seed.storage.data().unwrap().to_vec();
    let main = Arc::clone(session.specification(owner).unwrap());
    let alternate = Arc::clone(
        session
            .state_resources(owner)
            .unwrap()
            .specification(0xfb4)
            .unwrap(),
    );
    assert!(!Arc::ptr_eq(&main, &alternate));
    assert_eq!(alternate.class, 3);
    assert!(alternate.needs.is_empty());
    let channels = std::array::from_fn(|i| std::array::from_fn(|j| (17 + i * 9 + j) as u32));
    let mut state = State::new(channels);
    let mut retained = channels;
    assert!(state.gate(0, Some(owner), owner).is_err());
    for (index, view) in [1, 2, 1, 2].into_iter().enumerate() {
        let frame = index as u64 + 1;
        let modes = crate::camera_mode::State::new(0, view, 0.).unwrap();
        let display = state
            .prepare(
                frame,
                &session,
                PreWorldCamera {
                    modes: &modes,
                    forced: 0,
                    profile: 0,
                    controlled: Some(owner),
                    owner,
                },
            )
            .unwrap();
        assert_eq!(display.owns(&owner), view == 1);
        assert!(!display.owns(&held));
        assert_eq!(state.gate(frame, Some(owner), owner).unwrap(), view == 1);
        assert!(state.gate(frame + 1, Some(owner), owner).is_err());
        let header = state.header().unwrap();
        assert_eq!(header.source, owner);
        assert_eq!(header.fields.channels, retained);
        assert_eq!(header.fields.position, fields.position);
        assert_eq!(header.fields.configuration, fields.configuration);
        assert_eq!(header.fields.object_flags, fields.object_flags);
        assert!(Arc::ptr_eq(&header.specification, &alternate));
        assert_eq!(
            session.get(owner).unwrap().seed.storage.data().unwrap(),
            payload
        );
        assert_eq!(session.get(owner).unwrap().channels, Some(fields.channels));
        assert!(Arc::ptr_eq(session.specification(owner).unwrap(), &main));
        if index == 0 {
            retained = std::array::from_fn(|i| std::array::from_fn(|j| (0x180 + i * 9 + j) as u32));
            state.fields_mut(frame).unwrap().channels = retained;
        } else if view == 2 {
            assert!(state.fields_mut(frame).is_err());
        }
    }
    let modes = crate::camera_mode::State::new(0, 1, 0.).unwrap();
    let invalid = state.prepare(
        5,
        &session,
        PreWorldCamera {
            modes: &modes,
            forced: 0,
            profile: 0,
            controlled: Some(owner),
            owner: held,
        },
    );
    assert!(invalid.is_err());
    assert!(state.failure().is_some());
    assert!(state.gate(5, Some(owner), owner).is_err());
    assert!(!state.display(Some(owner)).active);
    assert_eq!(state.header().unwrap().source, owner);
}
