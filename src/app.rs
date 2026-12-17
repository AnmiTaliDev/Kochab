// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;

use rune::{App, AppSpec, Key, KeyEvent, Tx};

use crate::audio::Speaker;
use crate::material::Mode;
use crate::progress::{self, Progress};
use crate::synth;
use crate::trainer::{Action, Trainer};
use crate::view;

pub const WINDOW: (f32, f32) = (960.0, 720.0);

const APP_ID: &str = "dev.anmitali.Kochab";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Home,
    Training,
    Stats,
    Reference,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    Act(Action),
    Open(Screen),
    Train(Mode),
}

pub struct State {
    pub trainer: Trainer,
    pub screen: Screen,
    pub error: Option<String>,
    pub path: Option<PathBuf>,
    speaker: Speaker,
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
            screen: Screen::Home,
            error,
            path,
            speaker: Speaker::default(),
        }
    }

    pub fn run(&mut self, command: Command) {
        match command {
            Command::Act(action) => self.act(action),
            Command::Open(screen) => {
                self.act(Action::Stop);
                self.screen = screen;
            }
            Command::Train(mode) => {
                self.screen = Screen::Training;
                self.act(Action::Mode(mode));
                self.act(Action::Submit);
            }
        }
    }

    fn act(&mut self, action: Action) {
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

fn typed(text: &str) -> impl Iterator<Item = Command> {
    text.chars().map(|c| Command::Act(Action::Type(c)))
}

pub fn commands(screen: Screen, key: &Key) -> Vec<Command> {
    match (screen, key) {
        (_, Key::Escape) => vec![Command::Open(Screen::Home)],
        (Screen::Home, Key::Enter) => vec![Command::Train(Mode::Groups)],
        (Screen::Training, Key::Enter) => vec![Command::Act(Action::Submit)],
        (Screen::Training, Key::Backspace) => vec![Command::Act(Action::Erase)],
        (Screen::Training, Key::Text(text)) if text == " " => vec![Command::Act(Action::Space)],
        (Screen::Training, Key::Text(text)) => typed(text).collect(),
        (Screen::Reference, Key::Text(text)) => text
            .chars()
            .map(|c| Command::Act(Action::Play(c)))
            .collect(),
        _ => Vec::new(),
    }
}

fn on_key(state: &mut State, event: &KeyEvent, _: &mut Tx) -> bool {
    if event.mods.cmd {
        return false;
    }
    let commands = commands(state.screen, &event.key);
    for &command in &commands {
        state.run(command);
    }
    !commands.is_empty()
}

fn initial() -> State {
    State::new(progress::default_path())
}

pub fn run() {
    rune::set_app_id(APP_ID);
    let spec = AppSpec {
        min_size: Some((900.0, 640.0)),
        ..AppSpec::new("Kochab", WINDOW, initial, view::view)
    };
    App::new(spec).on_key_capture(on_key).run();
}
