// SPDX-License-Identifier: GPL-3.0-only

#[cfg(windows)]
compile_error!("Решено не поддерживать легаси слоп");

#[cfg(not(windows))]
mod audio;
#[cfg(not(windows))]
mod course;
#[cfg(not(windows))]
mod morse;
#[cfg(not(windows))]
mod synth;

fn main() {}
