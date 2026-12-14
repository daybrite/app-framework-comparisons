use super::*;
use day::datetime::{DayDate, date_picker};

#[derive(Clone, PartialEq)]
pub(super) struct Profile {
    name: String,
    notifications: bool,
    season: usize,
    date: DayDate,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            name: str::sample_username().format(),
            notifications: true,
            season: 3,
            date: DayDate::today_local(),
        }
    }
}
fn seasons() -> [(usize, LocalizedText); 4] {
    [
        (0, str::spring()),
        (1, str::summer()),
        (2, str::autumn()),
        (3, str::winter()),
    ]
}

// Keep the date a civil value even when the device crosses time zones.
fn long_date(date: DayDate) -> String {
    let seconds = date.to_epoch_days() as f64 * 86400.;
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    {
        use objc2_foundation::{NSDate, NSDateFormatter, NSDateFormatterStyle, NSTimeZone};
        let f = NSDateFormatter::new();
        f.setTimeZone(Some(&NSTimeZone::timeZoneForSecondsFromGMT(0)));
        f.setDateStyle(NSDateFormatterStyle::LongStyle);
        f.stringFromDate(&NSDate::dateWithTimeIntervalSince1970(seconds))
            .to_string()
    }
    #[cfg(not(all(feature = "uikit", target_os = "ios")))]
    {
        day::format_date(seconds, day::DateFields::YearMonthDay)
    }
}

fn summary(p: Profile) -> impl Piece {
    let photo = seasons()[p.season].1.format();
    let notices = if p.notifications {
        str::notifications_on()
    } else {
        str::notifications_off()
    };
    let badges = scroll(
        row((
            activity::badge(0, str::first_hike()),
            activity::badge(1, str::earth_day()),
            activity::badge(2, str::tenth_hike()),
        ))
        .spacing(8.),
    )
    .horizontal()
    .height(136.)
    .grow(Dimension::Width);
    scroll(
        column((
            label(p.name).font(Font::Title).bold(),
            label(notices),
            label(str::photo_summary(photo)),
            label(str::date_summary(long_date(p.date))),
            rule(0., 0.),
            label(str::badges())
                .font(Font::Headline)
                .weight(FontWeight::Semibold),
            badges,
            rule(0., 0.),
            label(str::hikes())
                .font(Font::Headline)
                .weight(FontWeight::Semibold),
            activity::recent(),
        ))
        .align(HAlign::Leading)
        .spacing(9.)
        .grow(Dimension::Width)
        .padding(16.),
    )
    .always_bounce()
    .grow(Dimension::Both)
}

#[derive(Clone, Copy)]
struct Draft {
    name: Signal<String>,
    notifications: Signal<bool>,
    season: Signal<usize>,
    date: Signal<DayDate>,
}
impl Draft {
    fn new(p: Profile) -> Self {
        Self {
            name: Signal::new(p.name),
            notifications: Signal::new(p.notifications),
            season: Signal::new(p.season),
            date: Signal::new(p.date),
        }
    }
    fn read(self) -> Profile {
        Profile {
            name: self.name.get_untracked(),
            notifications: self.notifications.get_untracked(),
            season: self.season.get_untracked(),
            date: self.date.get_untracked(),
        }
    }
}

pub(super) fn year_from(date: DayDate, offset: i32) -> DayDate {
    let y = date.year + offset;
    DayDate::new(y, date.month, date.day)
        .or_else(|| DayDate::new(y, 2, 28))
        .expect("valid adjacent year")
}
fn setting(title: LocalizedText, control: impl Piece, height: f64) -> impl Piece {
    row((label(title).grow(Dimension::Width), control))
        .spacing(8.)
        .align(VAlign::Center)
        .padding(Insets::new(0., 20., 0., 20.))
        .aligned(Alignment::Center)
        .height(height)
        .grow(Dimension::Width)
}
fn editor(d: Draft, view: &day::NativeRef) -> impl Piece {
    let name = text_field(d.name)
        .plain()
        .align(TextAlign::Trailing)
        .placeholder(str::username());
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    let name = name.tweak(day_toolkit_uikit::uikit(|v, _, _| {
        use objc2_ui_kit::{UIColor, UITextField};
        if let Some(field) = v.downcast_ref::<UITextField>() {
            field.setTextColor(Some(&UIColor::secondaryLabelColor()));
        }
    }));
    let date = switch(
        move || d.date.get(),
        move |&date| {
            date_picker(d.date)
                .min(year_from(date, -1))
                .max(year_from(date, 1))
                .compact()
        },
    );
    let form = column((
        row((label(str::username()), name.grow(Dimension::Width)))
            .spacing(8.)
            .align(VAlign::Center)
            .padding(Insets::new(0., 20., 0., 20.))
            .aligned(Alignment::Center)
            .height(51.)
            .grow(Dimension::Width),
        rule(20., 20.),
        setting(str::enable_notifications(), toggle(d.notifications), 51.),
        rule(20., 20.),
        setting(
            str::seasonal_photo(),
            picker(d.season, seasons()).menu(),
            51.,
        ),
        rule(20., 20.),
        setting(str::goal_date(), date, 64.),
    ))
    .spacing(0.)
    .grow(Dimension::Width)
    .background(SystemColor::ElevatedSurface)
    .corner_radius(26.)
    .padding(Insets::new(35., 8., 20., 8.))
    .grow(Dimension::Width);
    scroll(form)
        .always_bounce()
        .background(SystemColor::GroupedBackground)
        .native_ref(view)
        .grow(Dimension::Both)
}

fn end_editing(_view: &day::NativeRef) {
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    _view.with(|node| {
        day_toolkit_uikit::with_native(node, |view, _, _| {
            view.endEditing(true);
            if let Some(window) = view.window() {
                window.layoutIfNeeded();
            }
        })
    });
}

pub(super) fn sheet(app: App) -> impl Piece {
    cover(app.showing_profile, move |_| {
        let edit = Signal::new(false);
        switch(
            move || edit.get(),
            move |&editing| {
                let p = app.profile.get_untracked();
                let (buttons, content) = if editing {
                    let d = Draft::new(p);
                    let view = day::NativeRef::new();
                    let form = editor(d, &view);
                    let cancel_view = view.clone();
                    let top = row((
                        button(str::cancel()).plain().action(move || {
                            end_editing(&cancel_view);
                            edit.set(false);
                        }),
                        spacer(),
                        button(str::done()).plain().action(move || {
                            end_editing(&view);
                            app.profile.set(d.read());
                            edit.set(false);
                        }),
                    ))
                    .grow(Dimension::Width);
                    (top.any(), form.any())
                } else {
                    (
                        row((
                            spacer(),
                            button(str::edit()).plain().action(move || edit.set(true)),
                        ))
                        .grow(Dimension::Width)
                        .any(),
                        summary(p).any(),
                    )
                };
                column((buttons, content))
                    .spacing(14.)
                    .padding(Insets::new(11., 16., 16., 16.))
                    .grow(Dimension::Both)
                    .background(SystemColor::Background)
            },
        )
    })
    .sheet()
}
