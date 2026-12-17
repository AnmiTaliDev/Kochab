// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::rhythm::rhythm;
use super::style::{INK, button, card, note, paragraph, tile};
use super::{header, symbol_state};
use crate::app::{Command, State};
use crate::i18n::Strings;
use crate::trainer::Action;

fn grid(state: &State, selected: char) -> El {
    let mut grid = row().flex_wrap().w_full().gap(10.0);
    for (index, symbol) in state.trainer.progress.course().order.chars().enumerate() {
        let mut tile = tile(symbol.to_string(), symbol_state(state, index, symbol), 58.0)
            .key(format!("symbol-{index}"))
            .on_press(move |state: &mut State| state.run(Command::Select(symbol)));
        if symbol == selected {
            tile = tile.border(4.0, super::style::rgb(INK));
        }
        grid = grid.child(tile);
    }
    grid
}

fn detail(state: &State, s: &Strings, symbol: char) -> El {
    let course = state.trainer.progress.course();
    let tally = course.tallies.get(&symbol.to_string());
    let accuracy = match tally {
        Some(tally) if tally.heard > 0 => format!(
            "{} {}%, {} {}",
            s.accuracy,
            tally.correct * 100 / tally.heard,
            s.answers,
            tally.heard
        ),
        _ => s.not_heard.to_string(),
    };
    let confused = course
        .top_confusions(usize::MAX)
        .into_iter()
        .find(|&(sent, _, _)| sent == symbol);
    let index = course.order.chars().position(|c| c == symbol).unwrap_or(0);
    let mut detail = card()
        .w(320.0)
        .child(note(s.selected))
        .child(row().w_full().center().child(tile(
            symbol.to_string(),
            symbol_state(state, index, symbol),
            140.0,
        )))
        .child(rhythm(state.trainer.progress.settings.lang, symbol).w_full())
        .child(button(
            "listen",
            s.listen,
            "",
            true,
            Command::Act(Action::Play(symbol)),
        ))
        .child(button(
            "listen-slow",
            s.slower,
            "",
            false,
            Command::Act(Action::PlaySlow(symbol)),
        ));
    if !state.trainer.words_with(symbol).is_empty() {
        detail = detail.child(button(
            "listen-word",
            s.listen_in_word,
            "",
            false,
            Command::Act(Action::PlayWord(symbol)),
        ));
    }
    detail = detail.child(paragraph(accuracy));
    if let Some((_, typed, _)) = confused {
        detail = detail.child(paragraph(format!("{} {typed}", s.confused_with)));
    }
    detail
}

pub fn screen(state: &State, s: &Strings) -> El {
    let order = &state.trainer.progress.course().order;
    let selected = state
        .selected
        .filter(|&c| order.contains(c))
        .or_else(|| order.chars().next())
        .unwrap_or('K');
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.reference, s.reference_hint, None))
        .child(paragraph(s.chant_about))
        .child(
            row()
                .w_full()
                .gap(16.0)
                .child(card().grow(1.0).w(0.0).child(grid(state, selected)))
                .child(detail(state, s, selected)),
        )
}
