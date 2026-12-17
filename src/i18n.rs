// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

use crate::material::{Lock, Mode};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    Ru,
}

pub struct Strings {
    pub groups_mode: &'static str,
    pub words_mode: &'static str,
    pub phrases_mode: &'static str,
    pub callsigns_mode: &'static str,
    pub numbers_mode: &'static str,
    pub weak_mode: &'static str,
    pub latin: &'static str,
    pub cyrillic: &'static str,
    pub start: &'static str,
    pub next: &'static str,
    pub check: &'static str,
    pub replay: &'static str,
    pub stop: &'static str,
    pub show: &'static str,
    pub idle_groups: &'static str,
    pub idle_words: &'static str,
    pub idle_phrases: &'static str,
    pub idle_callsigns: &'static str,
    pub idle_numbers: &'static str,
    pub idle_weak: &'static str,
    pub words_locked: &'static str,
    pub phrases_locked: &'static str,
    pub digits_locked: &'static str,
    pub latin_only: &'static str,
    pub no_mistakes: &'static str,
    pub guess_prompt: &'static str,
    pub your_guess: &'static str,
    pub no_guess: &'static str,
    pub answer_is: &'static str,
    pub listen_prompt: &'static str,
    pub sent: &'static str,
    pub received: &'static str,
    pub accuracy: &'static str,
    pub round: &'static str,
    pub unlocked: &'static str,
    pub repeat_lesson: &'static str,
    pub symbols: &'static str,
    pub level: &'static str,
    pub char_speed: &'static str,
    pub effective_speed: &'static str,
    pub tone: &'static str,
    pub volume: &'static str,
    pub threshold: &'static str,
    pub group_length: &'static str,
    pub groups: &'static str,
    pub keys: &'static str,
}

const EN: Strings = Strings {
    groups_mode: "Groups",
    words_mode: "Words",
    phrases_mode: "Phrases",
    callsigns_mode: "Callsigns",
    numbers_mode: "Numbers",
    weak_mode: "Weak symbols",
    latin: "Latin",
    cyrillic: "Cyrillic",
    start: "Start",
    next: "Next",
    check: "Check",
    replay: "Replay",
    stop: "Stop",
    show: "Show answer",
    idle_groups: "Listen to groups of symbols and type what you hear.",
    idle_words: "Listen to whole words and type them.",
    idle_phrases: "Listen to phrases and type them with spaces.",
    idle_callsigns: "Listen to amateur radio callsigns and type them.",
    idle_numbers: "Listen to groups of digits and type them.",
    idle_weak: "Practice the symbols you miss most.",
    words_locked: "Not enough symbols for words yet.",
    phrases_locked: "Not enough symbols for phrases yet.",
    digits_locked: "Needs more digits to be unlocked.",
    latin_only: "Available for the Latin alphabet only.",
    no_mistakes: "No weak symbols yet.",
    guess_prompt: "New symbol. Guess it and press a key.",
    your_guess: "Your guess:",
    no_guess: "No guess.",
    answer_is: "The symbol is",
    listen_prompt: "Type what you hear.",
    sent: "Sent",
    received: "Typed",
    accuracy: "Accuracy:",
    round: "Round",
    unlocked: "New symbol unlocked:",
    repeat_lesson: "Repeat the lesson.",
    symbols: "Symbols:",
    level: "Symbols",
    char_speed: "Character speed, WPM",
    effective_speed: "Effective speed, WPM",
    tone: "Tone, Hz",
    volume: "Volume, %",
    threshold: "Pass threshold, %",
    group_length: "Group length",
    groups: "Groups per lesson",
    keys: "Enter: continue. Space: replay or word gap. Backspace: erase. Esc: stop.",
};

const RU: Strings = Strings {
    groups_mode: "Группы",
    words_mode: "Слова",
    phrases_mode: "Фразы",
    callsigns_mode: "Позывные",
    numbers_mode: "Числа",
    weak_mode: "Слабые символы",
    latin: "Латиница",
    cyrillic: "Кириллица",
    start: "Начать",
    next: "Дальше",
    check: "Проверить",
    replay: "Повторить",
    stop: "Стоп",
    show: "Показать ответ",
    idle_groups: "Слушайте группы символов и печатайте услышанное.",
    idle_words: "Слушайте слова целиком и печатайте их.",
    idle_phrases: "Слушайте фразы и печатайте их с пробелами.",
    idle_callsigns: "Слушайте радиолюбительские позывные и печатайте их.",
    idle_numbers: "Слушайте группы цифр и печатайте их.",
    idle_weak: "Тренируйте символы, в которых чаще всего ошибаетесь.",
    words_locked: "Пока мало символов для слов.",
    phrases_locked: "Пока мало символов для фраз.",
    digits_locked: "Нужно открыть больше цифр.",
    latin_only: "Доступно только для латиницы.",
    no_mistakes: "Слабых символов пока нет.",
    guess_prompt: "Новый символ. Угадайте его и нажмите клавишу.",
    your_guess: "Ваша догадка:",
    no_guess: "Без догадки.",
    answer_is: "Это символ",
    listen_prompt: "Печатайте то, что слышите.",
    sent: "Передано",
    received: "Набрано",
    accuracy: "Точность:",
    round: "Раунд",
    unlocked: "Открыт новый символ:",
    repeat_lesson: "Повторите урок.",
    symbols: "Символы:",
    level: "Символов",
    char_speed: "Скорость символа, WPM",
    effective_speed: "Эффективная скорость, WPM",
    tone: "Тон, Гц",
    volume: "Громкость, %",
    threshold: "Порог перехода, %",
    group_length: "Длина группы",
    groups: "Групп в уроке",
    keys: "Enter: дальше. Пробел: повтор или пробел в фразе. Backspace: стереть. Esc: стоп.",
};

impl Strings {
    pub fn mode(&self, mode: Mode) -> &'static str {
        match mode {
            Mode::Groups => self.groups_mode,
            Mode::Words => self.words_mode,
            Mode::Phrases => self.phrases_mode,
            Mode::Callsigns => self.callsigns_mode,
            Mode::Numbers => self.numbers_mode,
            Mode::Weak => self.weak_mode,
        }
    }

    pub fn idle(&self, mode: Mode) -> &'static str {
        match mode {
            Mode::Groups => self.idle_groups,
            Mode::Words => self.idle_words,
            Mode::Phrases => self.idle_phrases,
            Mode::Callsigns => self.idle_callsigns,
            Mode::Numbers => self.idle_numbers,
            Mode::Weak => self.idle_weak,
        }
    }

    pub fn lock(&self, lock: Lock) -> &'static str {
        match lock {
            Lock::Words => self.words_locked,
            Lock::Phrases => self.phrases_locked,
            Lock::Digits => self.digits_locked,
            Lock::LatinOnly => self.latin_only,
            Lock::NoMistakes => self.no_mistakes,
        }
    }
}

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::En => &EN,
        Lang::Ru => &RU,
    }
}
