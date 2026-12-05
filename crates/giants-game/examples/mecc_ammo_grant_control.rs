//! Ammunition-store comparison, separate from a complete purchase transaction.
use std::{
    env, fs,
    io::{self, BufRead},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::args().nth(1).ok_or("expected supplied game folder")?;
    let bytes = fs::read(std::path::Path::new(&root).join("Bin/weapondefs.bin"))?;
    let catalog = giants_formats::weapons::parse_with_profile(
        &bytes,
        giants_formats::weapons::Profile::Debug,
    )?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.len() != 3 || words[2].len() != 1024 {
            return Err("expected icon, quantity and complete supplied 512-byte payload".into());
        }
        let mut data = words[2]
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16))
            .collect::<Result<Vec<_>, _>>()?;
        giants_game::mecc_ammunition::add_declared(
            2,
            &mut data,
            words[0].parse()?,
            words[1].parse()?,
            &catalog,
        )?;
        println!(
            "{}",
            data.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    Ok(())
}
