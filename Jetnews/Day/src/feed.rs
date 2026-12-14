use super::*;

fn byline(story: &Story, author: bool) -> LocalizedText {
    str::home_post_min_read(str::HomePostMinRead {
        name: if author {
            story.author.clone()
        } else {
            story.date.clone()
        },
        minutes: story.minutes.clone(),
    })
}
pub(super) fn hero(post: Post) -> impl Piece {
    image(post.art())
        .resizable()
        .fill()
        .decorative()
        .height(180.)
        .grow(Dimension::Width)
        .corner_radius(8.)
}
fn top(app: News) -> impl Piece {
    let story = LEAD.article();
    column((
        txt(str::home_top_section_title(), Type::Section),
        hero(LEAD).padding(Insets::new(16., 0., 16., 0.)),
        heading(story.title.as_str(), Type::Title).grow(Dimension::Width),
        txt(story.author.as_str(), Type::Label).padding(Insets::new(8., 0., 4., 0.)),
        txt(byline(story, false), Type::Meta),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .padding(16.)
    .grow(Dimension::Width)
    .background(Color::CLEAR)
    .on_tap(move || app.opened.set(Some(LEAD)))
    .a11y(move |a| a.role(Role::Button).label(story.title.as_str()))
}
fn divider_line() -> impl Piece {
    rule().padding(Insets::new(0., 14., 0., 14.))
}
fn feedback() {
    day::task(async {
        alert(str::fewer_stories())
            .message(str::fewer_stories_content())
            .button(str::agree(), ())
            .present()
            .await;
    });
}
fn compact(app: News, post: Post, history: bool) -> impl Piece {
    let story = post.article();
    let pad = if history { 12. } else { 10. };
    let thumbnail = image(post.thumb())
        .fill()
        .decorative()
        .frame(40., 40.)
        .corner_radius(4.)
        .padding(16.);
    let titles = column((
        history.then(|| txt(str::home_post_based_on_history(), Type::Small)),
        heading(story.title.as_str(), Type::Section).grow(Dimension::Width),
        txt(byline(story, true), Type::Caption)
            .grow(Dimension::Width)
            .padding(Insets::new(if history { 4. } else { 0. }, 0., 0., 0.)),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .padding(Insets::new(pad, 0., pad, 0.))
    .grow(Dimension::Width);
    // Keep each accessory a sibling so hitting the bookmark never opens a post.
    let open = move || app.opened.set(Some(post));
    let thumbnail = thumbnail.background(Color::CLEAR).on_tap(open);
    let titles = titles
        .background(Color::CLEAR)
        .on_tap(open)
        .a11y(move |a| a.role(Role::Button).label(story.title.as_str()))
        .grow(Dimension::Width);
    let action = if history {
        icon(v::more_vert, muted(), str::cd_more_actions(), feedback).any()
    } else {
        bookmark(app, post)
            .frame(48., 48.)
            .padding(Insets::new(2., 6., 2., 6.))
            .any()
    };
    column((
        row((thumbnail, titles, action))
            .spacing(0.)
            .align(VAlign::Top)
            .grow(Dimension::Width),
        divider_line(),
    ))
    .spacing(0.)
    .grow(Dimension::Width)
}
fn tile(app: News, post: Post) -> impl Piece {
    let story = post.article();
    column((
        image(post.art()).fill().decorative().frame(280., 100.),
        column((
            heading(story.title.as_str(), Type::Subhead)
                .height(64.)
                .grow(Dimension::Width),
            txt(story.author.as_str(), Type::Caption).max_lines(1),
            txt(byline(story, false), Type::Meta),
        ))
        .spacing(0.)
        .align(HAlign::Leading)
        .padding(16.)
        .grow(Dimension::Width),
    ))
    .spacing(0.)
    .width(280.)
    .background(card())
    .corner_radius(4.)
    .on_tap(move || app.opened.set(Some(post)))
    .a11y(move |a| a.role(Role::Button).label(story.title.as_str()))
}
fn carousel(app: News) -> impl Piece {
    let cards = POPULAR
        .map(|post| tile(app, post))
        .into_iter()
        .collect::<Vec<_>>();
    column((
        txt(str::home_popular_section_title(), Type::Title).padding(16.),
        scroll(
            row(cards)
                .spacing(8.)
                .padding(Insets::new(0., 16., 0., 16.)),
        )
        .horizontal()
        .height(232.)
        .grow(Dimension::Width),
        spacer().height(16.),
        divider_line(),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .grow(Dimension::Width)
}
fn search(app: News) -> impl Piece {
    let focused = Signal::new(false);
    let field = text_field(app.query)
        .plain()
        .placeholder(str::home_search())
        .submit_label(SubmitLabel::Search)
        .on_submit(move || {
            app.query.set(String::new());
            focused.set(false);
            toast(str::no_query());
        })
        .focused(focused);
    row((glyph(v::search, muted(), 24.), field.grow(Dimension::Width)))
        .spacing(0.)
        .align(VAlign::Center)
        .padding(Insets::new(0., 12., 0., 0.))
        .height(56.)
        .grow(Dimension::Width)
        .surface(move || {
            let (color, size) = if focused.get() {
                (primary(), 2.)
            } else {
                (outline(), 1.)
            };
            Surface::new().border(color, size).corner_radius(4.)
        })
        .padding(Insets::new(0., 16., 0., 16.))
}
fn posts(app: News, wide: bool) -> impl Piece {
    let mut sections = Vec::new();
    if wide {
        sections.push(search(app).any());
    }
    sections.push(top(app).wrapper_id(day::id!(lead_story)).any());
    sections.push(divider_line().any());
    sections.extend(RECOMMENDED.into_iter().enumerate().map(|(index, post)| {
        compact(app, post, false)
            .wrapper_id(day::id!(recommended_story, index as u64))
            .any()
    }));
    if !wide {
        sections.push(carousel(app).any());
    }
    sections.extend(HISTORY.into_iter().enumerate().map(|(index, post)| {
        compact(app, post, true)
            .wrapper_id(day::id!(history_story, index as u64))
            .any()
    }));
    let feed = scroll(
        column(sections)
            .align(HAlign::Leading)
            .spacing(0.)
            .grow(Dimension::Width),
    )
    .scroll_state(app.feed_scroll);
    pull_to_refresh(app.refreshing, feed.grow(Dimension::Both))
        .on_refresh(move || app.refresh())
        .grow(Dimension::Both)
}
pub(super) fn page(app: News, wide: bool) -> impl Piece {
    column((
        (!wide).then(|| navigation::bar(app, false)),
        switch(
            move || app.ready.get(),
            move |ready| {
                if *ready {
                    posts(app, wide).any()
                } else {
                    spinner()
                        .frame(44., 44.)
                        .aligned(Alignment::Center)
                        .grow(Dimension::Both)
                        .any()
                }
            },
        )
        .grow(Dimension::Both),
    ))
    .spacing(0.)
    .grow(Dimension::Both)
    .overlay_aligned(
        Alignment::Bottom,
        when(
            move || app.failed.get(),
            move || {
                row((
                    txt(str::load_error(), Type::Caption)
                        .color(inverse(ink()))
                        .grow(Dimension::Width),
                    txt(str::retry(), Type::Label)
                        .color(inverse(primary()))
                        .padding(12.)
                        .on_tap(move || app.refresh())
                        .a11y(|a| a.role(Role::Button).label(str::retry())),
                ))
                .align(VAlign::Center)
                .height(48.)
                .padding(Insets::new(0., 16., 0., 8.))
                .background(inverse(surface_color()))
                .corner_radius(4.)
                .max_width(550.)
                .padding(Insets::new(0., 12., 28., 12.))
            },
        ),
    )
}
