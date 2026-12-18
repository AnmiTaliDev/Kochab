// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, el, row};

use super::style::{BLUE, INK, SUB, button, card, note, rgb, write};
use super::today;
use crate::app::{Command, Screen, State};
use crate::course::Script;
use crate::history;
use crate::i18n::Strings;
use crate::plan::StepState;
use crate::trainer::Action;

const CARD_WIDTH: f32 = 220.0;
const CARD_GAP: f32 = 14.0;

fn mark() -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(el().w(14.0).h(14.0).radius(7.0).fill(rgb(BLUE)))
        .child(el().w(46.0).h(14.0).radius(7.0).fill(rgb(BLUE)))
        .child(el().w(14.0).h(14.0).radius(7.0).fill(rgb(BLUE)))
}

fn alphabet(state: &State, s: &Strings) -> El {
    let current = state.trainer.progress.settings.script;
    let choice = |key: &str, name, script| {
        button(
            key,
            name,
            "",
            current == script,
            Command::Act(Action::Script(script)),
        )
    };
    row()
        .gap(8.0)
        .child(choice("latin", s.latin, Script::Latin))
        .child(choice("cyrillic", s.cyrillic, Script::Cyrillic))
}

fn status(state: &State, s: &Strings) -> String {
    let progress = &state.trainer.progress;
    let course = progress.course();
    let streak = history::streak(&progress.history, history::today());
    format!(
        "{} {} / {}. {} {streak}",
        s.unlocked_count,
        course.level,
        course.size(),
        s.streak,
    )
}

fn next_step(state: &State, s: &Strings) -> El {
    let current = state
        .plan()
        .into_iter()
        .find(|step| step.state == StepState::Current);
    match current {
        Some(step) => {
            let (name, _) = today::step_text(state, s, step);
            col()
                .gap(10.0)
                .center()
                .child(note(s.next_step))
                .child(write(name, 22.0, 700.0, INK))
                .child(button(
                    "home-start",
                    s.start,
                    "Enter",
                    true,
                    Command::Train(step.mode),
                ))
        }
        None => col()
            .gap(10.0)
            .center()
            .child(write(s.plan_done, 22.0, 700.0, INK))
            .child(button(
                "home-practice",
                s.practice,
                "",
                true,
                Command::Open(Screen::Practice),
            )),
    }
}

fn entry(key: &str, name: &str, about: &str, screen: Screen) -> El {
    card()
        .key(key.to_string())
        .w(CARD_WIDTH)
        .gap(6.0)
        .on_press(move |state: &mut State| state.run(Command::Open(screen)))
        .child(write(name, 17.0, 700.0, INK))
        .child(write(about, 14.0, 400.0, SUB).w_full().wrap())
}

pub fn screen(state: &State, s: &Strings) -> El {
    let entries = row()
        .flex_wrap()
        .w(CARD_WIDTH * 3.0 + CARD_GAP * 2.0)
        .gap(CARD_GAP)
        .child(entry("home-today", s.today, s.today_about, Screen::Today))
        .child(entry(
            "home-course",
            s.course,
            s.course_about,
            Screen::Course,
        ))
        .child(entry(
            "home-practice-card",
            s.practice,
            s.practice_about,
            Screen::Practice,
        ))
        .child(entry(
            "home-stats",
            s.progress,
            s.progress_about,
            Screen::Stats,
        ))
        .child(entry(
            "home-reference",
            s.reference,
            s.reference_about,
            Screen::Reference,
        ))
        .child(entry("home-help", s.help, s.help_about, Screen::Help));
    let content = col()
        .gap(26.0)
        .center()
        .child(mark())
        .child(write("Kochab", 44.0, 700.0, INK))
        .child(write(s.home_about, 17.0, 400.0, SUB))
        .child(alphabet(state, s))
        .child(note(status(state, s)))
        .child(next_step(state, s))
        .child(entries)
        .child(button(
            "home-settings",
            s.settings,
            "",
            false,
            Command::Open(Screen::Settings),
        ));
    col()
        .w_full()
        .py(40.0)
        .child(row().w_full().center().child(content))
}
