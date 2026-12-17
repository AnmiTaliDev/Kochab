// SPDX-License-Identifier: GPL-3.0-only

use crate::i18n::Lang;
use crate::morse;

const RUSSIAN: &str = include_str!("../words/chants.txt");

#[derive(Debug, PartialEq)]
pub struct Syllable {
    pub text: &'static str,
    pub long: bool,
}

pub fn chant(lang: Lang, symbol: char) -> Vec<Syllable> {
    let Some(code) = morse::code(symbol) else {
        return Vec::new();
    };
    let signals = code.chars().map(|signal| signal == '-');
    match lang {
        Lang::Ru => russian(code)
            .split('-')
            .zip(signals)
            .map(|(text, long)| Syllable { text, long })
            .collect(),
        Lang::En => signals
            .enumerate()
            .map(|(index, long)| {
                let text = if long {
                    "dah"
                } else if index + 1 == code.len() {
                    "dit"
                } else {
                    "di"
                };
                Syllable { text, long }
            })
            .collect(),
    }
}

fn russian(code: &str) -> &'static str {
    RUSSIAN
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|&(candidate, _)| candidate == code)
        .map(|(_, chant)| chant)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{CYRILLIC_ORDER, LATIN_ORDER};

    fn is_long(syllable: &str) -> bool {
        let letters: Vec<char> = syllable.chars().collect();
        letters
            .windows(2)
            .any(|pair| pair[0] == pair[1] && "аеёиоуыэюя".contains(pair[0]))
    }

    #[test]
    fn every_course_symbol_has_a_chant_in_its_rhythm() {
        for symbol in LATIN_ORDER.chars().chain(CYRILLIC_ORDER.chars()) {
            let code = morse::code(symbol).unwrap();
            let syllables = chant(Lang::Ru, symbol);
            assert_eq!(syllables.len(), code.len(), "{symbol}");
            assert_eq!(russian(code).split('-').count(), code.len(), "{symbol}");
            for syllable in &syllables {
                assert_eq!(is_long(syllable.text), syllable.long, "{symbol}");
            }
        }
    }

    #[test]
    fn english_chants_end_in_dit_or_dah() {
        let spoken: Vec<_> = chant(Lang::En, 'R').iter().map(|s| s.text).collect();
        assert_eq!(spoken, ["di", "dah", "dit"]);
    }
}
