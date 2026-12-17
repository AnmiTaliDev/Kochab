// SPDX-License-Identifier: GPL-3.0-only

use rune::tok::{self, TextStyle, Theme};
use rune::{Cx, El, col, row, text};

use crate::app::State;
use crate::course::{Mark, Script};
use crate::i18n::{self, Lang, Strings};
use crate::trainer::{Action, Mode, Phase, Setting};
use crate::words;

const HEADING: TextStyle = TextStyle::new(22.0, 600.0);
const SYMBOL: TextStyle = TextStyle::new(56.0, 600.0);
const ANSWER: TextStyle = TextStyle::new(28.0, 500.0).mono();
const NORMAL: TextStyle = TextStyle::new(14.0, 400.0);

fn label(content: impl Into<String>, style: TextStyle, theme: &Theme) -> El {
    text(content.into()).font(style).color(theme.text)
}

fn hint(content: impl Into<String>, theme: &Theme) -> El {
    text(content.into())
        .font(NORMAL)
        .color(theme.text_secondary)
}

fn button(key: String, title: &str, selected: bool, action: Action, theme: &Theme) -> El {
    let fill = if selected {
        tok::accent(0, true)
    } else {
        theme.control_off
    };
    row()
        .key(key)
        .h(30.0)
        .px(12.0)
        .center()
        .radius(6.0)
        .fill(fill)
        .on_press(move |state: &mut State| state.act(action))
        .child(label(title, NORMAL, theme))
}

fn toolbar(state: &State, s: &Strings, theme: &Theme) -> El {
    let mode = state.trainer.mode;
    let settings = &state.trainer.progress.settings;
    let script = settings.script;
    let lang = settings.lang;
    row()
        .gap(6.0)
        .center_y()
        .child(button(
            "groups".into(),
            s.groups_mode,
            mode == Mode::Groups,
            Action::Mode(Mode::Groups),
            theme,
        ))
        .child(button(
            "words".into(),
            s.words_mode,
            mode == Mode::Words,
            Action::Mode(Mode::Words),
            theme,
        ))
        .child(row().w(20.0))
        .child(button(
            "latin".into(),
            s.latin,
            script == Script::Latin,
            Action::Script(Script::Latin),
            theme,
        ))
        .child(button(
            "cyrillic".into(),
            s.cyrillic,
            script == Script::Cyrillic,
            Action::Script(Script::Cyrillic),
            theme,
        ))
        .child(row().w(20.0))
        .child(button(
            "en".into(),
            "English",
            lang == Lang::En,
            Action::Lang(Lang::En),
            theme,
        ))
        .child(button(
            "ru".into(),
            "Русский",
            lang == Lang::Ru,
            Action::Lang(Lang::Ru),
            theme,
        ))
}

fn marks_row(title: &str, marks: &[Mark], typed: bool, theme: &Theme) -> El {
    let mut line = row()
        .gap(8.0)
        .center_y()
        .child(row().w(110.0).child(hint(title, theme)));
    for mark in marks {
        let symbol = if typed { mark.typed } else { mark.expected };
        let color = if mark.is_correct() {
            theme.text
        } else {
            tok::accent(3, true)
        };
        let cell = text(symbol.unwrap_or('·').to_string())
            .font(ANSWER)
            .color(color);
        line = line.child(row().w(24.0).center().child(cell));
    }
    line
}

fn card(state: &State, s: &Strings, theme: &Theme) -> El {
    let trainer = &state.trainer;
    let mut body = col().center().gap(12.0);
    let mut actions = row().key("actions").gap(8.0);
    match &trainer.phase {
        Phase::Idle => {
            body = body.key("idle");
            let available = trainer.words().len();
            let prompt = match trainer.mode {
                Mode::Groups => s.idle_groups,
                Mode::Words if available < words::MINIMUM_WORDS => s.words_locked,
                Mode::Words => s.idle_words,
            };
            body = body.child(label(prompt, NORMAL, theme));
            if trainer.mode == Mode::Words {
                body = body.child(hint(format!("{} {available}", s.words_available), theme));
            }
            actions = actions.child(button("start".into(), s.start, true, Action::Submit, theme));
        }
        Phase::Guess { .. } => {
            body = body.key("guess");
            body =
                body.child(label("?", SYMBOL, theme))
                    .child(label(s.guess_prompt, NORMAL, theme));
            actions = actions
                .child(button("show".into(), s.show, false, Action::Submit, theme))
                .child(button(
                    "replay".into(),
                    s.replay,
                    false,
                    Action::Replay,
                    theme,
                ));
        }
        Phase::Reveal { symbol, guess } => {
            body = body.key("reveal");
            let guessed = match guess {
                Some(guess) => format!("{} {guess}", s.your_guess),
                None => s.no_guess.to_string(),
            };
            body = body
                .child(hint(s.answer_is, theme))
                .child(label(symbol.to_string(), SYMBOL, theme))
                .child(hint(guessed, theme));
            actions = actions
                .child(button("next".into(), s.next, true, Action::Submit, theme))
                .child(button(
                    "replay".into(),
                    s.replay,
                    false,
                    Action::Replay,
                    theme,
                ));
        }
        Phase::Listen { typed, .. } => {
            body = body.key("listen");
            body = body.child(hint(s.listen_prompt, theme)).child(label(
                format!("{typed}_"),
                ANSWER,
                theme,
            ));
            actions = actions
                .child(button("check".into(), s.check, true, Action::Submit, theme))
                .child(button("stop".into(), s.stop, false, Action::Stop, theme));
        }
        Phase::Checked { marks, .. } => {
            body = body.key("checked");
            body = body
                .child(marks_row(s.sent, marks, false, theme))
                .child(marks_row(s.received, marks, true, theme));
            actions = actions
                .child(button("next".into(), s.next, true, Action::Submit, theme))
                .child(button(
                    "replay".into(),
                    s.replay,
                    false,
                    Action::Replay,
                    theme,
                ))
                .child(button("stop".into(), s.stop, false, Action::Stop, theme));
        }
        Phase::Done { percent, unlocked } => {
            body = body.key("done");
            let result = match unlocked {
                Some(symbol) => format!("{} {symbol}", s.unlocked),
                None => s.repeat_lesson.to_string(),
            };
            body = body
                .child(label(format!("{} {percent}%", s.accuracy), HEADING, theme))
                .child(label(result, NORMAL, theme));
            actions = actions.child(button("next".into(), s.next, true, Action::Submit, theme));
        }
    }
    col()
        .key("card")
        .w_full()
        .h(250.0)
        .center()
        .gap(12.0)
        .radius(10.0)
        .fill(theme.card)
        .child(body)
        .child(actions)
}

fn status(state: &State, s: &Strings, theme: &Theme) -> El {
    let trainer = &state.trainer;
    let unlocked: Vec<String> = trainer
        .progress
        .course()
        .unlocked()
        .iter()
        .map(char::to_string)
        .collect();
    let score = trainer.score;
    let round = match trainer.mode {
        Mode::Groups => format!(
            "{} {}/{}",
            s.round, score.rounds, trainer.progress.settings.groups
        ),
        Mode::Words => format!("{} {}", s.round, score.rounds),
    };
    col()
        .w_full()
        .gap(4.0)
        .child(hint(
            format!("{round}. {} {}%", s.accuracy, score.percent()),
            theme,
        ))
        .child(hint(format!("{} {}", s.symbols, unlocked.join(" ")), theme).wrap())
}

fn stepper(setting: Setting, title: &str, value: usize, theme: &Theme) -> El {
    let minus = button(
        format!("{setting:?}-minus"),
        "-",
        false,
        Action::Adjust(setting, -1),
        theme,
    );
    let plus = button(
        format!("{setting:?}-plus"),
        "+",
        false,
        Action::Adjust(setting, 1),
        theme,
    );
    row()
        .w(340.0)
        .gap(8.0)
        .center_y()
        .child(row().w(210.0).child(hint(title, theme)))
        .child(minus)
        .child(
            row()
                .w(40.0)
                .center()
                .child(label(value.to_string(), NORMAL, theme)),
        )
        .child(plus)
}

fn settings(state: &State, s: &Strings, theme: &Theme) -> El {
    let settings = &state.trainer.progress.settings;
    let level = state.trainer.progress.course().level;
    let left = col()
        .gap(6.0)
        .child(stepper(Setting::Level, s.level, level, theme))
        .child(stepper(
            Setting::CharSpeed,
            s.char_speed,
            settings.char_wpm as usize,
            theme,
        ))
        .child(stepper(
            Setting::EffectiveSpeed,
            s.effective_speed,
            settings.effective_wpm as usize,
            theme,
        ))
        .child(stepper(
            Setting::Tone,
            s.tone,
            settings.tone_hz as usize,
            theme,
        ));
    let right = col()
        .gap(6.0)
        .child(stepper(
            Setting::Volume,
            s.volume,
            settings.volume as usize,
            theme,
        ))
        .child(stepper(
            Setting::Threshold,
            s.threshold,
            settings.threshold as usize,
            theme,
        ))
        .child(stepper(
            Setting::GroupLength,
            s.group_length,
            settings.group_length as usize,
            theme,
        ))
        .child(stepper(
            Setting::Groups,
            s.groups,
            settings.groups as usize,
            theme,
        ));
    row().gap(24.0).child(left).child(right)
}

pub fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = tok::theme(true);
    let s = i18n::strings(state.trainer.progress.settings.lang);
    let mut root = col()
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(14.0)
        .fill(theme.bg)
        .child(toolbar(state, s, &theme))
        .child(card(state, s, &theme))
        .child(status(state, s, &theme))
        .child(settings(state, s, &theme))
        .child(hint(s.keys, &theme));
    if let Some(error) = &state.error {
        root = root.child(
            text(error.clone())
                .font(NORMAL)
                .color(tok::accent(3, true))
                .wrap(),
        );
    }
    root
}

#[cfg(test)]
mod tests {
    use rune::{Env, Key, Runtime};

    use super::*;

    fn runtime() -> Runtime<State> {
        let env = Env {
            system_dark: true,
            scale: 1.0,
        };
        let mut runtime = Runtime::new(State::new(None), view, (760.0, 620.0), env);
        runtime.frame(0.0);
        runtime
    }

    #[test]
    fn every_control_is_inside_the_window() {
        let mut runtime = runtime();
        for key in ["groups", "ru", "start", "Groups-plus", "Level-minus"] {
            let (x, y) = runtime.find(key).unwrap_or_else(|| panic!("{key}"));
            assert!(
                x > 0.0 && x < 760.0 && y > 0.0 && y < 620.0,
                "{key}: {x} {y}"
            );
        }
        let (x, y) = runtime.find("ru").unwrap();
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        assert!(runtime.state.trainer.progress.settings.lang == Lang::Ru);
    }

    #[test]
    fn enter_maps_to_submit() {
        assert_eq!(crate::app::key_action(&Key::Enter), [Action::Submit]);
        assert_eq!(
            crate::app::key_action(&Key::Text(" ".into())),
            [Action::Replay]
        );
    }
}
