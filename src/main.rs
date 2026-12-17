// SPDX-License-Identifier: GPL-3.0-only

#[cfg(windows)]
compile_error!("Решено не поддерживать легаси слоп");

#[cfg(not(windows))]
mod app;
#[cfg(not(windows))]
mod audio;
#[cfg(not(windows))]
mod chants;
#[cfg(not(windows))]
mod course;
#[cfg(not(windows))]
mod data;
#[cfg(not(windows))]
mod history;
#[cfg(not(windows))]
mod i18n;
#[cfg(not(windows))]
mod material;
#[cfg(not(windows))]
mod morse;
#[cfg(not(windows))]
mod plan;
#[cfg(not(windows))]
mod progress;
#[cfg(not(windows))]
mod synth;
#[cfg(not(windows))]
mod trainer;
#[cfg(not(windows))]
mod view;
#[cfg(not(windows))]
mod words;

fn main() {
    #[cfg(not(windows))]
    app::run();
}
