// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

use crate::course::{Course, Script};
use crate::words;

const MINIMUM_WORDS: usize = 10;
const MINIMUM_PHRASES: usize = 5;
const WEAK_ERROR: f32 = 0.05;
const WEAK_SYMBOLS: usize = 5;
const PREFIXES: [&str; 18] = [
    "K", "W", "N", "R", "UA", "DL", "G", "F", "I", "EA", "SP", "OK", "UR", "UN", "JA", "VK", "PY",
    "LU",
];

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Groups,
    Words,
    Phrases,
    Callsigns,
    Numbers,
    Weak,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lock {
    Words,
    Phrases,
    Digits,
    LatinOnly,
    NoMistakes,
}

fn pick<'a, T>(items: &'a [T], random: &mut fastrand::Rng) -> &'a T {
    &items[random.usize(..items.len())]
}

fn sequence(symbols: &[char], length: usize, random: &mut fastrand::Rng) -> String {
    (0..length).map(|_| *pick(symbols, random)).collect()
}

fn listed(
    mut items: Vec<String>,
    minimum: usize,
    lock: Lock,
    previous: &str,
    random: &mut fastrand::Rng,
) -> Result<String, Lock> {
    if items.len() < minimum {
        return Err(lock);
    }
    items.retain(|item| item != previous);
    Ok(items.swap_remove(random.usize(..items.len())))
}

fn callsign(unlocked: &[char], random: &mut fastrand::Rng) -> Result<String, Lock> {
    let digits: Vec<char> = unlocked
        .iter()
        .copied()
        .filter(char::is_ascii_digit)
        .collect();
    let letters: Vec<char> = unlocked
        .iter()
        .copied()
        .filter(char::is_ascii_alphabetic)
        .collect();
    let prefixes: Vec<&str> = PREFIXES
        .into_iter()
        .filter(|prefix| prefix.chars().all(|c| letters.contains(&c)))
        .collect();
    if digits.is_empty() || prefixes.is_empty() {
        return Err(Lock::Digits);
    }
    let mut callsign = pick(&prefixes, random).to_string();
    callsign.push(*pick(&digits, random));
    let suffix = random.usize(1..=3);
    callsign.push_str(&sequence(&letters, suffix, random));
    Ok(callsign)
}

fn weak(course: &Course, length: usize, random: &mut fastrand::Rng) -> Result<String, Lock> {
    let mut unlocked = course.unlocked();
    unlocked.sort_by(|&a, &b| course.error(b).total_cmp(&course.error(a)));
    let mistaken = unlocked
        .iter()
        .filter(|&&c| course.error(c) > WEAK_ERROR)
        .count();
    if mistaken == 0 {
        return Err(Lock::NoMistakes);
    }
    unlocked.truncate(mistaken.clamp(3, WEAK_SYMBOLS));
    Ok(sequence(&unlocked, length, random))
}

pub fn target(
    mode: Mode,
    script: Script,
    course: &Course,
    length: usize,
    previous: &str,
    random: &mut fastrand::Rng,
) -> Result<String, Lock> {
    let unlocked = course.unlocked();
    match mode {
        Mode::Groups => Ok(course.group(length, random)),
        Mode::Words => listed(
            words::words(script, &unlocked),
            MINIMUM_WORDS,
            Lock::Words,
            previous,
            random,
        ),
        Mode::Phrases => listed(
            words::phrases(script, &unlocked),
            MINIMUM_PHRASES,
            Lock::Phrases,
            previous,
            random,
        ),
        Mode::Callsigns if script == Script::Cyrillic => Err(Lock::LatinOnly),
        Mode::Callsigns => callsign(&unlocked, random),
        Mode::Numbers => {
            let digits: Vec<char> = unlocked.into_iter().filter(char::is_ascii_digit).collect();
            if digits.len() < 2 {
                return Err(Lock::Digits);
            }
            Ok(sequence(&digits, length, random))
        }
        Mode::Weak => weak(course, length, random),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [Mode; 6] = [
        Mode::Groups,
        Mode::Words,
        Mode::Phrases,
        Mode::Callsigns,
        Mode::Numbers,
        Mode::Weak,
    ];

    fn course(level: usize) -> Course {
        let mut course = Course {
            level,
            ..Course::default()
        };
        course.repair(Script::Latin);
        course
    }

    fn make(mode: Mode, course: &Course) -> Result<String, Lock> {
        target(
            mode,
            Script::Latin,
            course,
            5,
            "",
            &mut fastrand::Rng::with_seed(3),
        )
    }

    #[test]
    fn every_mode_except_weak_works_with_the_full_course() {
        let course = course(100);
        for mode in MODES {
            if mode != Mode::Weak {
                let target = make(mode, &course).unwrap();
                assert!(target.chars().all(|c| c == ' ' || course.order.contains(c)));
            }
        }
    }

    #[test]
    fn digit_modes_are_locked_without_digits() {
        assert_eq!(make(Mode::Numbers, &course(2)), Err(Lock::Digits));
        assert_eq!(make(Mode::Callsigns, &course(2)), Err(Lock::Digits));
    }

    #[test]
    fn weak_mode_uses_mistaken_symbols() {
        let mut course = course(10);
        assert_eq!(make(Mode::Weak, &course), Err(Lock::NoMistakes));
        course.errors.insert("S".to_string(), 0.5);
        assert!(make(Mode::Weak, &course).unwrap().len() == 5);
    }
}
