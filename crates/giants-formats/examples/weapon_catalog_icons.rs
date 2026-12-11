//! Read-only list of the declared icons of a supplied weapon catalog. Declared
//! fields only: an admitted shop entry is not a purchase, wield or effect proof.
use std::{env, fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let path = PathBuf::from(args.next().ok_or("expected supplied weapondefs.bin")?);
    let profile = match args.next().as_deref() {
        Some("debug") => giants_formats::weapons::Profile::Debug,
        Some(other) => return Err(format!("unknown profile {other:?}").into()),
        None => giants_formats::weapons::Profile::Gog,
    };
    let catalog = giants_formats::weapons::parse_with_profile(&fs::read(path)?, profile)?;
    println!("icons={}", catalog.icons.len());
    for (&id, icon) in &catalog.icons {
        let s = icon.shop;
        println!(
            "icon={id} description={:?} projectile={} weight={} player_type={:?} style={:?} wield_class={:?} pickup_class={:?} ammo_icon={:?} max_ammo={:?} give_ammo={:?} menu_type={:?}",
            icon.description,
            icon.projectile,
            icon.weight,
            icon.player_type,
            s.style,
            s.wield_class,
            s.pickup_class,
            s.ammo_icon,
            s.max_ammo,
            s.give_ammo,
            s.menu_type,
        );
    }
    Ok(())
}
