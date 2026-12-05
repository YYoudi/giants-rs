//! Supplied numeric native comparison; no ordinary firing acknowledgement.
use std::io::{self, BufRead};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.len() != 8 {
            return Err("expected six point words and two ordered random draws".into());
        }
        let points = words[..6]
            .iter()
            .map(|w| u32::from_str_radix(w, 16).map(f32::from_bits))
            .collect::<Result<Vec<_>, _>>()?;
        let point = giants_game::mecc_shot_spread::apply(
            points[..3].try_into()?,
            points[3..].try_into()?,
            [words[6].parse()?, words[7].parse()?],
        )?;
        println!(
            "{:08x} {:08x} {:08x}",
            point[0].to_bits(),
            point[1].to_bits(),
            point[2].to_bits()
        );
    }
    Ok(())
}
