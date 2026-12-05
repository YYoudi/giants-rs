//! Private inspection stream of supplied artwork; redirect outside Git.
//! Each requested image emits width/height/byte length (u32 LE), then RGBA.
use std::{
    env,
    io::{self, Write},
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected supplied game folder")?);
    let names = args.collect::<Vec<_>>();
    let borrowed = names.iter().map(String::as_str).collect::<Vec<_>>();
    let art = giants_game::menu_art::Art::load(&root, &borrowed)?;
    let mut output = io::stdout().lock();
    for name in names {
        let image = art.get(&name).ok_or("requested texture absent")?;
        for word in [image.width, image.height, u32::try_from(image.rgba.len())?] {
            output.write_all(&word.to_le_bytes())?;
        }
        output.write_all(&image.rgba)?;
    }
    Ok(())
}
