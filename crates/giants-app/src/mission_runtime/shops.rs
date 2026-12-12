//! Common-runtime shop adapters over actual declarations and controlled motion.
//! These return requests/data; they never acknowledge an absent GUI or sound.
use super::*;

pub(crate) struct ShopEntry {
    pub ticket: u64,
    pub player: ActorId,
    pub shop: ActorId,
    pub step: u64,
    pub allowed: bool,
}
impl Runtime {
    pub(crate) fn prepare_selected_weapon_art(
        &self,
        ticket: u64,
        icon: i32,
        root: &std::path::Path,
    ) -> Result<giants_game::held_weapon::Arsenal, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("weapon equipment ticket absent")?;
        let player = active.player_owner()?;
        let slots = active.resident_states.mecc_weapon_slots(player)?;
        if slots.icons[slots.selected] != icon || !slots.owns(icon) {
            return Err("weapon art requires the actual selected owned inventory item".into());
        }
        let catalog = giants_formats::weapons::parse_with_profile(
            &std::fs::read(root.join("Bin/weapondefs.bin")).map_err(|e| e.to_string())?,
            giants_formats::weapons::Profile::Debug,
        )
        .map_err(|e| e.to_string())?;
        giants_game::held_weapon::Weapon::load_arsenal(
            active.payload.plan.resources(),
            &catalog,
            icon,
        )
        .map_err(|e| e.to_string())
    }
    pub(crate) fn prepare_weapon_shops(
        &mut self,
        ticket: u64,
        root: &std::path::Path,
    ) -> Result<Vec<ActorId>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("shop preparation ticket absent")?;
        let player = active.player_owner()?;
        if active.resident_states.get(player).unwrap().class != 2 {
            return Err("Mecc shop adapter requires the actual Mecc player".into());
        }
        let ids = active
            .resident_states
            .list(1)
            .into_iter()
            .filter(|&id| {
                active
                    .resident_states
                    .get(id)
                    .is_some_and(|a| a.class == 1092 && a.seed.storage.state() == 102)
            })
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return Ok(ids);
        }
        let globals = giants_formats::global_data::parse(
            &std::fs::read(root.join("Bin/GData.gbn")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let mut throw = [0f32; 4];
        for (value, at) in throw.iter_mut().zip([0x155c, 0x154c, 0x1054, 0x1058]) {
            *value = globals.scalar(at).map_err(|e| e.to_string())?;
        }
        *THROW_GLOBALS.lock().unwrap_or_else(|p| p.into_inner()) = Some(throw);
        for &id in &ids {
            active
                .resident_states
                .prepare_minishop_primary(id, &globals)?;
        }
        Ok(ids)
    }
    pub(crate) fn advance_weapon_shops(
        &mut self,
        ticket: u64,
        step: u64,
        seconds: f32,
    ) -> Result<(), String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("shop step ticket absent")?;
        let areas = active.payload.signals.areas.snapshot(|id| {
            active
                .resident_states
                .get(id)
                .and_then(|a| a.construction_fields.as_ref())
                .map(|f| f.dispatch_context)
                .ok_or_else(|| "shop slow-area owner absent".into())
        })?;
        for id in active.resident_states.list(1) {
            if active
                .resident_states
                .get(id)
                .is_some_and(|a| a.class == 1092 && a.seed.storage.state() == 102)
            {
                active
                    .resident_states
                    .advance_minishop_components(id, step, seconds, &areas)?;
            }
        }
        Ok(())
    }
    pub(crate) fn weapon_shop_snapshot(
        &self,
        ticket: u64,
        shop: ActorId,
    ) -> Result<giants_game::resident_states::MinishopSnapshot, String> {
        self.active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("shop view ticket absent")?
            .resident_states
            .minishop_snapshot(shop)
    }
    pub(crate) fn weapon_shop_entries(
        &self,
        ticket: u64,
        step: u64,
    ) -> Result<Vec<ShopEntry>, String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("shop entry ticket absent")?;
        let player = active.player_owner()?;
        if active.controlled_mecc_owner != Some(player) {
            return Err("shop crossing requires actual ordinary controlled movement".into());
        }
        active
            .resident_states
            .controlled_mecc_motion(player, step)?;
        let health = active.resident_states.mecc_health(player)?;
        let fields = active
            .resident_states
            .get(player)
            .unwrap()
            .construction_fields
            .as_ref()
            .ok_or("shop player fields absent")?;
        if health.damage >= health.limit || fields.control_flags & 0x20000 != 0 {
            return Ok(Vec::new());
        }
        let mut requests = Vec::new();
        for id in active.resident_states.list(1) {
            let actor = active.resident_states.get(id).unwrap();
            if actor.class != 1092 || actor.seed.storage.state() != 102 {
                continue;
            }
            let shop = active.resident_states.minishop_snapshot(id)?;
            if shop.component_frame != step {
                return Err("shop anchor does not belong to this controlled frame".into());
            }
            if shop.damage >= shop.limit
                || !giants_game::minishop::crossed_entry(
                    fields.position,
                    fields.current,
                    shop.anchor,
                )?
            {
                continue;
            }
            let allowed = shop.context == 0 || shop.context == fields.dispatch_context;
            requests.push(ShopEntry {
                ticket,
                player,
                shop: id,
                step,
                allowed,
            });
            if allowed {
                break;
            }
        }
        Ok(requests)
    }
    /// Item slots and the grenade, mine and flare counts of the player.
    pub(crate) fn weapon_shop_items(&self, ticket: u64) -> Result<([i32; 3], [i32; 3]), String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.ticket == ticket)
            .ok_or("shop items ticket absent")?;
        let player = active.player_owner()?;
        active.resident_states.mecc_items(player)
    }
    /// One physical step of the controlled Mecc's grenade throw wind-up, with
    /// an optional new request. The launch of the projectile is not acquired;
    /// a decided throw is reported and changes no inventory.
    pub(crate) fn step_controlled_throw(
        &mut self,
        ticket: u64,
        step: u64,
        seconds: f32,
        request: Option<i32>,
    ) -> Result<Option<(i32, f32)>, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("throw ticket absent")?;
        let owner = active.player_owner()?;
        if active.owned_mecc.is_some() || active.controlled_mecc_owner != Some(owner) {
            return Err("throw step requires its ordinary controlled Mecc owner".into());
        }
        // The shops are prepared after the first mission steps; without a
        // request there is nothing to advance until then.
        let Some([limit, windup, grenade, mine]) =
            *THROW_GLOBALS.lock().unwrap_or_else(|p| p.into_inner())
        else {
            if request.is_some() {
                return Err("throw request before the shop preparation of this mission".into());
            }
            return Ok(None);
        };
        let before = active.resident_states.mecc_items(owner)?;
        let timer = active.resident_states.mecc_throw_timer(owner)?;
        if let Some(icon) = request {
            let accepted = active
                .resident_states
                .mecc_request_throw(owner, icon, limit)?;
            println!(
                "mission_throw_request ticket={ticket} step={step} icon={icon} accepted={accepted} timer={timer} held={:?}",
                before.0
            );
        }
        let decision = active
            .resident_states
            .mecc_advance_throw(owner, seconds, windup, grenade, mine)?;
        Ok(match decision {
            giants_game::mecc_other_inventory::Throw::Ready { icon, speed } => {
                let after = active.resident_states.mecc_items(owner)?;
                debug_assert_eq!(before, after);
                Some((icon, speed))
            }
            _ => None,
        })
    }
    pub(crate) fn weapon_shop_click(
        &mut self,
        ticket: u64,
        shop: ActorId,
        icon: i32,
        pressed: bool,
        displayed: [i32; 3],
        catalog: &giants_formats::weapons::Catalog,
    ) -> Result<giants_game::mecc_shop::Click, String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.ticket == ticket)
            .ok_or("shop click ticket absent")?;
        let player = active.player_owner()?;
        active
            .resident_states
            .apply_minishop_weapon_click(shop, player, icon, pressed, displayed, catalog)
    }
}

/// Request limit, wind-up duration and the grenade and mine launch speeds of
/// the supplied global table, read when the mission's shops are prepared.
static THROW_GLOBALS: std::sync::Mutex<Option<[f32; 4]>> = std::sync::Mutex::new(None);
