use super::*;

struct Unreached;
impl crate::primary_enemy_fire::Dependencies<Effect> for Unreached {
    fn prepare_effect(
        &mut self,
        _: &mut Session,
        _: crate::enemy_projectile::EffectRequest<'_>,
        _: &mut Random,
    ) -> Result<crate::enemy_projectile::EffectOutcome, String> {
        panic!("a cold/foreign source must not reach effect creation")
    }
    fn positional_sound(
        &mut self,
        _: &mut Session,
        _: u32,
        _: [f32; 3],
    ) -> Result<crate::enemy_projectile::SoundOutcome, String> {
        panic!("a cold/foreign source must not reach audio")
    }
}

#[test]
#[ignore = "requires GIANTS_BUILDING_ROOT; actual declared Story1 guard, rejection before owned secondary, no live firing/GPU acceptance"]
fn installed_guard_secondary_refuses_cold_and_foreign_sources_before_creation() {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_BUILDING_ROOT").unwrap());
    let menu = crate::mission_selection::MissionMenu::parse(
        &std::fs::read(root.join("Bin/w_Story1.bin")).unwrap(),
        0,
        true,
    )
    .unwrap();
    let packet =
        crate::mission_loading::prepare(&root, menu.request("Story1", 0).unwrap()).unwrap();
    let plan = packet.instance_plan(&root, "English").unwrap();
    let mut session = Session::new(10201);
    let _report = crate::declared_residents::construct_acquired(&plan, &mut session);
    let owner = session
        .list(1)
        .into_iter()
        .find(|&id| {
            session.get(id).is_some_and(|a| {
                a.class == 73
                    && a.construction_fields
                        .as_ref()
                        .is_some_and(|f| f.action == 2)
            })
        })
        .unwrap();
    let channels = session.get(owner).unwrap().channels.unwrap();
    let state = crate::state23_animation::State {
        class: 73,
        mode: 86,
        timer: 0.,
        counter: 0,
        forward_speed: 0.,
        channels,
    };
    let before = session.counts();
    let mut factory = crate::primary_enemy_fire::Factory::new(plan.resources());
    let mut random = Random(102);
    let mut services = Unreached;
    for id in [
        owner,
        Id {
            ticket: 10202,
            serial: owner.serial,
        },
    ] {
        assert!(
            session
                .current_guard_secondary_reference_point(id, 0)
                .is_err()
        );
        let mut bridge = crate::primary_enemy_fire::Bridge::new(
            &mut session,
            &mut factory,
            id,
            crate::primary_enemy_fire::Scope::OwnedGuardSecondary,
            &mut services,
        );
        assert!(
            bridge
                .fire_guard_secondary(&state, [0.; 3], 0., &mut random)
                .is_err()
        );
        assert!(bridge.attempt().is_none());
    }
    assert_eq!(session.counts(), before);
    assert_eq!(factory.cached_classes(), 0);
    assert_eq!(random.0, 102);
    assert!(session.state23_combat(owner).is_none());
}
