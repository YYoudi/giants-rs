//! Read-only supplied weapon/model preparation; not firing or fidelity proof.
use std::{env, fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected supplied game folder")?);
    let resources =
        giants_game::scene_resources::SceneResources::load(&root, "w_Story2.bin", "English")?;
    let catalog = giants_formats::weapons::parse_with_profile(
        &fs::read(root.join("Bin/weapondefs.bin"))?,
        giants_formats::weapons::Profile::Debug,
    )?;
    let menu = giants_game::mission_selection::MissionMenu::parse(
        &fs::read(root.join("Bin/w_Story2.bin"))?,
        0,
        true,
    )?;
    let packet = giants_game::mission_loading::prepare(&root, menu.request("Story2", 3)?)?;
    let plan = packet.instance_plan(&root, "English")?;
    let player = giants_game::player_initial::Prepared::load(
        &root,
        &plan,
        packet.world.as_ref().ok_or("source world absent")?,
        packet.mission.as_ref().ok_or("source mission absent")?,
    )?;
    for arg in args {
        let icon = arg.parse::<i32>()?;
        let item = catalog.icons.get(&icon).ok_or("supplied icon absent")?;
        let class = giants_game::held_weapon::wield_class(&catalog, icon, true)?;
        let model = resources.model_rgb565(class, 0)?;
        let passes = model
            .mesh
            .subobjects
            .iter()
            .map(|p| {
                format!(
                    "{:08x}/alpha={}",
                    p.material.flags,
                    model.alpha_textures.contains(&p.material.texture)
                )
            })
            .collect::<Vec<_>>();
        println!("icon={icon} model={} passes={passes:?}", model.name);
        match giants_game::held_weapon::Weapon::load_arsenal(&resources, &catalog, icon) {
            Ok(prepared) => {
                let held = &prepared.weapon;
                println!(
                    "icon={icon} projectile={} class={} model={} parts={} references={} scale_bits={:08x} prepared=true",
                    item.projectile,
                    held.class,
                    held.model.name,
                    held.model.mesh.subobjects.len(),
                    held.references.len(),
                    held.scale.to_bits()
                );
                println!(
                    "surfaces={:?} normals={}",
                    prepared.surfaces,
                    prepared.normals.len()
                );
                match held
                    .matrix(
                        &player.animation,
                        &player.tree,
                        player.animation.timeline[0],
                        player.matrix,
                        player.scale,
                    )
                    .and_then(|matrix| held.muzzle(matrix).map_err(Into::into))
                {
                    Ok(muzzle) => {
                        println!("icon={icon} initial_body_attachment=true muzzle={muzzle:?}")
                    }
                    Err(error) => {
                        println!("icon={icon} initial_body_attachment=false reason={error}")
                    }
                }
            }
            Err(error) => println!(
                "icon={icon} projectile={} prepared=false reason={error}",
                item.projectile
            ),
        }
    }
    Ok(())
}
