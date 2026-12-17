// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::style::{INK, card, heading, line, note, paragraph, write};
use crate::i18n::Strings;

const NOTICE: &str = include_str!("../../NOTICE");

fn fact(name: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(16.0)
        .child(note(name).w(140.0))
        .child(write(value, 14.0, 500.0, INK).grow(1.0).w(0.0).wrap())
}

fn program(s: &Strings) -> El {
    card()
        .w_full()
        .child(heading("Kochab"))
        .child(paragraph(s.about_app))
        .child(line())
        .child(fact(s.version, env!("CARGO_PKG_VERSION")))
        .child(fact(s.copyright, env!("CARGO_PKG_AUTHORS")))
        .child(fact(s.license, "GNU GPL 3.0 only"))
}

fn notice() -> El {
    let mut card = card().w_full().gap(6.0).child(heading("NOTICE"));
    for entry in NOTICE.split("\n\n").skip(1) {
        let mut lines = entry.lines();
        card = card.child(line());
        if let Some(name) = lines.next() {
            card = card.child(write(name, 15.0, 700.0, INK));
        }
        for text in lines {
            card = card.child(paragraph(text));
        }
    }
    card
}

pub fn panel(s: &Strings) -> El {
    col().w_full().gap(14.0).child(program(s)).child(notice())
}
