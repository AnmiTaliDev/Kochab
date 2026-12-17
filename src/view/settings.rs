// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, col, row};
use rune_kit::{Kit, Slider};

use super::header;
use super::style::{BLUE, INK, button, card, heading, line, mono, note, rgb, write};
use crate::app::{Command, State};
use crate::i18n::{Lang, Strings};
use crate::trainer::{Action, Setting};

struct Scale {
    low: u32,
    high: u32,
    step: u32,
}

fn scale(setting: Setting) -> Scale {
    let (low, high, step) = match setting {
        Setting::CharSpeed => (10, 50, 1),
        Setting::EffectiveSpeed => (5, 50, 1),
        Setting::Tone => (300, 1000, 50),
        Setting::Volume => (10, 100, 10),
        Setting::Threshold => (50, 100, 5),
        Setting::GroupLength => (1, 10, 1),
        Setting::Groups => (1, 50, 1),
        Setting::Level => (2, 60, 1),
    };
    Scale { low, high, step }
}

fn control(name: &str, setting: Setting, value: u32) -> El {
    let Scale { low, high, step } = scale(setting);
    let mut kit = Kit::neutral(false);
    kit.c.bg_accent = rgb(BLUE);
    Slider::new(format!("slider-{setting:?}"), value as f32)
        .range(low as f32..=high as f32)
        .step(step as f32)
        .label(name.to_string())
        .hide_label()
        .on_change(move |state: &mut State, moved: f32, _| {
            let snapped = (moved / step as f32).round() as u32 * step;
            if snapped != value {
                state.run(Command::Act(Action::Set(setting, snapped)));
            }
        })
        .build(&kit)
}

pub fn slider(name: &str, setting: Setting, value: u32) -> El {
    row()
        .w_full()
        .gap(16.0)
        .center_y()
        .child(write(name, 15.0, 600.0, INK).grow(1.0))
        .child(control(name, setting, value))
        .child(row().w(56.0).child(mono(value.to_string(), 15.0, INK)))
}

pub fn language_switch(state: &State) -> El {
    let lang = state.trainer.progress.settings.lang;
    let choice = |key: &str, name, value| {
        button(
            key,
            name,
            "",
            lang == value,
            Command::Act(Action::Lang(value)),
        )
    };
    row()
        .gap(8.0)
        .child(choice("lang-ru", "Русский", Lang::Ru))
        .child(choice("lang-en", "English", Lang::En))
}

fn section(name: &str) -> El {
    card().w_full().gap(12.0).child(heading(name))
}

pub fn screen(state: &State, s: &Strings) -> El {
    let settings = &state.trainer.progress.settings;
    let level = state.trainer.progress.course().level as u32;
    let test = button("test", s.test_sound, "", false, Command::Act(Action::Test));
    let sound = section(s.sound)
        .child(line())
        .child(slider(s.tone, Setting::Tone, settings.tone_hz))
        .child(slider(s.volume, Setting::Volume, settings.volume))
        .child(row().child(test));
    let speed = section(s.speed)
        .child(line())
        .child(slider(s.char_speed, Setting::CharSpeed, settings.char_wpm))
        .child(note(s.char_speed_about))
        .child(slider(
            s.effective_speed,
            Setting::EffectiveSpeed,
            settings.effective_wpm,
        ));
    let lesson = section(s.lesson)
        .child(line())
        .child(slider(s.level, Setting::Level, level))
        .child(slider(s.threshold, Setting::Threshold, settings.threshold))
        .child(slider(
            s.group_length,
            Setting::GroupLength,
            settings.group_length,
        ))
        .child(slider(s.groups, Setting::Groups, settings.groups));
    let language = section(s.language)
        .child(line())
        .child(language_switch(state));
    let mut list = col()
        .w(720.0)
        .gap(14.0)
        .child(sound)
        .child(speed)
        .child(lesson)
        .child(language);
    if let Some(path) = &state.path {
        list = list.child(note(format!("{} {}", s.progress_file, path.display())));
    }
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.settings, "", None))
        .child(list)
}
