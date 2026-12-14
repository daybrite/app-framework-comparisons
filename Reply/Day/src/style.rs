//! Normal-contrast color roles from the reference's ui/theme/Color.kt.
// Copyright 2022 The Android Open Source Project
// SPDX-License-Identifier: Apache-2.0
use day::Ink;
use day::prelude::*;
fn pair(light: u32, dark: u32) -> Ink {
    Ink::adaptive(Color::hex(light), Color::hex(dark))
}
pub fn surface() -> Ink {
    pair(0xfff8f4, 0x18120b)
}
pub fn text() -> Ink {
    pair(0x201b13, 0xede0d4)
}
pub fn muted() -> Ink {
    pair(0x4f4539, 0xd3c4b4)
}
pub fn card() -> Ink {
    pair(0xf0e0cf, 0x4f4539)
}
pub fn primary() -> Ink {
    pair(0x805610, 0xf4bd6f)
}
pub fn on_primary() -> Ink {
    pair(0xffffff, 0x452b00)
}
pub fn selected() -> Ink {
    pair(0xffddb3, 0x633f00)
}
pub fn selected_text() -> Ink {
    pair(0x291800, 0xffddb3)
}
pub fn opened() -> Ink {
    pair(0xfbdebc, 0x56442a)
}
pub fn opened_text() -> Ink {
    pair(0x271904, 0xfbdebc)
}
pub fn outline() -> Ink {
    pair(0x817567, 0x9c8f80)
}
pub fn high() -> Ink {
    pair(0xf3e6da, 0x2f2921)
}
pub fn container() -> Ink {
    pair(0xf9ecdf, 0x251f17)
}
pub fn thread() -> Ink {
    pair(0xfcefe2, 0x362f27)
}
pub fn bright() -> Ink {
    pair(0xfff8f4, 0x3f3830)
}
pub fn fab() -> Ink {
    pair(0xd4eabb, 0x3a4c2a)
}
pub fn fab_text() -> Ink {
    pair(0x102004, 0xd4eabb)
}

pub fn glyph(asset: VectorName, color: Ink, size: f64) -> impl Piece {
    vector(asset).tint(color).decorative().frame(size, size)
}
pub fn avatar(asset: ImageName, size: f64) -> impl Piece {
    image(asset)
        .fill()
        .decorative()
        .frame(size, size)
        .corner_radius(size / 2.)
}
pub fn caption(value: LocalizedText, ink: Ink) -> impl Piece {
    label(value)
        .font(Font::System(12.))
        .weight(FontWeight::Semibold)
        .letter_spacing(0.5 / 12.)
        .line_height(14. / 12.)
        .color(ink)
}
pub fn body(value: LocalizedText, ink: Ink) -> impl Piece {
    label(value)
        .font(Font::System(16.))
        .letter_spacing(0.15 / 16.)
        .line_height(24. / 16.)
        .color(ink)
        .grow(Dimension::Width)
}
pub fn action(value: LocalizedText, ink: Ink) -> impl Piece {
    label(value)
        .font(Font::System(14.))
        .weight(FontWeight::Semibold)
        .line_height(20. / 14.)
        .color(ink)
}
