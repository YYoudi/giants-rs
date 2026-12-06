//! Shared acquired camera-override writers. Startup, actual owner resolution,
//! nonmatrix view production and world ordering remain separate services.
//! Literal prototype PS2 `camera_set_camera` remains an unknown navigation
//! route for these writers and the shared owner prefix, not a confirmed identity.
use crate::procedural_aim::Matrix;

#[derive(Clone, Debug)]
pub struct State<K> {
    pub enabled: bool,
    pub descriptor: Option<i32>,
    pub owner: Option<K>,
    /// Two uninterpreted three-word inputs, in setter argument order.
    pub triplets: [[u32; 3]; 2],
    /// Canonical raw reference/matrix status shared with camera-owner selection.
    /// A nonzero value selects the retained matrix; skipped selection preserves
    /// every bit, including values other than the writers' zero and one.
    pub reference_status: u32,
    /// Clear retains the actual matrix; absence never means identity.
    pub retained_view: Option<Matrix>,
    /// Additional acquired reset word; its wider meaning remains unknown.
    pub reset_word: u32,
    /// Producer metadata, separate from the acquired override-word projection.
    pub vertical_fov: Option<f32>,
    pub failure: Option<String>,
}
impl<K> Default for State<K> {
    /// Empty component staging, not a reconstruction of native camera startup.
    fn default() -> Self {
        Self {
            enabled: false,
            descriptor: None,
            owner: None,
            triplets: [[0; 3]; 2],
            reference_status: 0,
            retained_view: None,
            reset_word: 0,
            vertical_fov: None,
            failure: None,
        }
    }
}
impl<K> State<K> {
    fn check(&self) -> Result<(), &'static str> {
        if self.failure.is_some() {
            Err("camera override producer is quarantined")
        } else {
            Ok(())
        }
    }
    pub fn clear_override(&mut self) -> Result<(), &'static str> {
        self.check()?;
        self.descriptor = None;
        self.enabled = false;
        self.reference_status = 0;
        self.reset_word = 0;
        Ok(())
    }
    pub fn bind_owner(&mut self, owner: Option<K>, reference: i32) -> Result<(), &'static str> {
        self.check()?;
        self.owner = owner;
        self.descriptor = (reference != -1).then_some(reference);
        self.reference_status = 0;
        self.enabled = true;
        Ok(())
    }
    /// Preserve descriptor/owner/matrix selection and retained matrix.
    pub fn copy_triplets(&mut self, first: [u32; 3], second: [u32; 3]) -> Result<(), &'static str> {
        self.check()?;
        self.triplets = [first, second];
        self.enabled = true;
        Ok(())
    }
    pub fn select_matrix(&mut self, matrix: Matrix) -> Result<(), &'static str> {
        self.check()?;
        self.descriptor = None;
        self.reference_status = 1;
        self.retained_view = Some(matrix);
        self.enabled = true;
        Ok(())
    }
    /// This narrow consumer does not acknowledge active owner/vector routes.
    pub fn active_view(&self) -> Result<Option<Matrix>, &'static str> {
        self.check()?;
        if !self.enabled {
            return Ok(None);
        }
        if self.reference_status == 0 {
            return Err("nonmatrix forced camera requires its view producer");
        }
        self.retained_view
            .map(Some)
            .ok_or("selected camera override matrix absent")
    }
    /// Read the same current mode and force state at every caller query.
    pub fn target_uses_viewport(&self, mode: &crate::camera_mode::State) -> Result<bool, String> {
        self.check()?;
        mode.target_uses_viewport(u32::from(self.enabled))
    }
}

/// Temporary projection of the canonical owner/status into the acquired owner
/// prefix. Dropping it commits completed prefix writes even on a later error.
/// No second persistent owner or status is created by the enclosing runtime.
pub struct OwnerBinding<'a, K: Copy> {
    shared: &'a mut State<K>,
    owner: crate::camera_owner::State<K>,
}
impl<K: Copy> OwnerBinding<'_, K> {
    pub fn state(&mut self) -> &mut crate::camera_owner::State<K> {
        &mut self.owner
    }
}
impl<K: Copy> Drop for OwnerBinding<'_, K> {
    fn drop(&mut self) {
        self.shared.owner = self.owner.owner();
        self.shared.reference_status = self.owner.reference_status();
        if let Some(error) = self.owner.failure() {
            self.shared.failure = Some(error.to_owned());
        }
    }
}
impl<K: Copy> State<K> {
    /// Reborrow the same acquired owner/status fields used by the override
    /// writers. The caller still supplies actual controlled/override identities,
    /// reference preparation and the enclosing camera schedule. This does not
    /// initialize either a process or a mission. A successful reference callback
    /// must still retain its actual matrix/reset writes in the enclosing owner;
    /// the status publication alone is not a matrix-production receipt.
    ///
    /// Prototype PS2 camera/reference names remain unknown navigation routes;
    /// this joins observed PC field aliases, without importing a prototype ABI.
    pub fn borrow_owner(&mut self) -> Result<OwnerBinding<'_, K>, &'static str> {
        self.check()?;
        let owner = crate::camera_owner::State::new(self.owner, self.reference_status);
        Ok(OwnerBinding {
            shared: self,
            owner,
        })
    }
    pub fn owner(&self) -> Option<K> {
        self.owner
    }
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
    pub fn reference(&self) -> Result<i32, &'static str> {
        self.check()?;
        Ok(self.descriptor.unwrap_or(-1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nonmatrix_override_cannot_be_acknowledged_as_an_ordinary_view() {
        let mut s = State::<u32>::default();
        let mode = crate::camera_mode::State::new(0, 1, 0.).unwrap();
        assert!(s.target_uses_viewport(&mode).unwrap());
        s.bind_owner(Some(7), -7).unwrap();
        assert_eq!(s.descriptor, Some(-7));
        assert!(!s.target_uses_viewport(&mode).unwrap());
        assert!(s.active_view().is_err());
        s.select_matrix(Matrix::identity()).unwrap();
        s.reset_word = 19;
        s.clear_override().unwrap();
        assert_eq!(s.owner, Some(7));
        assert!(s.retained_view.is_some());
        assert_eq!(s.reset_word, 0);
        assert!(s.active_view().unwrap().is_none());
        assert!(s.target_uses_viewport(&mode).unwrap());
        s.failure = Some("required producer failure".into());
        assert!(s.bind_owner(None, -1).is_err());
        assert!(s.target_uses_viewport(&mode).is_err());
        assert_eq!(s.owner, Some(7));
    }
}

#[cfg(test)]
mod owner_binding_tests {
    use super::*;
    struct Reference {
        calls: Vec<(u32, i32)>,
        fail: bool,
    }
    impl crate::camera_owner::Services<u32> for Reference {
        fn object_flags(&mut self, _: u32) -> Result<u32, String> {
            Ok(0)
        }
        fn prepare_reference(&mut self, owner: u32, reference: i32) -> Result<(), String> {
            self.calls.push((owner, reference));
            if self.fail {
                Err("required reference consumer failed".into())
            } else {
                Ok(())
            }
        }
    }
    #[test]
    #[ignore = "Requires GIANTS_CAMERA_SHARED_CONTROL; supplied original prefix requests, not reference bodies or rendering"]
    fn original_writers_and_owner_prefix_share_one_field_history() {
        struct Requests {
            flags: [u32; 4],
            calls: Vec<(u32, i32)>,
        }
        impl crate::camera_owner::Services<u32> for Requests {
            fn object_flags(&mut self, owner: u32) -> Result<u32, String> {
                Ok(self.flags[owner as usize])
            }
            fn prepare_reference(&mut self, owner: u32, reference: i32) -> Result<(), String> {
                self.calls.push((owner, reference));
                Ok(())
            }
        }
        fn matrix(w: &[u32]) -> Matrix {
            let values: [u32; 16] = w[1..17].try_into().unwrap();
            Matrix {
                flags: w[0],
                values: values.map(f32::from_bits),
            }
        }
        let text =
            std::fs::read_to_string(std::env::var_os("GIANTS_CAMERA_SHARED_CONTROL").unwrap())
                .unwrap();
        let mut cases = 0;
        for line in text.lines() {
            let w: Vec<u32> = line
                .split_whitespace()
                .map(|x| u32::from_str_radix(x, 16).unwrap())
                .collect();
            let key = |n| (n != 0).then_some(n);
            let mut requests = Requests {
                flags: w[3..7].try_into().unwrap(),
                calls: vec![],
            };
            let seed = &w[7..35];
            let mut shared = State {
                owner: key(seed[0]),
                reference_status: seed[1],
                descriptor: (seed[2] != u32::MAX).then_some(seed[2] as i32),
                enabled: seed[3] != 0,
                triplets: [
                    seed[7..10].try_into().unwrap(),
                    seed[4..7].try_into().unwrap(),
                ],
                reset_word: seed[10],
                retained_view: Some(matrix(&seed[11..28])),
                vertical_fov: None,
                failure: None,
            };
            let mut at = 35;
            for _ in 0..6 {
                let kind = w[at];
                let count = w[at + 1] as usize;
                let args = &w[at + 2..at + 2 + count];
                at += 2 + count;
                match kind {
                    0 => shared.bind_owner(key(args[0]), args[1] as i32).unwrap(),
                    1 => shared.select_matrix(matrix(args)).unwrap(),
                    2 => shared.clear_override().unwrap(),
                    3 => {
                        let reference = shared.reference().unwrap();
                        let mut owners = shared.borrow_owner().unwrap();
                        owners
                            .state()
                            .select(
                                crate::camera_owner::Input {
                                    controlled: key(w[0]),
                                    reference,
                                    override_enabled: w[1],
                                    override_owner: key(w[2]),
                                },
                                &mut requests,
                            )
                            .unwrap();
                    }
                    _ => panic!("unknown supplied operation"),
                }
                let mut actual = vec![
                    shared.owner.unwrap_or(0),
                    shared.reference_status,
                    shared.reference().unwrap() as u32,
                    u32::from(shared.enabled),
                ];
                actual.extend(shared.triplets[1]);
                actual.extend(shared.triplets[0]);
                actual.push(shared.reset_word);
                let view = shared.retained_view.unwrap();
                actual.push(view.flags);
                actual.extend(view.values.map(f32::to_bits));
                assert_eq!(actual, w[at..at + 28], "case {cases} op {kind}");
                at += 28;
                let count = w[at] as usize;
                at += 1;
                assert_eq!(requests.calls.len(), count);
                for (owner, reference) in &requests.calls {
                    assert_eq!([*owner, *reference as u32], w[at..at + 2]);
                    at += 2;
                }
            }
            assert_eq!(at, w.len());
            cases += 1;
        }
        assert_eq!(cases, 96);
    }
    #[test]
    fn reborrow_preserves_raw_status_and_writers_share_the_selected_owner() {
        let mut shared = State {
            owner: Some(8),
            reference_status: 7,
            ..State::default()
        };
        let mut reference = Reference {
            calls: vec![],
            fail: false,
        };
        {
            let mut owners = shared.borrow_owner().unwrap();
            owners
                .state()
                .select(
                    crate::camera_owner::Input {
                        controlled: None,
                        reference: 0,
                        override_enabled: 1,
                        override_owner: Some(9),
                    },
                    &mut reference,
                )
                .unwrap();
        }
        assert_eq!(shared.owner, Some(8));
        assert_eq!(shared.reference_status, 7);
        assert!(reference.calls.is_empty());
        shared.bind_owner(Some(9), 4).unwrap();
        assert_eq!(shared.reference_status, 0);
        {
            let mut owners = shared.borrow_owner().unwrap();
            owners
                .state()
                .select(
                    crate::camera_owner::Input {
                        controlled: Some(1),
                        reference: 4,
                        override_enabled: 1,
                        override_owner: Some(2),
                    },
                    &mut reference,
                )
                .unwrap();
        }
        assert_eq!(shared.owner, Some(9));
        assert_eq!(shared.reference_status, 1);
        assert_eq!(reference.calls, [(9, 4)]);
        // A request-level prefix does not fabricate the required matrix body.
        assert!(shared.active_view().is_err());
        shared.select_matrix(Matrix::identity()).unwrap();
        shared.clear_override().unwrap();
        assert_eq!(shared.owner, Some(9));
        assert_eq!(shared.reference_status, 0);
        assert!(shared.retained_view.is_some());
    }
    #[test]
    fn late_owner_failure_commits_prefix_and_quarantines_all_shared_writers() {
        let mut shared = State {
            reference_status: 7,
            ..State::default()
        };
        let mut reference = Reference {
            calls: vec![],
            fail: true,
        };
        {
            let mut owners = shared.borrow_owner().unwrap();
            assert!(
                owners
                    .state()
                    .select(
                        crate::camera_owner::Input {
                            controlled: Some(1),
                            reference: 4,
                            override_enabled: 1,
                            override_owner: Some(2),
                        },
                        &mut reference
                    )
                    .is_err()
            );
        }
        assert_eq!(shared.owner, Some(2));
        assert_eq!(shared.reference_status, 7);
        assert!(shared.failure().is_some());
        assert!(shared.borrow_owner().is_err());
        assert!(shared.clear_override().is_err());
        assert!(shared.select_matrix(Matrix::identity()).is_err());
        assert_eq!(reference.calls, [(2, 4)]);
    }
}

#[cfg(test)]
mod snapshot_tests {
    #[test]
    fn selector_snapshots_read_the_current_common_override_without_reusing_a_boolean() {
        let mode = crate::camera_mode::State::new(0, u32::MAX, 0.).unwrap();
        let mut state = super::State::<u32>::default();
        let snapshot = |state: &super::State<u32>| {
            crate::delphi_target_scan::View::from_shared(
                &mode,
                state,
                crate::first_person::Camera {
                    position: [1., 2., 3.],
                    angles: [0.; 3],
                },
                [1., 2., 3.],
                [0., -1., 0.],
            )
            .unwrap()
        };
        let before = snapshot(&state);
        assert!(before.uses_viewport());
        state
            .select_matrix(crate::procedural_aim::Matrix::identity())
            .unwrap();
        assert!(!snapshot(&state).uses_viewport());
        assert!(before.uses_viewport());
        state.clear_override().unwrap();
        assert!(snapshot(&state).uses_viewport());
    }
}
