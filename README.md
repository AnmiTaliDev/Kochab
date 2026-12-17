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

## Usage

- Groups: a new symbol is played first and shown only after a guess or a skip. Then groups of unlocked symbols are played. A lesson that reaches the pass threshold unlocks the next symbol.
- Words: whole words made of unlocked symbols. Available once there are at least 10 such words.

| Key | Action |
| --- | --- |
| Enter | Start, check, continue |
| Space | Replay |
| Backspace | Erase |
| Esc | Stop |

The Russian alphabet uses a Russian keyboard layout. Ё is sent and typed as Е, Ъ as Ь. Punctuation uses the international codes.

Settings and progress are stored in `$XDG_DATA_HOME/kochab/progress.toml` (default `~/.local/share/kochab/progress.toml`). The symbol order of each alphabet can be changed there with the `order` key.

## Platforms

Linux only. The build fails on Windows.

## License

Copyright (C) AnmiTaliDev.

The program is licensed under [GPL-3.0-only](LICENSE). The word lists in `words/` are licensed under [CC BY-SA 4.0](words/LICENSE).
