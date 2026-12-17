// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::path::Path;

use crate::progress::{self, Progress};

pub fn import(path: &Path) -> Result<Progress, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let table: toml::Table =
        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if !table.contains_key("settings") {
        return Err(format!("{}: not a Kochab progress file", path.display()));
    }
    progress::load(path)
}

pub fn backup(path: &Path, progress: &Progress) -> Result<(), String> {
    progress::save(&path.with_extension("toml.bak"), progress)
}

pub fn reset(progress: &Progress) -> Progress {
    let mut fresh = Progress {
        settings: progress.settings.clone(),
        ..Progress::default()
    };
    fresh.repair();
    fresh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_foreign_file_is_not_imported() {
        let directory = std::env::temp_dir().join(format!("kochab-import-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("other.toml");
        fs::write(&path, "name = \"other\"\n").unwrap();
        let result = import(&path);
        fs::remove_dir_all(&directory).unwrap();
        assert!(result.is_err());
    }

    #[test]
    fn reset_keeps_the_settings() {
        let mut progress = Progress::default();
        progress.settings.tone_hz = 700;
        progress.latin.level = 9;
        let fresh = reset(&progress);
        assert_eq!(fresh.settings.tone_hz, 700);
        assert_eq!(fresh.latin.level, Progress::default().latin.level.max(2));
    }
}
