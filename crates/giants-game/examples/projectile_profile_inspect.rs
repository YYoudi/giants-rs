//! Read-only supplied projectile constructor/resource metadata. Keep output
//! private: declarations do not establish native construction or behavior.
use giants_game::{
    actor_fields::Fields,
    scene_resources::SceneResources,
    state_storage::{Profile, Seed},
};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected supplied game folder")?);
    let resources = SceneResources::load(&root, "w_Story2.bin", "English")?;
    let declarations = giants_game::projectile_definition::DebugDefinitions::parse(&fs::read(
        root.join("Bin/weapondefs.bin"),
    )?)?;
    for arg in args {
        let icon = arg.parse::<i32>()?;
        let selector = declarations
            .catalog
            .icons
            .get(&icon)
            .ok_or("icon absent")?
            .projectile;
        let definition = declarations
            .entries
            .get(&selector)
            .ok_or("projectile absent")?;
        let class = definition.class();
        let binding = resources
            .classes
            .models
            .first_selection(class)
            .ok_or("class selection absent")?
            .as_ref()
            .map_err(Clone::clone)?;
        println!(
            "metadata\t{class}\t{}\t{}\t{}",
            binding.class_catalog.file_name().unwrap().to_string_lossy(),
            binding.spec_id,
            binding.spec_catalog.file_name().unwrap().to_string_lossy()
        );
        let program = resources
            .classes
            .models
            .first_program(class)
            .ok_or("class absent")?
            .program
            .as_ref()
            .map_err(Clone::clone)?;
        let seed = Seed::from_program_for(
            program,
            Profile::Debug,
            giants_game::arithmetic::Precision::Double53,
        )?;
        let specification =
            giants_game::specification::Prepared::load_registered(&resources, class)?;
        let fields = Fields::load(&resources, class, &specification)?;
        println!(
            "resources class={class} channels={:?} descriptors={:?} needs={:?}",
            fields.channels,
            specification.animations.keys().collect::<Vec<_>>(),
            specification.needs
        );
        println!(
            "icon={icon} selector={selector} class={class} state={} storage={} diagnostics={:?} unresolved={:?} configuration={:?} response_flags={:#x} effects={:?}",
            seed.storage.state(),
            seed.storage.data().map_or(0, <[u8]>::len),
            seed.diagnostics,
            seed.unresolved,
            fields.configuration,
            fields.response_flags,
            (0..6).map(|i| definition.effect(i)).collect::<Vec<_>>()
        );
    }
    Ok(())
}
