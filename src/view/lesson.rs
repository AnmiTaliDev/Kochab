// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, el, row};

use super::rhythm::labelled;
use super::style::{
    BLUE, CARD, INK, LINE, STEP, SUB, Tile, WARN, WARN_GROUND, button, heading, mono, note, rgb,
    tile, write,
};
use crate::app::{Command, Screen, State};
use crate::course::Mark;
use crate::i18n::{Lang, Strings};
use crate::material::Mode;
use crate::trainer::{Action, Phase};

type Lit = Option<(char, usize)>;

const MISSED_SHOWN: usize = 4;
const WAVE: [f32; 7] = [28.0, 52.0, 84.0, 108.0, 84.0, 52.0, 28.0];

fn stage(phase: &Phase) -> usize {
    match phase {
        Phase::Guess { .. } => 0,
        Phase::Reveal { .. } => 1,
        Phase::Idle | Phase::Listen { .. } | Phase::Checked { .. } => 2,
        Phase::Done { .. } => 3,
    }
}

fn stepper(state: &State, s: &Strings) -> El {
    let current = stage(&state.trainer.phase);
    let mut steps = row().gap(8.0);
    for (index, name) in s.steps.iter().enumerate() {
        let fill = if index <= current { BLUE } else { STEP };
        let (color, weight) = if index == current {
            (INK, 600.0)
        } else {
            (SUB, 400.0)
        };
        steps = steps.child(
            col()
                .gap(6.0)
                .child(el().w(100.0).h(6.0).radius(3.0).fill(rgb(fill)))
                .child(write(*name, 13.0, weight, color)),
        );
    }
    steps
}

fn top_bar(state: &State, s: &Strings) -> El {
    let trainer = &state.trainer;
    let course = trainer.progress.course();
    let exit = button("exit", s.exit, "Esc", false, Command::Open(Screen::Today));
    let mut name = s.mode(trainer.mode).to_string();
    if trainer.mode == Mode::Groups {
        let newest = course
            .order
            .chars()
            .nth(course.introduced.min(course.level - 1));
        name = format!("{} {}", s.lesson, course.level - 1);
        if let Some(newest) = newest {
            name = format!("{name} · {} {newest}", s.symbol);
        }
    }
    let bar = row()
        .w_full()
        .gap(20.0)
        .center_y()
        .child(exit)
        .child(write(name, 17.0, 600.0, INK))
        .child(col().grow(1.0));
    if trainer.mode == Mode::Groups {
        bar.child(stepper(state, s))
    } else {
        let score = trainer.score;
        bar.child(note(format!(
            "{} {}. {} {}%",
            s.round,
            score.rounds,
            s.accuracy,
            score.percent()
        )))
    }
}

fn speaker() -> El {
    let mut bars = row().gap(8.0).center_y();
    for height in WAVE {
        bars = bars.child(el().w(10.0).h(height).radius(5.0).fill(rgb(BLUE)));
    }
    row()
        .w(220.0)
        .h(220.0)
        .center()
        .radius(110.0)
        .fill(rgb(CARD))
        .border(1.0, rgb(LINE))
        .child(bars)
}

fn act(key: &str, title: &str, hint: &str, primary: bool, action: Action) -> El {
    button(key, title, hint, primary, Command::Act(action))
}

fn repeat(footer: El, s: &Strings) -> El {
    footer
        .child(act("replay", s.replay, "Tab", false, Action::Replay))
        .child(act("slow", s.slower, "↓", false, Action::ReplaySlow))
}

fn cells(typed: &str, length: usize) -> El {
    let mut cells = row().gap(10.0);
    let filled = typed.chars().count();
    for index in 0..length.max(filled) {
        let symbol = typed.chars().nth(index).map(String::from);
        let edge = if index == filled { BLUE } else { LINE };
        cells = cells.child(
            row()
                .w(76.0)
                .h(92.0)
                .center()
                .radius(12.0)
                .fill(rgb(CARD))
                .border(2.0, rgb(edge))
                .child(mono(symbol.unwrap_or_default(), 40.0, INK)),
        );
    }
    cells
}

fn pairs(marks: &[Mark]) -> El {
    let mut pairs = row().flex_wrap().w_full().gap(10.0).center();
    for mark in marks {
        let shown = |symbol: Option<char>| match symbol {
            Some(' ') => "␣".to_string(),
            Some(symbol) => symbol.to_string(),
            None => "·".to_string(),
        };
        let (fill, edge, typed) = if mark.is_correct() {
            (CARD, LINE, SUB)
        } else {
            (WARN_GROUND, WARN, WARN)
        };
        pairs = pairs.child(
            col()
                .w(56.0)
                .padding(8.0)
                .gap(4.0)
                .center()
                .radius(12.0)
                .fill(rgb(fill))
                .border(2.0, rgb(edge))
                .child(mono(shown(mark.expected), 28.0, INK))
                .child(mono(shown(mark.typed), 28.0, typed)),
        );
    }
    pairs
}

fn missed(lang: Lang, s: &Strings, marks: &[Mark], lit: Lit) -> El {
    let mut symbols: Vec<char> = marks
        .iter()
        .filter(|mark| !mark.is_correct())
        .filter_map(|mark| mark.expected)
        .filter(|&symbol| symbol != ' ')
        .collect();
    symbols.sort_unstable();
    symbols.dedup();
    let mut list = col().gap(12.0);
    if !symbols.is_empty() {
        list = list.child(note(s.missed_chants));
    }
    for symbol in symbols.into_iter().take(MISSED_SHOWN) {
        list = list.child(labelled(lang, symbol, lit));
    }
    list
}

fn reveal(lang: Lang, s: &Strings, symbol: char, guess: Option<char>, lit: Lit) -> (El, El) {
    let answer = |name: &str, c: char, kind, size| {
        col()
            .gap(10.0)
            .center()
            .child(note(name))
            .child(tile(c.to_string(), kind, size))
    };
    let wrong = guess.filter(|&g| g != symbol);
    let mut shown = row().gap(48.0).center();
    if let Some(wrong) = wrong {
        shown = shown.child(answer(s.your_guess, wrong, Tile::Weak, 96.0));
    }
    shown = shown.child(answer(s.answer_is, symbol, Tile::Open, 140.0));
    let verdict = match (guess, wrong) {
        (None, _) => s.no_guess,
        (Some(_), None) => s.right,
        (Some(_), Some(_)) => s.compare,
    };
    let mut listen = row().gap(10.0).child(act(
        "replay",
        &format!("{} {symbol}", s.listen),
        "",
        false,
        Action::Play(symbol),
    ));
    if let Some(wrong) = wrong {
        listen = listen
            .child(act(
                "replay-guess",
                &format!("{} {wrong}", s.listen),
                "",
                false,
                Action::Play(wrong),
            ))
            .child(act(
                "replay-pair",
                &format!("{wrong}, {symbol}, {wrong}, {symbol}"),
                "",
                false,
                Action::PlayPair(wrong, symbol),
            ));
    }
    let mut chants = col().gap(12.0).child(labelled(lang, symbol, lit));
    if let Some(wrong) = wrong {
        chants = chants.child(labelled(lang, wrong, lit));
    }
    let center = col()
        .w_full()
        .gap(18.0)
        .center()
        .child(shown)
        .child(heading(verdict))
        .child(chants)
        .child(listen);
    let footer =
        repeat(row().gap(12.0), s).child(act("next", s.to_groups, "Enter", true, Action::Submit));
    (center, footer)
}

fn done(state: &State, s: &Strings, percent: u32, unlocked: Option<char>, lit: Lit) -> (El, El) {
    let threshold = state.trainer.progress.settings.threshold;
    let result = match unlocked {
        Some(symbol) => format!("{} {symbol}", s.unlocked),
        None => format!("{} {threshold}%. {}", s.threshold_is, s.repeat_lesson),
    };
    let confusion = state.trainer.lesson_confusion();
    let mut actions = row().gap(10.0);
    if let Some((sent, typed)) = confusion {
        actions = actions.child(act(
            "replay-pair",
            &format!("{} {sent}, {typed}", s.listen),
            "",
            false,
            Action::PlayPair(sent, typed),
        ));
    }
    let next = state.after_lesson();
    let title = match next {
        Command::Train(Mode::Groups) => s.again,
        Command::Train(_) => s.next_words,
        _ => s.finish,
    };
    if next != Command::Train(Mode::Groups) {
        actions = actions.child(button(
            "again",
            s.again,
            "",
            false,
            Command::Train(Mode::Groups),
        ));
    }
    let mut center = col()
        .w_full()
        .gap(20.0)
        .center()
        .child(mono(format!("{percent}%"), 72.0, INK))
        .child(write(result, 24.0, 700.0, INK))
        .child(pairs(&state.trainer.last_marks));
    let about = match confusion {
        Some((sent, typed)) => format!("{} {sent} → {typed}", s.lesson_confusion),
        None => s.last_group.to_string(),
    };
    center = center.child(note(about));
    if let Some((sent, typed)) = confusion {
        let lang = state.trainer.progress.settings.lang;
        center = center.child(
            col()
                .gap(12.0)
                .child(labelled(lang, sent, lit))
                .child(labelled(lang, typed, lit)),
        );
    }
    center = center.child(actions);
    (center, button("next", title, "Enter", true, next))
}

fn exercise(state: &State, s: &Strings, lit: Lit) -> (El, El) {
    let trainer = &state.trainer;
    let center = col().w_full().gap(22.0).center();
    let footer = row().gap(12.0);
    match &trainer.phase {
        Phase::Idle => {
            let text = match trainer.lock(trainer.mode) {
                Some(lock) => s.lock(lock),
                None => s.idle(trainer.mode),
            };
            (
                center.child(heading(text)),
                footer.child(act("start", s.start, "Enter", true, Action::Submit)),
            )
        }
        Phase::Guess { .. } => (
            center
                .child(speaker())
                .child(write(s.guess_question, 30.0, 700.0, INK))
                .child(note(s.guess_prompt)),
            repeat(footer, s).child(act("show", s.show, "Enter", true, Action::Submit)),
        ),
        Phase::Reveal { symbol, guess } => {
            reveal(trainer.progress.settings.lang, s, *symbol, *guess, lit)
        }
        Phase::Listen { target, typed } => {
            let mut center = center;
            if trainer.mode == Mode::Groups {
                let groups = trainer.progress.settings.groups;
                center = center.child(note(format!(
                    "{} {} / {groups}",
                    s.group,
                    trainer.score.rounds + 1
                )));
            }
            center = center.child(speaker());
            center = match trainer.mode {
                Mode::Groups | Mode::Numbers | Mode::Weak => {
                    center.child(cells(typed, target.chars().count()))
                }
                _ => center.child(mono(format!("{typed}_"), 40.0, INK)),
            };
            (
                center.child(note(s.keep_going)),
                repeat(footer, s)
                    .child(act("erase", s.erase, "Backspace", false, Action::Erase))
                    .child(act("check", s.check, "Enter", true, Action::Submit)),
            )
        }
        Phase::Checked { marks, .. } => (
            center
                .child(note(format!("{} / {}", s.sent, s.received)))
                .child(pairs(marks))
                .child(missed(trainer.progress.settings.lang, s, marks, lit)),
            repeat(footer, s).child(act("next", s.next, "Enter", true, Action::Submit)),
        ),
        Phase::Done { percent, unlocked } => done(state, s, *percent, *unlocked, lit),
    }
}

pub fn screen(state: &State, s: &Strings, lit: Lit) -> El {
    let (center, footer) = exercise(state, s, lit);
    let phase = stage(&state.trainer.phase);
    col()
        .h_full()
        .px(28.0)
        .pb(28.0)
        .pt(8.0)
        .gap(20.0)
        .child(top_bar(state, s))
        .child(
            col()
                .grow(1.0)
                .w_full()
                .center()
                .child(center.key(format!("phase-{phase}"))),
        )
        .child(row().key("footer").w_full().center().child(footer))
}
