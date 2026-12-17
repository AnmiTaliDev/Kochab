// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;
use std::time::Instant;

use crate::course::{self, Mark, Script};
use crate::history::{self, Session};
use crate::i18n::Lang;
use crate::material::{self, Lock, Mode};
use crate::morse;
use crate::progress::Progress;
use crate::words;

const IDLE_LIMIT_SECONDS: u32 = 120;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Setting {
    Level,
    CharSpeed,
    EffectiveSpeed,
    Tone,
    Volume,
    Threshold,
    GroupLength,
    Groups,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Type(char),
    Erase,
    Submit,
    Space,
    Replay,
    ReplaySlow,
    Theme(bool),
    Sidebar,
    Play(char),
    PlaySlow(char),
    PlayPair(char, char),
    PlayWord(char),
    Test,
    Stop,
    Mode(Mode),
    Script(Script),
    Lang(Lang),
    Set(Setting, u32),
    FinishOnboarding,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Phase {
    Idle,
    Guess {
        symbol: char,
    },
    Reveal {
        symbol: char,
        guess: Option<char>,
    },
    Listen {
        target: String,
        typed: String,
    },
    Checked {
        target: String,
        marks: Vec<Mark>,
    },
    Done {
        percent: u32,
        unlocked: Option<char>,
    },
}

#[derive(Default, Clone, Copy)]
pub struct Score {
    pub rounds: u32,
    pub correct: u32,
    pub total: u32,
    pub seconds: u32,
}

impl Score {
    pub fn percent(&self) -> u32 {
        (self.correct * 100).checked_div(self.total).unwrap_or(0)
    }
}

pub struct Trainer {
    pub progress: Progress,
    pub mode: Mode,
    pub phase: Phase,
    pub score: Score,
    pub changed: bool,
    session: Option<usize>,
    clock: Option<Instant>,
    mistakes: BTreeMap<(char, char), u32>,
    pub last_marks: Vec<Mark>,
    audio: Option<String>,
    random: fastrand::Rng,
}

impl Trainer {
    pub fn new(mut progress: Progress, random: fastrand::Rng) -> Self {
        progress.repair();
        Trainer {
            progress,
            mode: Mode::Groups,
            phase: Phase::Idle,
            score: Score::default(),
            changed: false,
            session: None,
            clock: None,
            mistakes: BTreeMap::new(),
            last_marks: Vec::new(),
            audio: None,
            random,
        }
    }

    pub fn take_audio(&mut self) -> Option<String> {
        self.audio.take()
    }

    pub fn lock(&self, mode: Mode) -> Option<Lock> {
        material::target(
            mode,
            self.progress.settings.script,
            self.progress.course(),
            1,
            "",
            &mut fastrand::Rng::with_seed(0),
        )
        .err()
    }

    pub fn apply(&mut self, action: Action) {
        match action {
            Action::Type(symbol) => self.type_symbol(morse::normalize(symbol)),
            Action::Erase => {
                if let Phase::Listen { typed, .. } = &mut self.phase {
                    typed.pop();
                }
            }
            Action::Submit => self.submit(),
            Action::Space => self.space(),
            Action::Replay | Action::ReplaySlow => self.replay(),
            Action::Theme(dark) => {
                self.progress.settings.dark = dark;
                self.changed = true;
            }
            Action::Sidebar => {
                self.progress.settings.sidebar_hidden = !self.progress.settings.sidebar_hidden;
                self.changed = true;
            }
            Action::Play(symbol) | Action::PlaySlow(symbol) => {
                self.play(morse::normalize(symbol));
            }
            Action::PlayPair(first, second) => {
                self.audio = Some(format!("{first} {second} {first} {second}"));
            }
            Action::PlayWord(symbol) => {
                let found = self.words_with(symbol);
                if !found.is_empty() {
                    self.audio = Some(found[self.random.usize(..found.len())].clone());
                }
            }
            Action::Test => {
                self.audio = Some(
                    match self.progress.settings.script {
                        Script::Latin => "PARIS",
                        Script::Cyrillic => "ПАРИС",
                    }
                    .to_string(),
                );
            }
            Action::Stop => self.phase = Phase::Idle,
            Action::Mode(mode) => {
                self.mode = mode;
                self.reset();
            }
            Action::Script(script) => {
                self.progress.settings.script = script;
                self.changed = true;
                self.reset();
            }
            Action::Lang(lang) => {
                self.progress.settings.lang = lang;
                self.changed = true;
            }
            Action::Set(setting, value) => self.set(setting, value),
            Action::FinishOnboarding => {
                self.progress.settings.onboarded = true;
                self.changed = true;
            }
        }
    }

    fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.new_session();
    }

    fn new_session(&mut self) {
        self.score = Score::default();
        self.session = None;
        self.clock = None;
        self.mistakes.clear();
        self.last_marks.clear();
    }

    pub fn lesson_confusion(&self) -> Option<(char, char)> {
        self.mistakes
            .iter()
            .max_by_key(|&(_, &times)| times)
            .map(|(&pair, _)| pair)
    }

    pub fn words_with(&self, symbol: char) -> Vec<String> {
        let unlocked = self.progress.course().unlocked();
        let mut found = words::words(self.progress.settings.script, &unlocked);
        found.retain(|word| word.contains(symbol));
        found
    }

    fn set(&mut self, setting: Setting, value: u32) {
        let settings = &mut self.progress.settings;
        match setting {
            Setting::CharSpeed => settings.char_wpm = value,
            Setting::EffectiveSpeed => settings.effective_wpm = value,
            Setting::Tone => settings.tone_hz = value,
            Setting::Volume => settings.volume = value,
            Setting::Threshold => settings.threshold = value,
            Setting::GroupLength => settings.group_length = value,
            Setting::Groups => settings.groups = value,
            Setting::Level => {
                self.progress.course_mut().level = value as usize;
                self.reset();
            }
        }
        self.progress.repair();
        self.changed = true;
    }

    fn type_symbol(&mut self, symbol: char) {
        if morse::code(symbol).is_none() {
            return;
        }
        match &mut self.phase {
            Phase::Guess { symbol: heard } => {
                let heard = *heard;
                self.reveal(heard, Some(symbol));
            }
            Phase::Listen { target, typed }
                if typed.chars().count() < target.chars().count() * 2 =>
            {
                typed.push(symbol);
            }
            _ => {}
        }
    }

    fn play(&mut self, symbol: char) {
        if morse::code(symbol).is_some() {
            self.audio = Some(format!("{symbol} {symbol} {symbol}"));
        }
    }

    fn space(&mut self) {
        match &mut self.phase {
            Phase::Listen { target, typed } if target.contains(' ') => {
                if !typed.is_empty() && !typed.ends_with(' ') {
                    typed.push(' ');
                }
            }
            _ => self.replay(),
        }
    }

    fn reveal(&mut self, symbol: char, guess: Option<char>) {
        self.phase = Phase::Reveal { symbol, guess };
        self.audio = Some(format!("{symbol} {symbol} {symbol}"));
    }

    fn submit(&mut self) {
        match self.phase.clone() {
            Phase::Idle | Phase::Done { .. } => {
                self.new_session();
                self.next_round();
            }
            Phase::Guess { symbol } => self.reveal(symbol, None),
            Phase::Reveal { .. } => {
                self.progress.course_mut().introduced += 1;
                self.changed = true;
                self.new_session();
                self.next_round();
            }
            Phase::Listen { target, typed } => {
                if !typed.is_empty() {
                    self.check(target, typed.trim_end());
                }
            }
            Phase::Checked { .. } => {
                if self.mode == Mode::Groups && self.score.rounds >= self.progress.settings.groups {
                    self.finish_lesson();
                } else {
                    self.next_round();
                }
            }
        }
    }

    fn next_round(&mut self) {
        if self.mode == Mode::Groups
            && let Some(symbol) = self.progress.course().pending_symbol()
        {
            self.phase = Phase::Guess { symbol };
            self.audio = Some(format!("{symbol} {symbol} {symbol}"));
            return;
        }
        let previous = match &self.phase {
            Phase::Checked { target, .. } => target.as_str(),
            _ => "",
        };
        let target = material::target(
            self.mode,
            self.progress.settings.script,
            self.progress.course(),
            self.progress.settings.group_length as usize,
            previous,
            &mut self.random,
        );
        let Ok(target) = target else {
            self.phase = Phase::Idle;
            return;
        };
        self.clock.get_or_insert_with(Instant::now);
        self.audio = Some(target.clone());
        self.phase = Phase::Listen {
            target,
            typed: String::new(),
        };
    }

    fn check(&mut self, target: String, typed: &str) {
        let marks = course::align(&target, typed);
        for mark in &marks {
            self.progress.course_mut().record(mark);
            if let (Some(expected), Some(typed)) = (mark.expected, mark.typed)
                && expected != typed
                && expected != ' '
                && typed != ' '
            {
                *self.mistakes.entry((expected, typed)).or_insert(0) += 1;
            }
        }
        let now = Instant::now();
        if let Some(previous) = self.clock.replace(now) {
            let spent = now.duration_since(previous).as_secs() as u32;
            self.score.seconds += spent.min(IDLE_LIMIT_SECONDS);
        }
        self.last_marks = marks.clone();
        self.score.rounds += 1;
        self.score.correct += marks.iter().filter(|m| m.is_correct()).count() as u32;
        self.score.total += marks.len() as u32;
        self.log_session();
        self.changed = true;
        self.phase = Phase::Checked { target, marks };
    }

    fn log_session(&mut self) {
        let session = Session {
            day: history::today(),
            script: self.progress.settings.script,
            mode: self.mode,
            rounds: self.score.rounds,
            correct: self.score.correct,
            total: self.score.total,
            seconds: self.score.seconds,
        };
        let history = &mut self.progress.history;
        match self.session {
            Some(index) => history[index] = session,
            None => {
                history.push(session);
                let excess = history.len().saturating_sub(history::KEPT_SESSIONS);
                history.drain(..excess);
                self.session = Some(history.len() - 1);
            }
        }
    }

    fn finish_lesson(&mut self) {
        let percent = self.score.percent();
        let threshold = self.progress.settings.threshold;
        let course = self.progress.course_mut();
        let mut unlocked = None;
        if percent >= threshold && course.level < course.size() {
            unlocked = course.order.chars().nth(course.level);
            course.level += 1;
            self.changed = true;
        }
        self.phase = Phase::Done { percent, unlocked };
    }

    fn replay(&mut self) {
        self.audio = match &self.phase {
            Phase::Guess { symbol } | Phase::Reveal { symbol, .. } => {
                Some(format!("{symbol} {symbol} {symbol}"))
            }
            Phase::Listen { target, .. } | Phase::Checked { target, .. } => Some(target.clone()),
            Phase::Idle | Phase::Done { .. } => None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trainer() -> Trainer {
        Trainer::new(Progress::default(), fastrand::Rng::with_seed(1))
    }

    #[test]
    fn a_group_can_be_repeated_while_listening() {
        let mut trainer = trainer();
        for _ in 0..8 {
            if !matches!(trainer.phase, Phase::Listen { .. }) {
                trainer.apply(Action::Submit);
            }
        }
        let Phase::Listen { target, .. } = trainer.phase.clone() else {
            panic!("{:?}", trainer.phase);
        };
        trainer.take_audio();
        for action in [Action::Replay, Action::ReplaySlow] {
            trainer.apply(action);
            assert_eq!(trainer.take_audio(), Some(target.clone()));
        }
    }

    fn type_text(trainer: &mut Trainer, text: &str) {
        for symbol in text.chars() {
            trainer.apply(Action::Type(symbol));
        }
    }

    fn target(trainer: &Trainer) -> String {
        match &trainer.phase {
            Phase::Listen { target, .. } => target.clone(),
            other => panic!("not listening: {other:?}"),
        }
    }

    #[test]
    fn new_symbols_are_guessed_before_they_are_shown() {
        let mut trainer = trainer();
        trainer.apply(Action::Submit);
        assert_eq!(trainer.phase, Phase::Guess { symbol: 'K' });
        assert_eq!(trainer.take_audio().as_deref(), Some("K K K"));
        trainer.apply(Action::Type('m'));
        assert_eq!(
            trainer.phase,
            Phase::Reveal {
                symbol: 'K',
                guess: Some('M')
            }
        );
        trainer.apply(Action::Submit);
        assert_eq!(trainer.phase, Phase::Guess { symbol: 'M' });
    }

    #[test]
    fn a_passed_lesson_unlocks_the_next_symbol() {
        let mut trainer = trainer();
        trainer.progress.latin.introduced = 2;
        trainer.apply(Action::Submit);
        for _ in 0..10 {
            let group = target(&trainer);
            type_text(&mut trainer, &group);
            trainer.apply(Action::Submit);
            trainer.apply(Action::Submit);
        }
        assert_eq!(
            trainer.phase,
            Phase::Done {
                percent: 100,
                unlocked: Some('U')
            }
        );
        trainer.apply(Action::Submit);
        assert_eq!(trainer.phase, Phase::Guess { symbol: 'U' });
    }

    #[test]
    fn space_separates_words_in_phrases() {
        let mut trainer = trainer();
        trainer.progress.latin.level = 41;
        trainer.apply(Action::Mode(Mode::Phrases));
        trainer.apply(Action::Submit);
        let phrase = target(&trainer);
        for symbol in phrase.chars() {
            trainer.apply(match symbol {
                ' ' => Action::Space,
                other => Action::Type(other),
            });
        }
        trainer.apply(Action::Submit);
        assert_eq!(trainer.score.percent(), 100);
    }

    #[test]
    fn words_need_enough_unlocked_symbols() {
        let mut trainer = trainer();
        trainer.apply(Action::Mode(Mode::Words));
        trainer.apply(Action::Submit);
        assert_eq!(trainer.phase, Phase::Idle);
        trainer.progress.latin.level = 12;
        trainer.apply(Action::Submit);
        let word = target(&trainer);
        type_text(&mut trainer, &word.to_lowercase());
        trainer.apply(Action::Submit);
        assert_eq!(trainer.score.percent(), 100);
        assert_eq!(trainer.progress.history.len(), 1);
        assert_eq!(trainer.progress.history[0].rounds, 1);
    }
}
