//! Borrowed player-interface artwork from the supplied menu archive.
//! This resource adapter does not initialize a native HUD/shop or assign item
//! semantics from a texture name. Mecc and Delphi consumers own their layouts.
use std::{collections::BTreeMap, path::Path};

pub struct Texture {
    pub width: u32,
    pub height: u32,
    /// Top-down straight-alpha color, from the existing acquired TGA decoder.
    pub rgba: Vec<u8>,
}

pub struct Art {
    textures: BTreeMap<String, Texture>,
}

impl Art {
    pub fn load(root: &Path, names: &[&str]) -> Result<Self, String> {
        if names.is_empty() || names.len() > 128 {
            return Err("menu art request outside resource budget".into());
        }
        let bytes = std::fs::read(root.join("Bin/w_menus.gzp")).map_err(|e| e.to_string())?;
        let archive = giants_formats::gzp::Archive::parse(&bytes).map_err(|e| e.to_string())?;
        let mut textures = BTreeMap::new();
        for &name in names {
            if !name.is_ascii()
                || !name.to_ascii_lowercase().ends_with(".tga")
                || name
                    .bytes()
                    .any(|b| !b.is_ascii_alphanumeric() && !b"_-.".contains(&b))
                || name.contains("..")
            {
                return Err("menu art requires a flat source texture name".into());
            }
            let key = name.to_ascii_lowercase();
            if textures.contains_key(&key) {
                return Err("duplicate menu art request".into());
            }
            let source = archive.read(name).map_err(|e| e.to_string())?;
            let image = giants_formats::tga::decode(&source).map_err(|e| e.to_string())?;
            let rgba = image
                .pixels
                .as_chunks::<3>()
                .0
                .iter()
                .enumerate()
                .flat_map(|(i, c)| [c[0], c[1], c[2], image.alpha.as_ref().map_or(255, |a| a[i])])
                .collect();
            textures.insert(
                key,
                Texture {
                    width: image.width,
                    height: image.height,
                    rgba,
                },
            );
        }
        Ok(Self { textures })
    }

    pub fn get(&self, name: &str) -> Option<&Texture> {
        self.textures.get(&name.to_ascii_lowercase())
    }

    pub fn into_textures(self) -> impl Iterator<Item = (String, Texture)> {
        self.textures.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires compatible supplied menu archive; GIANTS_UI_ROOT"]
    fn installed_mecc_and_delphi_art_decodes_without_bundled_assets() {
        let root = std::env::var_os("GIANTS_UI_ROOT").expect("GIANTS_UI_ROOT");
        let names = [
            "st_xhair_on.tga",
            "st_xhair_off.tga",
            "st_xhair_range.tga",
            "st_mec_machine.tga",
            "st_mec_launcher.tga",
            "st_mec_sniper.tga",
            "st_mec_mortar.tga",
            "st_mec_grenade.tga",
            "st_mec_mine.tga",
            "st_mec_wpslot.tga",
            "st_mec_shield.tga",
            "st_mec_bush.tga",
            "st_mec_repair.tga",
            "st_rp_slot.tga",
            "st_bow.tga",
            "Rp_xhair_red.tga",
        ];
        let art = Art::load(Path::new(&root), &names).expect("source player UI art");
        for name in names {
            let image = art.get(name).expect("requested texture");
            assert!(image.width > 0 && image.height > 0);
            assert_eq!(
                image.rgba.len(),
                image.width as usize * image.height as usize * 4
            );
            assert!(image.rgba.as_chunks::<4>().0.iter().any(|p| p[3] != 0));
        }
    }
}
