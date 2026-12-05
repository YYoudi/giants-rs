//! Owned physical-tail copy writes, before the common post/secondary phases.
//! Prototype PS2 `reaper_walkrun_go` is an unknown navigation route; this does
//! not assign a containing PC identity, prototype ABI or rendered-copy readiness.
use super::*;
use crate::delphi_copy_history as copies;

pub(super) type Display<'a> = dyn FnMut(&Session, Id) -> Result<bool, String> + 'a;

impl Session {
    /// Called once inside the owning physical cycle. The caller retains the
    /// completed physical output and quarantines any late failure. The actual
    /// display predicate is required only on the active path, once per copy.
    pub(super) fn apply_delphi_copy_history(
        &mut self,
        owner: Id,
        output: &crate::delphi_physical::Output,
        globals: &giants_formats::global_data::GlobalData,
        blending: crate::animation_channels::Blending,
        mut display: Option<&mut Display<'_>>,
    ) -> Result<(), String> {
        let group = self
            .delphi_special(owner)
            .ok_or("Delphi copy history requires its owned special group")?
            .clone();
        let history = copies::History::from_payload(&output.payload)?;
        let active = output.fields.control_flags & 0x100 != 0
            && crate::delphi_physical::word(&output.payload, 0xe2c) == 0;
        let delay = globals.scalar(0x500).map_err(|error| error.to_string())?;
        // The native tail scans the actual list, rather than its constructor's
        // remembered array. Keep that order, including for partial failures.
        let ordered = self
            .list(3)
            .into_iter()
            .filter(|&id| {
                self.get(id).is_some_and(|actor| {
                    actor.seed.storage.state() == 62
                        && actor
                            .delphi_copy_source
                            .is_some_and(|source| source.owner == owner)
                })
            })
            .collect::<Vec<_>>();
        if ordered.len() != group.copies.len()
            || group
                .copies
                .iter()
                .any(|copy| !ordered.contains(&copy.actor))
        {
            return Err("Delphi copy history list differs from its owned group".into());
        }
        for id in ordered {
            let actor = self.get(id).ok_or("Delphi copy history actor retired")?;
            let source = actor
                .delphi_copy_source
                .ok_or("Delphi copy source absent")?;
            let descriptor = group.copies.iter().find(|copy| copy.actor == id).unwrap();
            let fields = actor
                .construction_fields
                .as_ref()
                .ok_or("Delphi copy fields absent")?;
            if actor.class != 311
                || actor.seed.storage.profile() != Profile::Debug
                || source.index != descriptor.index
                || actor.channels != Some(fields.channels)
            {
                return Err(
                    "Delphi copy history requires acquired fields and canonical channels".into(),
                );
            }
            // Same acquired first non-retiring parent/reference lookup as the
            // physical held reset. Do not replace its result with the array ID.
            let held = self
                .wield_list()?
                .into_iter()
                .find(|child| {
                    child.flags & 0x8000 == 0 && child.parent == Some(id) && child.reference == 1
                })
                .map(|child| child.id);
            if held.is_some_and(|held| held != descriptor.held) {
                return Err("Delphi copy history selected an unacquired held relationship".into());
            }
            let mut state = copies::State {
                position: fields.position,
                heading: fields.angles[0],
                channels: fields.channels,
                flags: fields.object_flags,
                held_flags: held.map(|held| {
                    self.get(held)
                        .unwrap()
                        .construction_fields
                        .as_ref()
                        .unwrap()
                        .object_flags
                }),
            };
            let visible = active
                && !display
                    .as_mut()
                    .ok_or("Delphi active copy display producer unprepared")?(
                    self, owner
                )?;
            let result = copies::advance(
                &mut state,
                &history,
                copies::Input {
                    index: source.index,
                    delay,
                    visible,
                    blending,
                },
            );
            let actor = self
                .residents
                .get_mut(&id.serial)
                .ok_or("Delphi copy retired during display query")?;
            let fields = actor
                .construction_fields
                .as_mut()
                .ok_or("Delphi copy fields retired")?;
            fields.position = state.position;
            fields.angles[0] = state.heading;
            fields.channels = state.channels;
            fields.object_flags = state.flags;
            actor.channels = Some(state.channels);
            if let Some(held) = held {
                self.residents
                    .get_mut(&held.serial)
                    .ok_or("Delphi copy held actor retired during display query")?
                    .construction_fields
                    .as_mut()
                    .ok_or("Delphi copy held fields retired")?
                    .object_flags = state.held_flags.unwrap();
            }
            result?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires GIANTS_DELPHI_ROOT; CPU owned-copy binding, not live dash admission"]
    fn source_delphi_copy_history_keeps_order_prefix_and_other_owner_fields() {
        let root = std::path::PathBuf::from(std::env::var("GIANTS_DELPHI_ROOT").unwrap());
        let resources =
            crate::scene_resources::SceneResources::load(&root, "w_Rstory1.bin", "English")
                .unwrap();
        let globals =
            giants_formats::global_data::parse(&std::fs::read(root.join("Bin/GData.gbn")).unwrap())
                .unwrap();
        let weapons = giants_formats::weapons::parse_with_profile(
            &std::fs::read(root.join("Bin/weapondefs.bin")).unwrap(),
            giants_formats::weapons::Profile::Debug,
        )
        .unwrap();
        let factory = crate::delphi_special::Factory::load(&resources, &globals, &weapons).unwrap();
        let mut session = Session::new(1291);
        let mut owners = vec![];
        for _ in 0..2 {
            owners.push(
                factory
                    .construct_player_fields(
                        &mut session,
                        crate::delphi_player::ColdFrame {
                            position: [0.; 3],
                            current: [0.; 3],
                            previous: [0.; 3],
                            angles: [0.; 3],
                        },
                        crate::animation_channels::Blending::Disabled,
                    )
                    .unwrap()
                    .owner,
            );
        }
        let owner = owners[0];
        let ordered = session
            .list(3)
            .into_iter()
            .filter(|&id| {
                session
                    .delphi_copy_source(id)
                    .is_some_and(|s| s.owner == owner)
            })
            .collect::<Vec<_>>();
        assert!(ordered.len() >= 2);
        let actor = session.get(owner).unwrap();
        let mut out = crate::delphi_physical::Output {
            fields: actor.construction_fields.as_ref().unwrap().clone(),
            payload: actor.seed.storage.data().unwrap().to_vec(),
        };
        // Supplied physical-output/history boundary, not a successful dash or
        // an acknowledgement of its readiness/motion/display producers.
        out.payload[0x68..0x6c].copy_from_slice(&79u32.to_le_bytes());
        for i in 0..80 {
            let values = [
                (i as f32).to_bits(),
                0,
                0,
                0,
                1,
                0,
                0,
                254,
                0,
                ((i as f32) * 0.025).to_bits(),
            ];
            for (j, value) in values.into_iter().enumerate() {
                let at = 0x6c + i * 40 + j * 4;
                out.payload[at..at + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
        // The acquired lookup skips a retiring held object. The old blanket
        // constructor-array hide would incorrectly mutate that object too.
        let held = session
            .delphi_special(owner)
            .unwrap()
            .copies
            .iter()
            .find(|copy| copy.actor == ordered[0])
            .unwrap()
            .held;
        let held_fields = session
            .residents
            .get_mut(&held.serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap();
        held_fields.object_flags = (held_fields.object_flags | 0x8000) & !0x40000000;
        let held_before = held_fields.object_flags;
        let copy_fields = session
            .residents
            .get_mut(&ordered[0].serial)
            .unwrap()
            .construction_fields
            .as_mut()
            .unwrap();
        copy_fields.object_flags &= !0x40000000;
        let mut inactive_queries = 0;
        session
            .apply_delphi_copy_history(
                owner,
                &out,
                &globals,
                crate::animation_channels::Blending::Disabled,
                Some(&mut |_: &Session, _| {
                    inactive_queries += 1;
                    Err("unexpected inactive display query".into())
                }),
            )
            .unwrap();
        assert_eq!(inactive_queries, 0);
        assert_ne!(
            session
                .get(ordered[0])
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .object_flags
                & 0x40000000,
            0
        );
        assert_eq!(
            session
                .get(held)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap()
                .object_flags,
            held_before
        );
        let before = session
            .list(0)
            .into_iter()
            .map(|id| {
                (
                    id,
                    session
                        .get(id)
                        .unwrap()
                        .construction_fields
                        .as_ref()
                        .unwrap()
                        .clone(),
                )
            })
            .collect::<Vec<_>>();
        out.fields.control_flags |= 0x100;
        let mut calls = vec![];
        let result = session.apply_delphi_copy_history(
            owner,
            &out,
            &globals,
            crate::animation_channels::Blending::Disabled,
            Some(&mut |_: &Session, queried| {
                assert_eq!(queried, owner);
                calls.push(queried);
                if calls.len() == 2 {
                    Err("second display query refused".into())
                } else {
                    Ok(false)
                }
            }),
        );
        assert_eq!(result.unwrap_err(), "second display query refused");
        assert_eq!(calls.len(), 2);
        let first = session
            .get(ordered[0])
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap();
        assert!(first.position[0] > 0.);
        assert_eq!(first.object_flags & 0x40000000, 0);
        assert_eq!(
            session.get(ordered[0]).unwrap().channels,
            Some(first.channels)
        );
        for (id, fields) in before {
            if id == ordered[0] {
                continue;
            }
            let after = session
                .get(id)
                .unwrap()
                .construction_fields
                .as_ref()
                .unwrap();
            assert_eq!(
                after.position.map(f32::to_bits),
                fields.position.map(f32::to_bits)
            );
            assert_eq!(after.object_flags, fields.object_flags);
            assert_eq!(after.channels, fields.channels);
        }
        session.clear();
        assert!(session.list(0).is_empty());
    }
}
