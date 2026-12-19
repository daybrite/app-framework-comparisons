use super::*;
use day::Ink;
use mail::{MAIL, Message};

pub(super) fn star(color: Ink) -> impl Piece {
    button(str::favorite())
        .image(vectors::star_border)
        .icon_only()
        .plain()
        .icon_tint(ui::outline())
        .background(color)
        .corner_radius(Corner::CAPSULE)
        .action(|| {})
}

fn card(state: Inbox, id: usize, msg: Message) -> impl Piece {
    let selected = move || state.selected.with(|set| set[id]);
    let opened = move || state.opened.get().unwrap_or(ThreadId(0)).0 == id;
    let choose = move || state.select(id);
    let photo = switch(selected, move |checked| {
        if *checked {
            ui::glyph(vectors::check, ui::on_primary(), 24.)
                .padding(8.)
                .background(ui::primary())
                .corner_radius(20.)
                .any()
        } else {
            ui::avatar((msg.avatar)(), 40.).any()
        }
    });
    let photo = button((msg.sender)())
        .content(photo)
        .selected(selected)
        .action(choose);
    let ink = move || {
        if selected() {
            ui::selected_text()
        } else if opened() {
            ui::opened_text()
        } else {
            ui::muted()
        }
    };
    let head = row((
        photo,
        column((
            label((msg.name)()).preset(&ui::CAPTION).color(ink),
            label((msg.time)()).preset(&ui::CAPTION).color(ink),
        ))
        .align(HAlign::Leading)
        .padding(Insets::symmetric(0., 4.))
        .grow(Dimension::Width),
        star(ui::high()),
    ))
    .spacing(12.)
    .align(VAlign::Top)
    .grow(Dimension::Width);
    column((
        head,
        label((msg.subject)())
            .preset(&ui::BODY)
            .color(ink)
            .padding(Insets::new(12., 0., 8., 0.))
            .grow(Dimension::Width),
        label((msg.body)())
            .preset(&ui::PREVIEW)
            .color(ink)
            .max_lines(2)
            .grow(Dimension::Width),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .padding(20.)
    .grow(Dimension::Width)
    .background(move || {
        if selected() {
            ui::selected()
        } else if opened() {
            ui::opened()
        } else {
            ui::card()
        }
    })
    .corner_radius(16.)
    .on_tap(move || state.open(id))
    .on_long_press(move |_| choose())
    .a11y(move |a| {
        a.role(Role::Button)
            .label((msg.subject)())
            .value((msg.sender)())
            .selected(selected)
    })
}

fn search_row(state: Inbox, id: usize) -> impl Piece {
    let msg = MAIL[id];
    row((
        ui::avatar((msg.avatar)(), 32.),
        column((
            label((msg.subject)()).preset(&ui::BODY).color(ui::text()),
            label((msg.sender)())
                .preset(&ui::PREVIEW)
                .color(ui::muted()),
        ))
        .align(HAlign::Leading)
        .spacing(4.)
        .grow(Dimension::Width),
    ))
    .spacing(16.)
    .padded()
    .grow(Dimension::Width)
    .background(ui::surface())
    .on_tap(move || state.open(id))
    .a11y(move |a| {
        a.role(Role::Button)
            .label((msg.subject)())
            .value((msg.sender)())
    })
}

fn search(state: Inbox) -> impl Piece {
    search_field(state.query)
        .placeholder(str::search_emails())
        .bar(state.searching)
        .back(str::back_button(), move || state.close_search())
        .on_submit(move |_| state.searching.set(false))
        .trailing(ui::avatar(res::images::avatar_6, 32.))
        .background(ui::high())
        .corner_radius(Corner::CAPSULE)
        .padding(Insets::new(16., 16., 0., 16.))
        .grow(Dimension::Width)
}

fn suggestions(state: Inbox) -> impl Piece {
    when(
        move || state.searching.get(),
        move || {
            let results = switch(
                move || state.query.get(),
                move |query| {
                    let ids = mail::search(query);
                    if ids.is_empty() {
                        label(if query.is_empty() {
                            str::no_search_history()
                        } else {
                            str::no_item_found()
                        })
                        .color(ui::text())
                        .padded()
                        .grow(Dimension::Width)
                        .any()
                    } else {
                        column(
                            ids.into_iter()
                                .map(|id| search_row(state, id))
                                .collect::<Vec<_>>(),
                        )
                        .spacing(4.)
                        .padded()
                        .grow(Dimension::Width)
                        .any()
                    }
                },
            );
            scroll(results)
                .max_height(184.)
                .grow(Dimension::Width)
                .background(ui::high())
                .corner_radius(16.)
                .padding(Insets::symmetric(16., 4.))
        },
    )
}

pub(super) fn page(state: Inbox) -> impl Piece {
    let messages = MAIL
        .into_iter()
        .enumerate()
        .map(|(i, msg)| card(state, i, msg).wrapper_id(day::id!(inbox_message, i as u64)))
        .collect::<Vec<_>>();
    let list = scroll(
        column(messages)
            .spacing(Space::S)
            .padding(Insets::new(4., 16., 24., 16.))
            .grow(Dimension::Width),
    )
    .scroll_state(state.scroll)
    .grow(Dimension::Both)
    .overlay(when(
        move || state.searching.get(),
        move || {
            spacer()
                .grow(Dimension::Both)
                .background(Color::CLEAR)
                .on_tap(move || state.searching.set(false))
        },
    ))
    .overlay_aligned(Alignment::Top, suggestions(state));
    column((search(state), list))
        .spacing(Space::S)
        .grow(Dimension::Both)
}
