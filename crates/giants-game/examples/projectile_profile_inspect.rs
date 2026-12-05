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
        if env::var("GIANTS_INSPECT_PROJECTILE_MODELS").as_deref() == Ok("1") {
            let model = resources
                .model_slot_for_body(
                    class,
                    0,
                    giants_game::scene_resources::TextureEncoding::Rgb565OrArgb4444,
                )?
                .ok_or("model absent")?;
            println!(
                "model class={class} normals={} parts={} materials={:?}",
                model.mesh.normal_count,
                model.mesh.subobjects.len(),
                model
                    .mesh
                    .subobjects
                    .iter()
                    .map(|p| p.material.flags)
                    .collect::<Vec<_>>()
            );
        }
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
        if env::var("GIANTS_INSPECT_PROJECTILE_EFFECTS").as_deref() == Ok("1") {
            let image = &resources
                .classes
                .models
                .effects
                .last()
                .ok_or("active effect image absent")?
                .image;
            for slot in 0..6 {
                let Some(name) = definition.effect(slot) else {
                    continue;
                };
                let (_, entry) = image.find(name).ok_or("effect absent")?;
                let program = image.program(entry.offset)?;
                for record in program.records.iter().filter(|r| r.opcode == 0x10) {
                    let tail = record.bytes.get(5..).ok_or("child operand truncated")?;
                    let end = tail
                        .iter()
                        .position(|v| *v == 0)
                        .ok_or("child name unterminated")?;
                    let child = std::str::from_utf8(&tail[..end])?;
                    let (_, entry) = image.find(child).ok_or("child effect absent")?;
                    let child_program = image.program(entry.offset)?;
                    println!(
                        "effect_child parent={name} child={child} opcodes={:?}",
                        child_program
                            .records
                            .iter()
                            .map(|r| r.opcode)
                            .collect::<Vec<_>>()
                    );
                }
                let plan = giants_game::effect_burst::Plan::project(image, name)
                    .and_then(|p| p.create(&mut 1))
                    .map(|spawns| spawns.len());
                let mixed = giants_game::effect_scene::Plan::project(image, name)
                    .map(|p| p.requires_external_resume());
                println!("effect_mixed name={name} requires_resume={mixed:?}");
                println!(
                    "effect icon={icon} slot={slot} name={name} opcodes={:?} burst_profile={plan:?}",
                    program.records.iter().map(|r| r.opcode).collect::<Vec<_>>()
                );
            }
        }
    }
    Ok(())
}
