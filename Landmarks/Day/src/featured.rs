use super::*;

fn panel(place: &'static Landmark) -> impl Piece {
    let caption = column((
        label(place.name.as_str())
            .font(Font::Title)
            .bold()
            .color(Color::WHITE),
        label(place.park.as_str()).color(Color::WHITE),
    ))
    .align(HAlign::Leading)
    .spacing(4.)
    .padding(16.);
    let shade = LinearGradient::new(
        UnitPoint::CENTER,
        UnitPoint::BOTTOM,
        [(0., Color::CLEAR), (1., Color::rgba(0., 0., 0., 0.6))],
    );
    image(place.banner())
        .stretch()
        .aspect_ratio(1.5)
        .decorative()
        .grow(Dimension::Both)
        .overlay(
            spacer()
                .grow(Dimension::Both)
                .surface(Surface::new().fill(shade)),
        )
        .overlay_aligned(Alignment::BottomLeading, caption)
}

// Keep a page on each side of the current one, just as Apple's
// UIPageViewController data source wraps at either end.
pub(super) fn order(index: usize, count: usize) -> Vec<usize> {
    let start = (index + count - 1) % count;
    (0..count).map(|n| (start + n) % count).collect()
}
fn carousel() -> impl Piece {
    let pages = landmarks()
        .iter()
        .filter(|l| l.is_featured)
        .map(|l| panel(l).any())
        .collect::<Vec<_>>();
    let count = pages.len();
    let state = Signal::new(PagerState {
        selected: 0,
        order: order(0, count),
        epoch: 1,
    });
    let busy = Signal::new(false);
    let show = move |index: usize| {
        state.update(|p| {
            p.selected = index;
            p.order = order(index, count);
            p.epoch += 1;
        })
    };
    let dots = (0..count)
        .map(move |index| {
            switch(
                move || state.with(|p| p.selected == index),
                move |active| {
                    spacer()
                        .frame(7., 7.)
                        .background(Color::rgba(1., 1., 1., if *active { 1. } else { 0.4 }))
                        .corner_radius(3.5)
                },
            )
            .padding(Insets::new(10., 5.5, 10., 5.5))
            .background(Color::CLEAR)
            .on_tap(move || {
                if !busy.get_untracked() {
                    show(index)
                }
            })
            .a11y(move |a| {
                a.role(Role::Button).label(str::page(str::Page {
                    index: (index + 1) as i64,
                    count: count as i64,
                }))
            })
        })
        .collect::<Vec<_>>();
    pager(state, busy, pages, show)
        .grow(Dimension::Width)
        .aspect_ratio(1.5)
        .overlay_aligned(
            Alignment::BottomTrailing,
            row(dots).spacing(0.).padding(Insets::new(0., 0., 0., 16.)),
        )
}
fn category(browser: Browser, category: Category) -> impl Piece {
    let tiles = landmarks()
        .iter()
        .filter(|l| l.category == category)
        .map(move |place| {
            button(place.name.as_str())
                .content(
                    column((
                        image(place.photo())
                            .stretch()
                            .decorative()
                            .frame(155., 155.)
                            .corner_radius(5.),
                        label(place.name.as_str())
                            .font(Font::Caption)
                            .color(SystemColor::Accent),
                    ))
                    .align(HAlign::Leading)
                    .spacing(4.)
                    .padding(Insets::new(0., 15., 0., 0.)),
                )
                .action(move || browser.select(place.id))
        })
        .collect::<Vec<_>>();
    column((
        label(category.title())
            .font(Font::Headline)
            .weight(FontWeight::Semibold)
            .padding(Insets::new(5., 15., 0., 0.)),
        scroll(
            row(tiles)
                .align(VAlign::Top)
                .spacing(0.)
                .padding(Insets::new(7., 0., 0., 0.)),
        )
        .horizontal()
        .height(185.)
        .padding(Insets::new(8.5, 0., 0.5, 0.))
        .grow(Dimension::Width),
        rule(16., 16.),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .grow(Dimension::Width)
}
pub(super) fn gallery(browser: Browser, wide: bool) -> impl Piece {
    let app = browser.app;
    scroll(
        column((
            carousel(),
            category(browser, Category::Lakes),
            category(browser, Category::Mountains),
            category(browser, Category::Rivers),
            profile::sheet(app),
        ))
        .spacing(0.)
        .grow(Dimension::Width)
        .padding(if wide {
            Insets::new(0., 16., 16., 16.)
        } else {
            Insets::ZERO
        }),
    )
    .always_bounce()
    .scroll_state(browser.position)
}
pub(super) fn home(browser: Browser, wide: bool) -> impl Piece {
    let app = browser.app;
    let page = gallery(browser, wide);
    page.toolbar(
        toolbar_button(day::id!(profile), str::profile())
            .image(res::vectors::profile)
            .placement(ToolbarPlacement::Primary)
            .action(move || app.showing_profile.set(true)),
    )
}
