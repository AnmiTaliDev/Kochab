// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;

use rune::{App, AppSpec, Key, KeyEvent, Tx};

use crate::audio::Speaker;
use crate::progress::{self, Progress};
use crate::synth;
use crate::trainer::{Action, Trainer};
use crate::view;

pub struct State {
    pub trainer: Trainer,
    pub error: Option<String>,
    speaker: Speaker,
    path: Option<PathBuf>,
}

impl State {
    pub fn new(path: Option<PathBuf>) -> Self {
        let (progress, path, error) = match path {
            Some(path) => match progress::load(&path) {
                Ok(progress) => (progress, Some(path), None),
                Err(error) => (Progress::default(), None, Some(error)),
            },
            None => (Progress::default(), None, None),
        };
        State {
            trainer: Trainer::new(progress, fastrand::Rng::new()),
            error,
            speaker: Speaker::default(),
            path,
        }
    }

    pub fn act(&mut self, action: Action) {
        self.trainer.apply(action);
        if action == Action::Stop {
            self.speaker.stop();
        }
        if let Some(text) = self.trainer.take_audio() {
            let pcm = synth::render(&text, self.trainer.progress.settings.signal());
            if let Err(error) = self.speaker.play(pcm) {
                self.error = Some(error);
            }
        }
        if std::mem::take(&mut self.trainer.changed)
            && let Some(path) = &self.path
            && let Err(error) = progress::save(path, &self.trainer.progress)
        {
            self.error = Some(error);
        }
    }
}

pub fn key_action(key: &Key) -> Vec<Action> {
    match key {
        Key::Enter => vec![Action::Submit],
        Key::Backspace => vec![Action::Erase],
        Key::Escape => vec![Action::Stop],
        Key::Text(text) if text == " " => vec![Action::Replay],
        Key::Text(text) => text.chars().map(Action::Type).collect(),
        _ => Vec::new(),
    }
}

fn on_key(state: &mut State, event: &KeyEvent, _: &mut Tx) -> bool {
    if event.mods.cmd {
        return false;
    }
    let actions = key_action(&event.key);
    for &action in &actions {
        state.act(action);
    }
    !actions.is_empty()
}

fn initial() -> State {
    State::new(progress::default_path())
}

pub fn run() {
    let spec = AppSpec::new("Kochab", (760.0, 620.0), initial, view::view);
    App::new(spec).on_key_capture(on_key).run();
}
