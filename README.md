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

| Mode | Content |
| --- | --- |
| Groups | The course. A new symbol is played first and shown only after a guess or a skip. Then groups of unlocked symbols are played. A lesson that reaches the pass threshold unlocks the next symbol. |
| Words | Whole words. |
| Phrases | Short phrases and radio exchanges, typed with spaces. |
| Callsigns | Generated amateur radio callsigns. Latin alphabet only. |
| Numbers | Groups of digits. |
| Weak symbols | Groups of the symbols with the most mistakes. |

A mode is available when the unlocked symbols are enough for it. The statistics screen shows accuracy by day and by symbol, frequent mistakes and recent sessions. The reference screen plays any symbol.

| Key | Action |
| --- | --- |
| Enter | Start, check, continue |
| Space | Replay, or word gap in phrases |
| Backspace | Erase |
| Esc | Go to the home screen |

The Russian alphabet uses a Russian keyboard layout. Ё is sent and typed as Е, Ъ as Ь. Punctuation uses the international codes.

Settings, progress and history are stored in `$XDG_DATA_HOME/kochab/progress.toml` (default `~/.local/share/kochab/progress.toml`). The symbol order of each alphabet can be changed there with the `order` key.

## Platforms

Linux only. The build fails on Windows.

## License

Copyright (C) AnmiTaliDev.

The program is licensed under [GPL-3.0-only](LICENSE). The word and phrase lists in `words/` are licensed under [CC BY-SA 4.0](words/LICENSE).
