// SPDX-License-Identifier: GPL-3.0-only

use rune::{El, Tx, col, el, row};

use super::style::{BLUE, CARD, INK, LINE, SUB, rgb, write};
use crate::app::{Screen, State};
use crate::i18n::Strings;

#[derive(Clone, Copy)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

fn screen_name(screen: Screen, s: &Strings) -> &'static str {
    match screen {
        Screen::Onboarding(_) => "",
        Screen::Today => s.today,
        Screen::Course => s.course,
        Screen::Practice => s.practice,
        Screen::Stats => s.progress,
        Screen::Reference => s.reference,
        Screen::Settings => s.settings,
        Screen::About => s.about,
        Screen::Lesson => s.lesson,
    }
}

fn logo() -> El {
    row()
        .gap(3.0)
        .center_y()
        .child(el().w(5.0).h(5.0).radius(2.5).fill(rgb(BLUE)))
        .child(el().w(15.0).h(5.0).radius(2.5).fill(rgb(BLUE)))
}

fn control(key: &str, control: Control) -> El {
    let icon = match control {
        Control::Minimize => el().w(12.0).h(2.0).fill(rgb(INK)),
        Control::Maximize => el().w(11.0).h(11.0).radius(2.0).border(1.5, rgb(INK)),
        Control::Close => write("×", 20.0, 500.0, INK),
    };
    row()
        .key(key.to_string())
        .w(46.0)
        .h_full()
        .center()
        .on_press(move |_: &mut State, tx: &mut Tx| match control {
            Control::Minimize => tx.minimize(),
            Control::Maximize => tx.toggle_maximized(),
            Control::Close => tx.close_window(),
        })
        .child(icon)
}

pub fn titlebar(state: &State, s: &Strings, height: f32) -> El {
    let bar = row()
        .key("titlebar")
        .w_full()
        .h(height - 1.0)
        .pl(16.0)
        .gap(10.0)
        .center_y()
        .fill(rgb(CARD))
        .window_drag()
        .child(logo())
        .child(write("Kochab", 15.0, 700.0, INK))
        .child(write(screen_name(state.screen, s), 14.0, 500.0, SUB))
        .child(col().grow(1.0))
        .child(control("window-minimize", Control::Minimize))
        .child(control("window-maximize", Control::Maximize))
        .child(control("window-close", Control::Close));
    col()
        .w_full()
        .child(bar)
        .child(el().w_full().h(1.0).fill(rgb(LINE)))
}
