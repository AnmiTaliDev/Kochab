// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::course::Script;
use crate::material::Mode;

pub const KEPT_SESSIONS: usize = 2000;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Session {
    pub day: i32,
    pub script: Script,
    pub mode: Mode,
    pub rounds: u32,
    pub correct: u32,
    pub total: u32,
    #[serde(default)]
    pub seconds: u32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Totals {
    pub sessions: u32,
    pub correct: u32,
    pub total: u32,
}

impl Totals {
    pub fn percent(&self) -> u32 {
        (self.correct * 100).checked_div(self.total).unwrap_or(0)
    }

    fn add(&mut self, session: &Session) {
        self.sessions += 1;
        self.correct += session.correct;
        self.total += session.total;
    }
}

pub fn today() -> i32 {
    chrono::Local::now().date_naive().num_days_from_ce()
}

pub fn day_label(day: i32) -> String {
    NaiveDate::from_num_days_from_ce_opt(day)
        .map(|date| date.format("%d.%m").to_string())
        .unwrap_or_default()
}

pub fn totals<'a>(sessions: impl IntoIterator<Item = &'a Session>) -> Totals {
    let mut totals = Totals::default();
    for session in sessions {
        totals.add(session);
    }
    totals
}

pub fn daily(sessions: &[Session], today: i32, days: i32) -> Vec<(i32, Totals)> {
    let mut by_day: BTreeMap<i32, Totals> = (today - days + 1..=today)
        .map(|day| (day, Totals::default()))
        .collect();
    for session in sessions {
        if let Some(totals) = by_day.get_mut(&session.day) {
            totals.add(session);
        }
    }
    by_day.into_iter().collect()
}

pub fn streak(sessions: &[Session], today: i32) -> u32 {
    let trained = |day: i32| sessions.iter().any(|s| s.day == day);
    let mut day = if trained(today) { today } else { today - 1 };
    let mut length = 0;
    while trained(day) {
        length += 1;
        day -= 1;
    }
    length
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(day: i32) -> Session {
        Session {
            day,
            script: Script::Latin,
            mode: Mode::Groups,
            rounds: 1,
            correct: 4,
            total: 5,
            seconds: 60,
        }
    }

    #[test]
    fn streak_survives_until_the_end_of_the_next_day() {
        let sessions = [on(10), on(11), on(12)];
        assert_eq!(streak(&sessions, 12), 3);
        assert_eq!(streak(&sessions, 13), 3);
        assert_eq!(streak(&sessions, 14), 0);
    }

    #[test]
    fn daily_totals_include_empty_days() {
        let days = daily(&[on(10), on(10)], 11, 3);
        assert_eq!(days.len(), 3);
        assert_eq!(days[1].1.percent(), 80);
        assert_eq!(days[2].1.sessions, 0);
    }
}
