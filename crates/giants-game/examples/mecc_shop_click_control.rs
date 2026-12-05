//! Weapon-click store/feedback-request comparison; no audio/GUI acknowledgement.
use std::{
    env, fs,
    io::{self, BufRead},
};
fn decode(s: &str, n: usize) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if s.len() != n * 2 {
        return Err("comparison payload length".into());
    }
    Ok(s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16))
        .collect::<Result<Vec<_>, _>>()?)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::args().nth(1).ok_or("expected supplied game folder")?;
    let catalog = giants_formats::weapons::parse_with_profile(
        &fs::read(std::path::Path::new(&root).join("Bin/weapondefs.bin"))?,
        giants_formats::weapons::Profile::Debug,
    )?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        let values = line.split_whitespace().collect::<Vec<_>>();
        if values.len() != 7 {
            return Err("expected icon, pressed, three actual displayed choices, player payload, stock payload".into());
        }
        let mut data = decode(values[5], 524)?;
        let stock = giants_game::minishop::Stock::read(
            &decode(values[6], 328)?,
            102,
            giants_game::state_storage::Profile::Debug,
        )?;
        let result = giants_game::mecc_shop::weapon_click(
            &mut data,
            &stock,
            &catalog,
            values[0].parse()?,
            values[1] == "1",
            [values[2].parse()?, values[3].parse()?, values[4].parse()?],
        )?;
        print!(
            "{} {} {} ",
            result.sound.map_or_else(|| "-".into(), |s| s.to_string()),
            u8::from(result.granted),
            result.effective_icon
        );
        println!(
            "{}",
            data.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    Ok(())
}
