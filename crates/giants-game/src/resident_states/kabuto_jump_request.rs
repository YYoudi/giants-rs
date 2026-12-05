//! Owned PC request continuation. Prototype PS2 `kabuto_jump` remains an
//! unknown navigation route. Selection does not complete airborne/landing work.
use super::*;
use crate::kabuto_reaction_admission::World as _;

impl<W: reaction::Services> Adapter<'_, W> {
    pub(super) fn acquire_airborne(
        &mut self,
        input: reaction::Input,
        caller: &mut crate::kabuto_action_select::Scratch,
    ) -> Result<Option<reaction::Next>, String> {
        self.check()?;
        let g = self.session.kabuto_group(self.owner).unwrap();
        let velocity = g.motion.velocity[2];
        let floor = g.contact().floor;
        let position = self.jump_position()?;
        if !velocity.is_finite() || !floor.is_finite() {
            return Err("Kabuto air continuation requires actual finite motion/contact".into());
        }
        let high = f64::from(position[2]) - f64::from(floor) > 25.;
        if matches!(input.previous_clip, 168 | 171) && velocity <= 0. && high {
            caller.slot = 169;
            self.checkpoint(*caller)?;
            return Ok(Some(reaction::Next::ChooseSelection));
        }
        if input.previous_clip == 169 && self.flags()? & 0x10000 != 0 {
            if !input.wrapped || !high {
                return Ok(Some(reaction::Next::CheckSelection));
            }
            caller.slot = 154;
            caller.flags = 0x21;
            caller.speed_source = 0;
            self.checkpoint(*caller)?;
            return Ok(Some(reaction::Next::ChooseSelection));
        }
        Ok(None)
    }
    pub(super) fn acquire_jump_animation(
        &mut self,
        input: reaction::Input,
        caller: &mut crate::kabuto_action_select::Scratch,
    ) -> Result<reaction::Next, String> {
        self.check()?;
        let captured = self
            .session
            .kabuto_group(self.owner)
            .unwrap()
            .resource_phase_view
            .and_then(|v| v.resources)
            .ok_or("Kabuto jump requires actual retained animation frames")?;
        let plan = crate::kabuto_jump_launch::animation(
            input.previous_clip,
            captured.previous_frame,
            captured.current_frame,
            input.wrapped,
        )?;
        if plan == crate::kabuto_jump_launch::Animation::Launch {
            let prepared = crate::kabuto_jump_launch::prepare(
                self.jump_position()?,
                [
                    self.jump_scalar(0x60)?,
                    self.jump_scalar(0x64)?,
                    self.jump_scalar(0x68)?,
                ],
                [
                    self.jump_scalar(0x144)?,
                    self.jump_scalar(0x148)?,
                    self.jump_scalar(0x14c)?,
                ],
                self.jump_scalar(0x1b4)?,
                self.jump_scalar(0xec)?,
            )?;
            // These are the parent's actual output stores. The copied scalar
            // acceleration argument does not replace the actor's cache vector.
            self.session
                .residents
                .get_mut(&self.owner.serial)
                .unwrap()
                .kabuto_group
                .as_mut()
                .unwrap()
                .motion
                .velocity = prepared.launch.velocity;
            self.store(0xe8, prepared.gravity_mass.to_bits())?;
            self.set_flags(self.flags()? | 0x10000)?;
        }
        if !input.wrapped {
            return Ok(reaction::Next::CheckSelection);
        }
        caller.flags = 0x21;
        if input.previous_clip == 170 {
            caller.slot = 171;
            caller.reference_speed = 0.;
            self.checkpoint(*caller)?;
            Ok(reaction::Next::CommitSelection)
        } else {
            caller.slot = 168;
            self.checkpoint(*caller)?;
            Ok(reaction::Next::ChooseSelection)
        }
    }
    fn jump_scalar(&self, at: usize) -> Result<f32, String> {
        let value = f32::from_bits(self.word(at)?);
        if !value.is_finite() {
            return Err("Kabuto jump scalar outside finite profile".into());
        }
        Ok(value)
    }
    fn jump_global(&self, at: usize) -> Result<f32, String> {
        self.check()?;
        let value = self.globals.scalar(at).map_err(|e| e.to_string())?;
        if !value.is_finite() {
            return Err("Kabuto jump global outside finite profile".into());
        }
        Ok(value)
    }
    fn jump_position(&self) -> Result<[f32; 3], String> {
        self.check()?;
        let value = self
            .session
            .get(self.owner)
            .unwrap()
            .construction_fields
            .as_ref()
            .unwrap()
            .position;
        if !value.into_iter().all(f32::is_finite) {
            return Err("Kabuto jump position outside finite profile".into());
        }
        Ok(value)
    }
    fn jump_store_target(&mut self, point: [f32; 3]) -> Result<(), String> {
        for (i, v) in point.into_iter().enumerate() {
            self.store(0x60 + i * 4, v.to_bits())?;
        }
        Ok(())
    }
    fn jump_sound(
        &mut self,
        caller: &mut crate::kabuto_action_select::Scratch,
    ) -> Result<(), String> {
        self.checkpoint(*caller)?;
        let result = self.world.start_sound(self.session, self.owner, 0x442);
        self.check()?;
        result?;
        if self.notifications()? {
            caller.packet_word = 0x442;
            self.checkpoint(*caller)?;
            let result =
                self.world
                    .notify_start_sound(self.session, self.owner, &mut caller.packet_word);
            self.checkpoint(*caller)?;
            result?;
        }
        Ok(())
    }
    pub(super) fn acquire_jump(
        &mut self,
        caller: &mut crate::kabuto_action_select::Scratch,
    ) -> Result<Option<reaction::Next>, String> {
        let flags = self.flags()?;
        if flags & 0x20000 != 0 {
            return Ok(None);
        }
        if self.jump_scalar(0x344)? > 0. {
            return Ok(None);
        }
        if self.header_flags()? & 0x80000 == 0 && self.physics_flags()? & 8 == 0 {
            return Ok(None);
        }
        self.set_flags(flags | 0x20000)?;
        let position = self.jump_position()?;
        let plane = self.world.jump_surface(self.session, self.owner, position);
        self.check()?;
        let plane = plane?;
        // The native surface query precedes the later flag test.
        if self.flags()? & 0x10000 != 0 {
            return Ok(None);
        }
        if !plane[2].is_finite() || !(-1. ..=1.).contains(&plane[2]) {
            return Err("Kabuto jump normal outside acquired angle profile".into());
        }
        let angle = f64::from(plane[2]).acos();
        if f64::from(self.jump_global(0x15d4)?) * f64::from(0.017453292_f32) < angle {
            return Ok(None);
        }
        let speed = self.session.kabuto_group(self.owner).unwrap().motion.model[1];
        if !speed.is_finite() {
            return Err("Kabuto jump speed outside finite profile".into());
        }
        let slot = if f64::from(speed).abs() <= f64::from(self.jump_global(0x6e0)?) * 0.0625 {
            let trace = self.world.jump_target(self.session, self.owner);
            self.check()?;
            let trace = trace?;
            if let Some(point) = trace.written_point {
                self.jump_store_target(point)?;
            }
            let Some(mut point) = trace.ray.point else {
                return Ok(Some(reaction::Next::CheckSelection));
            };
            let position = self.jump_position()?;
            let dx = f64::from(point[0]) - f64::from(position[0]);
            let dy = f64::from(point[1]) - f64::from(position[1]);
            let squared = dx * dx + dy * dy;
            let spilled = squared as f32;
            let rise = self.jump_scalar(0x1b4)?;
            if f64::from(point[2]) - f64::from(position[2]) > f64::from(rise) {
                point[2] = (f64::from(rise) + f64::from(position[2])) as f32;
                self.store(0x68, point[2].to_bits())?;
            }
            let limit = f64::from(self.jump_scalar(0x1a4)?);
            if squared >= limit * limit {
                return Ok(Some(reaction::Next::CheckSelection));
            }
            self.jump_sound(caller)?;
            // This scalar is deliberately reread after the first callbacks.
            let near = f64::from(self.jump_scalar(0x1a0)?);
            let slot = if f64::from(spilled) < near * near {
                166
            } else {
                167
            };
            self.jump_sound(caller)?;
            slot
        } else {
            let forward = self
                .session
                .kabuto_group(self.owner)
                .unwrap()
                .motion
                .forward
                .ok_or("Kabuto jump requires actual retained heading direction")?;
            let input = crate::kabuto_jump_destination::Input {
                position: self.jump_position()?,
                direction: [forward[0], forward[1]],
                size: self.jump_scalar(0x108)?,
                base_size: self.jump_scalar(0x164)?,
                maximum_size: self.jump_scalar(0x170)?,
                minimum_distance: self.jump_scalar(0x1a4)?,
                base_distance: self.jump_scalar(0x1a8)?,
                maximum_distance: self.jump_scalar(0x1ac)?,
                maximum_rise: self.jump_scalar(0x1b4)?,
            };
            let destination = crate::kabuto_jump_destination::project(input, |point| {
                self.jump_store_target(point)?;
                let result = self.world.jump_height(self.session, self.owner, point);
                self.check()?;
                result
            })?;
            self.jump_store_target(destination.point)?;
            if f64::from(destination.distance) * f64::from(destination.distance) <= 0. {
                return Ok(Some(reaction::Next::CheckSelection));
            }
            self.jump_sound(caller)?;
            170
        };
        caller.slot = slot;
        self.checkpoint(*caller)?;
        let cooldown = self.jump_global(0x15d0)?;
        self.set_cooldown(cooldown)?;
        Ok(Some(reaction::Next::ChooseSelection))
    }
}
