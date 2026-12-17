// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;

use rune::{El, FileDialogOptions, Tx, col, row};
use rune_kit::{Kit, Slider};

use super::style::{
    BLUE, INK, button, card, heading, is_dark, line, mono, note, paragraph, plain_button, rgb,
    write,
};
use super::{about, header};
use crate::app::{Command, State, Tab};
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
    let mut kit = Kit::neutral(is_dark());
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
    card().w_full().gap(12.0).child(heading(name)).child(line())
}

fn sound(state: &State, s: &Strings) -> El {
    let settings = &state.trainer.progress.settings;
    let test = button("test", s.test_sound, "", false, Command::Act(Action::Test));
    section(s.sound)
        .child(slider(s.tone, Setting::Tone, settings.tone_hz))
        .child(slider(s.volume, Setting::Volume, settings.volume))
        .child(row().child(test))
}

fn speed(state: &State, s: &Strings) -> El {
    let settings = &state.trainer.progress.settings;
    let test = button("test", s.test_sound, "", false, Command::Act(Action::Test));
    section(s.speed)
        .child(slider(s.char_speed, Setting::CharSpeed, settings.char_wpm))
        .child(note(s.char_speed_about))
        .child(slider(
            s.effective_speed,
            Setting::EffectiveSpeed,
            settings.effective_wpm,
        ))
        .child(note(s.effective_speed_about))
        .child(row().child(test))
}

fn lesson(state: &State, s: &Strings) -> El {
    let settings = &state.trainer.progress.settings;
    let level = state.trainer.progress.course().level as u32;
    section(s.lesson)
        .child(slider(s.level, Setting::Level, level))
        .child(slider(s.threshold, Setting::Threshold, settings.threshold))
        .child(slider(
            s.group_length,
            Setting::GroupLength,
            settings.group_length,
        ))
        .child(slider(s.groups, Setting::Groups, settings.groups))
}

fn interface(state: &State, s: &Strings) -> El {
    let dark = state.trainer.progress.settings.dark;
    let theme = |key: &str, name, value| {
        button(
            key,
            name,
            "",
            dark == value,
            Command::Act(Action::Theme(value)),
        )
    };
    section(s.language)
        .child(language_switch(state))
        .child(line())
        .child(heading(s.theme))
        .child(
            row()
                .gap(8.0)
                .child(theme("theme-light", s.light, false))
                .child(theme("theme-dark", s.dark, true)),
        )
}

fn export_button(s: &Strings) -> El {
    plain_button("export", s.export, "", false).on_press(|_: &mut State, tx: &mut Tx| {
        let options = FileDialogOptions {
            file_name: Some("kochab-progress.toml".to_string()),
            ..FileDialogOptions::default()
        };
        tx.save_file(options, |state: &mut State, result, _| match result {
            Ok(Some(path)) => state.export_to(&path),
            Ok(None) => {}
            Err(error) => state.error = Some(error.to_string()),
        });
    })
}

fn import_button(s: &Strings) -> El {
    plain_button("import", s.import, "", false).on_press(|_: &mut State, tx: &mut Tx| {
        tx.open_file(
            FileDialogOptions::default(),
            |state: &mut State, result, _| match result {
                Ok(Some(path)) => state.import_from(&path),
                Ok(None) => {}
                Err(error) => state.error = Some(error.to_string()),
            },
        );
    })
}

fn folder_button(s: &Strings, path: PathBuf) -> El {
    plain_button("folder", s.open_folder, "", false).on_press(
        move |state: &mut State, tx: &mut Tx| {
            if let Err(error) = tx.reveal_path(&path) {
                state.error = Some(error.to_string());
            }
        },
    )
}

fn data(state: &State, s: &Strings) -> El {
    let section = section(s.data);
    let Some(path) = &state.path else {
        return section.child(paragraph(s.no_progress_file));
    };
    let mut section = section
        .child(note(s.progress_file))
        .child(paragraph(path.display().to_string()))
        .child(
            row()
                .gap(8.0)
                .child(export_button(s))
                .child(import_button(s))
                .child(folder_button(s, path.clone())),
        )
        .child(paragraph(s.backup_about))
        .child(line());
    section = if state.confirm_reset {
        section.child(paragraph(s.reset_question)).child(
            row()
                .gap(8.0)
                .child(button("reset-yes", s.reset_yes, "", true, Command::Reset))
                .child(button(
                    "reset-no",
                    s.cancel,
                    "",
                    false,
                    Command::AskReset(false),
                )),
        )
    } else {
        section.child(row().child(button("reset", s.reset, "", false, Command::AskReset(true))))
    };
    match &state.notice {
        Some(notice) => section.child(paragraph(format!("{} {notice}", s.done_with))),
        None => section,
    }
}

fn keys(s: &Strings) -> El {
    let mut section = section(s.keys);
    for (key, action) in s.shortcuts {
        section = section.child(
            row()
                .w_full()
                .gap(16.0)
                .child(mono(key, 14.0, INK).w(140.0))
                .child(note(action)),
        );
    }
    section
}

fn tabs(state: &State, s: &Strings) -> El {
    let mut tabs = row().flex_wrap().w_full().gap(8.0);
    for (tab, name) in Tab::ALL.into_iter().zip(s.tabs) {
        tabs = tabs.child(button(
            &format!("tab-{tab:?}"),
            name,
            "",
            state.tab == tab,
            Command::Tab(tab),
        ));
    }
    tabs
}

pub fn screen(state: &State, s: &Strings, room: f32) -> El {
    let content = match state.tab {
        Tab::Sound => sound(state, s),
        Tab::Speed => speed(state, s),
        Tab::Lesson => lesson(state, s),
        Tab::Interface => interface(state, s),
        Tab::Data => data(state, s),
        Tab::Keys => keys(s),
        Tab::About => about::panel(s),
    };
    col()
        .px(32.0)
        .pb(32.0)
        .pt(8.0)
        .gap(22.0)
        .child(header(s.settings, "", None))
        .child(col().w(room.min(900.0)).child(tabs(state, s)))
        .child(
            col()
                .w(room.min(720.0))
                .child(content.key(format!("panel-{:?}", state.tab))),
        )
}
