//! Explicit icon writes for comparison with an external declaration interpreter.
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("expected declaration file")?;
    let bytes = fs::read(path)?;
    let catalog = giants_formats::weapons::parse_with_profile(
        &bytes,
        giants_formats::weapons::Profile::Debug,
    )?;
    for (id, icon) in catalog.icons {
        let fields = icon.shop;
        print!("{id}");
        for field in [
            fields.style,
            fields.wield_class,
            fields.pickup_class,
            fields.ammo_icon,
            fields.max_ammo,
            fields.give_ammo,
            fields.menu_type,
        ] {
            match field {
                Some(value) => print!("\t{value}"),
                None => print!("\t-"),
            }
        }
        println!();
    }
    Ok(())
}
