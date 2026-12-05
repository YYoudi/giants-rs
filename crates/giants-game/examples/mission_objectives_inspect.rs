//! Read-only inspection of authored objective owners, without gameplay credit.
//! Redirect installation-derived output to private research storage.
use giants_game::{mission_loading, mission_selection::MissionMenu};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected game folder")?);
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
    let mission = packet.mission.as_ref().ok_or("mission absent")?;
    for mark in &mission.objective_marks {
        println!("mark={mark:?}");
        if let giants_formats::mission::ObjectRef::Placement(i) = mark.object {
            let source = plan
                .entries
                .get(i)
                .ok_or("placement absent")?
                .source
                .as_ref()
                .map_err(Clone::clone)?;
            println!(
                "class={} state={:?} selector={:?} word174={:?}",
                source.class,
                source.state_seed.as_ref().map(|seed| seed.storage.state()),
                source.mission_selector,
                source.mission_word_174
            );
        }
    }
    Ok(())
}
