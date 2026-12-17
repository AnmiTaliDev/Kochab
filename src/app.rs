// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;

use rune::{App, AppSpec, Key, KeyEvent, Titlebar, Tx};

use crate::audio::Speaker;
use crate::history;
use crate::material::Mode;
use crate::morse;
use crate::plan::{self, Step, StepState};
use crate::progress::{self, Progress};
use crate::synth;
use crate::trainer::{Action, Phase, Trainer};
use crate::view;

pub const WINDOW: (f32, f32) = (1280.0, 820.0);
pub const ONBOARDING_STEPS: u8 = 3;
pub const TITLEBAR_HEIGHT: f32 = 44.0;

const APP_ID: &str = "dev.anmitali.Kochab";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Onboarding(u8),
    Today,
    Course,
    Practice,
    Stats,
    Reference,
    Settings,
    About,
    Lesson,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    Sound,
    Speed,
    Lesson,
    Interface,
    Keys,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Sound,
        Tab::Speed,
        Tab::Lesson,
        Tab::Interface,
        Tab::Keys,
    ];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    Act(Action),
    Open(Screen),
    Train(Mode),
    Select(char),
    Tab(Tab),
}

pub struct State {
    pub trainer: Trainer,
    pub screen: Screen,
    pub tab: Tab,
    pub selected: Option<char>,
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
        let trainer = Trainer::new(progress, fastrand::Rng::new());
        let screen = if trainer.progress.settings.onboarded {
            Screen::Today
        } else {
            Screen::Onboarding(0)
        };
        State {
            trainer,
            screen,
            tab: Tab::Sound,
            selected: None,
            error,
            path,
            speaker: Speaker::default(),
        }
    }

    pub fn plan(&self) -> [Step; 3] {
        let progress = &self.trainer.progress;
        plan::today_plan(
            &progress.history,
            progress.settings.script,
            history::today(),
            progress.settings.groups,
            |mode| self.trainer.lock(mode).is_none(),
        )
    }

    pub fn run(&mut self, command: Command) {
        match command {
            Command::Act(action) => self.act(action),
            Command::Open(screen) => {
                self.act(Action::Stop);
                self.screen = screen;
            }
            Command::Train(mode) => {
                self.screen = Screen::Lesson;
                self.act(Action::Mode(mode));
                self.act(Action::Submit);
            }
            Command::Select(symbol) => {
                self.selected = Some(symbol);
                self.act(Action::Play(symbol));
            }
            Command::Tab(tab) => self.tab = tab,
        }
    }

    fn act(&mut self, action: Action) {
        self.trainer.apply(action);
        if action == Action::Stop {
            self.speaker.stop();
        }
        if let Some(text) = self.trainer.take_audio() {
            let mut signal = self.trainer.progress.settings.signal();
            if matches!(action, Action::ReplaySlow | Action::PlaySlow(_)) {
                signal = signal.slowed();
            }
            let pcm = synth::render(&text, signal);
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

    pub fn after_lesson(&self) -> Command {
        let threshold = self.trainer.progress.settings.threshold;
        if let Phase::Done { percent, .. } = self.trainer.phase
            && percent < threshold
        {
            Command::Train(Mode::Groups)
        } else if self.trainer.lock(Mode::Words).is_none() {
            Command::Train(Mode::Words)
        } else {
            Command::Open(Screen::Today)
        }
    }

    pub fn onboarding_next(&mut self, step: u8) {
        if step + 1 < ONBOARDING_STEPS {
            self.run(Command::Open(Screen::Onboarding(step + 1)));
        } else {
            self.run(Command::Act(Action::FinishOnboarding));
            self.run(Command::Open(Screen::Today));
        }
    }
}

fn lesson_key(state: &State, key: &Key) -> Vec<Command> {
    let act = |action| vec![Command::Act(action)];
    match key {
        Key::Enter if matches!(state.trainer.phase, Phase::Done { .. }) => {
            vec![state.after_lesson()]
        }
        Key::Enter => act(Action::Submit),
        Key::Backspace => act(Action::Erase),
        Key::Tab => act(Action::Replay),
        Key::Down => act(Action::ReplaySlow),
        Key::Text(text) if text == " " => act(Action::Space),
        Key::Text(text) => text
            .chars()
            .map(|c| Command::Act(Action::Type(c)))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn commands(state: &State, key: &Key) -> Vec<Command> {
    match (state.screen, key) {
        (Screen::Onboarding(_), _) => Vec::new(),
        (_, Key::Escape) => vec![Command::Open(Screen::Today)],
        (Screen::Lesson, _) => lesson_key(state, key),
        (Screen::Today, Key::Enter) => state
            .plan()
            .iter()
            .find(|step| step.state == StepState::Current)
            .map(|step| vec![Command::Train(step.mode)])
            .unwrap_or_default(),
        (Screen::Reference, Key::Text(text)) => {
            let order = &state.trainer.progress.course().order;
            text.chars()
                .map(morse::normalize)
                .filter(|&c| order.contains(c))
                .map(Command::Select)
                .collect()
        }
        _ => Vec::new(),
    }
}

fn on_key(state: &mut State, event: &KeyEvent, _: &mut Tx) -> bool {
    if event.mods.cmd {
        return false;
    }
    if let (Screen::Onboarding(step), Key::Enter) = (state.screen, &event.key) {
        state.onboarding_next(step);
        return true;
    }
    let commands = commands(state, &event.key);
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
        min_size: Some((1100.0, 720.0)),
        ..AppSpec::new("Kochab", WINDOW, initial, view::view)
    };
    App::new(spec)
        .titlebar(
            Titlebar::new(TITLEBAR_HEIGHT)
                .own_frame(true)
                .controls(false),
        )
        .on_key_capture(on_key)
        .run();
}
