//! The iOS-specific parts of the Scrumdinger comparison.
use day::prelude::*;
use day_toolkit_uikit::{uikit, with_native};
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIColor, UIImage, UIImageRenderingMode, UIImageSymbolConfiguration, UIImageSymbolWeight,
    UIImageView,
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
pub fn symbol(icon: super::Icon, light: bool) -> impl Piece {
    use super::Icon::*;
    let (name, size, weight) = match icon {
        AddAttendee { .. } => ("plus.circle.fill", 14., UIImageSymbolWeight::Regular),
        People => ("person.3", 12., UIImageSymbolWeight::Regular),
        Clock => ("clock", 12., UIImageSymbolWeight::Regular),
        Calendar => ("calendar", 20., UIImageSymbolWeight::Regular),
        Elapsed => (
            "hourglass.bottomhalf.fill",
            17.,
            UIImageSymbolWeight::Regular,
        ),
        Remaining => ("hourglass.tophalf.fill", 17., UIImageSymbolWeight::Regular),
        MicOff => ("mic.slash", 28., UIImageSymbolWeight::Regular),
        Forward => ("forward.fill", 17., UIImageSymbolWeight::Regular),
        Timer => ("timer", 22., UIImageSymbolWeight::Regular),
        Length => ("clock", 21., UIImageSymbolWeight::Regular),
        Palette => ("paintpalette", 23., UIImageSymbolWeight::Regular),
        Person => ("person", 20., UIImageSymbolWeight::Regular),
        History => (
            "calendar.badge.exclamationmark",
            20.,
            UIImageSymbolWeight::Regular,
        ),
        Check => ("checkmark", 17., UIImageSymbolWeight::Semibold),
        Disclosure => ("chevron.forward", 13., UIImageSymbolWeight::Semibold),
    };
    image(day::ImageSource::default())
        .decorative()
        .tweak(uikit(move |view, _, _| {
            let Some(iv) = view.downcast_ref::<UIImageView>() else {
                return;
            };
            let config =
                UIImageSymbolConfiguration::configurationWithPointSize_weight(size, weight);
            if let Some(glyph) = UIImage::systemImageNamed_withConfiguration(
                &NSString::from_str(name),
                Some(&config),
            ) {
                let color = if matches!(icon, Disclosure) {
                    UIColor::tertiaryLabelColor()
                } else if matches!(icon, AddAttendee { enabled: false }) {
                    UIColor::secondaryLabelColor()
                } else if !matches!(
                    icon,
                    Clock | People | Elapsed | Remaining | MicOff | Forward
                ) {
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
