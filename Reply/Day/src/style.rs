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
// Reply changes bodyLarge tracking and the weights of the smaller roles.
// Semantic fonts leave the outer line edges and scaling to the toolkit.
pub const CAPTION: TextPreset = TextPreset::new(Font::Caption)
    .weight(FontWeight::Semibold)
    .letter_spacing(MaterialType::LABEL_MEDIUM.tracking_em());
pub const BODY: TextPreset =
    TextPreset::new(Font::Body).letter_spacing(0.15 / MaterialType::BODY_LARGE.size);
pub const PREVIEW: TextPreset = TextPreset::new(Font::Subheadline).weight(FontWeight::Medium);

pub fn action(value: LocalizedText, ink: Ink) -> impl Piece {
    label(value)
        .preset(&TextPreset::material(MaterialType::LABEL_LARGE, None))
        .weight(FontWeight::Semibold)
        .color(ink)
}
