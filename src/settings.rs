use crate::render::{PetKind, PET_KINDS};
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const DEFAULT_TOP_CLEARANCE_PX: i32 = 88;

pub struct Settings {
    pub edge_style: crate::edge::Style,
    pub kind: PetKind,
    pub count: usize,
    pub mix_species: bool,
    pub auto_reroll: bool,
    pub border_only: bool,
    pub top_clearance_px: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            edge_style: crate::edge::Style::default(),
            kind: PetKind::Bird,
            count: 1,
            mix_species: false,
            auto_reroll: true,
            border_only: true,
            top_clearance_px: DEFAULT_TOP_CLEARANCE_PX,
        }
    }
}

impl Settings {
    pub fn path() -> Option<PathBuf> {
        let directory = env::var_os("LOCALAPPDATA").or_else(|| env::var_os("APPDATA"))?;
        Some(PathBuf::from(directory).join("BirdPetPublic").join("settings.txt"))
    }

    pub fn load(path: &Path) -> Self {
        let mut settings = Self::default();
        if let Ok(contents) = fs::read_to_string(path) {
            for line in contents.lines() {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                match key.trim() {
                    "edge_style" => {
                        for (style, _, value_key) in crate::edge::Style::OPTIONS {
                            if value.trim() == value_key {
                                settings.edge_style = style;
                                break;
                            }
                        }
                    }
                    "kind" => {
                        if let Ok(index) = value.trim().parse::<usize>() {
                            if index == 21 {
                                settings.kind = PetKind::Dragon;
                            } else if index == 22 {
                                settings.kind = PetKind::Snake;
                            } else if let Some(&kind) = PET_KINDS.iter().find(|&&kind| kind as usize == index) {
                                settings.kind = match kind {
                                    k if PetKind::FOREST.contains(&k) => PetKind::Bird,
                                    k if PetKind::MEADOW.contains(&k) => PetKind::Horse,
                                    k if PetKind::CYBERPUNK.contains(&k) => PetKind::Dragon,
                                    k if PetKind::FARM.contains(&k) => PetKind::Chicken,
                                    k if PetKind::GRAVEYARD.contains(&k) => PetKind::Skeleton,
                                    k if PetKind::SPACE.contains(&k) => PetKind::Spaceship,
                                    k if PetKind::SNOW.contains(&k) => PetKind::Penguin,
                                    k if PetKind::BEACH.contains(&k) => PetKind::Crab,
                                    _ => kind,
                                };
                            }
                        }
                    }
                    "count" => {
                        if let Ok(count @ 1..=crate::render::FISH_COUNT) = value.trim().parse::<usize>() {
                            settings.count = count;
                        }
                    }
                    "mix_species" => {
                        if let Ok(enabled) = value.trim().parse::<bool>() {
                            settings.mix_species = enabled;
                        }
                    }
                    "auto_reroll" => {
                        if let Ok(enabled) = value.trim().parse::<bool>() {
                            settings.auto_reroll = enabled;
                        }
                    }
                    "border_only" => {
                        if let Ok(enabled) = value.trim().parse::<bool>() {
                            settings.border_only = enabled;
                        }
                    }
                    "top_clearance_px" => {
                        if let Ok(clearance) = value.trim().parse::<i32>() {
                            settings.top_clearance_px = clearance.clamp(44, 400);
                        }
                    }
                    _ => {}
                }
            }
        }
        if settings.edge_style != crate::edge::Style::Off {
            settings.edge_style = crate::edge::Style::for_pet(settings.kind);
        }
        settings
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = (|| {
            let mut file = File::create(&temporary)?;
            writeln!(file, "kind={}", self.kind as usize)?;
            writeln!(file, "count={}", self.count)?;
            writeln!(file, "mix_species={}", self.mix_species)?;
            writeln!(file, "auto_reroll={}", self.auto_reroll)?;
            writeln!(file, "border_only={}", self.border_only)?;
            writeln!(file, "top_clearance_px={}", self.top_clearance_px)?;
            writeln!(file, "edge_style={}", self.edge_style.key())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_reroll_defaults_on_and_persists() {
        let dir = env::temp_dir().join(format!("bird_pet_settings_test_{}", std::process::id()));
        let path = dir.join("settings.txt");
        let _ = fs::remove_dir_all(&dir);

        assert!(Settings::load(&path).auto_reroll);

        let mut s = Settings::default();
        s.auto_reroll = false;
        s.save(&path).expect("save settings");
        assert!(!Settings::load(&path).auto_reroll);

        s.auto_reroll = true;
        s.save(&path).expect("save settings");
        assert!(Settings::load(&path).auto_reroll);

        let _ = fs::remove_dir_all(&dir);
    }
}
