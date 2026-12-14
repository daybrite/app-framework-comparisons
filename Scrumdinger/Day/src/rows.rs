// Inset grouped lists, measured in points on the iOS 27 simulator. Leave the
// content width to the container and let rows grow with larger text sizes.
use super::{Icon, icon};
use day::prelude::*;

pub const SECTION_GAP: f64 = 27.667;
const MARGIN: f64 = 16.0;
const INSET: f64 = 20.0;

pub fn inset(content: impl Piece) -> impl Piece {
    content
        .padding(Insets::new(10., MARGIN, 24., MARGIN))
        .grow(Dimension::Width)
}

pub fn group(title: LocalizedText, content: impl PieceSeq) -> impl Piece {
    column((
        label(title)
            .font(Font::Headline)
            .color(SystemColor::SecondaryText)
            .padding(Insets::new(0., INSET, 0., INSET)),
        block(content),
    ))
    .spacing(9.333)
    .align(HAlign::Leading)
    .grow(Dimension::Width)
}

pub fn block(content: impl PieceSeq) -> impl Piece {
    column(content)
        .spacing(0.)
        .grow(Dimension::Width)
        .background(SystemColor::ElevatedSurface)
        .corner_radius(26.)
}

pub fn separator(leading: f64) -> impl Piece {
    spacer()
        .height(0.667)
        .grow(Dimension::Width)
        .background(SystemColor::Separator)
        .padding(Insets::new(0., leading, 0., INSET))
}

pub fn item(content: impl Piece, height: f64, leading: Option<f64>) -> impl Piece {
    let line = leading.map(separator);
    // A zero-width spacer sets a minimum cross-axis size without pinning
    // the actual content to the top when a row has room to spare.
    let min = height - 12. - if leading.is_some() { 0.667 } else { 0. };
    let body = row((spacer().frame(0., min), content))
        .spacing(0.)
        .align(VAlign::Center)
        .grow(Dimension::Width)
        .padding(Insets::new(6., INSET, 6., INSET));
    column((line, body)).spacing(0.).grow(Dimension::Width)
}

pub fn symbol_label(kind: Icon, text: impl Piece) -> impl Piece {
    row((icon(kind, false), text))
        .spacing(16.)
        .align(VAlign::Center)
}
