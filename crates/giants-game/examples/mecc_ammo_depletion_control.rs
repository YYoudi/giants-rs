//! Supplied empty-area local clock and native weapon-depletion comparison.
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.len() != 4 || words[3].len() != 1048 {
            return Err("expected state, icon, global seconds bits and 524-byte payload".into());
        }
        let mut data = words[3]
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16))
            .collect::<Result<Vec<_>, _>>()?;
        let global = f32::from_bits(u32::from_str_radix(words[2], 16)?);
        let seconds = giants_game::object_time::seconds(
            global,
            Some(giants_game::object_time::Sample {
                owner: 0,
                position: [0.; 3],
            }),
            None,
            &[],
        );
        giants_game::mecc_ammunition::consume_weapon(
            words[0].parse()?,
            &mut data,
            words[1].parse()?,
            seconds,
        )?;
        println!(
            "{}",
            data.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    Ok(())
}
