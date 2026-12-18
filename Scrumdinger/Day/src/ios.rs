//! The iOS-specific parts of the Scrumdinger comparison.
use day::prelude::*;
use day_toolkit_uikit::{uikit, with_native};
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIColor, UIImage, UIImageRenderingMode, UIImageSymbolConfiguration, UIImageView,
};

// SwiftUI Text(date, style: .date) uses the long date in the device time zone.
pub fn meeting_date(seconds: u64) -> String {
    use objc2_foundation::{NSDate, NSDateFormatter, NSDateFormatterStyle};
    let date = NSDate::dateWithTimeIntervalSince1970(seconds as f64);
    NSDateFormatter::localizedStringFromDate_dateStyle_timeStyle(
        &date,
        NSDateFormatterStyle::LongStyle,
        NSDateFormatterStyle::NoStyle,
    )
    .to_string()
}

pub fn attendee_list(names: &[String]) -> String {
    use objc2_foundation::{NSArray, NSListFormatter};
    let strings = names
        .iter()
        .map(|name| NSString::from_str(name))
        .collect::<Vec<_>>();
    NSListFormatter::localizedStringByJoiningStrings(&NSArray::from_retained_slice(&strings))
        .to_string()
}

// Finish the keyboard layout before Day starts removing the cover. Otherwise
// dismissing with an active field can re-enter Day's layout during teardown.
pub fn end_editing(form: &day::NativeRef) {
    form.with(|node| {
        with_native(node, |view, _, _| {
            view.endEditing(true);
            if let Some(window) = view.window() {
                window.layoutIfNeeded();
            }
        })
    });
}

// These are system SF Symbols, resolved by UIKit at runtime.
pub(super) fn symbol(icon: super::Icon, light: bool) -> impl Piece {
    use super::Icon::*;
    use objc2_ui_kit::{
        UIFontTextStyleBody, UIFontTextStyleCaption1, UIFontTextStyleHeadline,
        UIFontTextStyleTitle1,
    };
    // UIKit gives the image view its intrinsic size from the current text style.
    // SAFETY: these are immutable UIKit constants available on all supported iOS versions.
    let (name, style) = unsafe {
        match icon {
            People => ("person.3", UIFontTextStyleCaption1),
            Clock => ("clock", UIFontTextStyleCaption1),
            Calendar => ("calendar", UIFontTextStyleBody),
            Elapsed => ("hourglass.bottomhalf.fill", UIFontTextStyleBody),
            Remaining => ("hourglass.tophalf.fill", UIFontTextStyleBody),
            MicOff => ("mic.slash", UIFontTextStyleTitle1),
            Timer => ("timer", UIFontTextStyleHeadline),
            Person => ("person", UIFontTextStyleBody),
            History => ("calendar.badge.exclamationmark", UIFontTextStyleBody),
            Check => ("checkmark", UIFontTextStyleHeadline),
            Disclosure => ("chevron.forward", UIFontTextStyleHeadline),
        }
    };
    image(day::ImageSource::default())
        .decorative()
        .tweak(uikit(move |view, _, _| {
            let Some(iv) = view.downcast_ref::<UIImageView>() else {
                return;
            };
            let config = UIImageSymbolConfiguration::configurationWithTextStyle(style);
            if let Some(glyph) = UIImage::systemImageNamed_withConfiguration(
                &NSString::from_str(name),
                Some(&config),
            ) {
                let color = if matches!(icon, Disclosure) {
                    UIColor::tertiaryLabelColor()
                } else if !matches!(icon, Clock | People | Elapsed | Remaining | MicOff) {
                    UIColor::systemBlueColor()
                } else {
                    UIColor::colorWithWhite_alpha(if light { 1. } else { 0. }, 1.)
                };
                iv.setImage(Some(&glyph.imageWithTintColor_renderingMode(
                    &color,
                    UIImageRenderingMode::AlwaysOriginal,
                )));
            }
        }))
}
