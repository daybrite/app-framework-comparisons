use super::*;
use day_piece_map::{LngLat, MapView};

fn favorite(app: App, id: Id) -> impl Piece {
    let selected = move || app.favorites.with(|set| set.contains(&id));
    button(move || {
        if selected() {
            str::remove_favorite().format()
        } else {
            str::add_favorite().format()
        }
    })
    .icon(Symbol::Star)
    .icon_only()
    .plain()
    .icon_tint(move || {
        if selected() {
            Ink::from(Color::hex(0xffb300))
        } else {
            Ink::system(SystemColor::SecondaryText)
        }
    })
    .selected(selected)
    .action(move || app.favorites.update(|set| toggle_id(set, id)))
}

fn listing(browser: Browser, id: Id) -> impl Piece {
    let l = id.place();
    let app = browser.app;
    let star = switch(
        move || app.favorites.with(|s| s.contains(&id)),
        |on| on.then(|| glyph(Glyph::Favorite).frame(22., 22.)),
    );
    row((
        image(l.photo()).stretch().decorative().frame(50., 50.),
        label(l.name.as_str())
            .separator_anchor()
            .grow(Dimension::Width),
        star,
    ))
    .spacing(Space::S)
    .align(VAlign::Center)
    .grow(Dimension::Width)
}

pub(super) fn list(browser: Browser, wide: bool) -> impl Piece {
    let app = browser.app;
    let places = day::prelude::list(
        items(
            move || app.favorites.with(|set| filtered(app.only.get(), set)),
            |id: &Id| *id,
        ),
        move |slot: ItemSlot<Id, Id>| switch(move || slot.key(), move |&id| listing(browser, id)),
    )
    .header(move || labeled(str::favorites_only(), toggle(app.only)).padding(Space::M))
    .scroll_state(browser.position);
    if wide {
        places.on_select(move |id| browser.select(id))
    } else {
        places
            .inset_grouped()
            .on_navigate(move |id| browser.select(id))
    }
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
