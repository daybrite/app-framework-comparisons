use super::*;
use day_piece_map::{LngLat, MapView};

fn favorite(app: App, id: Id) -> impl Piece {
    switch(
        move || app.favorites.with(|f| f.contains(&id)),
        move |&on| {
            button(if on {
                str::remove_favorite()
            } else {
                str::add_favorite()
            })
            .content(
                glyph(if on { Glyph::Favorite } else { Glyph::Star })
                    .frame(22., 22.)
                    .padding(Insets::new(9., 7., 9., 10.)),
            )
            .selected(on)
            .action(move || app.favorites.update(|set| toggle_id(set, id)))
        },
    )
}
fn listing(browser: Browser, id: Id, wide: bool) -> impl Piece {
    let l = id.place();
    let app = browser.app;
    let star = switch(
        move || app.favorites.with(|s| s.contains(&id)),
        |on| on.then(|| glyph(Glyph::Favorite).frame(22., 22.)),
    );
    button(l.name.as_str())
        .content(
            row((
                image(l.photo()).stretch().decorative().frame(50., 50.),
                label(l.name.as_str()).grow(Dimension::Width),
                star,
                (!wide).then(|| glyph(Glyph::Next).frame(13., 16.)),
            ))
            .spacing(9.)
            .align(VAlign::Center)
            .padding(if wide {
                Insets::new(7., 16., 7., 16.)
            } else {
                Insets::new(14.75, 20., 14.75, 20.)
            })
            .grow(Dimension::Width),
        )
        .action(move || browser.select(id))
        .grow(Dimension::Width)
}
pub(super) fn list(browser: Browser, wide: bool) -> impl Piece {
    let app = browser.app;
    let entries = each(
        items(
            move || app.favorites.with(|set| filtered(app.only.get(), set)),
            |id: &Id| *id,
        ),
        move |slot: ItemSlot<Id, Id>| {
            column((
                listing(browser, slot.key(), wide),
                (!wide).then(|| rule(78., 20.)),
            ))
            .grow(Dimension::Width)
            .spacing(0.)
        },
    );
    let filter = row((
        label(str::favorites_only()).grow(Dimension::Width),
        toggle(app.only),
    ))
    .align(VAlign::Center)
    .padding(Insets::new(12., 20., 12., 18.))
    .grow(Dimension::Width);
    if wide {
        return scroll(
            column((filter, entries))
                .spacing(0.)
                .padding(Insets::new(0., 16., 16., 16.))
                .grow(Dimension::Width),
        )
        .always_bounce()
        .scroll_state(browser.position)
        .any();
    }
    let group = column((filter, rule(20., 20.), entries))
        .spacing(0.)
        .grow(Dimension::Width)
        .background(SystemColor::ElevatedSurface)
        .corner_radius(26.)
        .padding(Insets::new(0., 16., 20., 16.))
        .grow(Dimension::Width);
    scroll(group)
        .always_bounce()
        .scroll_state(browser.position)
        .any()
}
fn header(l: &'static Landmark) -> impl Piece {
    let c = &l.coordinates;
    // Match the reference's 0.2° latitude span on a 300-point map.
    let zoom = (300.0f64 * 360. * c.latitude.to_radians().cos() / (512. * 0.2)).log2();
    let view = MapView::new(LngLat::new(c.longitude, c.latitude), zoom);
    #[cfg(target_os = "android")]
    let map = day_piece_map_google::map(view).overlay_aligned(
        Alignment::Top,
        when(
            move || matches!(view.status.get(), day_piece_map::MapStatus::Failed(_)),
            move || {
                link(
                    str::open_google_maps(),
                    format!(
                        "https://www.google.com/maps/search/?api=1&query={},{}",
                        c.latitude, c.longitude
                    ),
                )
                .padding(Insets::new(68., 0., 0., 0.))
            },
        ),
    );
    #[cfg(not(target_os = "android"))]
    let map = day_piece_map_apple::map(view);
    let map = map.height(300.).grow(Dimension::Width);
    // The photo clips inside its own circle. A second surface casts the
    // shadow outside the white ring without clipping it.
    let photo = image(l.photo())
        .decorative()
        .frame(246., 246.)
        .corner_radius(123.)
        .padding(4.)
        .surface(
            Surface::new()
                .fill(Color::WHITE)
                .corner_radius(127.)
                .shadow(Shadow::new(Color::rgba(0., 0., 0., 0.35), 14.)),
        );
    column((map, spacer().height(130.)))
        .spacing(0.)
        .grow(Dimension::Width)
        .overlay_aligned(Alignment::Bottom, photo)
}
pub(super) fn detail(app: App, id: Id) -> impl Piece {
    let l = id.place();
    let title = row((label(l.name.as_str()).font(Font::Title), favorite(app, id)))
        .spacing(0.)
        .align(VAlign::Center);
    let meta = row((
        label(l.park.as_str())
            .font(Font::Subheadline)
            .color(SystemColor::SecondaryText)
            .grow(Dimension::Width),
        label(l.state.as_str())
            .font(Font::Subheadline)
            .color(SystemColor::SecondaryText),
    ))
    .spacing(8.);
    let line = rule(0., 0.).padding(Insets::new(9., 0., 8., 0.));
    let body = column((
        title,
        meta,
        line,
        label(str::about(l.name.as_str())).font(Font::Title2),
        label(l.description.as_str())
            .grow(Dimension::Width)
            .padding(Insets::new(2., 0., 0., 0.)),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .padding(Insets::new(18., 16., 28., 16.))
    .grow(Dimension::Width);
    scroll(column((header(l), body)).spacing(0.).grow(Dimension::Width)).always_bounce()
}
