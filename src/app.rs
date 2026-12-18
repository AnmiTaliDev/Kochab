// SPDX-License-Identifier: GPL-3.0-only

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rune::{App, AppSpec, Key, KeyEvent, Titlebar, Tx};

use crate::audio::Speaker;
use crate::data;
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
    Home,
    Today,
    Course,
    Practice,
    Stats,
    Reference,
    Settings,
    Help,
    Lesson,
}

const SECTIONS: [Screen; 8] = [
    Screen::Home,
    Screen::Today,
    Screen::Course,
    Screen::Practice,
    Screen::Stats,
    Screen::Reference,
    Screen::Help,
    Screen::Settings,
];

pub const REFERENCE_COLUMNS: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    Sound,
    Speed,
    Lesson,
    Interface,
    Data,
    Keys,
    About,
}

impl Tab {
    pub const ALL: [Tab; 7] = [
        Tab::Sound,
        Tab::Speed,
        Tab::Lesson,
        Tab::Interface,
        Tab::Data,
        Tab::Keys,
        Tab::About,
    ];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    Act(Action),
    Open(Screen),
    Train(Mode),
    Select(char),
    Tab(Tab),
    AskReset(bool),
    Reset,
}

pub struct State {
    pub trainer: Trainer,
    pub screen: Screen,
    pub tab: Tab,
    pub selected: Option<char>,
    pub confirm_reset: bool,
    pub notice: Option<String>,
    playing: Option<(i64, Vec<synth::Beat>)>,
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
            Screen::Home
        } else {
            Screen::Onboarding(0)
        };
        State {
            trainer,
            screen,
            tab: Tab::Sound,
            selected: None,
            confirm_reset: false,
            notice: None,
            playing: None,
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
                self.forget_messages();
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
            Command::Tab(tab) => {
                self.forget_messages();
                self.tab = tab;
            }
            Command::AskReset(ask) => self.confirm_reset = ask,
            Command::Reset => {
                self.confirm_reset = false;
                let fresh = data::reset(&self.trainer.progress);
                self.replace_progress(fresh);
            }
        }
    }

    fn act(&mut self, action: Action) {
        self.trainer.apply(action);
        if action == Action::Stop {
            self.speaker.stop();
            self.playing = None;
        }
        if let Some(text) = self.trainer.take_audio() {
            let mut signal = self.trainer.progress.settings.signal();
            if matches!(action, Action::ReplaySlow | Action::PlaySlow(_)) {
                signal = signal.slowed();
            }
            let pcm = synth::render(&text, signal);
            match self.speaker.play(pcm) {
                Ok(()) => self.playing = Some((unix_ms(), synth::beats(&text, signal))),
                Err(error) => self.error = Some(error),
            }
        }
        if std::mem::take(&mut self.trainer.changed)
            && let Some(path) = &self.path
            && let Err(error) = progress::save(path, &self.trainer.progress)
        {
            self.error = Some(error);
        }
    }

    pub fn sounding(&self, now_ms: i64) -> (Option<(char, usize)>, Option<i64>) {
        let Some((started, beats)) = &self.playing else {
            return (None, None);
        };
        let (lit, next) = synth::sounding(beats, (now_ms - started) as f32 / 1000.0);
        (
            lit.map(|beat| (beat.symbol, beat.element)),
            next.map(|seconds| started + (seconds * 1000.0).ceil() as i64),
        )
    }

    fn forget_messages(&mut self) {
        self.confirm_reset = false;
        self.notice = None;
    }

    pub fn export_to(&mut self, path: &Path) {
        match progress::save(path, &self.trainer.progress) {
            Ok(()) => self.notice = Some(path.display().to_string()),
            Err(error) => self.error = Some(error),
        }
    }

    pub fn import_from(&mut self, path: &Path) {
        match data::import(path) {
            Ok(imported) => {
                self.replace_progress(imported);
                self.notice = Some(path.display().to_string());
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn replace_progress(&mut self, progress: Progress) {
        let Some(path) = &self.path else {
            return;
        };
        let saved = data::backup(path, &self.trainer.progress)
            .and_then(|()| progress::save(path, &progress));
        match saved {
            Ok(()) => {
                self.act(Action::Stop);
                self.trainer = Trainer::new(progress, fastrand::Rng::new());
                self.selected = None;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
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
            Command::Open(Screen::Home)
        }
    }

    pub fn onboarding_next(&mut self, step: u8) {
        if step + 1 < ONBOARDING_STEPS {
            self.run(Command::Open(Screen::Onboarding(step + 1)));
        } else {
            self.run(Command::Act(Action::FinishOnboarding));
            self.run(Command::Open(Screen::Home));
        }
    }
}

fn unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

fn neighbor(state: &State, step: isize) -> Vec<Command> {
    let order: Vec<char> = state.trainer.progress.course().order.chars().collect();
    let current = state
        .selected
        .and_then(|selected| order.iter().position(|&c| c == selected))
        .unwrap_or(0);
    current
        .checked_add_signed(step)
        .and_then(|index| order.get(index))
        .map(|&symbol| vec![Command::Select(symbol)])
        .unwrap_or_default()
}

fn neighbor_tab(state: &State, step: isize) -> Vec<Command> {
    let current = Tab::ALL.iter().position(|&tab| tab == state.tab);
    current
        .and_then(|index| index.checked_add_signed(step))
        .and_then(|index| Tab::ALL.get(index))
        .map(|&tab| vec![Command::Tab(tab)])
        .unwrap_or_default()
}

fn shortcut(key: char) -> Vec<Command> {
    if key == 'b' {
        return vec![Command::Act(Action::Sidebar)];
    }
    key.to_digit(10)
        .and_then(|digit| (digit as usize).checked_sub(1))
        .and_then(|index| SECTIONS.get(index))
        .map(|&screen| vec![Command::Open(screen)])
        .unwrap_or_default()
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
        (_, &Key::Command(key)) => shortcut(key),
        (Screen::Settings, Key::Left) => neighbor_tab(state, -1),
        (Screen::Settings, Key::Right) => neighbor_tab(state, 1),
        (Screen::Reference, Key::Left) => neighbor(state, -1),
        (Screen::Reference, Key::Right) => neighbor(state, 1),
        (Screen::Reference, Key::Up) => neighbor(state, -(REFERENCE_COLUMNS as isize)),
        (Screen::Reference, Key::Down) => neighbor(state, REFERENCE_COLUMNS as isize),
        (_, Key::Escape) => vec![Command::Open(Screen::Home)],
        (Screen::Lesson, _) => lesson_key(state, key),
        (Screen::Home | Screen::Today, Key::Enter) => state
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
    if event.mods.cmd && !matches!(event.key, Key::Command(_)) {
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
        min_size: Some((900.0, 640.0)),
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
