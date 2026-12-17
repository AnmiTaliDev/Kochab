// SPDX-License-Identifier: GPL-3.0-only

use rune::tok::Theme;
use rune::{El, col, el, row};

use super::{
    HEADING, NORMAL, SMALL, SUBHEADING, TILE, accent, hint, label, panel, script_switch, warning,
};
use crate::app::State;
use crate::history::{self, Session};
use crate::i18n::Strings;

const CHART_DAYS: i32 = 14;
const CHART_HEIGHT: f32 = 100.0;
const LISTED_CONFUSIONS: usize = 8;
const LISTED_SESSIONS: usize = 10;

fn summary(sessions: &[Session], s: &Strings, theme: &Theme) -> El {
    let totals = history::totals(sessions);
    let figure = |title: &str, value: String| {
        col()
            .w(200.0)
            .gap(4.0)
            .child(label(value, HEADING, theme))
            .child(hint(title.trim_end_matches(':'), theme))
    };
    panel(theme).child(
        row()
            .child(figure(s.total_sessions, totals.sessions.to_string()))
            .child(figure(s.total_answers, totals.total.to_string()))
            .child(figure(s.accuracy, format!("{}%", totals.percent())))
            .child(figure(
                s.streak,
                history::streak(sessions, history::today()).to_string(),
            )),
    )
}

fn chart(sessions: &[Session], s: &Strings, theme: &Theme) -> El {
    let mut columns = row().gap(8.0);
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
        let bar = el().w(28.0).h(height).radius(2.0).fill(accent());
        let space = col().h(CHART_HEIGHT - height);
        columns = columns.child(
            col()
                .w(44.0)
                .gap(2.0)
                .center()
                .child(hint(value, theme).font(SMALL).h(16.0))
                .child(space)
                .child(bar)
                .child(hint(history::day_label(day), theme).font(SMALL)),
        );
    }
    panel(theme)
        .child(label(s.accuracy_by_day, SUBHEADING, theme))
        .child(columns)
}

fn symbols(state: &State, s: &Strings, theme: &Theme) -> El {
    let course = state.trainer.progress.course();
    let threshold = state.trainer.progress.settings.threshold;
    let mut tallies: Vec<_> = course
        .tallies
        .iter()
        .filter(|(_, tally)| tally.heard > 0)
        .map(|(symbol, tally)| (tally.correct * 100 / tally.heard, symbol, tally.heard))
        .collect();
    tallies.sort();
    let mut tiles = row().flex_wrap().w_full().gap(6.0);
    for (percent, symbol, heard) in tallies {
        let color = if percent < threshold {
            warning()
        } else {
            theme.text
        };
        tiles = tiles.child(
            col()
                .w(64.0)
                .h(64.0)
                .center()
                .radius(6.0)
                .fill(theme.control_off)
                .child(label(symbol.clone(), TILE, theme))
                .child(label(format!("{percent}%"), NORMAL, theme).color(color))
                .child(hint(heard.to_string(), theme).font(SMALL)),
        );
    }
    panel(theme)
        .child(label(s.by_symbol, SUBHEADING, theme))
        .child(tiles)
}

fn confusions(state: &State, s: &Strings, theme: &Theme) -> El {
    let mut list = row().flex_wrap().w_full().gap(20.0);
    for (sent, typed, count) in state
        .trainer
        .progress
        .course()
        .top_confusions(LISTED_CONFUSIONS)
    {
        list = list.child(label(format!("{sent} → {typed}: {count}"), TILE, theme));
    }
    panel(theme)
        .child(label(s.confusions, SUBHEADING, theme))
        .child(list)
}

fn recent(sessions: &[Session], s: &Strings, theme: &Theme) -> El {
    let mut list = panel(theme).child(label(s.recent, SUBHEADING, theme));
    for session in sessions.iter().rev().take(LISTED_SESSIONS) {
        let percent = history::totals([session]).percent();
        let cell = |width: f32, value: String| row().w(width).child(hint(value, theme));
        list = list.child(
            row()
                .child(cell(80.0, history::day_label(session.day)))
                .child(cell(180.0, s.mode(session.mode).to_string()))
                .child(cell(100.0, format!("{} {}", s.round, session.rounds)))
                .child(cell(60.0, format!("{percent}%"))),
        );
    }
    list
}

pub fn screen(state: &State, s: &Strings, theme: &Theme) -> El {
    let script = state.trainer.progress.settings.script;
    let sessions: Vec<Session> = state
        .trainer
        .progress
        .history
        .iter()
        .copied()
        .filter(|session| session.script == script)
        .collect();
    let screen = col().gap(14.0).child(script_switch(state, s, theme));
    if sessions.is_empty() {
        return screen.child(hint(s.no_data, theme));
    }
    screen
        .child(summary(&sessions, s, theme))
        .child(chart(&sessions, s, theme))
        .child(symbols(state, s, theme))
        .child(confusions(state, s, theme))
        .child(recent(&sessions, s, theme))
}
