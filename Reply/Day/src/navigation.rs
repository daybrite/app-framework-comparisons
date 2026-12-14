use super::*;
const TABS: [Tab; 4] = [Tab::Inbox, Tab::Articles, Tab::Direct, Tab::Groups];

// Reply uses icon-only destinations with the entire pill as the active indicator.
fn destination(state: Inbox, tab: Tab, layout: Navigation) -> impl Piece {
    let selected = move || state.tab.get() == tab;
    let pill = row((
        ui::glyph(tab.icon(), ui::muted(), 24.),
        (layout == Navigation::Drawer).then(|| ui::action(tab.title(), ui::text())),
    ))
    .align(VAlign::Center)
    .spacing(12.);
    let content = if layout == Navigation::Drawer {
        pill.padding(Insets::new(16., 24., 16., 24.))
            .grow(Dimension::Width)
            .any()
    } else {
        let vertical = if layout == Navigation::Rail { 16. } else { 4. };
        pill.padding(Insets::new(vertical, 16., vertical, 16.))
            .any()
    };
    let item = content
        .background(move || {
            if selected() {
                ui::opened()
            } else {
                Color::CLEAR.into()
            }
        })
        .corner_radius(28.);
    let target = if layout == Navigation::Bar {
        row((spacer(), item, spacer()))
            .spacing(0.)
            .align(VAlign::Center)
            .grow(Dimension::Width)
            .padding(Insets::new(24., 0., 24., 0.))
            .any()
    } else {
        item.any()
    };
    let destination = target
        .background(Color::CLEAR)
        .on_tap(move || state.navigate(tab))
        .a11y(move |a| a.label(tab.title()).role(Role::Button).selected(selected));
    if layout == Navigation::Bar {
        destination.grow(Dimension::Width).any()
    } else {
        destination.any()
    }
}

fn sidebar(state: Inbox, mode: Navigation, modal: bool) -> impl Piece {
    let drawer = mode == Navigation::Drawer;
    let heading = if drawer {
        row((
            label(move || str::app_title().format().to_uppercase())
                .color(ui::primary())
                .font(Font::System(16.))
                .weight(FontWeight::Medium),
            spacer(),
            modal.then(|| {
                ui::glyph(vectors::menu_open, ui::muted(), 24.)
                    .background(Color::CLEAR)
                    .on_tap(move || state.drawer.set(false))
                    .a11y(|a| a.role(Role::Button).label(str::close_drawer()))
            }),
        ))
        .padding(16.)
        .grow(Dimension::Width)
        .any()
    } else {
        ui::glyph(vectors::menu, ui::muted(), 24.)
            .padding(12.)
            .background(Color::CLEAR)
            .on_tap(move || state.drawer.set(true))
            .a11y(|a| a.role(Role::Button).label(str::navigation_drawer()))
            .any()
    };
    let action = if drawer {
        row((
            ui::glyph(vectors::edit, ui::fab_text(), 24.),
            spacer(),
            ui::action(str::compose(), ui::fab_text()),
            spacer(),
        ))
        .align(VAlign::Center)
        .padding(16.)
        .grow(Dimension::Width)
        .background(ui::fab())
        .corner_radius(24.)
        .a11y(|a| a.role(Role::Button).label(str::compose()))
        .any()
    } else {
        compose(false).any()
    };
    let links = column(
        TABS.map(|tab| destination(state, tab, mode))
            .into_iter()
            .collect::<Vec<_>>(),
    )
    .spacing(if drawer { 0. } else { 4. });
    // Center the destinations in the entire sidebar, leaving space for the header
    // if the window is too short for the groups to fit separately.
    column((
        column((heading, action)).spacing(12.),
        spacer(),
        links,
        spacer(),
        spacer().height(if drawer { 124. } else { 116. }),
    ))
    .spacing(0.)
    .padding(if drawer { 16. } else { 12. })
    .width(if drawer { 300. } else { 80. })
    .grow(Dimension::Height)
    .background(ui::high())
}

fn compose(extended: bool) -> impl Piece {
    // This is an inert action in Google's reference too.
    row((
        ui::glyph(vectors::edit, ui::fab_text(), 24.),
        extended.then(|| ui::action(str::compose(), ui::fab_text())),
    ))
    .align(VAlign::Center)
    .spacing(12.)
    .padding(Insets::new(16., 16., 16., if extended { 20. } else { 16. }))
    .background(ui::fab())
    .corner_radius(16.)
    .shadow(Shadow::new(Color::hex(0).with_alpha(0.19), 6.).offset(0., 4.))
    .on_tap(|| {})
    .a11y(|a| a.role(Role::Button).label(str::compose()))
}

fn content(state: Inbox, layout: Layout) -> impl Piece {
    switch(
        move || state.tab.get() == Tab::Inbox,
        move |inbox| {
            if !inbox {
                return column((
                    spacer(),
                    label(str::empty_screen_title())
                        .font(Font::System(22.))
                        .color(ui::primary()),
                    label(str::empty_screen_subtitle())
                        .font(Font::System(12.))
                        .color(ui::outline())
                        .align(TextAlign::Center),
                    spacer(),
                ))
                .padding(16.)
                .grow(Dimension::Both)
                .any();
            }
            let screen = list_detail(
                state.opened,
                move |_| inbox::page(state),
                move |id, mode| thread::page(state, id.0, mode == DetailLayout::Split),
            )
            .empty(move || thread::page(state, 0, true))
            .split_when(move || layout.dual)
            .spacing(16.)
            .page_style(|_| PageStyle::new().content_only())
            .grow(Dimension::Both);
            if !layout.dual && layout.nav == Navigation::Bar {
                screen
                    .overlay_aligned(
                        Alignment::BottomTrailing,
                        when(
                            move || !state.searching.get() && state.opened.get().is_none(),
                            move || {
                                switch(
                                    move || state.scroll.at_start() || state.scroll.backward(),
                                    |extended| compose(*extended),
                                )
                                .padding(16.)
                            },
                        ),
                    )
                    .any()
            } else {
                screen.any()
            }
        },
    )
    .grow(Dimension::Both)
}

pub(super) fn page(state: Inbox, layout: Layout) -> impl Piece {
    let main = content(state, layout);
    match layout.nav {
        Navigation::Bar => column((
            main,
            row(TABS
                .map(|tab| destination(state, tab, Navigation::Bar))
                .into_iter()
                .collect::<Vec<_>>())
            .spacing(0.)
            .align(VAlign::Center)
            .grow(Dimension::Width)
            .height(80.)
            .background(ui::container()),
        ))
        .spacing(0.)
        .grow(Dimension::Both)
        .any(),
        Navigation::Rail => row((sidebar(state, Navigation::Rail, false), main))
            .spacing(0.)
            .grow(Dimension::Both)
            .overlay(when(
                move || state.drawer.get(),
                move || {
                    row((
                        sidebar(state, Navigation::Drawer, true),
                        spacer()
                            .grow(Dimension::Both)
                            .background(Color::hex(0).with_alpha(0.32))
                            .on_tap(move || state.drawer.set(false)),
                    ))
                    .spacing(0.)
                    .grow(Dimension::Both)
                },
            ))
            .any(),
        Navigation::Drawer => row((sidebar(state, Navigation::Drawer, false), main))
            .spacing(0.)
            .grow(Dimension::Both)
            .any(),
    }
}
