// SPDX-License-Identifier: GPL-3.0-only

use crate::course::Script;
use crate::history::Session;
use crate::material::Mode;

pub const WARMUP_ROUNDS: u32 = 5;
pub const WORD_ROUNDS: u32 = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StepState {
    Done,
    Current,
    Later,
    Unavailable,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Step {
    pub mode: Mode,
    pub state: StepState,
    pub rounds: u32,
    pub goal: u32,
}

pub fn today_plan(
    history: &[Session],
    script: Script,
    today: i32,
    lesson_rounds: u32,
    available: impl Fn(Mode) -> bool,
) -> [Step; 3] {
    let mut current_taken = false;
    [
        (Mode::Weak, WARMUP_ROUNDS),
        (Mode::Groups, lesson_rounds),
        (Mode::Words, WORD_ROUNDS),
    ]
    .map(|(mode, goal)| {
        let done_today = history
            .iter()
            .filter(|s| s.day == today && s.script == script && s.mode == mode);
        let rounds = if mode == Mode::Groups {
            done_today.map(|s| s.rounds).max().unwrap_or(0)
        } else {
            done_today.map(|s| s.rounds).sum()
        };
        let state = if rounds >= goal {
            StepState::Done
        } else if !available(mode) {
            StepState::Unavailable
        } else if current_taken {
            StepState::Later
        } else {
            current_taken = true;
            StepState::Current
        };
        Step {
            mode,
            state,
            rounds,
            goal,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(mode: Mode, rounds: u32) -> Session {
        Session {
            day: 5,
            script: Script::Latin,
            mode,
            rounds,
            correct: 1,
            total: 1,
            seconds: 1,
        }
    }

    fn states(history: &[Session], warmup: bool) -> [StepState; 3] {
        today_plan(history, Script::Latin, 5, 10, |mode| {
            warmup || mode != Mode::Weak
        })
        .map(|step| step.state)
    }

    #[test]
    fn the_first_unfinished_step_is_current() {
        use StepState::{Current, Done, Later, Unavailable};
        assert_eq!(states(&[], true), [Current, Later, Later]);
        assert_eq!(states(&[], false), [Unavailable, Current, Later]);
        let done = [session(Mode::Weak, 5), session(Mode::Groups, 10)];
        assert_eq!(states(&done, true), [Done, Done, Current]);
    }
}
