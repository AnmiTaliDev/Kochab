// SPDX-License-Identifier: GPL-3.0-only

mod about;
mod course;
mod help;
mod home;
mod lesson;
mod onboarding;
mod practice;
mod reference;
mod rhythm;
mod settings;
mod stats;
mod style;
mod titlebar;
mod today;

use rune::{Cx, El, ScrollSpec, col, row};

use crate::app::{Command, Screen, State};
use crate::course::Script;
use crate::i18n::{self, Strings};
use crate::trainer::Action;
use style::{GROUND, ON_ACCENT, SIDE_ACTIVE, SIDE_INK, SIDEBAR, Tile, WARN, rgb, set_dark, write};

fn symbol_state(state: &State, index: usize, symbol: char) -> Tile {
    let course = state.trainer.progress.course();
    let threshold = state.trainer.progress.settings.threshold;
    let weak = course
        .tallies
        .get(&symbol.to_string())
        .is_some_and(|tally| tally.correct * 100 < tally.heard * threshold);
    if index == course.level {
        Tile::Next
    } else if index > course.level {
        Tile::Locked
    } else if weak {
        Tile::Weak
    } else {
        Tile::Open
    }
}

fn header(heading: &str, subheading: &str, side: Option<El>) -> El {
    let mut text = col().gap(4.0).grow(1.0).child(style::title(heading));
    if !subheading.is_empty() {
        text = text.child(style::note(subheading));
    }
    let header = row().w_full().gap(16.0).center_y().child(text);
    match side {
        Some(side) => header.child(side),
        None => header,
    }
}

fn side_item(state: &State, key: &str, title: &str, screen: Screen) -> El {
    let active = state.screen == screen;
    let item = row()
        .key(key.to_string())
        .w_full()
        .h(44.0)
        .px(14.0)
        .center_y()
        .radius(10.0)
        .on_press(move |state: &mut State| state.run(Command::Open(screen)))
        .child(write(
            title,
            15.0,
            500.0,
            if active { ON_ACCENT } else { SIDE_INK },
        ));
    if active {
        item.fill(rgb(SIDE_ACTIVE))
    } else {
        item
    }
}

fn alphabet_switch(state: &State, s: &Strings) -> El {
    let current = state.trainer.progress.settings.script;
    let choice = |key: &str, title, script| {
        let active = current == script;
        let choice = row()
            .key(key.to_string())
            .grow(1.0)
            .h(36.0)
            .center()
            .radius(8.0)
            .on_press(move |state: &mut State| state.run(Command::Act(Action::Script(script))))
            .child(write(
                title,
                14.0,
                600.0,
                if active { SIDEBAR } else { SIDE_INK },
            ));
        if active {
            choice.fill(rgb(ON_ACCENT))
        } else {
            choice
        }
    };
    row()
        .w_full()
        .padding(4.0)
        .gap(4.0)
        .radius(10.0)
        .fill(rgb(SIDE_ACTIVE))
        .child(choice("latin", s.latin, Script::Latin))
        .child(choice("cyrillic", s.cyrillic, Script::Cyrillic))
}

fn sidebar(state: &State, s: &Strings) -> El {
    col()
        .key("sidebar")
        .w(232.0)
        .h_full()
        .px(14.0)
        .py(14.0)
        .gap(4.0)
        .fill(rgb(SIDEBAR))
        .child(alphabet_switch(state, s))
        .child(col().h(16.0))
        .child(side_item(state, "home", s.home, Screen::Home))
        .child(side_item(state, "today", s.today, Screen::Today))
        .child(side_item(state, "course", s.course, Screen::Course))
        .child(side_item(state, "practice", s.practice, Screen::Practice))
        .child(side_item(state, "stats", s.progress, Screen::Stats))
        .child(side_item(
            state,
            "reference",
            s.reference,
            Screen::Reference,
        ))
        .child(col().grow(1.0))
        .child(side_item(state, "help", s.help, Screen::Help))
        .child(side_item(state, "settings", s.settings, Screen::Settings))
}

const SIDEBAR_WIDTH: f32 = 232.0;
const SCREEN_PADDING: f32 = 64.0;

pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    let settings = &state.trainer.progress.settings;
    set_dark(settings.dark);
    let chrome = cx.chrome_insets();
    let s = i18n::strings(settings.lang);
    let (lit, next) = state.sounding(cx.unix_ms());
    if let Some(at) = next {
        cx.wake_at_unix(at);
    }
    let immersive = matches!(
        state.screen,
        Screen::Lesson | Screen::Onboarding(_) | Screen::Home
    );
    let show_sidebar = !immersive && !settings.sidebar_hidden;
    let side = if show_sidebar { SIDEBAR_WIDTH } else { 0.0 };
    let room = cx.window_size().0 - side - SCREEN_PADDING;
    let content = match state.screen {
        Screen::Onboarding(step) => onboarding::screen(state, s, step),
        Screen::Lesson => lesson::screen(state, s, lit),
        Screen::Home => home::screen(state, s),
        Screen::Today => today::screen(state, s, room),
        Screen::Course => course::screen(state, s),
        Screen::Practice => practice::screen(state, s),
        Screen::Stats => stats::screen(state, s, room),
        Screen::Reference => reference::screen(state, s, lit, room),
        Screen::Help => help::screen(state, s, lit, room),
        Screen::Settings => settings::screen(state, s, room),
    };
    let mut main = col().grow(1.0).w(0.0).h_full();
    if let Some(error) = &state.error {
        let message = write(error.clone(), 14.0, 500.0, WARN).w_full().wrap();
        main = main.child(row().key("error").padding(12.0).child(message));
    }
    main = main.child(
        content
            .key(format!("screen-{:?}", state.screen))
            .w_full()
            .scroll(ScrollSpec::default())
            .grow(1.0)
            .shrink()
            .min_h(0.0),
    );
    let mut body = row().w_full().grow(1.0).shrink().min_h(0.0);
    if show_sidebar {
        body = body.child(sidebar(state, s));
    }
    let mut root = col().w_full().h_full().fill(rgb(GROUND));
    if chrome.height > 0.0 {
        root = root.child(titlebar::titlebar(state, s, chrome.height, !immersive));
    }
    root.child(body.child(main))
}

#[cfg(test)]
mod tests {
    use rune::{ChromeInsets, Env, Key, Runtime};

    use super::*;
    use crate::app::{TITLEBAR_HEIGHT, Tab, WINDOW, commands};
    use crate::i18n::Lang;
    use crate::material::Mode;
    use crate::trainer::Phase;

    fn runtime() -> Runtime<State> {
        let env = Env {
            system_dark: false,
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
    fn first_run_leads_to_every_screen_and_a_lesson() {
        let mut runtime = runtime();
        assert_eq!(runtime.state.screen, Screen::Onboarding(0));
        press(&mut runtime, "lang-ru");
        assert!(runtime.state.trainer.progress.settings.lang == Lang::Ru);
        for _ in 0..3 {
            press(&mut runtime, "onboarding-next");
        }
        assert_eq!(runtime.state.screen, Screen::Home);
        press(&mut runtime, "home-today");
        assert_eq!(runtime.state.screen, Screen::Today);
        for (key, screen) in [
            ("course", Screen::Course),
            ("practice", Screen::Practice),
            ("stats", Screen::Stats),
            ("reference", Screen::Reference),
            ("settings", Screen::Settings),
            ("help", Screen::Help),
            ("today", Screen::Today),
        ] {
            press(&mut runtime, key);
            assert_eq!(runtime.state.screen, screen);
        }
        press(&mut runtime, "settings");
        for tab in Tab::ALL {
            press(&mut runtime, &format!("tab-{tab:?}"));
            assert_eq!(runtime.state.tab, tab);
        }
        press(&mut runtime, "home");
        assert_eq!(runtime.state.screen, Screen::Home);
        press(&mut runtime, "home-start");
        assert_eq!(runtime.state.screen, Screen::Lesson);
        assert_eq!(runtime.state.trainer.phase, Phase::Guess { symbol: 'K' });
        press(&mut runtime, "show");
        press(&mut runtime, "exit");
        assert_eq!(runtime.state.screen, Screen::Home);
    }

    #[test]
    fn the_titlebar_follows_the_window_frame() {
        let mut runtime = runtime();
        assert!(runtime.find("titlebar").is_none());
        runtime.set_chrome_insets(ChromeInsets::new(0.0, 0.0, TITLEBAR_HEIGHT));
        runtime.frame(1.0 / 60.0);
        for key in [
            "titlebar",
            "window-minimize",
            "window-maximize",
            "window-close",
        ] {
            assert!(runtime.find(key).is_some(), "{key}");
        }
    }

    #[test]
    fn shortcuts_and_the_sidebar_work() {
        let mut runtime = runtime();
        runtime.state.screen = Screen::Today;
        assert_eq!(
            commands(&runtime.state, &Key::Command('7')),
            [Command::Open(Screen::Help)]
        );
        assert!(commands(&runtime.state, &Key::Command('9')).is_empty());
        runtime.set_chrome_insets(ChromeInsets::new(0.0, 0.0, TITLEBAR_HEIGHT));
        runtime.frame(1.0 / 60.0);
        press(&mut runtime, "sidebar-toggle");
        assert!(runtime.find("sidebar").is_none());
        press(&mut runtime, "sidebar-toggle");
        assert!(runtime.find("sidebar").is_some());
        runtime.state.screen = Screen::Settings;
        assert_eq!(
            commands(&runtime.state, &Key::Right),
            [Command::Tab(Tab::Speed)]
        );
        runtime.state.screen = Screen::Reference;
        assert_eq!(commands(&runtime.state, &Key::Down), [Command::Select('P')]);
    }

    #[test]
    fn keys_depend_on_the_screen() {
        let mut state = State::new(None);
        state.screen = Screen::Today;
        assert_eq!(
            commands(&state, &Key::Enter),
            [Command::Train(Mode::Groups)]
        );
        state.screen = Screen::Reference;
        assert_eq!(
            commands(&state, &Key::Text("k".into())),
            [Command::Select('K')]
        );
        state.screen = Screen::Lesson;
        assert_eq!(
            commands(&state, &Key::Text(" ".into())),
            [Command::Act(Action::Space)]
        );
        assert_eq!(
            commands(&state, &Key::Escape),
            [Command::Open(Screen::Home)]
        );
    }
}
