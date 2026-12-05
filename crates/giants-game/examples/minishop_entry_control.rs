//! Entry geometry comparison only; no source anchor, authority or GUI fabricated.
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let values = line?
            .split_whitespace()
            .map(|s| u32::from_str_radix(s, 16).map(f32::from_bits))
            .collect::<Result<Vec<_>, _>>()?;
        if values.len() != 9 {
            return Err("expected current/history/anchor coordinate bits".into());
        }
        println!(
            "{}",
            u8::from(giants_game::minishop::crossed_entry(
                values[..3].try_into()?,
                values[3..6].try_into()?,
                values[6..].try_into()?
            )?)
        );
    }
    Ok(())
}
