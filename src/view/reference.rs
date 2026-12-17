// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::rhythm::rhythm;
use super::style::{INK, button, card, note, paragraph, tile};
use super::{header, symbol_state};
use crate::app::{Command, REFERENCE_COLUMNS, State};
use crate::i18n::Strings;
use crate::trainer::Action;

const TILE: f32 = 48.0;
const GAP: f32 = 6.0;
const WIDE: f32 = 840.0;
const CARD_PADDING: f32 = 44.0;

fn grid(state: &State, selected: char, size: f32) -> El {
    let symbols: Vec<char> = state.trainer.progress.course().order.chars().collect();
    let mut grid = col().gap(GAP);
    for (line, chunk) in symbols.chunks(REFERENCE_COLUMNS).enumerate() {
        let mut tiles = row().gap(GAP);
        for (column, &symbol) in chunk.iter().enumerate() {
            let index = line * REFERENCE_COLUMNS + column;
            let mut tile = tile(symbol.to_string(), symbol_state(state, index, symbol), size)
                .key(format!("symbol-{index}"))
                .on_press(move |state: &mut State| state.run(Command::Select(symbol)));
            if symbol == selected {
                tile = tile.border(4.0, super::style::rgb(INK));
            }
            tiles = tiles.child(tile);
        }
        grid = grid.child(tiles);
    }
    grid
}

fn detail(state: &State, s: &Strings, symbol: char, lit: Option<(char, usize)>, width: f32) -> El {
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
        .w(width)
        .child(note(s.selected))
        .child(row().w_full().center().child(tile(
            symbol.to_string(),
            symbol_state(state, index, symbol),
            140.0,
        )))
        .child(rhythm(state.trainer.progress.settings.lang, symbol, lit).w_full())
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

pub fn screen(state: &State, s: &Strings, lit: Option<(char, usize)>, room: f32) -> El {
    let order = &state.trainer.progress.course().order;
    let selected = state
        .selected
        .filter(|&c| order.contains(c))
        .or_else(|| order.chars().next())
        .unwrap_or('K');
    let width = if room < WIDE { 240.0 } else { 320.0 };
    let columns = REFERENCE_COLUMNS as f32;
    let fitting = (room - width - 16.0 - CARD_PADDING - GAP * (columns - 1.0)) / columns;
    let panels = row()
        .w_full()
        .gap(16.0)
        .child(card().child(grid(state, selected, fitting.min(TILE))))
        .child(detail(state, s, selected, lit, width));
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.reference, s.reference_hint, None))
        .child(panels)
}
