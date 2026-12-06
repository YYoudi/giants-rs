//! Inventory-component comparison endpoint, not ordinary shop acceptance.
use std::{
    env, fs,
    io::{self, BufRead},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::args().nth(1).ok_or("expected supplied game folder")?;
    let bytes = fs::read(std::path::Path::new(&root).join("Bin/weapondefs.bin"))?;
    let catalog = giants_formats::weapons::parse_with_profile(
        &bytes,
        giants_formats::weapons::Profile::Debug,
    )?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.len() != 5 || !matches!(words[4].len(), 1024 | 1048) {
            return Err("expected operation, icon, slot, quantity and 512/524-byte payload".into());
        }
        let mut data = words[4]
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16))
            .collect::<Result<Vec<_>, _>>()?;
        let icon = words[1].parse()?;
        match words[0] {
            "cycle" => {
                let direction = if icon == 0 {
                    giants_game::mecc_weapon_inventory::Direction::Backward
                } else {
                    giants_game::mecc_weapon_inventory::Direction::Forward
                };
                let cycle =
                    giants_game::mecc_weapon_inventory::cycle_component(2, &mut data, direction)?;
                println!(
                    "{} {} {} {} {}",
                    cycle.icon,
                    cycle.slots.selected,
                    u8::from(cycle.moved),
                    cycle.sound.map_or(-1, |s| s as i32),
                    data.iter().map(|b| format!("{b:02x}")).collect::<String>()
                );
            }
            "admit" => {
                let result =
                    giants_game::mecc_weapon_inventory::admission(2, &data, icon, &catalog)?;
                println!("{} {}", u8::from(result.accepted), result.effective_icon);
            }
            "grant" => {
                let slot: i32 = words[2].parse()?;
                let slot = if slot == -1 {
                    None
                } else {
                    Some(usize::try_from(slot)?)
                };
                giants_game::mecc_weapon_inventory::grant_component(
                    2,
                    &mut data,
                    icon,
                    slot,
                    words[3].parse()?,
                    &catalog,
                )?;
                println!(
                    "{}",
                    data.iter().map(|b| format!("{b:02x}")).collect::<String>()
                );
            }
            _ => return Err("unknown comparison operation".into()),
        }
    }
    Ok(())
}
