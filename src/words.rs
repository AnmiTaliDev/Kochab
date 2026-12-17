// SPDX-License-Identifier: GPL-3.0-only

use crate::course::Script;

fn word_lists(script: Script) -> &'static [&'static str] {
    match script {
        Script::Latin => &[
            include_str!("../words/en.txt"),
            include_str!("../words/en-abbr.txt"),
        ],
        Script::Cyrillic => &[include_str!("../words/ru.txt")],
    }
}

fn phrase_list(script: Script) -> &'static str {
    match script {
        Script::Latin => include_str!("../words/en-phrases.txt"),
        Script::Cyrillic => include_str!("../words/ru-phrases.txt"),
    }
}

fn readable(text: &str, unlocked: &[char]) -> Option<String> {
    let upper = text.to_uppercase();
    upper
        .chars()
        .all(|c| c == ' ' || unlocked.contains(&c))
        .then_some(upper)
}

pub fn words(script: Script, unlocked: &[char]) -> Vec<String> {
    word_lists(script)
        .iter()
        .flat_map(|list| list.split_whitespace())
        .filter_map(|word| readable(word, unlocked))
        .collect()
}

pub fn phrases(script: Script, unlocked: &[char]) -> Vec<String> {
    phrase_list(script)
        .lines()
        .filter_map(|phrase| readable(phrase, unlocked))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::morse;

    fn assert_keyable_and_unique<'a>(items: impl Iterator<Item = &'a str>) {
        let mut seen = HashSet::new();
        for item in items {
            assert!(
                item.split(' ').all(|word| !word.is_empty()
                    && word
                        .chars()
                        .all(|c| morse::code(morse::normalize(c)).is_some()
                            && c != 'ё'
                            && c != 'ъ')),
                "{item:?}"
            );
            assert!(seen.insert(item.to_uppercase()), "duplicate {item}");
        }
    }

    #[test]
    fn every_entry_is_keyable_and_unique() {
        for script in [Script::Latin, Script::Cyrillic] {
            assert_keyable_and_unique(
                word_lists(script)
                    .iter()
                    .flat_map(|list| list.split_whitespace()),
            );
            assert_keyable_and_unique(phrase_list(script).lines());
        }
    }
}
