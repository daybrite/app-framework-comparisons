use super::*;
use day_toolkit_uikit::uikit;
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIColor, UIImage, UIImageRenderingMode, UIImageSymbolConfiguration, UIImageSymbolWeight,
    UIImageView,
};

pub(super) fn glyph(kind: Glyph) -> impl Piece {
    image(day::ImageSource::default())
        .decorative()
        .tweak(uikit(move |v, _, _| {
            let Some(iv) = v.downcast_ref::<UIImageView>() else {
                return;
            };
            let (name, color, pt) = match kind {
                Glyph::Star => ("star", UIColor::systemGrayColor(), 17.),
                Glyph::Favorite => ("star.fill", UIColor::systemYellowColor(), 17.),
                Glyph::Next => ("chevron.forward", UIColor::tertiaryLabelColor(), 13.),
                Glyph::Expand => ("chevron.right.circle", UIColor::systemBlueColor(), 21.),
                Glyph::Collapse => ("chevron.down.circle", UIColor::systemBlueColor(), 31.),
            };
            let weight = if matches!(kind, Glyph::Next) {
                UIImageSymbolWeight::Semibold
            } else {
                UIImageSymbolWeight::Regular
            };
            let config = UIImageSymbolConfiguration::configurationWithPointSize_weight(pt, weight);
            if let Some(glyph) = UIImage::systemImageNamed_withConfiguration(
                &NSString::from_str(name),
                Some(&config),
            ) {
                iv.setImage(Some(&glyph.imageWithTintColor_renderingMode(
                    &color,
                    UIImageRenderingMode::AlwaysOriginal,
                )));
            }
        }))
}
