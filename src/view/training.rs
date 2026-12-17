// SPDX-License-Identifier: GPL-3.0-only

use rune::tok::Theme;
use rune::{El, col, row, text};

use super::{ANSWER, HEADING, NORMAL, SYMBOL, button, hint, label, meter, panel, warning};
use crate::app::{Command, Screen, State};
use crate::course::Mark;
use crate::i18n::Strings;
use crate::material::Mode;
use crate::trainer::{Action, Phase};

fn marks_grid(marks: &[Mark], theme: &Theme) -> El {
    let mut grid = row().flex_wrap().w_full().gap(4.0).center();
    for mark in marks {
        let color = if mark.is_correct() {
            theme.text
        } else {
            warning()
        };
        let shown = |symbol: Option<char>| symbol.unwrap_or('·').to_string();
        let cell = col()
            .w(22.0)
            .center()
            .child(text(shown(mark.expected)).font(ANSWER).color(theme.text))
            .child(text(shown(mark.typed)).font(ANSWER).color(color));
        grid = grid.child(cell);
    }
    grid
}

fn header(state: &State, s: &Strings, theme: &Theme) -> El {
    let trainer = &state.trainer;
    let score = trainer.score;
    let groups = trainer.progress.settings.groups;
    let round = match trainer.mode {
        Mode::Groups => format!("{} {}/{groups}", s.round, score.rounds),
        _ => format!("{} {}", s.round, score.rounds),
    };
    let mut header = row()
        .gap(16.0)
        .center_y()
        .child(button(
            "back".into(),
            s.back,
            false,
            Command::Open(Screen::Home),
            theme,
        ))
        .child(label(s.mode(trainer.mode), HEADING, theme))
        .child(hint(
            format!("{round}. {} {}%", s.accuracy, score.percent()),
            theme,
        ));
    if trainer.mode == Mode::Groups {
        let fraction = score.rounds as f32 / groups as f32;
        header = header.child(meter(fraction, 180.0, theme));
    }
    header
}

fn act(key: &str, title: &str, selected: bool, action: Action, theme: &Theme) -> El {
    button(
        key.to_string(),
        title,
        selected,
        Command::Act(action),
        theme,
    )
}

fn card(state: &State, s: &Strings, theme: &Theme) -> El {
    let trainer = &state.trainer;
    let mut body = col().w_full().center().gap(14.0);
    let mut actions = row().key("actions").gap(8.0);
    match &trainer.phase {
        Phase::Idle => {
            body = body
                .key("idle")
                .child(label(s.idle(trainer.mode), NORMAL, theme));
            match trainer.lock(trainer.mode) {
                Some(lock) => body = body.child(hint(s.lock(lock), theme)),
                None => actions = actions.child(act("start", s.start, true, Action::Submit, theme)),
            }
        }
        Phase::Guess { .. } => {
            body = body
                .key("guess")
                .child(label("?", SYMBOL, theme))
                .child(label(s.guess_prompt, NORMAL, theme));
            actions = actions
                .child(act("show", s.show, false, Action::Submit, theme))
                .child(act("replay", s.replay, false, Action::Replay, theme));
        }
        Phase::Reveal { symbol, guess } => {
            let guessed = match guess {
                Some(guess) => format!("{} {guess}", s.your_guess),
                None => s.no_guess.to_string(),
            };
            body = body
                .key("reveal")
                .child(hint(s.answer_is, theme))
                .child(label(symbol.to_string(), SYMBOL, theme))
                .child(hint(guessed, theme));
            actions = actions
                .child(act("next", s.next, true, Action::Submit, theme))
                .child(act("replay", s.replay, false, Action::Replay, theme));
        }
        Phase::Listen { typed, .. } => {
            body = body
                .key("listen")
                .child(hint(s.listen_prompt, theme))
                .child(label(format!("{typed}_"), ANSWER, theme));
            actions = actions.child(act("check", s.check, true, Action::Submit, theme));
        }
        Phase::Checked { marks, .. } => {
            body = body
                .key("checked")
                .child(hint(format!("{} / {}", s.sent, s.received), theme))
                .child(marks_grid(marks, theme));
            actions = actions
                .child(act("next", s.next, true, Action::Submit, theme))
                .child(act("replay", s.replay, false, Action::Replay, theme));
        }
        Phase::Done { percent, unlocked } => {
            let result = match unlocked {
                Some(symbol) => format!("{} {symbol}", s.unlocked),
                None => s.repeat_lesson.to_string(),
            };
            body = body
                .key("done")
                .child(label(format!("{} {percent}%", s.accuracy), HEADING, theme))
                .child(label(result, NORMAL, theme));
            actions = actions.child(act("next", s.next, true, Action::Submit, theme));
        }
    }
    panel(theme)
        .key("card")
        .h(360.0)
        .center()
        .child(body)
        .child(actions)
}

pub fn screen(state: &State, s: &Strings, theme: &Theme) -> El {
    col()
        .gap(14.0)
        .child(header(state, s, theme))
        .child(card(state, s, theme))
        .child(hint(s.keys, theme))
}
