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
    let platforms = match args.next().as_deref() {
        None => false,
        Some("--platforms") => true,
        _ => return Err("expected --platforms or no further arguments".into()),
    };
    let menu = MissionMenu::parse(
        &fs::read(root.join("Bin").join(format!("w_{world}.bin")))?,
        0,
        true,
    )?;
    let packet = mission_loading::prepare(&root, menu.request(&world, index)?)?;
    let plan = packet.instance_plan(&root, "English")?;
    let mission = packet.mission.as_ref().ok_or("mission absent")?;
    let scenario = packet.scenario_index.ok_or("scenario identity absent")?;
    let record = packet
        .world
        .as_ref()
        .ok_or("world absent")?
        .scenarios
        .get(scenario)
        .ok_or("scenario record absent")?;
    println!(
        "scenario={scenario} kind={} required={} mission_slot={}",
        record.kind,
        record.parameter as i32,
        giants_game::mission_slot::index(
            packet.world.as_ref().unwrap(),
            &packet.request.mission_name
        )?
    );
    match giants_game::mission_objectives::Program::prepare(&packet, &plan) {
        Ok(program) => println!(
            "program=acquired proximity={} passive={} death={} quota={:?}",
            program.targets.len(),
            program.passive_targets.len(),
            program.death_targets.len(),
            program.quota
        ),
        Err(reason) => {
            println!("program=unavailable reason={reason}; no producer or completion inferred")
        }
    }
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
                "class={} state={:?} selector={:?} word174={:?} personality={:#x}",
                source.class,
                source.state_seed.as_ref().map(|seed| seed.storage.state()),
                source.mission_selector,
                source.mission_word_174,
                source.direct_flags.personality
            );
        }
    }
    if platforms {
        let world = packet.world_asset(&root)?;
        let prepared =
            giants_game::declared_mesh_scene::prepare_platform_candidates(&plan, &world.terrain);
        println!(
            "platform_candidates={} unresolved_geometry={}",
            prepared.objects.len(),
            prepared.needs.len()
        );
        for (mesh, record) in prepared.objects.iter().zip(&prepared.records) {
            println!(
                "platform id={} key={:?} class={} state={} flags={} collision={} footprint={}",
                mesh.fields.id,
                record.key,
                record.class,
                record.instance.state,
                mesh.fields.object_flags,
                mesh.fields.collision_flags,
                record.instance.footprint
            );
        }
    }
    Ok(())
}
