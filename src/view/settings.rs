// SPDX-License-Identifier: GPL-3.0-only

use rune::tok::Theme;
use rune::{El, col, row};

use super::{NORMAL, button, hint, label, panel, script_switch};
use crate::app::{Command, State};
use crate::i18n::{Lang, Strings};
use crate::trainer::{Action, Setting};

fn line(title: &str, control: El, theme: &Theme) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(row().w(260.0).child(hint(title, theme)))
        .child(control)
}

fn stepper(setting: Setting, value: u32, theme: &Theme) -> El {
    let change = |sign: &str, delta| {
        button(
            format!("{setting:?}-{delta}"),
            sign,
            false,
            Command::Act(Action::Adjust(setting, delta)),
            theme,
        )
    };
    row()
        .gap(8.0)
        .center_y()
        .child(change("-", -1))
        .child(
            row()
                .w(48.0)
                .center()
                .child(label(value.to_string(), NORMAL, theme)),
        )
        .child(change("+", 1))
}

pub fn screen(state: &State, s: &Strings, theme: &Theme) -> El {
    let settings = &state.trainer.progress.settings;
    let level = state.trainer.progress.course().level as u32;
    let lang = settings.lang;
    let language = |key: &str, title, value| {
        button(
            key.to_string(),
            title,
            lang == value,
            Command::Act(Action::Lang(value)),
            theme,
        )
    };
    let languages = row()
        .gap(6.0)
        .child(language("en", "English", Lang::En))
        .child(language("ru", "Русский", Lang::Ru));
    let mut list = panel(theme)
        .gap(8.0)
        .child(line(s.language, languages, theme))
        .child(line(s.alphabet, script_switch(state, s, theme), theme));
    for (title, setting, value) in [
        (s.level, Setting::Level, level),
        (s.char_speed, Setting::CharSpeed, settings.char_wpm),
        (
            s.effective_speed,
            Setting::EffectiveSpeed,
            settings.effective_wpm,
        ),
        (s.tone, Setting::Tone, settings.tone_hz),
        (s.volume, Setting::Volume, settings.volume),
        (s.threshold, Setting::Threshold, settings.threshold),
        (s.group_length, Setting::GroupLength, settings.group_length),
        (s.groups, Setting::Groups, settings.groups),
    ] {
        list = list.child(line(title, stepper(setting, value, theme), theme));
    }
    let test = button(
        "test".into(),
        s.test_sound,
        false,
        Command::Act(Action::Test),
        theme,
    );
    let mut screen = col().gap(14.0).child(list.child(row().child(test)));
    if let Some(path) = &state.path {
        screen = screen.child(hint(
            format!("{} {}", s.progress_file, path.display()),
            theme,
        ));
    }
    screen
}
