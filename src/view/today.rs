// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, el, row};

use super::header;
use super::style::{
    BLUE, CARD, EDGE, INK, SUB, TRACK, button, card, heading, line, meter, mono, note, paragraph,
    rgb, write,
};
use crate::app::{Command, Screen, State};
use crate::history;
use crate::i18n::Strings;
use crate::material::Mode;
use crate::plan::{Step, StepState};

fn marker(number: usize, state: StepState) -> El {
    let (label, fill, ink, edge) = match state {
        StepState::Done => ("✓".to_string(), BLUE, CARD, BLUE),
        StepState::Current => (number.to_string(), CARD, BLUE, BLUE),
        StepState::Later | StepState::Unavailable => (number.to_string(), CARD, SUB, EDGE),
    };
    row()
        .w(32.0)
        .h(32.0)
        .center()
        .radius(16.0)
        .fill(rgb(fill))
        .border(2.0, rgb(edge))
        .child(write(label, 15.0, 700.0, ink))
}

pub fn step_text(state: &State, s: &Strings, step: Step) -> (String, String) {
    let course = state.trainer.progress.course();
    let progress = format!(
        "{} {} / {}",
        s.rounds,
        step.rounds.min(step.goal),
        step.goal
    );
    let (name, about) = match step.mode {
        Mode::Weak => (s.warmup, s.idle_weak),
        Mode::Words => (s.words_step, s.idle_words),
        _ if course.pending_symbol().is_some() => (s.new_symbol_lesson, s.new_symbol_about),
        _ => (s.lesson, s.idle_groups),
    };
    let about = match (step.state, state.trainer.lock(step.mode)) {
        (StepState::Unavailable, Some(lock)) => s.lock(lock).to_string(),
        _ => format!("{about} {progress}"),
    };
    (name.to_string(), about)
}

fn step_row(state: &State, s: &Strings, number: usize, step: Step) -> El {
    let (name, about) = step_text(state, s, step);
    let text = col()
        .gap(2.0)
        .grow(1.0)
        .w(0.0)
        .child(write(name, 17.0, 600.0, INK))
        .child(paragraph(about));
    let mut line = row()
        .w_full()
        .gap(16.0)
        .center_y()
        .child(marker(number, step.state))
        .child(text);
    if step.state == StepState::Current {
        line = line.child(button(
            "start",
            s.start,
            "Enter",
            true,
            Command::Train(step.mode),
        ));
    }
    line
}

fn plan(state: &State, s: &Strings) -> El {
    let mut list = card().grow(1.0).w(0.0).child(heading(s.plan));
    for (index, step) in state.plan().into_iter().enumerate() {
        list = list
            .child(line())
            .child(step_row(state, s, index + 1, step));
    }
    if state.trainer.progress.history.is_empty() {
        list = list.child(line()).child(row().child(button(
            "how",
            s.how_it_works,
            "",
            false,
            Command::Open(Screen::Help),
        )));
    }
    list
}

fn streak(state: &State, s: &Strings) -> El {
    let sessions = &state.trainer.progress.history;
    let today = history::today();
    let mut week = row().gap(6.0);
    for day in today - 6..=today {
        let trained = sessions.iter().any(|session| session.day == day);
        let fill = if trained { BLUE } else { TRACK };
        week = week.child(el().w(26.0).h(26.0).radius(6.0).fill(rgb(fill)));
    }
    card()
        .child(note(s.streak))
        .child(write(
            history::streak(sessions, today).to_string(),
            34.0,
            700.0,
            INK,
        ))
        .child(week)
}

fn course_progress(state: &State, s: &Strings) -> El {
    let course = state.trainer.progress.course();
    card()
        .child(note(s.course))
        .child(heading(format!(
            "{} {} / {}",
            s.unlocked_count,
            course.level,
            course.size()
        )))
        .child(meter(
            course.level as f32 / course.size() as f32,
            170.0,
            BLUE,
        ))
        .child(button(
            "course-map",
            s.open_course,
            "",
            false,
            Command::Open(Screen::Course),
        ))
}

fn speed(state: &State, s: &Strings) -> El {
    let settings = &state.trainer.progress.settings;
    card()
        .child(note(s.speed))
        .child(mono(
            format!("{} / {} WPM", settings.char_wpm, settings.effective_wpm),
            24.0,
            INK,
        ))
        .child(paragraph(s.speed_about))
}

const SIDE_BY_SIDE: f32 = 780.0;

pub fn screen(state: &State, s: &Strings, room: f32) -> El {
    let cards = [streak(state, s), course_progress(state, s), speed(state, s)];
    let panels = if room < SIDE_BY_SIDE {
        let mut side = row().flex_wrap().w_full().gap(16.0);
        for card in cards {
            side = side.child(card.w((room - 16.0) / 2.0));
        }
        col()
            .w_full()
            .gap(16.0)
            .child(plan(state, s).w_full().grow(0.0))
            .child(side)
    } else {
        let mut side = col().w(300.0).gap(16.0);
        for card in cards {
            side = side.child(card);
        }
        let plan = col()
            .grow(1.0)
            .w(0.0)
            .child(plan(state, s).w_full().grow(0.0));
        row().w_full().gap(16.0).child(plan).child(side)
    };
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.today, s.today_about, None))
        .child(panels)
}
