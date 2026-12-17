// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, el, row};

use super::header;
use super::style::{
    BLUE, INK, SUB, Tile, WARN, button, card, heading, line, meter, note, rgb, tile, write,
};
use crate::app::{Command, State};
use crate::history::{self, Session};
use crate::i18n::Strings;
use crate::material::Mode;

const CHART_DAYS: i32 = 14;
const CHART_HEIGHT: f32 = 120.0;
const WEAK_SHOWN: usize = 4;
const SESSIONS_SHOWN: usize = 10;
const SIDE_BY_SIDE: f32 = 990.0;

fn figure(name: &str, value: String) -> El {
    card()
        .gap(6.0)
        .child(note(name))
        .child(write(value, 30.0, 700.0, INK))
}

fn duration(s: &Strings, seconds: u32) -> String {
    let minutes = seconds.div_ceil(60);
    if minutes < 60 {
        format!("{minutes} {}", s.minutes)
    } else {
        format!(
            "{} {} {} {}",
            minutes / 60,
            s.hours,
            minutes % 60,
            s.minutes
        )
    }
}

fn figures(state: &State, s: &Strings, sessions: &[Session], room: f32) -> El {
    let today = history::today();
    let week = history::totals(sessions.iter().filter(|x| x.day > today - 7));
    let seconds = sessions.iter().map(|x| x.seconds).sum();
    let figures = [
        figure(s.week_accuracy, format!("{}%", week.percent())),
        figure(s.total_time, duration(s, seconds)),
        figure(s.streak, history::streak(sessions, today).to_string()),
        figure(
            s.speed,
            format!("{} WPM", state.trainer.progress.settings.effective_wpm),
        ),
    ];
    let mut line = row().flex_wrap().w_full().gap(14.0);
    for figure in figures {
        line = line.child(if room < SIDE_BY_SIDE {
            figure.w((room - 14.0) / 2.0)
        } else {
            figure.grow(1.0).w(0.0)
        });
    }
    line
}

fn chart(s: &Strings, sessions: &[Session]) -> El {
    let mut columns = row().gap(6.0);
    for (day, totals) in history::daily(sessions, history::today(), CHART_DAYS) {
        let percent = totals.percent();
        let (height, value) = if totals.total == 0 {
            (2.0, String::new())
        } else {
            (
                (CHART_HEIGHT * percent as f32 / 100.0).max(2.0),
                percent.to_string(),
            )
        };
        columns = columns.child(
            col()
                .w(30.0)
                .gap(4.0)
                .center()
                .child(write(value, 11.0, 400.0, SUB).h(14.0))
                .child(col().h(CHART_HEIGHT - height))
                .child(el().w(24.0).h(height).radius(4.0).fill(rgb(BLUE)))
                .child(write(history::day_label(day), 10.0, 400.0, SUB)),
        );
    }
    card()
        .grow(1.0)
        .w(0.0)
        .child(heading(s.accuracy_by_day))
        .child(columns)
}

fn weak(state: &State, s: &Strings) -> El {
    let course = state.trainer.progress.course();
    let threshold = state.trainer.progress.settings.threshold;
    let mut tallies: Vec<(u32, &String)> = course
        .tallies
        .iter()
        .filter(|(_, tally)| tally.correct * 100 < tally.heard * threshold)
        .map(|(symbol, tally)| (tally.correct * 100 / tally.heard, symbol))
        .collect();
    tallies.sort();
    let mut panel = card().w(320.0).child(heading(s.improve));
    for (percent, symbol) in tallies.iter().take(WEAK_SHOWN) {
        panel = panel.child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(tile(symbol.to_string(), Tile::Weak, 36.0))
                .child(meter(*percent as f32 / 100.0, 170.0, WARN))
                .child(write(format!("{percent}%"), 14.0, 600.0, INK)),
        );
    }
    let confusions: Vec<String> = course
        .top_confusions(3)
        .into_iter()
        .map(|(sent, typed, _)| format!("{sent} → {typed}"))
        .collect();
    if !confusions.is_empty() {
        panel = panel.child(note(format!("{} {}", s.confusions, confusions.join(", "))));
    }
    if state.trainer.lock(Mode::Weak).is_none() {
        panel = panel.child(button(
            "train-weak",
            s.train_these,
            "",
            true,
            Command::Train(Mode::Weak),
        ));
    }
    panel
}

fn cells(values: [String; 4], color: u32) -> El {
    let mut line = row().w_full();
    for (value, width) in values.into_iter().zip([130.0, 200.0, 100.0, 80.0]) {
        line = line.child(row().w(width).child(write(value, 14.0, 400.0, color)));
    }
    line
}

fn recent(s: &Strings, sessions: &[Session]) -> El {
    let today = history::today();
    let mut table = card()
        .w_full()
        .gap(10.0)
        .child(heading(s.recent))
        .child(cells(s.columns.map(str::to_string), SUB));
    for session in sessions.iter().rev().take(SESSIONS_SHOWN) {
        let when = match today - session.day {
            0 => s.today.to_string(),
            1 => s.yesterday.to_string(),
            _ => history::day_label(session.day),
        };
        table = table.child(line()).child(cells(
            [
                when,
                s.mode(session.mode).to_string(),
                duration(s, session.seconds),
                format!("{}%", history::totals([session]).percent()),
            ],
            INK,
        ));
    }
    table
}

pub fn screen(state: &State, s: &Strings, room: f32) -> El {
    let script = state.trainer.progress.settings.script;
    let sessions: Vec<Session> = state
        .trainer
        .progress
        .history
        .iter()
        .copied()
        .filter(|session| session.script == script)
        .collect();
    let screen = col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(14.0)
        .child(header(s.progress, "", None));
    if sessions.is_empty() {
        return screen.child(note(s.no_data));
    }
    let panels = if room < SIDE_BY_SIDE {
        col()
            .w_full()
            .gap(14.0)
            .child(chart(s, &sessions).w_full().grow(0.0))
            .child(weak(state, s))
    } else {
        row()
            .w_full()
            .gap(14.0)
            .child(chart(s, &sessions))
            .child(weak(state, s))
    };
    screen
        .child(figures(state, s, &sessions, room))
        .child(panels)
        .child(recent(s, &sessions))
}
