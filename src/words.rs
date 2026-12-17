// SPDX-License-Identifier: GPL-3.0-only

use crate::course::Script;

pub const MINIMUM_WORDS: usize = 10;

fn lists(script: Script) -> &'static [&'static str] {
    match script {
        Script::Latin => &[
            include_str!("../words/en.txt"),
            include_str!("../words/en-abbr.txt"),
        ],
        Script::Cyrillic => &[include_str!("../words/ru.txt")],
    }
}

fn all(script: Script) -> impl Iterator<Item = &'static str> {
    lists(script)
        .iter()
        .flat_map(|list| list.split_whitespace())
}

pub fn available(script: Script, unlocked: &[char]) -> Vec<String> {
    all(script)
        .map(str::to_uppercase)
        .filter(|word| word.chars().all(|c| unlocked.contains(&c)))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::morse;

    #[test]
    fn every_word_is_keyable_and_unique() {
        for script in [Script::Latin, Script::Cyrillic] {
            let mut seen = HashSet::new();
            for word in all(script) {
                assert!(
                    word.chars()
                        .all(|c| morse::code(morse::normalize(c)).is_some()
                            && c != 'ё'
                            && c != 'ъ'),
                    "{word}"
                );
                assert!(seen.insert(word.to_uppercase()), "duplicate {word}");
            }
        }
    }
}
