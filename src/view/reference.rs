// SPDX-License-Identifier: GPL-3.0-only

use rune::tok::Theme;
use rune::{El, col, row};

use super::{HEADING, hint, label, script_switch};
use crate::app::{Command, State};
use crate::i18n::Strings;
use crate::trainer::Action;

pub fn screen(state: &State, s: &Strings, theme: &Theme) -> El {
    let mut tiles = row().flex_wrap().w_full().gap(8.0);
    for (index, symbol) in state.trainer.progress.course().order.chars().enumerate() {
        tiles = tiles.child(
            row()
                .key(format!("symbol-{index}"))
                .w(64.0)
                .h(64.0)
                .center()
                .radius(8.0)
                .fill(theme.card)
                .on_press(move |state: &mut State| state.run(Command::Act(Action::Play(symbol))))
                .child(label(symbol.to_string(), HEADING, theme)),
        );
    }
    col()
        .gap(14.0)
        .child(script_switch(state, s, theme))
        .child(hint(s.reference_hint, theme))
        .child(tiles)
}
