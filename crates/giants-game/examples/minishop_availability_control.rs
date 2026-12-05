//! Private native comparison endpoint; no player grants or shop entry.
use giants_game::{minishop, state_storage::Profile};
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.len() != 7 || words[6].len() != 656 {
            return Err(
                "expected family, icon, three current choices, network flag and stock".into(),
            );
        }
        let customer = match words[0] {
            "0" => minishop::Customer::Mecc,
            "1" => minishop::Customer::Delphi,
            _ => return Err("unsupported comparison customer".into()),
        };
        let data = words[6]
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16))
            .collect::<Result<Vec<_>, _>>()?;
        let stock = minishop::Stock::read(&data, 102, Profile::Debug)?;
        let current = [words[2].parse()?, words[3].parse()?, words[4].parse()?];
        let networked = match words[5] {
            "0" => false,
            "1" => true,
            _ => return Err("expected explicit network flag".into()),
        };
        println!(
            "{}",
            u8::from(stock.available(customer, words[1].parse()?, current, networked)?)
        );
    }
    Ok(())
}
