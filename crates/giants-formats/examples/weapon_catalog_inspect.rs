//! Read-only supplied weapon/icon declaration inventory; no firing or grant.
//! Keep installation-derived output in private research storage.
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected supplied game folder")?);
    let ids = args
        .map(|s| s.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;
    let bytes = fs::read(root.join("Bin/weapondefs.bin"))?;
    let catalog = giants_formats::weapons::parse_with_profile(
        &bytes,
        giants_formats::weapons::Profile::Debug,
    )?;
    for (id, icon) in &catalog.icons {
        if !ids.is_empty() && !ids.contains(id) {
            continue;
        }
        println!(
            "icon={id} text_key={:?} projectile={} weight={} player_type={:?}",
            icon.description, icon.projectile, icon.weight, icon.player_type
        );
        for at in &icon.records {
            let record = catalog
                .records
                .iter()
                .find(|r| r.offset == *at)
                .ok_or("icon record absent")?;
            if record.opcode != 0x30 {
                println!("  opcode={:#x} operands={:?}", record.opcode, record.args);
            }
        }
        if let Some(projectile) = catalog.projectiles.get(&icon.projectile) {
            println!(
                "  class={} flags={:#x} interval={} damage={} speed={} gravity={} range={} lifetime={} effects={:?}",
                projectile.class,
                projectile.flags,
                projectile.interval,
                projectile.direct_damage,
                projectile.launch_speed,
                projectile.gravity_mass,
                projectile.range,
                projectile.lifetime,
                projectile.effects
            );
        }
    }
    Ok(())
}
