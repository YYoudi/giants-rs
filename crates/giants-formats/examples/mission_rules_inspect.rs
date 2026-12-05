//! Read-only declaration inventory. This executes no predicates or callbacks.
//! Keep output derived from a supplied installation in a private research folder.
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(
        args.next()
            .ok_or("expected game folder and world identifiers")?,
    );
    let worlds: Vec<_> = args.collect();
    if worlds.is_empty() {
        return Err("expected at least one world identifier".into());
    }
    let text_bytes = fs::read(root.join("Bin/GTextEnglish.bin"))?;
    let text = giants_formats::gtext::Catalog::parse(&text_bytes)?;
    let text_table = giants_formats::gtext::parse(&text_bytes)?;
    for name in worlds {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("expected a world identifier".into());
        }
        let world = giants_formats::world::parse_world(&fs::read(
            root.join("Bin").join(format!("w_{name}.bin")),
        )?)?;
        println!("world={name} entry_poses={:?}", world.entry_poses);
        for (index, scenario) in world.scenarios.iter().enumerate() {
            if scenario.kind != 2 {
                continue;
            }
            let title = text.get(scenario.name.as_bytes()).unwrap_or_default();
            println!(
                "world={name} scenario_index={index} required={} name={} title={:?}",
                scenario.parameter,
                scenario.name,
                String::from_utf8_lossy(title)
            );
            let mission = giants_formats::mission::parse(&fs::read(
                root.join("Bin").join(format!("wm_{}.bin", scenario.name)),
            )?)?;
            println!("  slots={:?}", mission.slot_writes);
            println!("  starts={:?}", mission.starts);
            for mark in &mission.objective_marks {
                let placement = match mark.object {
                    giants_formats::mission::ObjectRef::Placement(i) => mission.placements.get(i),
                    _ => None,
                };
                println!(
                    "  mark offset={} object={:?} value={} placement={placement:?}",
                    mark.source_offset, mark.object, mark.value
                );
                println!(
                    "    selectors={:?}",
                    mission
                        .object_selectors
                        .iter()
                        .filter(|w| w.object == mark.object)
                        .collect::<Vec<_>>()
                );
                println!(
                    "    states={:?}",
                    mission
                        .state_writes
                        .iter()
                        .filter(|w| w.object == mark.object)
                        .collect::<Vec<_>>()
                );
            }
            for (key, value) in &text_table {
                if key
                    .to_ascii_lowercase()
                    .starts_with(scenario.name.to_ascii_lowercase().as_bytes())
                {
                    println!(
                        "  text {:?}={:?}",
                        String::from_utf8_lossy(key),
                        String::from_utf8_lossy(value)
                    );
                }
            }
        }
    }
    Ok(())
}
