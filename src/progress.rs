// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::course::{Course, Script};
use crate::history::Session;
use crate::i18n::Lang;
use crate::synth::Signal;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub script: Script,
    pub char_wpm: u32,
    pub effective_wpm: u32,
    pub tone_hz: u32,
    pub volume: u32,
    pub threshold: u32,
    pub group_length: u32,
    pub groups: u32,
    pub onboarded: bool,
    pub dark: bool,
    pub sidebar_hidden: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: Lang::En,
            script: Script::Latin,
            char_wpm: 20,
            effective_wpm: 10,
            tone_hz: 600,
            volume: 50,
            threshold: 90,
            group_length: 5,
            groups: 10,
            onboarded: false,
            dark: false,
            sidebar_hidden: false,
        }
    }
}

impl Settings {
    pub fn signal(&self) -> Signal {
        Signal {
            char_wpm: self.char_wpm,
            effective_wpm: self.effective_wpm,
            tone_hz: self.tone_hz,
            volume: self.volume,
        }
    }

    pub fn repair(&mut self) {
        self.char_wpm = self.char_wpm.clamp(10, 50);
        self.effective_wpm = self.effective_wpm.clamp(5, self.char_wpm);
        self.tone_hz = self.tone_hz.clamp(300, 1000);
        self.volume = self.volume.clamp(10, 100);
        self.threshold = self.threshold.clamp(50, 100);
        self.group_length = self.group_length.clamp(1, 10);
        self.groups = self.groups.clamp(1, 50);
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub settings: Settings,
    pub latin: Course,
    pub cyrillic: Course,
    pub history: Vec<Session>,
}

impl Progress {
    pub fn repair(&mut self) {
        self.settings.repair();
        self.latin.repair(Script::Latin);
        self.cyrillic.repair(Script::Cyrillic);
        let started =
            !self.history.is_empty() || self.latin.introduced > 0 || self.cyrillic.introduced > 0;
        self.settings.onboarded |= started;
    }

    pub fn course(&self) -> &Course {
        match self.settings.script {
            Script::Latin => &self.latin,
            Script::Cyrillic => &self.cyrillic,
        }
    }

    pub fn course_mut(&mut self) -> &mut Course {
        match self.settings.script {
            Script::Latin => &mut self.latin,
            Script::Cyrillic => &mut self.cyrillic,
        }
    }
}

pub fn default_path() -> Option<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")))?;
    Some(data.join("kochab/progress.toml"))
}

pub fn load(path: &Path) -> Result<Progress, String> {
    let mut progress = match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Progress::default(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    progress.repair();
    Ok(progress)
}

pub fn save(path: &Path, progress: &Progress) -> Result<(), String> {
    let text = toml::to_string(progress).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("toml.tmp");
    let write = || -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&temporary, text)?;
        fs::rename(&temporary, path)
    };
    write().map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Mark;
    use crate::material::Mode;

    #[test]
    fn saved_progress_loads_back() {
        let directory = std::env::temp_dir().join(format!("kochab-test-{}", std::process::id()));
        let path = directory.join("progress.toml");
        let mut progress = Progress::default();
        progress.repair();
        progress.latin.level = 7;
        progress.latin.record(&Mark {
            expected: Some('K'),
            typed: Some('M'),
        });
        progress.settings.lang = Lang::Ru;
        progress.history.push(Session {
            day: 1,
            script: Script::Latin,
            mode: Mode::Words,
            rounds: 2,
            correct: 3,
            total: 4,
            seconds: 30,
        });
        save(&path, &progress).unwrap();
        let loaded = load(&path).unwrap();
        fs::remove_dir_all(&directory).unwrap();
        assert_eq!(loaded.latin.level, 7);
        assert_eq!(loaded.latin.errors, progress.latin.errors);
        assert!(loaded.settings.lang == Lang::Ru);
        assert_eq!(loaded.history, progress.history);
        assert_eq!(loaded.latin.tallies, progress.latin.tallies);
        assert_eq!(loaded.latin.confusions, progress.latin.confusions);
    }
}
