// SPDX-License-Identifier: GPL-3.0-only

mod home;
mod reference;
mod settings;
mod stats;
mod training;

use rune::tok::{self, TextStyle, Theme};
use rune::{Color, Cx, El, ScrollSpec, col, el, row, text};

use crate::app::{Command, Screen, State};
use crate::course::Script;
use crate::i18n::{self, Strings};
use crate::trainer::Action;

const HEADING: TextStyle = TextStyle::new(22.0, 600.0);
const SUBHEADING: TextStyle = TextStyle::new(16.0, 600.0);
const NORMAL: TextStyle = TextStyle::new(14.0, 400.0);
const SMALL: TextStyle = TextStyle::new(11.0, 400.0);
const SYMBOL: TextStyle = TextStyle::new(64.0, 600.0);
const ANSWER: TextStyle = TextStyle::new(28.0, 500.0).mono();
const TILE: TextStyle = TextStyle::new(18.0, 600.0);

fn accent() -> Color {
    tok::accent(0, true)
}

fn warning() -> Color {
    tok::accent(3, true)
}

fn label(content: impl Into<String>, style: TextStyle, theme: &Theme) -> El {
    text(content.into()).font(style).color(theme.text)
}

fn hint(content: impl Into<String>, theme: &Theme) -> El {
    text(content.into())
        .font(NORMAL)
        .color(theme.text_secondary)
}

fn button(key: String, title: &str, selected: bool, command: Command, theme: &Theme) -> El {
    let fill = if selected {
        accent()
    } else {
        theme.control_off
    };
    row()
        .key(key)
        .h(32.0)
        .px(14.0)
        .center()
        .radius(6.0)
        .fill(fill)
        .on_press(move |state: &mut State| state.run(command))
        .child(label(title, NORMAL, theme))
}

fn panel(theme: &Theme) -> El {
    col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .radius(10.0)
        .fill(theme.card)
}

fn meter(fraction: f32, width: f32, theme: &Theme) -> El {
    let filled = el()
        .w(width * fraction.clamp(0.0, 1.0))
        .h(6.0)
        .radius(3.0)
        .fill(accent());
    row()
        .w(width)
        .h(6.0)
        .radius(3.0)
        .fill(theme.control_off)
        .child(filled)
}

fn script_switch(state: &State, s: &Strings, theme: &Theme) -> El {
    let script = state.trainer.progress.settings.script;
    let choice = |key: &str, title, value| {
        button(
            key.to_string(),
            title,
            script == value,
            Command::Act(Action::Script(value)),
            theme,
        )
    };
    row()
        .gap(6.0)
        .child(choice("latin", s.latin, Script::Latin))
        .child(choice("cyrillic", s.cyrillic, Script::Cyrillic))
}

fn navigation(state: &State, s: &Strings, theme: &Theme) -> El {
    let item = |key: &str, title, screen| {
        button(
            key.to_string(),
            title,
            state.screen == screen,
            Command::Open(screen),
            theme,
        )
    };
    row()
        .gap(6.0)
        .child(item("home", s.home, Screen::Home))
        .child(item("stats", s.stats, Screen::Stats))
        .child(item("reference", s.reference, Screen::Reference))
        .child(item("settings", s.settings, Screen::Settings))
}

pub fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = tok::theme(true);
    let s = i18n::strings(state.trainer.progress.settings.lang);
    let content = match state.screen {
        Screen::Home => home::screen(state, s, &theme),
        Screen::Training => training::screen(state, s, &theme),
        Screen::Stats => stats::screen(state, s, &theme),
        Screen::Reference => reference::screen(state, s, &theme),
        Screen::Settings => settings::screen(state, s, &theme),
    };
    let mut root = col()
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(14.0)
        .fill(theme.bg);
    if state.screen != Screen::Training {
        root = root.child(navigation(state, s, &theme).key("navigation"));
    }
    if let Some(error) = &state.error {
        let message = text(error.clone()).font(NORMAL).color(warning()).wrap();
        root = root.child(message.key("error"));
    }
    root.child(
        content
            .key(format!("screen-{:?}", state.screen))
            .w_full()
            .scroll(ScrollSpec::default())
            .grow(1.0)
            .shrink()
            .min_h(0.0),
    )
}

#[cfg(test)]
mod tests {
    use rune::{Env, Key, Runtime};

    use super::*;
    use crate::app::{WINDOW, commands};
    use crate::i18n::Lang;

    fn runtime() -> Runtime<State> {
        let env = Env {
            system_dark: true,
            scale: 1.0,
        };
        let mut runtime = Runtime::new(State::new(None), view, WINDOW, env);
        runtime.frame(0.0);
        runtime
    }

    fn press(runtime: &mut Runtime<State>, key: &str) {
        let (x, y) = runtime.find(key).unwrap_or_else(|| panic!("{key}"));
        assert!(
            x > 0.0 && x < WINDOW.0 && y > 0.0 && y < WINDOW.1,
            "{key}: {x} {y}"
        );
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        runtime.frame(1.0 / 60.0);
    }

    #[test]
    fn every_screen_is_reachable() {
        let mut runtime = runtime();
        for (key, screen) in [
            ("stats", Screen::Stats),
            ("reference", Screen::Reference),
            ("settings", Screen::Settings),
        ] {
            press(&mut runtime, key);
            assert_eq!(runtime.state.screen, screen);
        }
        press(&mut runtime, "ru");
        assert!(runtime.state.trainer.progress.settings.lang == Lang::Ru);
        press(&mut runtime, "home");
        press(&mut runtime, "mode-Numbers");
        assert_eq!(runtime.state.screen, Screen::Training);
        press(&mut runtime, "back");
        assert_eq!(runtime.state.screen, Screen::Home);
    }

    #[test]
    fn keys_depend_on_the_screen() {
        assert_eq!(
            commands(Screen::Training, &Key::Enter),
            [Command::Act(Action::Submit)]
        );
        assert_eq!(
            commands(Screen::Training, &Key::Text(" ".into())),
            [Command::Act(Action::Space)]
        );
        assert_eq!(
            commands(Screen::Stats, &Key::Escape),
            [Command::Open(Screen::Home)]
        );
        assert!(commands(Screen::Settings, &Key::Enter).is_empty());
    }
}
