use super::{Icon, icon};
use day::prelude::*;

pub fn symbol_label(kind: Icon, text: impl Piece) -> impl Piece {
    row((icon(kind, false), text))
        .spacing(Space::M)
        .align(VAlign::Center)
}
