//! Versioned normal-Mecc health/shield arithmetic. Target eligibility, team rules,
//! gyro redirection, voice/knockback and the death callback remain caller work.
//! Prototype PS2 search key `mecc_shot` is an unknown hurt-callback attribution;
//! the separate Rust `mecc_shot` module owns firing, not this recovered identity.
//! See docs/SYMBOL_NAVIGATION.md; prior PC aliases remain valid.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub limit: f32,
    pub damage: f32,
    pub shield: f32,
    pub flags: u32,
}
#[derive(Clone, Copy)]
pub struct Hit {
    pub kind: i32,
    pub amount: f32,
    pub globally_disabled: bool,
    /// Historical name of the independently supplied suppression gate;
    /// live producer/lifecycle acquisition remains separate from this arithmetic.
    /// The debug-reference word has console and temporary completion-countdown
    /// writers; cinematic activity alone does not produce this snapshot.
    pub cutscene: bool,
    /// Result of the separate attacker/team eligibility path.
    pub allowed: bool,
    pub shield_percent: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Result {
    pub state: State,
    pub died: bool,
    /// Arithmetic state before the final damage cap on a newly fatal hit.
    /// The debug-PC death callback observes this state and distinguishes excess
    /// damage. Equivalent callback ordering is unverified for other profiles.
    /// This receipt does not execute or acknowledge a death callback.
    pub lethal_state: Option<State>,
    pub shield_disabled: bool,
    pub effective_amount: f32,
}
impl State {
    /// Cold object defaults; later class/state/mission overrides are separate.
    pub fn cold() -> Self {
        Self {
            limit: 100.,
            damage: 0.,
            shield: 100.,
            flags: 0,
        }
    }
    pub fn alive(self) -> bool {
        self.damage < self.limit
    }
    pub fn remaining(self) -> f32 {
        (self.limit - self.damage).max(0.)
    }
    pub fn apply(self, hit: Hit) -> std::result::Result<Result, &'static str> {
        self.apply_for(crate::state_storage::Profile::Gog, hit)
    }
    /// Exact-version arithmetic only. The caller still owns the real source,
    /// context and services; a death decision is not execution of death.
    pub fn apply_for(
        self,
        profile: crate::state_storage::Profile,
        hit: Hit,
    ) -> std::result::Result<Result, &'static str> {
        if ![
            self.limit,
            self.damage,
            self.shield,
            hit.amount,
            hit.shield_percent,
        ]
        .into_iter()
        .all(f32::is_finite)
            || self.limit <= 0.
            || !(0. ..=100.).contains(&hit.shield_percent)
            || self.shield < 0.
        {
            return Err("Mecc damage outside finite health/shield profile");
        }
        let mut result = Result {
            state: self,
            died: false,
            lethal_state: None,
            shield_disabled: false,
            effective_amount: hit.amount,
        };
        let was_dead = !self.alive();
        if hit.globally_disabled || (hit.amount < 0. && was_dead) {
            return Ok(result);
        }
        let mut amount = hit.amount;
        if (amount < 0. || hit.allowed) && !hit.cutscene {
            if amount >= 0. && result.state.flags & 0x800000 != 0 {
                // Absorbed damage stays wide through comparison/subtraction;
                // only the remainder and reserve assignments are float stores.
                let hundredth = f64::from(0.01_f32);
                let absorbed = f64::from(hit.shield_percent) * f64::from(amount) * hundredth;
                amount =
                    ((1. - f64::from(hit.shield_percent) * hundredth) * f64::from(amount)) as f32;
                if absorbed >= f64::from(result.state.shield) {
                    let reserve = result.state.shield;
                    result.state.shield = 0.;
                    if profile == crate::state_storage::Profile::Debug || hit.kind != 19 {
                        amount = ((absorbed - f64::from(reserve)) + f64::from(amount)) as f32;
                    }
                } else {
                    result.state.shield = (f64::from(result.state.shield) - absorbed) as f32;
                }
                if result.state.shield <= 0. {
                    result.state.shield = 0.;
                    result.shield_disabled = true;
                    result.state.flags &= !0x800000;
                }
            }
            result.state.damage = (f64::from(amount) + f64::from(result.state.damage)) as f32;
        }
        result.effective_amount = amount;
        match (profile, hit.kind) {
            (crate::state_storage::Profile::Gog, 20..=22)
            | (crate::state_storage::Profile::Debug, 18..=20) => result.state.flags |= 0x200000,
            (crate::state_storage::Profile::Gog, 13 | 14 | 2 | 18 | 26)
            | (crate::state_storage::Profile::Debug, 13 | 14 | 3 | 16) => {}
            _ => result.state.flags |= 0x10,
        }
        if result.state.damage >= result.state.limit {
            result.died = !was_dead;
            if result.died {
                result.lethal_state = Some(result.state);
            }
            result.state.damage = result.state.limit;
        } else if result.state.damage < 0. {
            result.state.damage = 0.;
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_storage::Profile;

    fn hit(amount: f32) -> Hit {
        Hit {
            kind: 3,
            amount,
            globally_disabled: false,
            cutscene: false,
            allowed: true,
            shield_percent: 0.,
        }
    }

    #[test]
    fn fatal_receipt_keeps_callback_damage_separate_from_final_health() {
        // The complete original debug-PC melee/hurt/death chain observes250
        // on entry to the death callback and100 after returning from the hit.
        let result = State::cold().apply_for(Profile::Debug, hit(250.)).unwrap();
        assert!(result.died);
        assert_eq!(result.state.damage, 100.);
        assert_eq!(result.lethal_state.unwrap().damage, 250.);
        assert_eq!(result.lethal_state.unwrap().limit, 100.);
        assert_eq!(result.lethal_state.unwrap().flags, 0);

        let mut state = State::cold();
        state.damage = 90.;
        let result = state.apply_for(Profile::Debug, hit(35.)).unwrap();
        assert_eq!(result.lethal_state.unwrap().damage, 125.);
        assert_eq!(result.state.damage, 100.);
    }

    #[test]
    fn suppression_healing_and_already_dead_calls_do_not_create_a_death_receipt() {
        for request in [
            hit(12.),
            hit(-5.),
            Hit {
                cutscene: true,
                ..hit(250.)
            },
            Hit {
                allowed: false,
                ..hit(250.)
            },
            Hit {
                globally_disabled: true,
                ..hit(250.)
            },
        ] {
            let result = State::cold().apply_for(Profile::Debug, request).unwrap();
            assert!(!result.died);
            assert!(result.lethal_state.is_none());
        }
        let mut dead = State::cold();
        dead.damage = dead.limit;
        let result = dead.apply_for(Profile::Debug, hit(35.)).unwrap();
        assert!(!result.died);
        assert!(result.lethal_state.is_none());
    }

    #[test]
    #[ignore = "requires GIANTS_MECC_LETHAL_CONTROLS; complete original debug-PC melee/hurt/death chain with supplied incoming amount and initial health; no runtime death claim"]
    fn original_lethal_callback_health_and_final_cap_are_distinct() {
        let contents = std::fs::read_to_string(
            std::env::var("GIANTS_MECC_LETHAL_CONTROLS").expect("private lethal controls path"),
        )
        .unwrap();
        let mut count = 0;
        for line in contents.lines().filter(|line| !line.is_empty()) {
            let row: Vec<u32> = line
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            assert_eq!(row.len(), 7);
            let mut initial = State::cold();
            initial.damage = f32::from_bits(row[0]);
            initial.flags = row[4];
            let result = initial
                .apply_for(Profile::Debug, hit(f32::from_bits(row[1])))
                .unwrap();
            assert!(result.died);
            assert_eq!(row[6], 1, "exactly one original death callback");
            assert_eq!(result.lethal_state.unwrap().damage.to_bits(), row[2]);
            assert_eq!(result.state.damage.to_bits(), row[3]);
            assert_eq!(result.state.flags, row[5]);
            count += 1;
        }
        assert_eq!(count, 3);
    }
}
