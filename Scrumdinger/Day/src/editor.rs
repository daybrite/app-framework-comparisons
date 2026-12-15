use super::{Icon, Scrum, Scrums, icon, res};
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
        .map(|(rgb, name)| {
            button(name)
                .content(
                    row((
                        swatch(rgb, true).grow(Dimension::Width),
                        icon(Icon::Check, false)
                            .opacity(move || if theme.get() == rgb { 1. } else { 0. }),
                    ))
                    .spacing(Space::M)
                    .grow(Dimension::Width),
                )
                .selected(move || theme.get() == rgb)
                .action(move || {
                    theme.set(rgb);
                    path.set(vec![]);
                })
                .grow(Dimension::Width)
        })
        .collect::<Vec<_>>();
    scroll(section(colors).padding(Space::M)).always_bounce()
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
    row((
        slider(minutes)
            .range(5.0..=30.0)
            .step(1.0)
            .a11y(move |a| {
                a.label(res::str::length())
                    .value(res::str::minutes(minutes))
            })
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
            row((
                label(move || slot.get().1),
                spacer(),
                when(
                    move || revealed.get() == Some(index),
                    move || button(res::str::delete()).destructive().action(delete),
                ),
            ))
            .grow(Dimension::Width)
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
    let control = button(res::str::add_attendee())
        .icon(Symbol::Add)
        .icon_only()
        .plain()
        .enabled(move || !name.with(String::is_empty))
        .action(add);
    // The editor stays mounted while the keyed attendee group changes.
    let add_row = row((field(name, res::str::new_attendee()), control))
        .align(VAlign::Center)
        .grow(Dimension::Width);
    let theme_row = button(res::str::theme())
        .content(
            row((
                label(res::str::theme()),
                switch(move || theme.get(), |rgb| swatch(*rgb, true)).grow(Dimension::Width),
                icon(Icon::Disclosure, false),
            ))
            .spacing(Space::S)
            .align(VAlign::Center)
            .grow(Dimension::Width),
        )
        .action(move || path.set(vec![Themes]))
        .grow(Dimension::Width);
    let fields = form((
        section((
            field(title, res::str::title()),
            length_slider(minutes),
            theme_row,
        ))
        .title(res::str::meeting_info()),
        section((people, add_row)).title(res::str::attendees()),
    ));
    nav_stack(
        path,
        scroll(fields.padding(Space::M))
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
