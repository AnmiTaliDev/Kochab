// SPDX-License-Identifier: GPL-3.0-only

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::morse;

pub const LATIN_ORDER: &str = "KMURESNAPTLWI.JZ=FOY,VG5/Q92H38B?47C1D60X";
pub const CYRILLIC_ORDER: &str = "КМУРЕСНАПТЛВИ.ЙЗ=ФОЫ,ЖГ5/Щ92Х38Б?47Ц1Д60ЬШЧЮЯЭ";

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Script {
    Latin,
    Cyrillic,
}

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Tally {
    pub heard: u32,
    pub correct: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Course {
    pub order: String,
    pub level: usize,
    pub introduced: usize,
    pub errors: BTreeMap<String, f32>,
    pub tallies: BTreeMap<String, Tally>,
    pub confusions: BTreeMap<String, u32>,
}

impl Default for Course {
    fn default() -> Self {
        Course {
            order: String::new(),
            level: 2,
            introduced: 0,
            errors: BTreeMap::new(),
            tallies: BTreeMap::new(),
            confusions: BTreeMap::new(),
        }
    }
}

fn is_valid_order(order: &str) -> bool {
    let mut seen = HashSet::new();
    order.chars().count() >= 2
        && order
            .chars()
            .all(|c| morse::code(c).is_some() && morse::normalize(c) == c && seen.insert(c))
}

impl Course {
    pub fn repair(&mut self, script: Script) {
        if !is_valid_order(&self.order) {
            self.order = match script {
                Script::Latin => LATIN_ORDER,
                Script::Cyrillic => CYRILLIC_ORDER,
            }
            .to_string();
        }
        self.level = self.level.clamp(2, self.size());
        self.introduced = self.introduced.min(self.level);
    }

    pub fn size(&self) -> usize {
        self.order.chars().count()
    }

    pub fn unlocked(&self) -> Vec<char> {
        self.order.chars().take(self.level).collect()
    }

    pub fn pending_symbol(&self) -> Option<char> {
        if self.introduced < self.level {
            self.order.chars().nth(self.introduced)
        } else {
            None
        }
    }

    pub fn record(&mut self, mark: &Mark) {
        let Some(expected) = mark.expected.filter(|&c| c != ' ') else {
            return;
        };
        let correct = mark.is_correct();
        let error = self.errors.entry(expected.to_string()).or_insert(0.0);
        *error = *error * 0.8 + if correct { 0.0 } else { 0.2 };
        let tally = self.tallies.entry(expected.to_string()).or_default();
        tally.heard += 1;
        tally.correct += u32::from(correct);
        if let Some(typed) = mark.typed.filter(|&c| c != ' ')
            && !correct
        {
            *self
                .confusions
                .entry(format!("{expected}{typed}"))
                .or_insert(0) += 1;
        }
    }

    pub fn error(&self, symbol: char) -> f32 {
        self.errors.get(&symbol.to_string()).copied().unwrap_or(0.0)
    }

    pub fn top_confusions(&self, count: usize) -> Vec<(char, char, u32)> {
        let mut pairs: Vec<(char, char, u32)> = self
            .confusions
            .iter()
            .filter_map(|(pair, &times)| {
                let mut symbols = pair.chars();
                Some((symbols.next()?, symbols.next()?, times))
            })
            .collect();
        pairs.sort_by_key(|&(_, _, times)| Reverse(times));
        pairs.truncate(count);
        pairs
    }

    fn weight(&self, index: usize, symbol: char) -> f32 {
        let error = self.error(symbol);
        let newest = if index + 1 == self.level { 2.0 } else { 0.0 };
        1.0 + 4.0 * error + newest
    }

    pub fn group(&self, length: usize, random: &mut fastrand::Rng) -> String {
        let weighted: Vec<(char, f32)> = self
            .unlocked()
            .into_iter()
            .enumerate()
            .map(|(i, c)| (c, self.weight(i, c)))
            .collect();
        let total: f32 = weighted.iter().map(|(_, w)| w).sum();
        let mut group = String::new();
        for _ in 0..length {
            let mut roll = random.f32() * total;
            let mut chosen = weighted[weighted.len() - 1].0;
            for &(symbol, weight) in &weighted {
                if roll < weight {
                    chosen = symbol;
                    break;
                }
                roll -= weight;
            }
            group.push(chosen);
        }
        group
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub expected: Option<char>,
    pub typed: Option<char>,
}

impl Mark {
    pub fn is_correct(&self) -> bool {
        self.expected == self.typed
    }
}

pub fn align(expected: &str, typed: &str) -> Vec<Mark> {
    let e: Vec<char> = expected.chars().collect();
    let t: Vec<char> = typed.chars().collect();
    let mut cost = vec![vec![0usize; t.len() + 1]; e.len() + 1];
    for (i, row) in cost.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in cost[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=e.len() {
        for j in 1..=t.len() {
            let substitute = cost[i - 1][j - 1] + usize::from(e[i - 1] != t[j - 1]);
            cost[i][j] = substitute.min(cost[i - 1][j] + 1).min(cost[i][j - 1] + 1);
        }
    }
    let (mut i, mut j) = (e.len(), t.len());
    let mut marks = Vec::new();
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && cost[i][j] == cost[i - 1][j - 1] + usize::from(e[i - 1] != t[j - 1]) {
            marks.push(Mark {
                expected: Some(e[i - 1]),
                typed: Some(t[j - 1]),
            });
            i -= 1;
            j -= 1;
        } else if i > 0 && cost[i][j] == cost[i - 1][j] + 1 {
            marks.push(Mark {
                expected: Some(e[i - 1]),
                typed: None,
            });
            i -= 1;
        } else {
            marks.push(Mark {
                expected: None,
                typed: Some(t[j - 1]),
            });
            j -= 1;
        }
    }
    marks.reverse();
    marks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_orders_are_valid() {
        assert!(is_valid_order(LATIN_ORDER));
        assert!(is_valid_order(CYRILLIC_ORDER));
    }

    #[test]
    fn missed_symbol_does_not_shift_the_rest() {
        let marks = align("KMURE", "KURE");
        assert_eq!(marks.iter().filter(|m| m.is_correct()).count(), 4);
        assert_eq!(marks[1].typed, None);
    }

    #[test]
    fn confusions_are_counted_and_ordered() {
        let mut course = Course::default();
        for (expected, typed) in [('K', 'M'), ('S', 'H'), ('S', 'H')] {
            course.record(&Mark {
                expected: Some(expected),
                typed: Some(typed),
            });
        }
        assert_eq!(course.top_confusions(1), [('S', 'H', 2)]);
    }

    #[test]
    fn group_uses_unlocked_symbols() {
        let mut course = Course::default();
        course.repair(Script::Latin);
        let group = course.group(50, &mut fastrand::Rng::with_seed(1));
        assert!(group.chars().all(|c| c == 'K' || c == 'M'));
    }
}
