use super::Loaded;
#[test]
#[ignore = "requires GIANTS_KABUTO_ROOT; actual parsed records, supplied counter preservation; no objective credit or gameplay"]
fn installed_parsed_counter_keeps_identity_and_separates_predicate_support() {
    let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
    for world in ["Story1", "Kstory1"] {
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(format!("w_{world}.bin"))).unwrap(),
            0,
            true,
        )
        .unwrap();
        let mut packet =
            crate::mission_loading::prepare(&root, menu.request(world, 0).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let mut loaded = Loaded::from_parsed(&packet).unwrap();
        let record = &packet.world.as_ref().unwrap().scenarios[packet.scenario_index.unwrap()];
        assert_eq!(loaded.required, record.parameter as i32);
        assert_eq!(loaded.counter, 0);
        assert!(loaded.matches(&packet).unwrap());
        let request = packet.request.clone();
        packet.request.world.push('x');
        assert!(!loaded.matches(&packet).unwrap());
        packet.request = request;
        // A supplied post-parse write is retained through metadata reads;
        // matching a request must never silently perform parse/reset again.
        loaded.counter = 7;
        assert!(loaded.matches(&packet).unwrap());
        assert_eq!(loaded.counter, 7);
        if world == "Kstory1" {
            assert!(crate::mission_objectives::Program::prepare(&packet, &plan).is_err());
        } else {
            assert!(crate::mission_objectives::Program::prepare(&packet, &plan).is_ok());
        }
        packet.mission = None;
        assert!(Loaded::from_parsed(&packet).is_err());
    }
}
