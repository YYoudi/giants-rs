use super::*;

struct Control {
    words: Vec<u32>,
    trace: Vec<u32>,
    draws: usize,
    fail_birth: bool,
    point_shift: f32,
    shift_per_birth: f32,
}
impl World<u32, u32> for Control {
    fn state(&mut self, actor: u32) -> Result<u32, String> {
        Ok(self.words[if actor == 1 { 2 } else { 3 }])
    }
    fn parent(&mut self, _: u32) -> Result<Option<u32>, String> {
        Ok((self.words[3] != 0).then_some(3))
    }
    fn class(&mut self, _: u32) -> Result<i32, String> {
        Ok(self.words[4] as i32)
    }
    fn size(&mut self, _: u32) -> Result<f32, String> {
        Ok(f32::from_bits(self.words[5]))
    }
    fn notice(&mut self, notice: Notice) -> Result<(), String> {
        self.trace.extend([
            1,
            match notice {
                Notice::TooSmall => 1,
                Notice::ProtectedClass => 2,
            },
        ]);
        Ok(())
    }
    fn notification_eligible(&mut self, _: u32) -> Result<bool, String> {
        Ok(false)
    }
    fn notify(&mut self, _: u32, _: Input<u32, u32>) -> Result<(), String> {
        panic!("offline native control")
    }
    fn impact_factor(&mut self, _: u32) -> Result<f32, String> {
        Ok(f32::from_bits(self.words[7]))
    }
    fn point(&mut self, _: u32) -> Result<[f32; 3], String> {
        Ok(std::array::from_fn(|i| {
            f32::from_bits(self.words[9 + i]) + self.point_shift
        }))
    }
    fn jitter(&mut self) -> Result<f64, String> {
        let word = self.words[12 + self.draws];
        self.draws += 1;
        self.trace.extend([2, word]);
        Ok(f64::from(f32::from_bits(word)))
    }
    fn impact(&mut self, point: [f32; 3], factor: f32) -> Result<(), String> {
        self.trace.extend([
            3,
            point[0].to_bits(),
            point[1].to_bits(),
            point[2].to_bits(),
            factor.to_bits(),
        ]);
        self.point_shift += self.shift_per_birth;
        if self.fail_birth {
            Err("birth unavailable after retained prefix".into())
        } else {
            Ok(())
        }
    }
    fn material_lookup(&mut self, _: u32, point: u32) -> Result<(), String> {
        self.trace.extend([4, point, 3, 0, 6]);
        Ok(())
    }
    fn authoritative(&mut self, actor: u32) -> Result<bool, String> {
        assert_eq!(actor, 1);
        Ok(true)
    }
    fn action(&mut self, action: Action<u32, u32>) -> Result<(), String> {
        self.trace.extend([
            5,
            action.kind,
            action.amount.to_bits(),
            action.target,
            action.source,
            action.point.unwrap_or(0),
            0,
        ]);
        Ok(())
    }
}
fn input(w: &[u32]) -> Input<u32, u32> {
    Input {
        source: 1,
        target: (w[0] != 0).then_some(2),
        point: (w[1] != 0).then_some(4),
        origin: 5,
        amount: f32::from_bits(w[6]),
        flags: w[8],
    }
}
#[test]
#[ignore = "Requires GIANTS_KABUTO_HIT_CONTROL; complete original offline helper with supplied downstream entry observers, not gameplay"]
fn installed_hit_helper_matches_original() {
    let text =
        std::fs::read_to_string(std::env::var_os("GIANTS_KABUTO_HIT_CONTROL").unwrap()).unwrap();
    let mut lines = text.lines();
    assert_eq!(
        lines.next().unwrap(),
        "690bad39847b0f578163e547e6a6de10ffe9213635a069bd1ce96a75dfd39ead"
    );
    let mut count = 0;
    for (number, line) in lines.enumerate() {
        let words: Vec<_> = line
            .split_whitespace()
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        let mut world = Control {
            words: words[..21].to_vec(),
            trace: vec![],
            draws: 0,
            fail_birth: false,
            point_shift: 0.,
            shift_per_birth: 0.,
        };
        apply(input(&world.words), &mut world).unwrap();
        assert_eq!(world.trace, &words[21..], "original helper case {number}");
        count += 1;
    }
    assert_eq!(count, 140);
}
#[test]
fn interrupted_birth_keeps_draws_and_never_dispatches_or_looks_up_material() {
    let mut words = vec![0; 21];
    words[0] = 1;
    words[1] = 1;
    words[2] = 1;
    words[4] = 73;
    words[6] = 25f32.to_bits();
    words[7] = 1f32.to_bits();
    let mut world = Control {
        words,
        trace: vec![],
        draws: 0,
        fail_birth: true,
        point_shift: 0.,
        shift_per_birth: 0.,
    };
    assert_eq!(
        apply(input(&world.words), &mut world),
        Err("birth unavailable after retained prefix".into())
    );
    assert_eq!(world.draws, 3);
    assert_eq!(world.trace.len(), 11);
    assert_eq!(world.trace[6], 3);
}
#[test]
fn each_birth_reloads_its_current_point_before_new_draws() {
    let mut words = vec![0; 21];
    words[0] = 1;
    words[1] = 1;
    words[2] = 1;
    words[4] = 73;
    words[6] = 25f32.to_bits();
    words[7] = 1f32.to_bits();
    let mut world = Control {
        words,
        trace: vec![],
        draws: 0,
        fail_birth: false,
        point_shift: 0.,
        shift_per_birth: 1.,
    };
    assert_eq!(
        apply(input(&world.words), &mut world),
        Ok(Outcome::Dispatched)
    );
    assert_eq!(world.draws, 9);
    for (index, at) in [7, 18, 29].into_iter().enumerate() {
        assert_eq!(&world.trace[at..at + 3], &[(index as f32).to_bits(); 3]);
    }
}
