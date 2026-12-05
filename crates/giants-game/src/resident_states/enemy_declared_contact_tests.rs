use crate::enemy_projectile::{DeclaredImpact, DeclaredImpactServices, DeclaredTarget, FlightOutcome, ObjectContactOutcome, Phase};
// Supplied query/house service boundaries, not runtime/world availability.
struct Services {
    fields: crate::actor_fields::Fields,
    calls: Vec<&'static str>,
    suppressed: bool,
    fail: Option<&'static str>,
    consumed: f32,
}
impl DeclaredImpactServices for Services {
    fn target(&mut self, key: crate::static_geometry::SourceKey) -> Result<DeclaredTarget, String> {
        assert_eq!(key, (false, 69));
        Ok(DeclaredTarget { fields: self.fields.clone(), health: (self.fields.configuration[20] == 61).then_some(crate::building_damage::House { damage: self.consumed, limit: 330. }) })
    }
    fn world_suppressed(&mut self, _: &Session) -> Result<bool, String> {
        self.calls.push("world"); Ok(self.suppressed)
    }
    fn hurt(&mut self, session: &mut Session, request: DeclaredImpact, random: &mut crate::audio_parameters::Random) -> Result<(), String> {
        self.calls.push("hurt");
        assert_eq!(request.point, [3., 4., 5.]); assert_eq!(request.tag, 0x1234);
        assert_eq!(session.get(request.source).unwrap().construction_fields.as_ref().unwrap().object_flags & 0x8000, 0);
        if self.fields.configuration[20] != 0 { self.consumed += request.amount; random.next_15(); }
        if self.fail == Some("hurt") { Err("reached house service failure".into()) } else { Ok(()) }
    }
    fn terminal(&mut self, session: &Session, request: DeclaredImpact) -> Result<(), String> {
        self.calls.push("terminal");
        assert_eq!(session.enemy_projectile(request.source).unwrap().phase, Phase::ObjectImpactServices);
        if self.fail == Some("terminal") { Err("reached terminal failure".into()) } else { Ok(()) }
    }
}
fn fixture(class: i32) -> (Session, Id, Services) {
    let mut session = Session::new(1939);
    let shot = expiry_fixture(&mut session, class);
    let actor = session.residents.get_mut(&shot.serial).unwrap();
    let fields = actor.construction_fields.as_mut().unwrap();
    fields.configuration[12] = if class == 90 { 10f32 } else { 20f32 }.to_bits();
    let mut house = fields.clone(); house.class = 545; house.configuration[20] = 61;
    house.object_flags = 0; house.response_flags = 0;
    actor.enemy_projectile.as_mut().unwrap().pending_flight = Some(FlightOutcome::DeclaredContact { target: (false,69), point: [3.,4.,5.], tag: 0x1234 });
    (session, shot, Services { fields: house, calls: vec![], suppressed: false, fail: None, consumed: 0. })
}
#[test]
fn declared_house_contact_preserves_native_guards_amount_and_retirement_kind() {
    for class in [90,232] {
        for mode in 0..4 {
            let (mut session, shot, mut services) = fixture(class);
            services.suppressed = mode == 1;
            if mode == 2 { services.fields.configuration[15] |= 0x4000000; }
            if mode == 3 { services.fields.configuration[14] |= 0x4000000; }
            let payload = session.get(shot).unwrap().seed.storage.data().unwrap().to_vec();
            let mut rng = crate::audio_parameters::Random(17);
            let outcome = session.complete_enemy_projectile_declared_contact(shot, &mut rng, &mut services).unwrap();
            assert_eq!(outcome == ObjectContactOutcome::Marked, mode == 0);
            assert_eq!(services.consumed, if mode == 0 { if class == 90 {10.}else{20.} } else {0.});
            assert_eq!(services.calls, match mode {0=>vec!["world","hurt","terminal"],3=>vec!["world","terminal"],_=>vec!["world"]});
            assert_eq!(session.get(shot).unwrap().seed.storage.data().unwrap(),payload);
            assert_eq!(rng.0 == 17,mode != 0);
            assert!(session.enemy_projectile(shot).unwrap().pending_flight.is_none());
            assert!(session.complete_enemy_projectile_declared_contact(shot,&mut rng,&mut services).is_err());
            let mut retirement = RetirementMock::default();
            assert!(session.cleanup_enemy_projectile(shot,&mut retirement).is_err());
            if mode == 0 {
                session.cleanup_enemy_projectile_object_contact(shot,&mut retirement).unwrap();
                assert!(session.get(shot).is_none()); assert_eq!(retirement.calls,1);
            } else { assert!(session.cleanup_enemy_projectile_object_contact(shot,&mut retirement).is_err()); }
        }
    }
}
#[test]
fn declared_house_failure_retains_consumed_prefix_and_cannot_replay() {
    for failure in ["hurt","terminal"] {
        let (mut session,shot,mut services) = fixture(232);
        services.fail = Some(failure); let mut rng = crate::audio_parameters::Random(17);
        assert!(session.complete_enemy_projectile_declared_contact(shot,&mut rng,&mut services).is_err());
        assert_eq!(services.consumed,20.); assert_ne!(rng.0,17);
        let actor = session.get(shot).unwrap();
        assert_eq!(actor.construction_fields.as_ref().unwrap().object_flags & 0x8000 != 0,failure=="terminal");
        let meta = session.enemy_projectile(shot).unwrap();
        assert_eq!(meta.phase,Phase::Failed); assert!(meta.pending_flight.is_some()); assert!(meta.object_impact.is_none());
        let calls = services.calls.len();
        assert!(session.complete_enemy_projectile_declared_contact(shot,&mut rng,&mut services).is_err());
        assert_eq!(services.calls.len(),calls);
    }
}

#[test]
fn actual_state0_descriptor_needs_no_health_or_rng_but_retires_the_shot() {
    for class in [90, 232] {
        let (mut session, shot, mut services) = fixture(class);
        services.fields.configuration[20] = 0;
        // Configured health is not a mutable health owner or a shot callback.
        services.fields.configuration[12] = 1000f32.to_bits();
        let mut rng = crate::audio_parameters::Random(17);
        let target = services.target((false, 69)).unwrap();
        assert!(target.health.is_none()); assert!(target.terminal_no_effect().unwrap());
        assert_eq!(session.complete_enemy_projectile_declared_contact(shot, &mut rng, &mut services).unwrap(), ObjectContactOutcome::Marked);
        assert_eq!(services.consumed, 0.); assert_eq!(rng.0, 17);
        let mut release = RetirementMock::default();
        session.cleanup_enemy_projectile_object_contact(shot, &mut release).unwrap();
        assert_eq!(release.calls, 1);
        services.fields.response_flags = 2;
        assert!(services.target((false, 69)).unwrap().terminal_no_effect().is_err());
    }
}
