use super::*;

fn wordmark(tint: day::Ink) -> impl Piece {
    vector(v::jetnews_wordmark)
        .frame(80., 24.)
        .tint(tint)
        .a11y(|a| a.label(str::app_name()))
}
pub(super) fn bar(app: News, interests: bool) -> impl Piece {
    let wide = day::size_class().unwrap_or_default().width >= WidthClass::Expanded;
    let title = if interests {
        txt(str::interests_title(), Type::Title)
            .color(primary())
            .any()
    } else {
        wordmark(primary()).any()
    };
    let menu = if wide {
        spacer().width(48.).any()
    } else {
        icon(
            v::jetnews_logo,
            muted(),
            str::cd_open_navigation_drawer(),
            move || app.drawer.set(true),
        )
        .any()
    };
    row((
        menu,
        spacer(),
        title,
        spacer(),
        icon(v::search, muted(), str::cd_search(), || {
            toast(str::no_search())
        }),
    ))
    .spacing(0.)
    .padding(Insets::new(8., 4., 8., 4.))
    .align(VAlign::Center)
    .height(64.)
    .grow(Dimension::Width)
    .on_drag_along(DragAxis::Horizontal, move |d: Drag| {
        if !wide && d.phase == DragPhase::Ended && d.translation.x > 48. {
            app.drawer.set(true);
        }
    })
}
fn destination(app: News, interests: bool, rail: bool) -> impl Piece {
    let (asset, title) = if interests {
        (v::list_alt, str::interests_title())
    } else {
        (v::home, str::home_title())
    };
    let active = move || app.interests.get() == interests;
    let color = move || {
        if active() {
            selected()
        } else {
            Color::CLEAR.into()
        }
    };
    let name = title.clone();
    let image = vector(asset)
        .tint(move || if active() { selected_ink() } else { muted() })
        .decorative()
        .frame(24., 24.);
    let item = if rail {
        column((
            image
                .padding(Insets::new(4., 16., 4., 16.))
                .background(color)
                .corner_radius(16.),
            when(active, move || txt(name.clone(), Type::Small)),
        ))
        .spacing(4.)
        .align(HAlign::Center)
        .height(60.)
        .any()
    } else {
        row((image, txt(name, Type::Label).color(muted()), spacer()))
            .spacing(12.)
            .align(VAlign::Center)
            .height(56.)
            .padding(Insets::new(0., 16., 0., 16.))
            .grow(Dimension::Width)
            .background(color)
            .corner_radius(28.)
            .padding(Insets::new(0., 12., 0., 12.))
            .any()
    };
    item.background(Color::CLEAR)
        .on_tap(move || app.navigate(interests))
        .a11y(move |a| a.role(Role::Button).label(title.clone()).selected(active))
}
fn rail(app: News) -> impl Piece {
    column((
        glyph(v::jetnews_logo, primary(), 24.).padding(12.),
        spacer(),
        destination(app, false, true),
        destination(app, true, true),
        spacer(),
    ))
    .align(HAlign::Center)
    .spacing(0.)
    .width(80.)
    .grow(Dimension::Height)
}
fn drawer(app: News) -> impl Piece {
    let brand = row((glyph(v::jetnews_logo, primary(), 24.), wordmark(ink())))
        .align(VAlign::Center)
        .spacing(8.)
        .padding(Insets::new(24., 28., 24., 28.));
    let list = column((
        brand,
        destination(app, false, false),
        destination(app, true, false),
        spacer(),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .grow(Dimension::Both)
    .max_width(360.)
    .background(panel());
    let dismiss = rectangle()
        .fill(Color::hex(0).with_alpha(0.32))
        .grow(Dimension::Both)
        .on_tap(move || app.drawer.set(false))
        .a11y(|a| a.role(Role::Button).label(str::close_drawer()));
    dismiss
        .overlay_aligned(
            Alignment::Leading,
            list.on_tap(|| {}).padding(Insets::new(0., 0., 0., 48.)),
        )
        .on_drag_along(DragAxis::Horizontal, move |d: Drag| {
            if d.phase == DragPhase::Ended && d.translation.x < -48. {
                app.drawer.set(false);
            }
        })
}
fn home(app: News, wide: bool) -> impl Piece {
    list_detail(
        app.opened,
        move |mode| feed::page(app, mode == DetailLayout::Split),
        move |post, mode| reader::page(app, *post, mode == DetailLayout::Split),
    )
    .split_when(move || wide)
    .list_width(334.)
    .empty(|| {
        txt(str::home_detail_placeholder(), Type::Label)
            .aligned(Alignment::Center)
            .grow(Dimension::Both)
    })
    .page_style(|_| PageStyle::new().content_only())
}
pub(super) fn page(app: News, size: WidthClass) -> impl Piece {
    let wide = size >= WidthClass::Expanded;
    let body = switch(
        move || app.interests.get(),
        move |&interests| {
            if interests {
                interests::page(app, size).any()
            } else {
                home(app, wide).any()
            }
        },
    )
    .grow(Dimension::Both);
    if wide {
        row((rail(app), body))
            .spacing(0.)
            .grow(Dimension::Both)
            .any()
    } else {
        body.overlay(when(move || app.drawer.get(), move || drawer(app)))
            .any()
    }
}
