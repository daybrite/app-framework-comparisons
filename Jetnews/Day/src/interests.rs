use super::*;
type Name = fn() -> LocalizedText;
type Section = (Name, &'static [Name]);
const TOPICS: &[Section] = &[
    (
        str::language_android,
        &[str::android_0, str::android_1, str::android_2],
    ),
    (
        str::language_programming,
        &[
            str::programming_0,
            str::programming_1,
            str::programming_2,
            str::programming_3,
            str::programming_4,
        ],
    ),
    (
        str::language_technology,
        &[str::technology_0, str::technology_1],
    ),
];
const PEOPLE: &[Name] = &[
    str::person_0,
    str::person_1,
    str::person_2,
    str::person_3,
    str::person_4,
    str::person_5,
    str::person_6,
    str::person_7,
    str::person_8,
];
const PUBLICATIONS: &[Name] = &[
    str::journal_0,
    str::journal_1,
    str::journal_2,
    str::journal_3,
    str::journal_4,
    str::journal_5,
    str::journal_6,
    str::journal_7,
    str::journal_8,
];

fn tab(app: News, destination: Tab, text: Name, wide: bool) -> impl Piece {
    let active = move || app.tab.get() == destination;
    let item = txt(text(), Type::Section)
        .color(move || if active() { primary() } else { muted() })
        .align(TextAlign::Center)
        .padding(Space::S)
        .aligned(Alignment::Center)
        .min_height(48.)
        .overlay_aligned(
            Alignment::Bottom,
            rectangle()
                .fill(primary())
                .frame(24., 3.)
                .opacity(move || if active() { 1. } else { 0. }),
        )
        .background(Color::CLEAR)
        .on_tap(move || app.tab.set_if_changed(destination))
        .a11y(move |a| a.role(Role::Button).label(text()).selected(active));
    if wide {
        item.padding(Insets::symmetric(16., 0.))
            .grow(Dimension::Height)
            .any()
    } else {
        item.grow(Dimension::Both).any()
    }
}
fn option(app: News, choice: Interest, text: Name) -> impl Piece {
    let followed = move || app.selected.with(|s| s.contains(&choice));
    let badge = switch(followed, |selected| {
        let (asset, fg, bg) = if *selected {
            (v::check, on_primary(), primary())
        } else {
            (v::add, primary(), on_primary())
        };
        glyph(asset, fg, 20.)
            .padding(8.)
            .background(bg)
            .corner_radius(18.)
    });
    let picture = image(res::images::placeholder_1_1)
        .fill()
        .decorative()
        .frame(56., 56.)
        .corner_radius(4.);
    let item = row((
        picture,
        txt(text(), Type::Section).grow(Dimension::Width),
        badge,
    ))
    .spacing(16.)
    .grow(Dimension::Width)
    .background(Color::CLEAR)
    .on_tap(move || toggle(app.selected, choice))
    .a11y(move |a| a.role(Role::Button).label(text()).selected(followed));
    column((item, rule().padding(Insets::new(8., 72., 8., 0.))))
        .spacing(0.)
        .grow(Dimension::Width)
        .padding(Insets::symmetric(16., 0.))
}
fn group(app: News, items: &[Name], id: impl Fn(usize) -> Interest, two: bool) -> impl Piece {
    let mut rows = Vec::new();
    for (n, chunk) in items.chunks(if two { 2 } else { 1 }).enumerate() {
        if two {
            let first = option(app, id(n * 2), chunk[0]).grow(Dimension::Width);
            let second = match chunk.get(1) {
                Some(name) => option(app, id(n * 2 + 1), *name)
                    .grow(Dimension::Width)
                    .any(),
                None => spacer().grow(Dimension::Width).any(),
            };
            rows.push(
                row((first, second))
                    .spacing(4.)
                    .grow(Dimension::Width)
                    .max_width(904.)
                    .any(),
            );
        } else {
            rows.push(option(app, id(n), chunk[0]).any());
        }
    }
    column(rows)
        .spacing(0.)
        .align(HAlign::Leading)
        .grow(Dimension::Width)
}
fn list(app: News, tab: Tab, two: bool) -> impl Piece {
    let mut rows = Vec::new();
    match tab {
        Tab::Topics => {
            for (i, (title, items)) in TOPICS.iter().enumerate() {
                rows.push(txt(title(), Type::Section).padded().any());
                rows.push(group(app, items, |j| Interest::Topic(i, j), two).any());
            }
        }
        Tab::People => rows.push(
            group(app, PEOPLE, Interest::Person, two)
                .padding(Insets::new(16., 0., 0., 0.))
                .any(),
        ),
        Tab::Publications => rows.push(
            group(app, PUBLICATIONS, Interest::Publication, two)
                .padding(Insets::new(16., 0., 0., 0.))
                .any(),
        ),
    }
    scroll(
        column(rows)
            .spacing(0.)
            .align(HAlign::Leading)
            .grow(Dimension::Width),
    )
    .grow(Dimension::Both)
}
pub(super) fn page(app: News, size: WidthClass) -> impl Piece {
    let wide = size >= WidthClass::Expanded;
    let tabs = row((
        tab(app, Tab::Topics, str::interests_section_topics, wide),
        tab(app, Tab::People, str::interests_section_people, wide),
        tab(
            app,
            Tab::Publications,
            str::interests_section_publications,
            wide,
        ),
    ))
    .spacing(0.)
    .grow(Dimension::Width);
    column((
        navigation::bar(app, true),
        tabs,
        rule(),
        switch(
            move || app.tab.get(),
            move |selected| list(app, *selected, size >= WidthClass::Medium),
        )
        .grow(Dimension::Both),
    ))
    .align(HAlign::Leading)
    .spacing(0.)
    .grow(Dimension::Both)
    .background(surface_color())
}
