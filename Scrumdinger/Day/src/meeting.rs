// The timer uses elapsed time rather than the number of UI callbacks. Backgrounding
// the app or a slow frame can't grant a speaker extra seconds.
use super::{Icon, Meeting, Scrum, editor, icon, res};
use day::prelude::*;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Schedule {
    total: u64,
    speakers: usize,
}

impl Schedule {
    fn speaker(self, elapsed: u64) -> usize {
        ((elapsed.min(self.total) * self.speakers as u64) / self.total) as usize
    }

    fn next(self, elapsed: u64) -> u64 {
        let next = (self.speaker(elapsed) + 1).min(self.speakers);
        (self.total * next as u64).div_ceil(self.speakers as u64)
    }
}

pub fn view(scrum: Scrum) -> impl Piece {
    let mut names = scrum.attendees;
    if names.is_empty() {
        names.push(res::str::first_speaker().format());
    }
    let schedule = Schedule {
        total: (scrum.minutes * 60.) as u64,
        speakers: names.len(),
    };
    let light = editor::uses_white_text(scrum.rgb);
    let accent = Color::hex(if light { 0xffffff } else { 0 });
    let theme = Color::hex(scrum.rgb);
    let anchor = Signal::new((Instant::now(), 0_u64));
    let elapsed = Signal::new(0_u64);
    let timer = day::task(async move {
        loop {
            day::sleep(200).await;
            let (start, offset) = anchor.get_untracked();
            let value = (offset + start.elapsed().as_secs()).min(schedule.total);
            elapsed.set_if_changed(value);
            if value == schedule.total {
                break;
            }
        }
    });
    Scope::current().on_cleanup(move || timer.abort());
    let current = Memo::new(move || schedule.speaker(elapsed.get()));
    let advance = move || {
        let value = schedule.next(elapsed.get_untracked());
        anchor.set((Instant::now(), value));
        elapsed.set(value);
    };
    let bar = canvas(move |draw, size| {
        let fraction = elapsed.get() as f64 / schedule.total as f64;
        let width = (size.width - 32.).max(0.);
        draw.fill(
            Shape::RoundedRect(Rect::new(0., 0., size.width, 20.), 10.),
            accent,
        );
        draw.fill(
            Shape::RoundedRect(Rect::new(16., 8., width, 4.), 2.),
            theme.with_alpha(0.3),
        );
        if fraction > 0. {
            draw.fill(
                Shape::RoundedRect(Rect::new(16., 8., width * fraction, 4.), 2.),
                theme,
            );
        }
    })
    .height(20.)
    .grow(Dimension::Width);
    let times = row((
        column((
            label(res::str::seconds_elapsed())
                .font(Font::Caption)
                .color(accent),
            row((
                icon(Icon::Elapsed, light),
                label(move || res::str::number(elapsed.get() as i64).format()).color(accent),
            )),
        ))
        .align(HAlign::Leading)
        .spacing(4.),
        spacer(),
        column((
            label(res::str::seconds_remaining())
                .font(Font::Caption)
                .color(accent),
            row((
                label(move || res::str::number((schedule.total - elapsed.get()) as i64).format())
                    .color(accent),
                icon(Icon::Remaining, light),
            )),
        ))
        .align(HAlign::Trailing)
        .spacing(4.),
    ))
    .grow(Dimension::Width);
    let ring = canvas(move |draw, size| {
        let diameter = (size.width.min(size.height) - 24.).max(0.);
        let rect = Rect::new(
            (size.width - diameter) / 2.,
            (size.height - diameter) / 2.,
            diameter,
            diameter,
        );
        draw.stroke(Shape::Ellipse(rect), accent, 24.);
        let angle = 360. / schedule.speakers as f64;
        for i in 0..current.get() {
            draw.stroke(
                Shape::Arc {
                    rect,
                    start: Angle::deg(-89. + i as f64 * angle),
                    sweep: Angle::deg((angle - 1.).max(0.)),
                },
                theme,
                12.,
            );
        }
    })
    .grow(Dimension::Both);
    let status = column((
        label(move || {
            names
                .get(current.get())
                .cloned()
                .unwrap_or_else(|| res::str::no_speakers().format())
        })
        .font(Font::Title)
        .color(accent),
        when(
            move || current.get() < schedule.speakers,
            move || label(res::str::is_speaking()).color(accent),
        ),
        icon(Icon::MicOff, light)
            .padding(Insets::new(16., 0., 0., 0.))
            .background(Color::CLEAR)
            .a11y(|a| a.label(res::str::without_transcription())),
    ))
    .spacing(4.);
    let footer = when(
        move || current.get() + 1 < schedule.speakers,
        move || {
            row((
                label(move || {
                    res::str::speaker_number(res::str::SpeakerNumber {
                        index: (current.get() + 1) as i64,
                        total: schedule.speakers as i64,
                    })
                    .format()
                })
                .color(accent),
                spacer(),
                button(res::str::next_speaker())
                    .content(icon(Icon::Forward, light).padding(Insets::new(13., 10., 13., 10.)))
                    .action(advance)
                    // Align the glyph with the trailing edge of the progress bar
                    // while keeping the full 44-point touch target.
                    .padding(Insets::new(-11., 0., -11., -10.)),
            ))
            .grow(Dimension::Width)
        },
    )
    .otherwise(move || {
        label(move || {
            if current.get() == schedule.speakers {
                res::str::no_speakers().format()
            } else {
                res::str::last_speaker().format()
            }
        })
        .color(accent)
    });
    column((
        bar,
        times,
        zstack((ring, status)).grow(Dimension::Both),
        footer,
    ))
    .spacing(8.)
    .grow(Dimension::Both)
    .padding(16.)
    .background(theme)
    .corner_radius(16.)
    .padding(16.)
    .background(SystemColor::Background)
}

pub fn history(entry: &Meeting) -> impl Piece + use<> {
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    let names = super::ios::attendee_list(&entry.attendees);
    #[cfg(not(all(feature = "uikit", target_os = "ios")))]
    let names = entry.attendees.join(", ");
    let page = scroll(
        column((
            divider().padding(Insets::new(0., 0., 21., 0.)),
            label(res::str::attendees()).font(Font::Headline),
            label(names),
        ))
        .align(HAlign::Leading)
        .grow(Dimension::Width)
        .padding(16.),
    )
    .always_bounce();
    page.background(SystemColor::Background)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_follow_speaker_boundaries_and_stop_at_the_end() {
        let clock = Schedule {
            total: 300,
            speakers: 7,
        };
        let mut elapsed = 0;
        for i in 0..7 {
            assert_eq!(clock.speaker(elapsed), i);
            elapsed = clock.next(elapsed);
            assert_eq!(clock.speaker(elapsed - 1), i);
        }
        assert_eq!(elapsed, 300);
        assert_eq!(clock.next(300), 300);
        assert_eq!(clock.speaker(999), 7);
    }
}
