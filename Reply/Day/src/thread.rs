use super::*;
use mail::MAIL;

fn heading(state: Inbox, id: usize, dual: bool) -> impl Piece {
    let back = (!dual).then(|| {
        ui::glyph(vectors::arrow_back, ui::text(), 16.)
            .padding(12.)
            .background(ui::surface())
            .corner_radius(20.)
            .on_tap(move || state.opened.set(None))
            .a11y(|a| a.label(str::back_button()).role(Role::Button))
    });
    row((
        back,
        column((
            label((MAIL[id].subject)())
                .font(Font::Headline)
                .weight(FontWeight::Semibold)
                .color(ui::muted())
                .max_lines(2),
            label(str::messages(mail::FIRST_THREAD.len() as i64))
                .preset(&ui::CAPTION)
                .color(ui::outline()),
        ))
        .align(if dual {
            HAlign::Leading
        } else {
            HAlign::Center
        })
        .spacing(4.)
        .grow(Dimension::Width),
        ui::glyph(vectors::more_vert, ui::muted(), 24.)
            .padding(8.)
            .background(Color::CLEAR)
            .a11y(|a| a.label(str::more_options_button()).role(Role::Button)),
    ))
    .padding(Insets::new(0., 16., 0., 8.))
    .min_height(64.)
    .grow(Dimension::Width)
}

fn reply(title: LocalizedText) -> impl Piece {
    row((spacer(), ui::action(title.clone(), ui::text()), spacer()))
        .spacing(0.)
        .padding(Insets::new(10., 12., 10., 12.))
        .grow(Dimension::Width)
        .background(ui::bright())
        .corner_radius(22.)
        .a11y(move |a| a.role(Role::Button).label(title))
        .grow(Dimension::Width)
}

fn message(id: usize) -> impl Piece {
    let msg = MAIL[id];
    let head = row((
        ui::avatar((msg.avatar)(), 40.),
        column((
            label((msg.name)()).preset(&ui::CAPTION).color(ui::text()),
            label(str::thread_time())
                .preset(&ui::CAPTION)
                .color(ui::outline()),
        ))
        .align(HAlign::Leading)
        .padding(Insets::symmetric(0., 4.))
        .grow(Dimension::Width),
        inbox::star(ui::container()),
    ))
    .align(VAlign::Top)
    .spacing(12.)
    .grow(Dimension::Width);
    column((
        head,
        label((msg.subject)())
            .preset(&ui::PREVIEW)
            .color(ui::outline())
            .padding(Insets::new(12., 0., 8., 0.)),
        label((msg.body)())
            .preset(&ui::BODY)
            .color(ui::muted())
            .grow(Dimension::Width),
        row((reply(str::reply()), reply(str::reply_all())))
            .spacing(12.)
            .padding(Insets::new(20., 0., 8., 0.))
            .grow(Dimension::Width),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .padding(20.)
    .grow(Dimension::Width)
    .background(ui::high())
    .corner_radius(16.)
}

pub(super) fn page(state: Inbox, id: usize, dual: bool) -> impl Piece {
    let rows = state
        .threads
        .with_untracked(|sets| sets[id])
        .map(message)
        .into_iter()
        .collect::<Vec<_>>();
    scroll(
        column((
            heading(state, id, dual),
            column(rows)
                .spacing(8.)
                .padding(Insets::new(4., 16., 24., 16.))
                .grow(Dimension::Width),
        ))
        .spacing(0.)
        .grow(Dimension::Width),
    )
    .grow(Dimension::Both)
    .background(ui::thread())
}
