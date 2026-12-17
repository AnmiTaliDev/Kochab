// SPDX-License-Identifier: GPL-3.0-only

use std::cell::Cell;

use rune::tok::TextStyle;
use rune::{Color, El, col, el, row, text};

use crate::app::{Command, State};

pub const INK: u32 = 0x12151C;
pub const SUB: u32 = 0x545C6B;
pub const LINE: u32 = 0xDCDFE6;
pub const EDGE: u32 = 0xB9BECA;
pub const BLUE: u32 = 0x1F4FD8;
pub const WARN: u32 = 0xA84300;
pub const WARN_GROUND: u32 = 0xFFF1E6;
pub const GROUND: u32 = 0xF3F4F7;
pub const CARD: u32 = 0xFFFFFF;
pub const TRACK: u32 = 0xE4E7ED;
pub const LOCKED: u32 = 0xE9EBF0;
pub const LOCKED_INK: u32 = 0x5F6675;
pub const SIDE_ACTIVE: u32 = 0x2A3040;
pub const SIDE_INK: u32 = 0xC3C8D4;
pub const ON_ACCENT: u32 = 0xFEFEFF;
pub const SIDEBAR: u32 = 0x12151D;
pub const STEP: u32 = 0xD5D9E1;
pub const PICKED: u32 = 0xEDF1FD;

thread_local! {
    static DARK: Cell<bool> = const { Cell::new(false) };
}

pub fn set_dark(dark: bool) {
    DARK.set(dark);
}

pub fn is_dark() -> bool {
    DARK.get()
}

fn darkened(value: u32) -> u32 {
    match value {
        INK => 0xE8EAF0,
        SUB => 0x9AA3B5,
        LINE => 0x2C3240,
        EDGE => 0x485064,
        BLUE => 0x3D6BEB,
        WARN => 0xF29B5C,
        WARN_GROUND => 0x33241A,
        GROUND => 0x0E1116,
        CARD => 0x1A1F2A,
        TRACK | STEP => 0x2C3240,
        LOCKED => 0x242A36,
        LOCKED_INK => 0x8A92A6,
        PICKED => 0x1E2B4D,
        other => other,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Open,
    Weak,
    Next,
    Locked,
}

pub fn rgb(value: u32) -> Color {
    Color::srgb(if is_dark() { darkened(value) } else { value })
}

pub fn write(content: impl Into<String>, size: f32, weight: f32, color: u32) -> El {
    text(content.into())
        .font(TextStyle::new(size, weight))
        .color(rgb(color))
}

pub fn mono(content: impl Into<String>, size: f32, color: u32) -> El {
    text(content.into())
        .font(TextStyle::new(size, 700.0).mono())
        .color(rgb(color))
}

pub fn title(content: impl Into<String>) -> El {
    write(content, 28.0, 700.0, INK)
}

pub fn heading(content: impl Into<String>) -> El {
    write(content, 18.0, 700.0, INK)
}

pub fn note(content: impl Into<String>) -> El {
    write(content, 14.0, 400.0, SUB)
}

pub fn paragraph(content: impl Into<String>) -> El {
    note(content).w_full().wrap()
}

pub fn card() -> El {
    col()
        .padding(22.0)
        .gap(14.0)
        .radius(14.0)
        .fill(rgb(CARD))
        .border(1.0, rgb(LINE))
}

fn button_base(key: String, primary: bool) -> El {
    let (fill, edge) = if primary { (BLUE, BLUE) } else { (CARD, EDGE) };
    row()
        .key(key)
        .h(44.0)
        .px(20.0)
        .gap(10.0)
        .center()
        .radius(10.0)
        .fill(rgb(fill))
        .border(1.0, rgb(edge))
}

fn button_content(base: El, title: &str, hint: &str, primary: bool) -> El {
    let color = if primary { ON_ACCENT } else { INK };
    let base = base.child(write(title, 15.0, 600.0, color));
    if hint.is_empty() {
        base
    } else {
        base.child(mono(hint, 12.0, color))
    }
}

pub fn button(key: &str, title: &str, hint: &str, primary: bool, command: Command) -> El {
    let base =
        button_base(key.to_string(), primary).on_press(move |state: &mut State| state.run(command));
    button_content(base, title, hint, primary)
}

pub fn plain_button(key: &str, title: &str, hint: &str, primary: bool) -> El {
    button_content(button_base(key.to_string(), primary), title, hint, primary)
}

pub fn meter(fraction: f32, width: f32, color: u32) -> El {
    let filled = el()
        .w(width * fraction.clamp(0.0, 1.0))
        .h(8.0)
        .radius(4.0)
        .fill(rgb(color));
    row()
        .w(width)
        .h(8.0)
        .radius(4.0)
        .fill(rgb(TRACK))
        .child(filled)
}

pub fn tile(symbol: impl Into<String>, kind: Tile, size: f32) -> El {
    let (fill, edge, ink) = match kind {
        Tile::Open => (BLUE, BLUE, ON_ACCENT),
        Tile::Weak => (WARN_GROUND, WARN, WARN),
        Tile::Next => (CARD, INK, INK),
        Tile::Locked => (LOCKED, LOCKED, LOCKED_INK),
    };
    row()
        .w(size)
        .h(size)
        .center()
        .radius(10.0)
        .fill(rgb(fill))
        .border(2.0, rgb(edge))
        .child(mono(symbol, size * 0.42, ink))
}

pub fn line() -> El {
    el().w_full().h(1.0).fill(rgb(LINE))
}
