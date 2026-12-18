// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

use crate::material::{Lock, Mode};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    Ru,
}

macro_rules! strings {
    ($($name:ident: $kind:ty = $en:expr, $ru:expr;)*) => {
        pub struct Strings {
            $(pub $name: $kind,)*
        }

        const EN: Strings = Strings { $($name: $en,)* };
        const RU: Strings = Strings { $($name: $ru,)* };
    };
}

type Text = &'static str;
type Pairs<const N: usize> = [(&'static str, &'static str); N];

strings! {
    home: Text = "Home", "Главная";
    today: Text = "Today", "Сегодня";
    course: Text = "Course", "Курс";
    practice: Text = "Practice", "Практика";
    progress: Text = "Progress", "Прогресс";
    reference: Text = "Reference", "Справочник";
    settings: Text = "Settings", "Настройки";
    latin: Text = "Latin", "Латиница";
    cyrillic: Text = "Cyrillic", "Кириллица";

    home_about: Text = "Receiving Morse code by ear.", "Прием азбуки Морзе на слух.";
    next_step: Text = "Next step", "Следующий шаг";
    plan_done: Text = "The plan for today is done.", "План на сегодня выполнен.";
    progress_about: Text = "Accuracy, time and weak symbols.", "Точность, время и слабые символы.";
    reference_about: Text = "Every symbol with its chant.", "Все символы с напевками.";
    help_about: Text = "How the method and the chants work.", "Как устроены метод и напевки.";
    today_about: Text = "One next step is always visible.", "Один следующий шаг виден сразу.";
    plan: Text = "Plan for today", "План на сегодня";
    warmup: Text = "Warm-up", "Разминка";
    new_symbol_lesson: Text = "New symbol and lesson", "Новый символ и урок";
    new_symbol_about: Text = "Hear a new symbol, guess it, see its chant, then type groups.", "Услышать новый символ, угадать, увидеть напевку, потом набирать группы.";
    words_step: Text = "Words by ear", "Слова на слух";
    rounds: Text = "Rounds:", "Раундов:";
    streak: Text = "Days in a row", "Дней подряд";
    unlocked_count: Text = "Symbols:", "Символов:";
    open_course: Text = "Open the course map", "Открыть карту курса";
    speed: Text = "Speed", "Скорость";
    speed_about: Text = "Character / effective (Farnsworth).", "Символ / эффективная (Фарнсворт).";

    course_about: Text = "Koch method in five stages.", "Метод Коха, пять этапов.";
    continue_course: Text = "Continue the course", "Продолжить курс";
    stages: Pairs<5> = [
        ("First sounds", "Rhythm and contrast"),
        ("First words", "Word practice opens"),
        ("Phrases", "Exchanges and punctuation"),
        ("Digits", "Numbers and callsigns open"),
        ("The rest", "The full set"),
    ], [
        ("Первые звуки", "Ритм и различение"),
        ("Первые слова", "Открывается режим слов"),
        ("Фразы", "Радиообмен и знаки"),
        ("Цифры", "Открываются числа и позывные"),
        ("Остаток", "Полный набор"),
    ];
    legend_open: Text = "open", "открыт";
    legend_weak: Text = "weak", "слабый";
    legend_next: Text = "next", "следующий";
    legend_locked: Text = "locked", "закрыт";

    practice_about: Text = "Free practice. It does not move the course.", "Свободные занятия, курс не двигают.";
    by_ear: Text = "EAR", "СЛУХ";
    real_text: Text = "REAL TEXT", "ОСМЫСЛЕННЫЙ ТЕКСТ";
    run: Text = "Start", "Запустить";
    best: Text = "Best:", "Лучший:";
    available: Text = "Available:", "Доступно:";

    groups_mode: Text = "Groups", "Группы";
    words_mode: Text = "Words", "Слова";
    phrases_mode: Text = "Phrases", "Фразы";
    callsigns_mode: Text = "Callsigns", "Позывные";
    numbers_mode: Text = "Numbers", "Числа";
    weak_mode: Text = "Weak symbols", "Слабые символы";
    idle_groups: Text = "Random groups of unlocked symbols.", "Случайные группы из открытых символов.";
    idle_words: Text = "Hear a word as a whole.", "Слышать слово целиком.";
    idle_phrases: Text = "Short phrases with spaces.", "Короткие фразы с пробелами.";
    idle_callsigns: Text = "As on the air.", "Как в настоящем эфире.";
    idle_numbers: Text = "Groups of digits.", "Группы цифр.";
    idle_weak: Text = "The symbols you miss most.", "То, в чем чаще всего ошибаетесь.";
    words_locked: Text = "Not enough symbols for words yet.", "Пока мало символов для слов.";
    phrases_locked: Text = "Not enough symbols for phrases yet.", "Пока мало символов для фраз.";
    digits_locked: Text = "Needs more digits.", "Нужно открыть больше цифр.";
    latin_only: Text = "Latin alphabet only.", "Только для латиницы.";
    no_mistakes: Text = "No weak symbols yet.", "Слабых символов пока нет.";

    steps: [Text; 4] = ["Guess", "Check", "Groups", "Result"], ["Угадать", "Проверить", "Группы", "Итог"];
    exit: Text = "Exit", "Выйти";
    lesson: Text = "Lesson", "Урок";
    symbol: Text = "symbol", "символ";
    start: Text = "Start", "Начать";
    next: Text = "Next", "Дальше";
    check: Text = "Check", "Проверить";
    erase: Text = "Erase", "Стереть";
    replay: Text = "Replay", "Повторить";
    slower: Text = "Slower", "Медленнее";
    show: Text = "Show the answer", "Показать ответ";
    guess_question: Text = "What do you think this is?", "Как думаешь, что это?";
    guess_prompt: Text = "Press any key with your guess. A wrong guess helps too.", "Нажми любую клавишу с догадкой. Ошибаться здесь нормально.";
    your_guess: Text = "Your guess", "Твоя догадка";
    answer_is: Text = "This is", "Это";
    no_guess: Text = "Listen once more and remember it.", "Послушай еще раз и запомни.";
    right: Text = "Correct.", "Верно.";
    compare: Text = "Listen to them one after another.", "Послушай их подряд.";
    listen: Text = "Listen", "Слушать";
    to_groups: Text = "Continue", "Дальше";
    group: Text = "Group", "Группа";
    keep_going: Text = "Missed a symbol? Keep typing.", "Пропустил символ? Пиши дальше, не останавливайся.";
    sent: Text = "Sent", "Передано";
    received: Text = "typed", "набрано";
    round: Text = "Round", "Раунд";
    accuracy: Text = "Accuracy:", "Точность:";
    unlocked: Text = "New symbol unlocked:", "Открыт символ:";
    threshold_is: Text = "The threshold is", "Порог";
    repeat_lesson: Text = "Repeat the lesson.", "Повтори урок.";
    last_group: Text = "The last group: sent above, typed below.", "Последняя группа: сверху передано, снизу набрано.";
    lesson_confusion: Text = "Most confused in this lesson:", "Чаще всего за урок путал:";
    again: Text = "Repeat the lesson", "Повторить урок";
    next_words: Text = "Next: words", "Дальше: слова";
    finish: Text = "Done", "Готово";

    week_accuracy: Text = "Accuracy, 7 days", "Точность за 7 дней";
    total_time: Text = "Total time", "Время всего";
    minutes: Text = "min", "мин";
    hours: Text = "h", "ч";
    accuracy_by_day: Text = "Accuracy by day, %", "Точность по дням, %";
    improve: Text = "To improve", "Что подтянуть";
    confusions: Text = "Confused:", "Путаешь:";
    train_these: Text = "Practice these", "Тренировать эти";
    recent: Text = "Recent sessions", "Последние занятия";
    columns: [Text; 4] = ["When", "Session", "Time", "Accuracy"], ["Когда", "Занятие", "Время", "Точность"];
    yesterday: Text = "Yesterday", "Вчера";
    no_data: Text = "No sessions yet.", "Занятий пока нет.";

    reference_hint: Text = "Click a symbol or press its key to hear it.", "Нажмите на символ или на его клавишу, чтобы услышать.";
    missed_chants: Text = "How the missed symbols sound:", "Как звучат пропущенные символы:";
    selected: Text = "Selected", "Выбран";
    listen_in_word: Text = "Listen in a word", "Слушать в слове";
    answers: Text = "answers:", "приемов:";
    not_heard: Text = "Not practised yet.", "Еще не тренировался.";
    confused_with: Text = "Most often confused with", "Чаще всего путаешь с";

    sound: Text = "Sound", "Звук";
    tone: Text = "Tone, Hz", "Тон, Гц";
    volume: Text = "Volume, %", "Громкость, %";
    test_sound: Text = "Test sound", "Проверить звук";
    char_speed: Text = "Character speed, WPM", "Скорость символа, WPM";
    char_speed_about: Text = "Below 18 you start counting dots.", "Меньше 18 не стоит: начнешь считать точки.";
    effective_speed: Text = "Effective speed, WPM", "Эффективная скорость, WPM";
    level: Text = "Unlocked symbols", "Открыто символов";
    threshold: Text = "Pass threshold, %", "Порог перехода, %";
    group_length: Text = "Group length", "Длина группы";
    groups: Text = "Groups per lesson", "Групп в уроке";
    language: Text = "Interface language", "Язык интерфейса";
    progress_file: Text = "Progress file:", "Файл прогресса:";

    effective_speed_about: Text = "Lower it to make the pauses between symbols longer.", "Чем меньше, тем длиннее паузы между символами.";
    tabs: [Text; 7] = ["Sound", "Speed", "Lesson", "Interface", "Data", "Keys", "About"], ["Звук", "Скорость", "Урок", "Интерфейс", "Данные", "Клавиши", "О программе"];
    keys: Text = "Keyboard", "Клавиатура";
    shortcuts: Pairs<9> = [
        ("Enter", "Start, check, continue"),
        ("Tab", "Replay"),
        ("Down", "Replay slower"),
        ("Space", "Replay, or word gap in phrases"),
        ("Backspace", "Erase"),
        ("Esc", "Go to the Home screen"),
        ("Ctrl+1 to Ctrl+8", "Open a section"),
        ("Ctrl+B", "Show or hide the sidebar"),
        ("Arrows", "Settings tabs, symbols in the reference"),
    ], [
        ("Enter", "Начать, проверить, дальше"),
        ("Tab", "Повторить"),
        ("Стрелка вниз", "Повторить медленнее"),
        ("Пробел", "Повторить, а во фразах пробел между словами"),
        ("Backspace", "Стереть"),
        ("Esc", "На главный экран"),
        ("Ctrl+1…8", "Открыть раздел"),
        ("Ctrl+B", "Показать или скрыть панель"),
        ("Стрелки", "Вкладки настроек, символы в справочнике"),
    ];

    about_app: Text = "Morse code trainer based on the Koch method.", "Тренажер приема азбуки Морзе по методу Коха.";
    version: Text = "Version", "Версия";
    copyright: Text = "Copyright", "Автор";
    license: Text = "License", "Лицензия";

    theme: Text = "Theme", "Тема";
    light: Text = "Light", "Светлая";
    dark: Text = "Dark", "Темная";
    data: Text = "Data", "Данные";
    export: Text = "Export", "Экспорт";
    import: Text = "Import", "Импорт";
    open_folder: Text = "Show in folder", "Показать в папке";
    backup_about: Text = "Before an import or a reset the current progress is copied to progress.toml.bak.", "Перед импортом и сбросом текущий прогресс копируется в progress.toml.bak.";
    reset: Text = "Reset progress", "Сбросить прогресс";
    reset_question: Text = "Reset the course, statistics and history of both alphabets? Settings are kept.", "Сбросить курс, статистику и историю обоих алфавитов? Настройки останутся.";
    reset_yes: Text = "Reset", "Сбросить";
    cancel: Text = "Cancel", "Отмена";
    done_with: Text = "Done:", "Готово:";
    no_progress_file: Text = "The progress file is not available.", "Файл прогресса недоступен.";

    help: Text = "Help", "Помощь";
    how_it_works: Text = "How it works", "Как это устроено";
    help_topics: Pairs<5> = [
        ("Koch method", "Symbols are sent at full speed from the start. You begin with two and get one more each time a lesson reaches the pass threshold."),
        ("Farnsworth timing", "Each symbol sounds at the character speed. The pauses between symbols are stretched down to the effective speed."),
        ("Guess, then check", "A new symbol is played before it is shown. Guess it, then you see the letter and its chant. After that, groups are played and you type what you hear."),
        ("Words", "When enough symbols are open, listen to words. The aim is to hear a word as one sound."),
        ("Chants", "Say the chant in rhythm with the signal: a long bar is a long sound, a short bar is a short one. The syllable that is sounding is highlighted. Chants help at the start, try to do without them over time."),
    ], [
        ("Метод Коха", "Символы сразу передаются на полной скорости. Начинаете с двух и получаете еще один, когда урок проходит порог."),
        ("Метод Фарнсворта", "Каждый символ звучит на скорости символа. Паузы между символами растянуты до эффективной скорости."),
        ("Угадайте, потом проверьте", "Новый символ сначала звучит без подписи. Угадайте его, потом увидите букву и напевку. Дальше идут группы: печатайте то, что слышите."),
        ("Слова", "Когда открыто достаточно символов, слушайте слова. Цель: слышать слово одним звуком."),
        ("Напевки", "Напевайте вместе с сигналом: длинная полоска это долгий звук, короткая это короткий. Звучащий слог подсвечивается. Напевки помогают на старте, со временем старайтесь обходиться без них."),
    ];

    step: Text = "Step", "Шаг";
    onboarding: Pairs<3> = [
        ("What will you receive?", "Every symbol is a short tune of long and short sounds. Remember it whole, like a word. A chant helps: di-dah is A."),
        ("Check the sound", "Pick a tone and a volume that are comfortable."),
        ("Speed", "Symbols are sent fast, pauses between them are long. Everything can be changed later."),
    ], [
        ("Что будем принимать?", "Каждый символ это мотив из долгих и коротких звуков. Его запоминают целиком, с напевкой: «ай-даа» это А."),
        ("Проверим звук", "Выберите удобные тон и громкость."),
        ("Скорость", "Символы передаются быстро, паузы между ними длинные. Все можно поменять позже."),
    ];
    latin_about: Text = "International code. Starts with K and M.", "Международный код. Старт с K и M.";
    cyrillic_about: Text = "Russian code. Needs a Russian keyboard layout.", "Русский код. Нужна русская раскладка.";
}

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
