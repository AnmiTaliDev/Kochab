// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::header;
use super::style::{INK, card, heading, line, note, paragraph, write};
use crate::i18n::Strings;

fn fact(name: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(16.0)
        .child(note(name).w(180.0))
        .child(write(value, 14.0, 500.0, INK).grow(1.0).w(0.0).wrap())
}

pub fn screen(s: &Strings, room: f32) -> El {
    let app = card()
        .w(room.min(720.0))
        .child(heading("Kochab"))
        .child(paragraph(s.about_app))
        .child(line())
        .child(fact(s.version, env!("CARGO_PKG_VERSION")))
        .child(fact(s.copyright, env!("CARGO_PKG_AUTHORS")))
        .child(fact(s.license, "GNU GPL 3.0 only"))
        .child(fact(s.word_lists, "CC BY-SA 4.0"))
        .child(fact(s.russian_chants, s.chants_source))
        .child(fact(s.built_with, "Rust, Rune"));
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.about, "", None))
        .child(app)
}
