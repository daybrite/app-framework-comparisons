use super::*;
use day::Ink;
use mail::{MAIL, Message};

pub(super) fn star(color: Ink) -> impl Piece {
    button(str::favorite())
        .content(
            ui::glyph(vectors::star_border, ui::outline(), 24.)
                .padding(12.)
                .background(color)
                .corner_radius(24.),
        )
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
            label((msg.name)())
                .font(Font::System(12.))
                .weight(FontWeight::Semibold)
                .letter_spacing(0.5 / 12.)
                .line_height(14. / 12.)
                .color(ink),
            label((msg.time)())
                .font(Font::System(12.))
                .weight(FontWeight::Semibold)
                .letter_spacing(0.5 / 12.)
                .line_height(14. / 12.)
                .color(ink),
        ))
        .spacing(0.)
        .align(HAlign::Leading)
        .padding(Insets::new(4., 0., 4., 0.))
        .grow(Dimension::Width),
        star(ui::high()),
    ))
    .spacing(12.)
    .align(VAlign::Top)
    .grow(Dimension::Width);
    column((
        head,
        label((msg.subject)())
            .font(Font::System(16.))
            .color(ink)
            .letter_spacing(0.15 / 16.)
            .line_height(19. / 16.)
            .padding(Insets::new(12., 0., 8., 0.))
            .grow(Dimension::Width),
        label((msg.body)())
            .font(Font::System(14.))
            .weight(FontWeight::Medium)
            .letter_spacing(0.25 / 14.)
            .line_height(19. / 14.)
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

fn collapsed_search(state: Inbox) -> impl Piece {
    row((
        ui::glyph(vectors::search, ui::muted(), 24.),
        label(move || {
            state.query.with(|query| {
                if query.is_empty() {
                    str::search_emails().format()
                } else {
                    query.clone()
                }
            })
        })
        .max_lines(1)
        .font(Font::System(16.))
        .color(ui::muted())
        .grow(Dimension::Width),
        ui::avatar(res::images::avatar_6, 32.),
    ))
    .spacing(6.)
    .align(VAlign::Center)
    .padding(Insets::new(12., 24., 12., 16.))
    .grow(Dimension::Width)
    .background(ui::high())
    .corner_radius(28.)
    .on_tap(move || state.searching.set(true))
    .a11y(|a| a.label(str::search_emails()).role(Role::Button))
}

fn search_row(state: Inbox, id: usize) -> impl Piece {
    let msg = MAIL[id];
    row((
        ui::avatar((msg.avatar)(), 32.),
        column((
            label((msg.subject)())
                .font(Font::System(16.))
                .color(ui::text()),
            label((msg.sender)())
                .font(Font::System(14.))
                .color(ui::muted()),
        ))
        .align(HAlign::Leading)
        .spacing(4.)
        .grow(Dimension::Width),
    ))
    .align(VAlign::Center)
    .spacing(16.)
    .padding(16.)
    .grow(Dimension::Width)
    .background(ui::surface())
    .on_tap(move || state.open(id))
    .a11y(move |a| {
        a.role(Role::Button)
            .label((msg.subject)())
            .value((msg.sender)())
    })
}

fn expanded_search(state: Inbox) -> impl Piece {
    let field = text_field(state.query)
        .plain()
        .placeholder(str::search_emails())
        .submit_label(SubmitLabel::Search)
        .on_submit(move || state.searching.set(false))
        .focused(Signal::new(true));
    let bar = row((
        button(str::back_button())
            .content(ui::glyph(vectors::arrow_back, ui::muted(), 24.).padding(8.))
            .action(move || state.close_search()),
        field.grow(Dimension::Width),
        ui::avatar(res::images::avatar_6, 32.),
    ))
    .align(VAlign::Center)
    .padding(Insets::new(0., 16., 0., 16.))
    .height(56.)
    .grow(Dimension::Width);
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
                .padding(16.)
                .grow(Dimension::Width)
                .any()
            } else {
                column(
                    ids.into_iter()
                        .map(|id| search_row(state, id))
                        .collect::<Vec<_>>(),
                )
                .spacing(4.)
                .padding(16.)
                .grow(Dimension::Width)
                .any()
            }
        },
    );
    column((bar, divider(), scroll(results).height(184.)))
        .spacing(0.)
        .grow(Dimension::Width)
        .background(ui::high())
        .corner_radius(28.)
        .shadow(Shadow::new(Color::hex(0).with_alpha(0.14), 6.).offset(0., 4.))
}

pub(super) fn page(state: Inbox) -> impl Piece {
    let messages = MAIL
        .into_iter()
        .enumerate()
        .map(|(i, msg)| card(state, i, msg).wrapper_id(day::id!(inbox_message, i as u64)))
        .collect::<Vec<_>>();
    let list = scroll(
        column(messages)
            .spacing(8.)
            .padding(Insets::new(4., 16., 24., 16.))
            .grow(Dimension::Width),
    )
    .scroll_state(state.scroll)
    .grow(Dimension::Both);
    column((spacer().height(80.), list))
        .spacing(0.)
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
        .overlay_aligned(
            Alignment::Top,
            switch(
                move || state.searching.get(),
                move |open| {
                    if *open {
                        expanded_search(state).any()
                    } else {
                        collapsed_search(state).any()
                    }
                },
            )
            .padding(16.)
            .grow(Dimension::Width),
        )
}
