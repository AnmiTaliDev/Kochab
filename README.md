# Kochab

Desktop trainer for receiving Morse code by ear in the Latin and Russian alphabets, based on the Koch method with Farnsworth timing.

## Dependencies

- Rust 1.99.1 (installed by `rustup` from `rust-toolchain.toml`)
- `libxkbcommon` and `libwayland-client` at run time
- PulseAudio (or `pipewire-pulse`) or ALSA at run time

## Build

```sh
cargo run --release
```

## Install

On Arch Linux, from a checkout:

```sh
cd packaging
makepkg -si
```

## Usage

The first run asks for the alphabet, the sound and the speed.

| Screen | Content |
| --- | --- |
| Today | The plan for the day: warm-up, lesson, words. |
| Course | The symbol order in five stages. |
| Practice | Free practice in any mode. |
| Progress | Accuracy by day, time, weak symbols and recent sessions. |
| Reference | Playback and chant of any symbol. |
| Help | How the method and the chants work. |
| Settings | Sound, speed, lesson, theme, language, export, import, reset, version and notices. |

A lesson plays each new symbol before showing it, then plays groups of unlocked symbols. A lesson that reaches the pass threshold unlocks the next symbol.

| Mode | Content |
| --- | --- |
| Groups | Groups of unlocked symbols. This is the course lesson. |
| Words | Whole words. |
| Phrases | Short phrases and radio exchanges, typed with spaces. |
| Callsigns | Generated amateur radio callsigns. Latin alphabet only. |
| Numbers | Groups of digits. |
| Weak symbols | Groups of the symbols with the most mistakes. |

A mode is available when the unlocked symbols are enough for it.

| Key | Action |
| --- | --- |
| Enter | Start, check, continue |
| Tab | Replay |
| Down | Replay slower |
| Space | Replay, or word gap in phrases |
| Backspace | Erase |
| Esc | Go to the Today screen |
| Ctrl+1 to Ctrl+7 | Open a section |
| Ctrl+B | Show or hide the sidebar |
| Arrows | Settings tabs, symbols in the reference |

The Russian alphabet uses a Russian keyboard layout. Ё is sent and typed as Е, Ъ as Ь. Punctuation uses the international codes.

Settings, progress and history are stored in `$XDG_DATA_HOME/kochab/progress.toml` (default `~/.local/share/kochab/progress.toml`). The symbol order of each alphabet can be changed there with the `order` key.

## Platforms

Linux only. The build fails on Windows.

## Acknowledgments

The Russian chants in `words/chants.txt` are taken from the Russian Wikipedia article [Азбука Морзе](https://ru.wikipedia.org/wiki/Азбука_Морзе), CC BY-SA 4.0.

## License

Copyright (C) AnmiTaliDev.

The program is licensed under [GPL-3.0-only](LICENSE). The word, phrase and chant lists in `words/` are licensed under [CC BY-SA 4.0](words/LICENSE).

Third-party material is listed in [NOTICE](NOTICE).
