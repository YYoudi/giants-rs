//! Offline primary numeric comparison; no ordinary shop access/GUI acceptance.
use std::io::{self, BufRead};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        match words.first().copied() {
            Some("init") if words.len() == 38 => {
                let global = u32::from_str_radix(words[1], 16)?;
                let mut channels = [[0; 9]; 4];
                for (value, word) in channels.iter_mut().flatten().zip(&words[2..]) {
                    *value = u32::from_str_radix(word, 16)?;
                }
                let state = giants_game::minishop::initialize_offline(&mut channels, global)?;
                print!("{:08x} {:08x}", state.global_word, state.damage.to_bits());
                for value in channels.into_iter().flatten() {
                    print!(" {value:08x}");
                }
                println!();
            }
            Some("tick") if words.len() == 3 && words[2].len() == 656 => {
                let delta = f32::from_bits(u32::from_str_radix(words[1], 16)?);
                let mut data = words[2]
                    .as_bytes()
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16))
                    .collect::<Result<Vec<_>, _>>()?;
                giants_game::minishop::advance_offline(&mut data, f64::from(delta))?;
                println!(
                    "{}",
                    data.iter().map(|b| format!("{b:02x}")).collect::<String>()
                );
            }
            _ => {
                return Err(
                    "expected init/global/36 channels or tick/delta/328-byte payload".into(),
                );
            }
        }
    }
    Ok(())
}
