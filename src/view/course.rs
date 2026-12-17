// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::style::{BLUE, INK, SUB, Tile, button, card, note, tile, write};
use super::{header, symbol_state};
use crate::app::{Command, State};
use crate::i18n::Strings;
use crate::material::Mode;
use crate::trainer::Action;

const STAGE_STARTS: [usize; 5] = [0, 8, 16, 23, 33];

fn symbol(state: &State, index: usize, symbol: char) -> El {
    tile(symbol.to_string(), symbol_state(state, index, symbol), 44.0)
        .key(format!("symbol-{index}"))
        .on_press(move |state: &mut State| state.run(Command::Act(Action::Play(symbol))))
}

fn stage(state: &State, s: &Strings, number: usize, start: usize, end: usize) -> El {
    let course = state.trainer.progress.course();
    let mut tiles = row().flex_wrap().grow(1.0).w(0.0).gap(8.0);
    for (index, c) in course.order.chars().enumerate().take(end).skip(start) {
        tiles = tiles.child(symbol(state, index, c));
    }
    let (name, about) = s.stages[number];
    let title = col()
        .w(220.0)
        .gap(2.0)
        .child(write(format!("{}. {name}", number + 1), 17.0, 700.0, INK))
        .child(note(about).w(220.0).wrap());
    let opened = course.level.clamp(start, end) - start;
    card().w_full().child(
        row()
            .w_full()
            .gap(16.0)
            .center_y()
            .child(title)
            .child(tiles)
            .child(write(
                format!("{opened} / {}", end - start),
                15.0,
                600.0,
                SUB,
            )),
    )
}

fn legend(s: &Strings) -> El {
    let mut legend = row().gap(20.0);
    for (kind, name) in [
        (Tile::Open, s.legend_open),
        (Tile::Weak, s.legend_weak),
        (Tile::Next, s.legend_next),
        (Tile::Locked, s.legend_locked),
    ] {
        legend = legend.child(
            row()
                .gap(8.0)
                .center_y()
                .child(tile("", kind, 18.0).radius(4.0))
                .child(note(name)),
        );
    }
    legend
}

pub fn screen(state: &State, s: &Strings) -> El {
    let size = state.trainer.progress.course().size();
    let start = button(
        "continue",
        s.continue_course,
        "",
        true,
        Command::Train(Mode::Groups),
    )
    .fill(super::style::rgb(BLUE));
    let mut screen = col().px(32.0).pb(32.0).pt(8.0).gap(12.0).child(header(
        s.course,
        s.course_about,
        Some(start),
    ));
    for (number, &first) in STAGE_STARTS.iter().enumerate() {
        let end = STAGE_STARTS.get(number + 1).copied().unwrap_or(size);
        if first < size {
            screen = screen.child(stage(state, s, number, first, end.min(size)));
        }
    }
    screen.child(legend(s))
}
