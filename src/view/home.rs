// SPDX-License-Identifier: GPL-3.0-only

use rune::tok::Theme;
use rune::{El, col, row};

use super::{
    HEADING, NORMAL, SMALL, SUBHEADING, TILE, accent, button, hint, label, meter, panel,
    script_switch, warning,
};
use crate::app::{Command, State};
use crate::history;
use crate::i18n::Strings;
use crate::material::{MODES, Mode};
use crate::trainer::Action;

fn tile(state: &State, index: usize, symbol: char, theme: &Theme) -> El {
    let course = state.trainer.progress.course();
    let threshold = state.trainer.progress.settings.threshold;
    let weak = course
        .tallies
        .get(&symbol.to_string())
        .is_some_and(|tally| tally.correct * 100 < tally.heard * threshold);
    let (fill, color) = if index >= course.level {
        (theme.control_track, theme.text_secondary)
    } else if weak {
        (warning(), theme.text)
    } else {
        (accent(), theme.text)
    };
    row()
        .key(format!("tile-{index}"))
        .w(36.0)
        .h(36.0)
        .center()
        .radius(6.0)
        .fill(fill)
        .on_press(move |state: &mut State| state.run(Command::Act(Action::Play(symbol))))
        .child(label(symbol.to_string(), TILE, theme).color(color))
}

fn course_map(state: &State, s: &Strings, theme: &Theme) -> El {
    let course = state.trainer.progress.course();
    let mut tiles = row().flex_wrap().w_full().gap(6.0);
    for (index, symbol) in course.order.chars().enumerate() {
        tiles = tiles.child(tile(state, index, symbol, theme));
    }
    let header = row()
        .gap(12.0)
        .center_y()
        .child(label(
            format!("{} {} / {}", s.unlocked_count, course.level, course.size()),
            SUBHEADING,
            theme,
        ))
        .child(meter(
            course.level as f32 / course.size() as f32,
            220.0,
            theme,
        ));
    let start = button(
        "continue".into(),
        s.continue_course,
        true,
        Command::Train(Mode::Groups),
        theme,
    );
    panel(theme)
        .child(header)
        .child(tiles)
        .child(row().child(start))
}

fn today(state: &State, s: &Strings, theme: &Theme) -> El {
    let sessions = &state.trainer.progress.history;
    if sessions.is_empty() {
        return hint(s.introduction, theme).wrap();
    }
    let day = history::today();
    let today = history::totals(sessions.iter().filter(|session| session.day == day));
    hint(
        format!(
            "{} {}. {} {}. {} {}%.",
            s.streak,
            history::streak(sessions, day),
            s.sessions_today,
            today.sessions,
            s.accuracy,
            today.percent()
        ),
        theme,
    )
}

fn mode_card(state: &State, s: &Strings, mode: Mode, theme: &Theme) -> El {
    let lock = state.trainer.lock(mode);
    let description = match lock {
        Some(lock) => s.lock(lock),
        None => s.idle(mode),
    };
    let title = label(s.mode(mode), SUBHEADING, theme);
    let title = match lock {
        Some(_) => title.color(theme.text_secondary),
        None => title,
    };
    col()
        .key(format!("mode-{mode:?}"))
        .w(296.0)
        .h(84.0)
        .padding(12.0)
        .gap(6.0)
        .radius(10.0)
        .fill(theme.card)
        .on_press(move |state: &mut State| state.run(Command::Train(mode)))
        .child(title)
        .child(hint(description, theme).font(SMALL).w(272.0).wrap())
}

pub fn screen(state: &State, s: &Strings, theme: &Theme) -> El {
    let mut modes = row().flex_wrap().w_full().gap(10.0);
    for mode in MODES {
        modes = modes.child(mode_card(state, s, mode, theme));
    }
    let header = row()
        .gap(16.0)
        .center_y()
        .child(label("Kochab", HEADING, theme))
        .child(script_switch(state, s, theme));
    col()
        .gap(14.0)
        .child(header)
        .child(course_map(state, s, theme))
        .child(today(state, s, theme).font(NORMAL))
        .child(modes)
}
