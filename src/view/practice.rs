// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::header;
use super::style::{INK, SUB, WARN, button, card, note, paragraph, write};
use crate::app::{Command, State};
use crate::course::Script;
use crate::i18n::Strings;
use crate::material::Mode;
use crate::words;

fn fact(state: &State, s: &Strings, mode: Mode) -> String {
    let progress = &state.trainer.progress;
    let script: Script = progress.settings.script;
    let unlocked = progress.course().unlocked();
    match mode {
        Mode::Words => format!("{} {}", s.available, words::words(script, &unlocked).len()),
        Mode::Phrases => format!(
            "{} {}",
            s.available,
            words::phrases(script, &unlocked).len()
        ),
        _ => progress
            .history
            .iter()
            .filter(|session| session.script == script && session.mode == mode)
            .filter_map(|session| (session.correct * 100).checked_div(session.total))
            .max()
            .map(|best| format!("{} {best}%", s.best))
            .unwrap_or_default(),
    }
}

fn mode_card(state: &State, s: &Strings, mode: Mode) -> El {
    let lock = state.trainer.lock(mode);
    let color = if lock.is_some() { SUB } else { INK };
    let bottom = match lock {
        Some(lock) => write(s.lock(lock), 13.0, 600.0, WARN).w_full().wrap(),
        None => col()
            .w_full()
            .gap(8.0)
            .child(note(fact(state, s, mode)))
            .child(row().child(button(
                &format!("mode-{mode:?}"),
                s.run,
                "",
                false,
                Command::Train(mode),
            ))),
    };
    card()
        .grow(1.0)
        .w(0.0)
        .h(200.0)
        .gap(8.0)
        .child(write(s.mode(mode), 19.0, 700.0, color))
        .child(paragraph(s.idle(mode)))
        .child(col().grow(1.0))
        .child(bottom)
}

fn section(state: &State, s: &Strings, name: &str, modes: [Mode; 3]) -> El {
    let mut cards = row().w_full().gap(14.0);
    for mode in modes {
        cards = cards.child(mode_card(state, s, mode));
    }
    col()
        .gap(10.0)
        .child(write(name, 14.0, 600.0, SUB))
        .child(cards)
}

pub fn screen(state: &State, s: &Strings) -> El {
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.practice, s.practice_about, None))
        .child(section(
            state,
            s,
            s.by_ear,
            [Mode::Groups, Mode::Weak, Mode::Numbers],
        ))
        .child(section(
            state,
            s,
            s.real_text,
            [Mode::Words, Mode::Phrases, Mode::Callsigns],
        ))
}
