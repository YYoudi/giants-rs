//! Text-only comparison endpoint for private original-PC stock controls.
use giants_game::{minishop, state_storage::Profile};
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.len() != 4 || words[3].len() != 656 {
            return Err("expected customer, icon, cooldown bits and complete stock payload".into());
        }
        let customer = match words[0] {
            "0" => minishop::Customer::Mecc,
            "1" => minishop::Customer::Delphi,
            _ => return Err("unsupported comparison customer".into()),
        };
        let icon = words[1].parse()?;
        let cooldown = f32::from_bits(u32::from_str_radix(words[2], 16)?);
        let mut data = words[3]
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16))
            .collect::<Result<Vec<_>, _>>()?;
        minishop::apply_use_notice(&mut data, 102, Profile::Debug, customer, icon, cooldown)?;
        println!(
            "{}",
            data.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    Ok(())
}
