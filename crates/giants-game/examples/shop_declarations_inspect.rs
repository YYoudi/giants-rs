//! Read-only authored mini-shop inventory. No entry, purchase or callback proof.
//! Redirect supplied-installation data to private research storage.
use giants_game::{
    mission_loading, mission_selection::MissionMenu, scene_resources::SourcePlacement,
};
use std::{env, fs, path::PathBuf};

fn show(key: &str, source: &SourcePlacement) -> Result<(), String> {
    let seed = source.state_seed.as_ref().map_err(Clone::clone)?;
    if seed.storage.state() != 102 {
        return Ok(());
    }
    let body = seed.storage.data().ok_or("shop source payload absent")?;
    let word = |at: usize| -> Result<i32, String> {
        Ok(i32::from_le_bytes(
            body.get(at..at + 4)
                .ok_or("shop source payload truncated")?
                .try_into()
                .unwrap(),
        ))
    };
    println!(
        "source={key} class={} profile={:?} position={:?}",
        source.class,
        seed.storage.profile(),
        source.position
    );
    // The existing mission-state writer supplies two explicitly ordered lists;
    // this projection is not a live shop's availability or an initialized owner.
    for base in [0, 164] {
        let count = word(base)?;
        if !(0..=20).contains(&count) {
            return Err("source shop list outside acquired mission-write capacity".into());
        }
        let icons = (0..count as usize)
            .map(|i| word(base + 4 + i * 4))
            .collect::<Result<Vec<_>, _>>()?;
        println!("  list_offset={base} count={count} icons={icons:?}");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected supplied game folder")?);
    let world = args.next().ok_or("expected world identifier")?;
    if world.is_empty()
        || !world
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("invalid world identifier".into());
    }
    let index: usize = args.next().ok_or("expected menu index")?.parse()?;
    let menu = MissionMenu::parse(
        &fs::read(root.join("Bin").join(format!("w_{world}.bin")))?,
        0,
        true,
    )?;
    let packet = mission_loading::prepare(&root, menu.request(&world, index)?)?;
    let plan = packet.instance_plan(&root, "English")?;
    for entry in &plan.entries {
        if let Ok(source) = &entry.source {
            show(&format!("mission:{}", entry.index), source)?;
        }
    }
    for (index, entry) in plan.world_entries.iter().enumerate() {
        if let Ok(source) = entry.class_input() {
            show(&format!("world:{index}"), source)?;
        }
    }
    Ok(())
}
