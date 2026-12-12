//! Source-owned mini-shop primary, independent of GUI and complete world ticks.
//! Prototype PS2 minishop_process / mecc_check_enter_minishop remain unknown
//! attribution routes. No prototype ABI/layout is imported.
use super::*;

#[derive(Debug)]
pub(super) struct Owned {
    global_word: u32,
    number: u64,
    component_frame: u64,
    failure: Option<String>,
}
pub struct Snapshot {
    pub owner: Id,
    pub stock: crate::minishop::Stock,
    pub anchor: [f32; 3],
    pub position: [f32; 3],
    pub angles: [f32; 3],
    pub context: u32,
    pub damage: f32,
    pub limit: f32,
    pub global_word: u32,
    pub component_frame: u64,
}
impl Session {
    /// Item slots and the grenade, mine and flare counts of a normal Mecc.
    pub fn mecc_items(&self, player: Id) -> Result<([i32; 3], [i32; 3]), String> {
        let data = self
            .get(player)
            .ok_or("item player absent")?
            .seed
            .storage
            .data()
            .ok_or("item payload absent")?;
        let counts = [
            crate::mecc_other_inventory::counted(data, 8)?,
            crate::mecc_other_inventory::counted(data, 9)?,
            crate::mecc_other_inventory::counted(data, 64)?,
        ]
        .map(|count| count.unwrap_or(-1));
        Ok((crate::mecc_other_inventory::slots(2, data)?, counts))
    }

    fn check_mecc_items(&self, player: Id) -> Result<(), String> {
        let actor = self.get(player).ok_or("item player absent or foreign")?;
        if actor.class != 2
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 2
        {
            return Err("throw requires its actual debug Mecc player".into());
        }
        Ok(())
    }

    /// Start of a grenade or mine throw request on the canonical player payload.
    pub fn mecc_request_throw(
        &mut self,
        player: Id,
        icon: i32,
        limit: f32,
    ) -> Result<bool, String> {
        self.check_mecc_items(player)?;
        let actor = self
            .residents
            .get_mut(&player.serial)
            .ok_or("throw player absent")?;
        let data = actor
            .seed
            .storage
            .data_mut()
            .ok_or("throw player payload absent")?;
        crate::mecc_other_inventory::request_throw(2, data, icon, limit)
    }

    /// Current wind-up timer of the canonical player payload.
    pub fn mecc_throw_timer(&self, player: Id) -> Result<f32, String> {
        let data = self
            .get(player)
            .and_then(|actor| actor.seed.storage.data())
            .ok_or("throw player payload absent")?;
        let raw = data
            .get(crate::mecc_other_inventory::WINDUP..crate::mecc_other_inventory::WINDUP + 4)
            .ok_or("throw timer absent")?;
        Ok(f32::from_le_bytes(raw.try_into().unwrap()))
    }

    /// One physical step of the throw wind-up on the canonical player payload.
    pub fn mecc_advance_throw(
        &mut self,
        player: Id,
        seconds: f32,
        windup: f32,
        grenade: f32,
        mine: f32,
    ) -> Result<crate::mecc_other_inventory::Throw, String> {
        self.check_mecc_items(player)?;
        let actor = self
            .residents
            .get_mut(&player.serial)
            .ok_or("throw player absent")?;
        let data = actor
            .seed
            .storage
            .data_mut()
            .ok_or("throw player payload absent")?;
        crate::mecc_other_inventory::advance_throw(2, data, seconds, windup, grenade, mine)
    }

    /// Apply the acquired offline weapon-click component to the canonical player
    /// payload. The caller owns current GUI/pressed/displayed-choice provenance,
    /// entry/exit, actual feedback playback and later wield replacement.
    pub fn apply_minishop_weapon_click(
        &mut self,
        shop: Id,
        player: Id,
        icon: i32,
        pressed: bool,
        displayed_weapons: [i32; 3],
        catalog: &giants_formats::weapons::Catalog,
    ) -> Result<crate::mecc_shop::Click, String> {
        self.check_minishop(shop)?;
        let owner = self
            .get(shop)
            .unwrap()
            .minishop
            .as_ref()
            .ok_or("shop primary uninitialized")?;
        if owner.failure.is_some() {
            return Err("shop primary failed; cancellation required".into());
        }
        let actor = self.get(player).ok_or("shop player absent or foreign")?;
        if actor.class != 2
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 2
        {
            return Err("weapon shop requires its actual debug Mecc player".into());
        }
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("shop player fields absent")?;
        let data = actor
            .seed
            .storage
            .data()
            .ok_or("shop player inventory absent")?;
        if data.len() != 524 || fields.control_flags & 0x01000000 != 0 {
            return Err("shop player requires its actual alternate-weapon cleanup".into());
        }
        for at in [0x19c, 0x1f8, 0x1e0, 0x1dc, 0x1d8, 0x1e8, 0x1e4] {
            if u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) != 0 {
                return Err("shop entry requires actual active weapon/effect/audio cleanup".into());
            }
        }
        let stock = crate::minishop::Stock::read(
            self.get(shop).unwrap().seed.storage.data().unwrap(),
            102,
            Profile::Debug,
        )?;
        let actor = self.residents.get_mut(&player.serial).unwrap();
        crate::mecc_shop::click(
            actor.seed.storage.data_mut().unwrap(),
            &stock,
            catalog,
            icon,
            pressed,
            displayed_weapons,
        )
    }
    fn check_minishop(&self, id: Id) -> Result<(), String> {
        let actor = self.get(id).ok_or("mini-shop owner absent or foreign")?;
        if !actor.acquired_construction
            || actor.class != 1092
            || actor.seed.storage.profile() != Profile::Debug
            || actor.seed.storage.state() != 102
            || actor.attachment.is_some()
            || actor.presentation_parent.is_some()
        {
            return Err("mini-shop requires its acquired unparented declared source owner".into());
        }
        crate::minishop::Stock::read(
            actor.seed.storage.data().ok_or("shop stock absent")?,
            102,
            Profile::Debug,
        )?;
        Ok(())
    }
    /// Full acquired offline first-primary numeric stores and actual channel
    /// selection. Reference/affine preparation consumes those exact clocks.
    /// This does not acknowledge the common ANM/event phase or a world tick.
    pub fn prepare_minishop_primary(
        &mut self,
        id: Id,
        globals: &giants_formats::global_data::GlobalData,
    ) -> Result<(), String> {
        self.check_minishop(id)?;
        let actor = self.get(id).unwrap();
        if actor.minishop.is_some() {
            return Err("mini-shop primary already prepared or failed".into());
        }
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("shop fields absent")?;
        if actor.channels != Some(fields.channels) {
            return Err("shop initial channels differ from constructor".into());
        }
        let word = *globals
            .words
            .get(0x10e0 / 4)
            .ok_or("source mini-shop global word absent")?;
        let mut channels = fields.channels;
        let initial = crate::minishop::initialize_offline(&mut channels, word)?;
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor.minishop = Some(Owned {
            global_word: initial.global_word,
            number: 0,
            component_frame: 0,
            failure: None,
        });
        actor.passive_damage = Some(initial.damage);
        actor.channels = Some(channels);
        actor.construction_fields.as_mut().unwrap().channels = channels;
        let result: Result<(), String> = (|| {
            // The acquired reference helper returns the actual position for an
            // out-of-range reference; it does not require an unused ANM cache.
            if !self
                .specification(id)
                .unwrap()
                .metadata
                .references
                .names
                .is_empty()
            {
                self.update_current_references(id)?;
            }
            self.prepare_actor_affine(id)?;
            self.current_reference_point(id, 0)?;
            Ok(())
        })();
        if let Err(ref error) = result {
            self.residents
                .get_mut(&id.serial)
                .unwrap()
                .minishop
                .as_mut()
                .unwrap()
                .failure = Some(error.clone());
        }
        result
    }
    /// Later primary only. Common animation/events must run separately before
    /// a subsequent current-reference snapshot is used by ordinary entry.
    pub fn advance_minishop_primary(
        &mut self,
        id: Id,
        number: u64,
        local_seconds: f64,
    ) -> Result<(), String> {
        self.check_minishop(id)?;
        let owner = self
            .get(id)
            .unwrap()
            .minishop
            .as_ref()
            .ok_or("shop primary not prepared")?;
        if owner.failure.is_some() || owner.number.checked_add(1) != Some(number) {
            return Err("shop primary failed, repeated or skipped its actual step".into());
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        crate::minishop::advance_offline(actor.seed.storage.data_mut().unwrap(), local_seconds)?;
        actor.minishop.as_mut().unwrap().number = number;
        Ok(())
    }
    pub fn minishop_snapshot(&self, id: Id) -> Result<Snapshot, String> {
        self.check_minishop(id)?;
        let actor = self.get(id).unwrap();
        let owner = actor
            .minishop
            .as_ref()
            .ok_or("shop primary uninitialized")?;
        if let Some(error) = &owner.failure {
            return Err(error.clone());
        }
        let fields = actor
            .construction_fields
            .as_ref()
            .ok_or("shop fields absent")?;
        let damage = actor.passive_damage.ok_or("shop damage producer absent")?;
        let limit = f32::from_bits(fields.configuration[12]);
        if !damage.is_finite() || !limit.is_finite() {
            return Err("shop health outside finite acquired profile".into());
        }
        Ok(Snapshot {
            owner: id,
            stock: crate::minishop::Stock::read(
                actor.seed.storage.data().unwrap(),
                102,
                Profile::Debug,
            )?,
            anchor: self.current_reference_point(id, 0)?,
            position: fields.position,
            angles: fields.angles,
            context: fields.dispatch_context,
            damage,
            limit,
            global_word: owner.global_word,
            component_frame: owner.component_frame,
        })
    }
    /// Ordered primary/animation/reference components for the ordinary offline
    /// shop adapter. This does not acknowledge unrelated common-world phases.
    pub fn advance_minishop_components(
        &mut self,
        id: Id,
        number: u64,
        global_seconds: f32,
        areas: &[crate::object_time::SlowArea],
    ) -> Result<(), String> {
        self.check_minishop(id)?;
        let actor = self.get(id).unwrap();
        let owner = actor
            .minishop
            .as_ref()
            .ok_or("shop primary uninitialized")?;
        if owner.failure.is_some() || owner.component_frame.checked_add(1) != Some(number) {
            return Err("shop components failed, repeated or skipped their current frame".into());
        }
        if !global_seconds.is_finite()
            || global_seconds < 0.
            || areas.iter().any(|a| {
                !a.center
                    .into_iter()
                    .chain([a.radius_squared, a.factor])
                    .all(f32::is_finite)
                    || a.radius_squared < 0.
                    || a.factor < 0.
            })
        {
            return Err("shop component clock outside acquired finite forward-time profile".into());
        }
        let fields = actor.construction_fields.as_ref().unwrap();
        let seconds = crate::object_time::seconds(
            global_seconds,
            Some(crate::object_time::Sample {
                owner: fields.dispatch_context,
                position: fields.position,
            }),
            None,
            areas,
        );
        let result: Result<(), String> = (|| {
            if number > 1 {
                self.advance_minishop_primary(id, number - 1, seconds)?;
            }
            self.advance_minishop_references(id, seconds as f32)?;
            self.residents
                .get_mut(&id.serial)
                .unwrap()
                .minishop
                .as_mut()
                .unwrap()
                .component_frame = number;
            Ok(())
        })();
        if let Err(ref error) = result {
            self.residents
                .get_mut(&id.serial)
                .unwrap()
                .minishop
                .as_mut()
                .unwrap()
                .failure = Some(error.clone());
        }
        result
    }
    /// Common numeric animation/reference phase for the acquired event-free
    /// shop clips. A source event needs its actual consumer, never a no-op.
    pub fn advance_minishop_references(&mut self, id: Id, seconds: f32) -> Result<(), String> {
        self.check_minishop(id)?;
        let actor = self.get(id).unwrap();
        let owner = actor
            .minishop
            .as_ref()
            .ok_or("shop primary uninitialized")?;
        if owner.failure.is_some() {
            return Err("shop primary failed; cancellation required".into());
        }
        let mut channels = actor.channels.ok_or("shop channels absent")?;
        let spec = self.specification(id).ok_or("shop specification absent")?;
        for channel in &channels {
            if channel[0] < 254
                && spec
                    .metadata
                    .events
                    .iter()
                    .any(|t| u32::from(t.slot) == channel[0] && !t.events.is_empty())
            {
                return Err("shop animation requires its actual source event consumers".into());
            }
        }
        let mut durations = vec![None; 256];
        for (&slot, descriptor) in &spec.animations {
            durations[usize::from(slot)] = Some(descriptor.template.duration);
        }
        let tick = crate::animation_channels::advance(
            &mut channels,
            &durations,
            [],
            seconds,
            crate::arithmetic::Precision::Double53,
        )
        .map_err(str::to_owned)?;
        if tick.missing != 0 {
            return Err("shop animation descriptor absent".into());
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        actor.channels = Some(channels);
        actor.construction_fields.as_mut().unwrap().channels = channels;
        let result: Result<(), String> = (|| {
            if !self
                .specification(id)
                .unwrap()
                .metadata
                .references
                .names
                .is_empty()
            {
                self.update_current_references(id)?;
            }
            self.prepare_actor_affine(id)?;
            self.current_reference_point(id, 0)?;
            Ok(())
        })();
        if let Err(ref error) = result {
            self.residents
                .get_mut(&id.serial)
                .unwrap()
                .minishop
                .as_mut()
                .unwrap()
                .failure = Some(error.clone());
        }
        result
    }
    /// Actual offline stock-use notice, separate from a player grant/purchase.
    pub fn apply_minishop_use_notice(
        &mut self,
        id: Id,
        customer: crate::minishop::Customer,
        icon: i32,
        cooldown: f32,
    ) -> Result<Option<usize>, String> {
        self.check_minishop(id)?;
        let owner = self
            .get(id)
            .unwrap()
            .minishop
            .as_ref()
            .ok_or("shop primary uninitialized")?;
        if owner.failure.is_some() {
            return Err("shop primary failed; cancellation required".into());
        }
        let actor = self.residents.get_mut(&id.serial).unwrap();
        crate::minishop::apply_use_notice(
            actor.seed.storage.data_mut().unwrap(),
            102,
            Profile::Debug,
            customer,
            icon,
            cooldown,
        )
    }
}
