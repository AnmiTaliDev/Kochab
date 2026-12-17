// SPDX-License-Identifier: GPL-3.0-only

#[cfg(windows)]
compile_error!("Решено не поддерживать легаси слоп");

#[cfg(not(windows))]
mod morse;

fn main() {}
