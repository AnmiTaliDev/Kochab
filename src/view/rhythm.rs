// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, el, row};

use super::style::{BLUE, INK, WARN, mono, rgb, write};
use crate::chants;
use crate::i18n::Lang;

const SHORT_WIDTH: f32 = 44.0;
const LONG_WIDTH: f32 = 96.0;

pub fn rhythm(lang: Lang, symbol: char, lit: Option<(char, usize)>) -> El {
    let mut syllables = row().flex_wrap().center().gap(8.0);
    for (index, syllable) in chants::chant(lang, symbol).into_iter().enumerate() {
        let (bar, text) = if lit == Some((symbol, index)) {
            (WARN, WARN)
        } else {
            (BLUE, INK)
        };
        let width = if syllable.long {
            LONG_WIDTH
        } else {
            SHORT_WIDTH
        };
        syllables = syllables.child(
            col()
                .gap(6.0)
                .center()
                .child(el().w(width).h(12.0).radius(6.0).fill(rgb(bar)))
                .child(write(syllable.text, 16.0, 600.0, text)),
        );
    }
    syllables
}

pub fn labelled(lang: Lang, symbol: char, lit: Option<(char, usize)>) -> El {
    row()
        .gap(14.0)
        .center_y()
        .child(mono(symbol.to_string(), 22.0, INK).w(24.0))
        .child(rhythm(lang, symbol, lit))
}
