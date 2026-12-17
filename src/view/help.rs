// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::header;
use super::rhythm::rhythm;
use super::style::{button, card, heading, paragraph};
use crate::app::{Command, State};
use crate::i18n::Strings;
use crate::trainer::Action;

pub fn screen(state: &State, s: &Strings, lit: Option<(char, usize)>, room: f32) -> El {
    let mut screen = col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(14.0)
        .child(header(s.help, "", None));
    for (index, (name, about)) in s.help_topics.into_iter().enumerate() {
        let mut topic = card()
            .w(room.min(720.0))
            .child(heading(name))
            .child(paragraph(about));
        if index == s.help_topics.len() - 1
            && let Some(symbol) = state.trainer.progress.course().order.chars().next()
        {
            topic = topic
                .child(rhythm(state.trainer.progress.settings.lang, symbol, lit))
                .child(row().child(button(
                    "help-listen",
                    &format!("{} {symbol}", s.listen),
                    "",
                    false,
                    Command::Act(Action::Play(symbol)),
                )));
        }
        screen = screen.child(topic);
    }
    screen
}
