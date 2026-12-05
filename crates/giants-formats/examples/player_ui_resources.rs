//! Read-only resource inventory. Installation-derived output stays private.
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("expected supplied game folder")?);
    let patterns: Vec<_> = args.map(|s| s.to_ascii_lowercase()).collect();
    for name in [
        "xx_menus.gzp",
        "w_menus.gzp",
        "xx_mecc_base.gzp",
        "xx_reaper_base.gzp",
    ] {
        let bytes = fs::read(root.join("Bin").join(name))?;
        let archive = giants_formats::gzp::Archive::parse(&bytes)?;
        println!("archive={name} entries={}", archive.entries().len());
        for entry in archive.entries() {
            let lower = entry.name.to_ascii_lowercase();
            if patterns.is_empty() || patterns.iter().any(|p| lower.contains(p)) {
                println!("  resource={} bytes={}", entry.name, entry.unpacked_size);
            }
        }
    }
    Ok(())
}
