// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};

use super::settings::{language_switch, slider};
use super::style::{BLUE, CARD, INK, LINE, SUB, button, plain_button, rgb, title, write};
use crate::app::{Command, ONBOARDING_STEPS, State};
use crate::course::Script;
use crate::i18n::Strings;
use crate::trainer::{Action, Setting};

fn choice(state: &State, key: &str, name: &str, about: &str, script: Script) -> El {
    let active = state.trainer.progress.settings.script == script;
    let (fill, edge) = if active {
        (0xEDF1FD, BLUE)
    } else {
        (CARD, LINE)
    };
    col()
        .key(key.to_string())
        .grow(1.0)
        .w(0.0)
        .padding(20.0)
        .gap(6.0)
        .radius(14.0)
        .fill(rgb(fill))
        .border(2.0, rgb(edge))
        .on_press(move |state: &mut State| state.run(Command::Act(Action::Script(script))))
        .child(write(name, 19.0, 700.0, INK))
        .child(write(about, 14.0, 400.0, SUB).w_full().wrap())
}

fn alphabet(state: &State, s: &Strings) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(
            row()
                .w_full()
                .gap(14.0)
                .child(choice(
                    state,
                    "latin",
                    s.latin,
                    s.latin_about,
                    Script::Latin,
                ))
                .child(choice(
                    state,
                    "cyrillic",
                    s.cyrillic,
                    s.cyrillic_about,
                    Script::Cyrillic,
                )),
        )
        .child(language_switch(state))
}

pub fn screen(state: &State, s: &Strings, step: u8) -> El {
    let settings = &state.trainer.progress.settings;
    let (question, about) = s.onboarding[usize::from(step.min(ONBOARDING_STEPS - 1))];
    let body = match step {
        0 => alphabet(state, s),
        1 => col()
            .gap(14.0)
            .child(slider(s.tone, Setting::Tone, settings.tone_hz))
            .child(slider(s.volume, Setting::Volume, settings.volume))
            .child(row().child(button(
                "test",
                s.test_sound,
                "",
                false,
                Command::Act(Action::Test),
            ))),
        _ => col()
            .gap(14.0)
            .child(slider(s.char_speed, Setting::CharSpeed, settings.char_wpm))
            .child(slider(
                s.effective_speed,
                Setting::EffectiveSpeed,
                settings.effective_wpm,
            )),
    };
    let next = plain_button("onboarding-next", s.next, "Enter", true)
        .on_press(move |state: &mut State| state.onboarding_next(step));
    let content = col()
        .w(640.0)
        .gap(18.0)
        .child(write(
            format!("{} {} / {ONBOARDING_STEPS}", s.step, step + 1),
            14.0,
            600.0,
            SUB,
        ))
        .child(title(question))
        .child(write(about, 16.0, 400.0, SUB).w_full().wrap())
        .child(body)
        .child(row().child(next));
    col().h_full().center().child(content)
}
