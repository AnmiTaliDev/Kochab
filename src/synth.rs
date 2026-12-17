// SPDX-License-Identifier: GPL-3.0-only

use std::f32::consts::{PI, TAU};

use crate::morse;

pub const SAMPLE_RATE: u32 = 48_000;

const RAMP_SECONDS: f32 = 0.005;
const LEAD_SECONDS: f32 = 0.15;
const TAIL_SECONDS: f32 = 0.1;

#[derive(Clone, Copy)]
pub struct Signal {
    pub char_wpm: u32,
    pub effective_wpm: u32,
    pub tone_hz: u32,
    pub volume: u32,
}

impl Signal {
    pub fn slowed(self) -> Signal {
        Signal {
            char_wpm: (self.char_wpm * 3 / 5).max(5),
            effective_wpm: (self.effective_wpm * 3 / 5).max(3),
            ..self
        }
    }
}

struct Timing {
    dot: f32,
    char_gap: f32,
    word_gap: f32,
}

fn timing(signal: Signal) -> Timing {
    let c = signal.char_wpm as f32;
    let s = signal.effective_wpm.min(signal.char_wpm) as f32;
    let delay = (60.0 * c - 37.2 * s) / (s * c);
    Timing {
        dot: 1.2 / c,
        char_gap: 3.0 * delay / 19.0,
        word_gap: 7.0 * delay / 19.0,
    }
}

fn samples_in(seconds: f32) -> usize {
    (seconds * SAMPLE_RATE as f32).round() as usize
}

fn silence(pcm: &mut Vec<f32>, seconds: f32) {
    pcm.resize(pcm.len() + samples_in(seconds), 0.0);
}

fn tone(pcm: &mut Vec<f32>, seconds: f32, signal: Signal) {
    let length = samples_in(seconds);
    let ramp = samples_in(RAMP_SECONDS);
    let amplitude = signal.volume as f32 / 100.0;
    for i in 0..length {
        let edge = i.min(length - 1 - i);
        let envelope = if edge < ramp {
            0.5 - 0.5 * (PI * edge as f32 / ramp as f32).cos()
        } else {
            1.0
        };
        let phase = TAU * signal.tone_hz as f32 * i as f32 / SAMPLE_RATE as f32;
        pcm.push(amplitude * envelope * phase.sin());
    }
}

fn keyed(pcm: &mut Vec<f32>, text: &str, signal: Signal) {
    let timing = timing(signal);
    for (word_index, word) in text.split_whitespace().enumerate() {
        if word_index > 0 {
            silence(pcm, timing.word_gap);
        }
        for (symbol_index, code) in word.chars().filter_map(morse::code).enumerate() {
            if symbol_index > 0 {
                silence(pcm, timing.char_gap);
            }
            for (element_index, element) in code.chars().enumerate() {
                if element_index > 0 {
                    silence(pcm, timing.dot);
                }
                let units = if element == '-' { 3.0 } else { 1.0 };
                tone(pcm, units * timing.dot, signal);
            }
        }
    }
}

pub fn render(text: &str, signal: Signal) -> Vec<f32> {
    let mut pcm = Vec::new();
    silence(&mut pcm, LEAD_SECONDS);
    keyed(&mut pcm, text, signal);
    silence(&mut pcm, TAIL_SECONDS);
    pcm
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paris_seconds(char_wpm: u32, effective_wpm: u32) -> f32 {
        let signal = Signal {
            char_wpm,
            effective_wpm,
            tone_hz: 600,
            volume: 50,
        };
        let mut pcm = Vec::new();
        keyed(&mut pcm, "PARIS", signal);
        pcm.len() as f32 / SAMPLE_RATE as f32 + timing(signal).word_gap
    }

    #[test]
    fn paris_matches_standard_speed() {
        assert!((paris_seconds(20, 20) - 3.0).abs() < 0.01);
    }

    #[test]
    fn paris_matches_farnsworth_speed() {
        assert!((paris_seconds(20, 10) - 6.0).abs() < 0.01);
    }
}
