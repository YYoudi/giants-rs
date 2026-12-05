// Explicit test services; none acknowledge a runtime hold or audio backend.
#[derive(Default)]
struct GrabControls {
    found: bool,
    class: i32,
    fail_query: bool,
    fail_bind: bool,
    events: Vec<&'static str>,
}
impl Services<u32, u32> for GrabControls {
    fn grab_target(&mut self, state: &mut State<u32, u32>) -> Result<Option<(u32, i32)>, String> {
        self.events.push("query");
        if self.fail_query {
            state.entry.control |= 0x10;
            return Err("supplied contact failure after control prefix".into());
        }
        Ok(self.found.then_some((42, self.class)))
    }
    fn grab_position_sound(&mut self, state: &State<u32, u32>, _: &mut Random) -> Result<(), String> {
        assert_eq!(state.entry.mode, 69);
        self.events.push("position_sound");
        Ok(())
    }
    fn grab_bind(&mut self, state: &State<u32, u32>, target: u32) -> Result<(), String> {
        assert_eq!((state.entry.mode, target), (70, 42));
        self.events.push("bind");
        if self.fail_bind { Err("supplied unavailable held-player consumer".into()) } else { Ok(()) }
    }
    fn owner_sound(&mut self, _: &State<u32, u32>, cue: u32, _: &mut Random)
        -> Result<SoundOutcome, String>
    {
        assert_eq!(cue, 1248);
        self.events.push("owner_sound");
        Ok(SoundOutcome::Submitted)
    }
    fn remove_effect(&mut self, _: &State<u32, u32>, _: u32, _: &mut Random) -> Result<(), String> {
        Err("unexpected grab effect retirement".into())
    }
}
fn grab_state(slot: u32, seconds: f32) -> State<u32, u32> {
    let mut s = close_state();
    s.entry.mode = 69;
    s.primary[0] = slot;
    s.primary[1] = seconds.to_bits();
    s
}
#[test]
fn grab_keeps_late_failure_prefixes_without_replaying_or_coercing_to_melee() {
    let peers = [candidate()];
    let frame = Frame::new(&peers, &[42]).unwrap();
    for query_failure in [true, false] {
        let mut machine = Machine::new(grab_state(51, 1.));
        let mut controls = GrabControls {
            found: true, class: 2, fail_query: query_failure, fail_bind: !query_failure,
            ..Default::default()
        };
        let mut random = Random(87);
        let input = FrameInput { context: context(), frame: &frame, range: 500. };
        assert!(machine.advance_variant_grab(input, &mut random, &mut controls).is_err());
        assert_eq!(machine.state().entry.mode, if query_failure { 69 } else { 70 });
        assert_eq!(machine.state().entry.control & 0x10 != 0, query_failure);
        let recorded = controls.events.clone();
        assert!(machine.advance_variant_grab(input, &mut random, &mut controls).is_err());
        assert_eq!(controls.events, recorded);
        assert_eq!(random.0, 87);
        assert!(!machine.awaiting_motion());
    }
}
#[test]
#[ignore = "Requires GIANTS_RIPPER_GRAB_PRIMARY_ROWS; whole original primary with supplied target-control/contact/audio boundaries, not ordinary hold availability"]
fn native_variant_grab_primary_matches_gate_and_binding_order() {
    let text = std::fs::read_to_string(std::env::var_os("GIANTS_RIPPER_GRAB_PRIMARY_ROWS").unwrap()).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next().unwrap(), "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead");
    let mut count = 0;
    for line in lines {
        let w: Vec<u32> = line.split_whitespace().map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
        assert_eq!(w.len(), 8);
        let mut peer = candidate();
        if w[3] != 0 { peer.control |= 0x0200_0000; }
        let peers = [peer];
        let frame = Frame::new(&peers, &[42]).unwrap();
        let mut machine = Machine::new(grab_state(w[0], f32::from_bits(w[1])));
        let mut controls = GrabControls { found: w[2] != 0, class: 2, ..Default::default() };
        let mut random = Random(87);
        machine.advance_variant_grab(FrameInput { context: context(), frame: &frame, range: 500. }, &mut random, &mut controls).unwrap();
        assert_eq!(machine.state().entry.mode, w[4], "row{count}");
        assert_eq!(controls.events.contains(&"bind"), w[5] != 0);
        if w[5] != 0 {
            assert_eq!(&w[6..], &[4, 0]);
            assert_eq!(controls.events, ["query", "position_sound", "bind"]);
        }
        assert_eq!(random.0, 87);
        assert!(machine.awaiting_motion());
        count += 1;
    }
    assert_eq!(count, 6);
}
