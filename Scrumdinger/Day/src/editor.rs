use super::{Icon, Scrum, Scrums, icon, res, rows};
use day::prelude::*;

// ThemeKit's sRGB colors and accent choices from the Apple sample.
// See ../../SwiftUI/LICENSE/LICENSE.txt.
const SKY: u32 = 0x6e92ff;

pub(super) fn uses_white_text(rgb: u32) -> bool {
    matches!(rgb, 0x360071 | 0xa51377 | 0x001441 | 0x4a070b | 0x914bf2)
}

fn themes() -> [(u32, LocalizedText); 16] {
    [
        (0xee80d1, res::str::theme_bubblegum()),
        (0xfff196, res::str::theme_buttercup()),
        (0x360071, res::str::theme_indigo()),
        (0xcfceff, res::str::theme_lavender()),
        (0xa51377, res::str::theme_magenta()),
        (0x001441, res::str::theme_navy()),
        (0xff8b42, res::str::theme_orange()),
        (0x4a070b, res::str::theme_oxblood()),
        (0x8682ff, res::str::theme_periwinkle()),
        (0xff5e5e, res::str::theme_poppy()),
        (0x914bf2, res::str::theme_purple()),
        (0xcbeae5, res::str::theme_seafoam()),
        (SKY, res::str::theme_sky()),
        (0xc29b7e, res::str::theme_tan()),
        (0x228f9e, res::str::theme_teal()),
        (0xffdf4d, res::str::theme_yellow()),
    ]
}

pub(super) fn swatch(rgb: u32, fill: bool) -> impl Piece {
    let name = themes()
        .into_iter()
        .find(|(color, _)| *color == rgb)
        .map(|(_, name)| name)
        .unwrap_or_else(res::str::theme_sky);
    let text = label(name).color(Color::hex(if uses_white_text(rgb) { 0xffffff } else { 0 }));
    let tag = row((text,)).padding(4.);
    let tag = if fill {
        row((spacer(), tag, spacer()))
            .spacing(0.)
            .grow(Dimension::Width)
            .any()
    } else {
        tag.any()
    };
    tag.background(Color::hex(rgb)).corner_radius(4.)
}

#[derive(Clone, Copy, PartialEq)]
struct Themes;
impl Route for Themes {
    fn key(&self) -> String {
        "theme".into()
    }
    fn from_key(key: &str) -> Option<Self> {
        (key == "theme").then_some(Self)
    }
    fn title(&self) -> String {
        res::str::theme().format()
    }
}

fn palette(theme: Signal<u32>, path: Signal<Vec<Themes>>) -> impl Piece {
    let colors = themes()
        .into_iter()
        .enumerate()
        .map(|(i, (rgb, name))| {
            button(name)
                .content(rows::item(
                    row((
                        swatch(rgb, true).grow(Dimension::Width),
                        icon(Icon::Check, false)
                            .opacity(move || if theme.get() == rgb { 1. } else { 0. }),
                    ))
                    .spacing(21.)
                    .grow(Dimension::Width),
                    58.333,
                    (i > 0).then_some(20.),
                ))
                .selected(move || theme.get() == rgb)
                .action(move || {
                    theme.set(rgb);
                    path.set(vec![]);
                })
                .grow(Dimension::Width)
        })
        .collect::<Vec<_>>();
    scroll(
        rows::block(colors)
            .padding(Insets::new(35., 16., 24., 16.))
            .grow(Dimension::Width),
    )
    .always_bounce()
}

pub(super) fn sheet(scrums: Scrums, id: Option<usize>, open: Signal<bool>) -> impl Piece {
    let form_view = day::NativeRef::new();
    cover(open, move |_| {
        let draft = id.map(|id| scrums.read(id)).unwrap_or_else(|| Scrum {
            title: String::new(),
            minutes: 5.,
            attendees: vec![],
            rgb: SKY,
        });
        let view = form_view.clone();
        editor(draft, id.is_some(), form_view.clone(), move |result| {
            #[cfg(all(feature = "uikit", target_os = "ios"))]
            super::ios::end_editing(&view);
            #[cfg(not(all(feature = "uikit", target_os = "ios")))]
            let _ = &view;
            if let Some(scrum) = result {
                scrums.save(id, scrum);
            }
            open.set(false);
        })
    })
    .sheet()
}

fn field(value: Signal<String>, placeholder: LocalizedText) -> impl Piece {
    text_field(value)
        .plain()
        .placeholder(placeholder)
        .grow(Dimension::Width)
}

fn length_slider(minutes: Signal<f64>) -> impl Piece {
    // UISlider snaps to steps but doesn't paint the SwiftUI tick marks.
    let ticks = canvas(|draw, size| {
        for i in 0..=25 {
            let x = 12. + (size.width - 24.).max(0.) * f64::from(i) / 25.;
            draw.fill(
                Shape::Ellipse(Rect::new(x - 1.75, 21., 3.5, 3.5)),
                SystemColor::Separator,
            );
        }
    })
    .height(26.)
    .grow(Dimension::Width);
    row((
        zstack((
            ticks,
            slider(minutes)
                .range(5.0..=30.0)
                .step(1.0)
                .a11y(move |a| {
                    a.label(res::str::length())
                        .value(res::str::minutes(minutes))
                })
                .grow(Dimension::Width),
        ))
        .grow(Dimension::Width),
        label(res::str::minutes(minutes)),
    ))
    .spacing(8.)
    .align(VAlign::Center)
    .grow(Dimension::Width)
}

fn editor(
    draft: Scrum,
    existing: bool,
    view: day::NativeRef,
    finish: impl Fn(Option<Scrum>) + Clone + 'static,
) -> impl Piece {
    let title = Signal::new(draft.title.clone());
    let minutes = Signal::new(draft.minutes);
    let theme = Signal::new(draft.rgb);
    let attendees = Signal::new(draft.attendees);
    let name = Signal::new(String::new());
    let path = Signal::new(Vec::<Themes>::new());
    let revealed = Signal::new(None::<usize>);
    let people = each(
        items(
            move || attendees.get().into_iter().enumerate().collect::<Vec<_>>(),
            |(i, _)| *i,
        ),
        move |slot: ItemSlot<(usize, String), usize>| {
            let index = slot.key();
            let delete = move || {
                revealed.set(None);
                attendees.update(|names| {
                    names.remove(index);
                });
            };
            rows::item(
                row((
                    label(move || slot.get().1),
                    spacer(),
                    when(
                        move || revealed.get() == Some(index),
                        move || button(res::str::delete()).destructive().action(delete),
                    ),
                ))
                .grow(Dimension::Width),
                52.,
                (index > 0).then_some(20.),
            )
            .on_drag_along(DragAxis::Horizontal, move |drag| {
                if drag.phase == DragPhase::Ended {
                    revealed.set((drag.translation.x < -20.).then_some(index));
                }
            })
        },
    );
    let add = move || {
        let next = name.get_untracked();
        if !next.is_empty() {
            attendees.update(|names| names.push(next));
            name.set(String::new());
            revealed.set(None);
        }
    };
    let control = button(res::str::add_attendee());
    let can_add = move || !name.with(String::is_empty);
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    let control = control.content(switch(can_add, |&enabled| {
        icon(Icon::AddAttendee { enabled }, false).padding(Insets::new(8., 10., 8., 10.))
    }));
    #[cfg(not(all(feature = "uikit", target_os = "ios")))]
    let control = control.icon(Symbol::Add).icon_only().plain();
    let control = control.enabled(can_add).action(add);
    // Keep this field mounted when the first attendee is appended.
    let add_row = rows::item(
        row((
            field(name, res::str::new_attendee()),
            control
                .frame(44., 40.)
                .padding(Insets::new(0., 0., 0., -12.)),
        ))
        .align(VAlign::Center)
        .grow(Dimension::Width),
        52.,
        None,
    );
    let above_add = when(
        move || !attendees.with(Vec::is_empty),
        || rows::separator(20.),
    );
    let fields = column((
        rows::group(
            res::str::meeting_info(),
            (
                rows::item(field(title, res::str::title()), 52., None),
                rows::item(length_slider(minutes), 61., Some(20.)),
                button(res::str::theme())
                    .content(rows::item(
                        row((
                            label(res::str::theme()),
                            switch(move || theme.get(), |rgb| swatch(*rgb, true))
                                .grow(Dimension::Width),
                            icon(Icon::Disclosure, false),
                        ))
                        .spacing(8.)
                        .align(VAlign::Center)
                        .grow(Dimension::Width),
                        58.333,
                        Some(20.),
                    ))
                    .action(move || path.set(vec![Themes]))
                    .grow(Dimension::Width),
            ),
        ),
        rows::group(res::str::attendees(), (people, above_add, add_row)),
    ))
    .spacing(rows::SECTION_GAP)
    .grow(Dimension::Width);
    nav_stack(
        path,
        scroll(rows::inset(fields))
            .always_bounce()
            .native_ref(&view),
    )
    .title(draft.title)
    .title_mode(if existing {
        NavTitleMode::Large
    } else {
        NavTitleMode::Inline
    })
    .destination(move |_| palette(theme, path))
    .toolbar(move || {
        if !path.with(Vec::is_empty) {
            return Vec::new();
        }
        let cancel = finish.clone();
        let finish = finish.clone();
        vec![
            toolbar_button(day::id!(cancel_scrum), res::str::cancel())
                .placement(ToolbarPlacement::Navigation)
                .action(move || cancel(None)),
            toolbar_button(day::id!(save_scrum), res::str::done())
                .placement(ToolbarPlacement::Primary)
                .prominent()
                .action(move || {
                    finish(Some(Scrum {
                        title: title.get_untracked(),
                        minutes: minutes.get_untracked(),
                        attendees: attendees.get_untracked(),
                        rgb: theme.get_untracked(),
                    }))
                }),
        ]
    })
}
