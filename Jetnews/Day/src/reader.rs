use super::*;

fn inline(p: &Paragraph, role: Type) -> TextBuilder {
    let mut result = TextBuilder::new().base(font(role));
    let mut cursor = 0;
    for span in &p.marks {
        if span.start < cursor || span.start >= span.end {
            continue;
        }
        let Some(part) = p.text.get(span.start..span.end) else {
            continue;
        };
        result = result.text(&p.text[cursor..span.start]);
        result = match span.kind {
            Style::Bold => result.strong(part),
            Style::Italic => result.emphasis(part),
            Style::Code => result.code(part),
            Style::Link if !span.url.is_empty() => result.link(part, &span.url),
            Style::Link => result.underline(part),
        };
        cursor = span.end;
    }
    result.text(&p.text[cursor..])
}

fn paragraph(p: &'static Paragraph) -> impl Piece {
    let role = match p.kind {
        Kind::Title => Type::Headline,
        Kind::Header => Type::Header,
        Kind::Subhead => Type::Subhead,
        Kind::Text => Type::Paragraph,
        Kind::Caption => Type::Small,
        Kind::CodeBlock => Type::Code,
        Kind::Quote | Kind::Bullet => Type::Body,
    };
    let body = txt(p.text.as_str(), role).runs_from(inline(p, role));
    let block = match p.kind {
        Kind::CodeBlock => body
            .monospace()
            .grow(Dimension::Width)
            .padding(16.)
            .background(card())
            .corner_radius(4.)
            .any(),
        Kind::Bullet => row((txt(str::bullet(), Type::Body), body.grow(Dimension::Width)))
            .spacing(8.)
            .align(VAlign::Top)
            .grow(Dimension::Width)
            .any(),
        _ => body.grow(Dimension::Width).padding(4.).any(),
    };
    let gap = if matches!(p.kind, Kind::Header | Kind::Subhead) {
        16.
    } else {
        24.
    };
    block
        .padding(Insets::new(0., 0., gap, 0.))
        .grow(Dimension::Width)
}
fn content(post: Post, offset: ScrollState) -> impl Piece {
    let story = post.article();
    let metadata = row((
        glyph(v::account_circle, ink(), 40.),
        column((
            txt(story.author.as_str(), Type::Label),
            txt(
                str::post_min_read(str::PostMinRead {
                    name: story.date.clone(),
                    minutes: story.minutes.clone(),
                }),
                Type::Meta,
            ),
        ))
        .spacing(0.)
        .align(HAlign::Leading),
    ))
    .spacing(8.)
    .align(VAlign::Center)
    .padding(Insets::new(0., 0., 24., 0.));
    let mut blocks = vec![
        feed::hero(post).any(),
        heading(story.title.as_str(), Type::Headline)
            .grow(Dimension::Width)
            .padding(Insets::new(16., 0., 8., 0.))
            .any(),
        txt(story.subtitle.as_str(), Type::Caption)
            .grow(Dimension::Width)
            .padding(Insets::new(0., 0., 16., 0.))
            .any(),
        metadata.any(),
    ];
    blocks.extend(story.paragraphs.iter().map(|p| paragraph(p).any()));
    scroll(
        column(blocks)
            .align(HAlign::Leading)
            .spacing(0.)
            .padding(Insets::new(0., 16., 0., 16.))
            .grow(Dimension::Width),
    )
    .scroll_state(offset)
    .grow(Dimension::Both)
}
fn header(app: News) -> impl Piece {
    row((
        icon(v::arrow_back, primary(), str::cd_navigate_up(), move || {
            app.back()
        }),
        spacer(),
        row((
            vector(v::icon_post_background)
                .decorative()
                .frame(36., 36.)
                .corner_radius(18.),
            txt(str::published_in(str::publication().format()), Type::Label),
        ))
        .spacing(8.)
        .align(VAlign::Center),
        spacer(),
        spacer().width(48.),
    ))
    .spacing(0.)
    .align(VAlign::Center)
    .height(64.)
    .grow(Dimension::Width)
}
fn unavailable() {
    day::task(async {
        alert(str::post_functionality_not_available())
            .button(str::close(), ())
            .present()
            .await;
    });
}
fn actions(app: News, post: Post, wide: bool) -> impl Piece {
    let other = move || {
        if !wide {
            unavailable()
        }
    };
    let share = move || {
        let article = post.article();
        let _ = day::Share::url(article.url.clone())
            .title(article.title.clone())
            .present();
    };
    row((
        icon(v::thumb_up, ink(), str::cd_add_to_favorites(), other),
        bookmark(app, post),
        icon(v::share, ink(), str::cd_share(), share),
        icon(v::text_settings, ink(), str::cd_text_settings(), other),
    ))
    .spacing(0.)
    .align(VAlign::Center)
}
pub(super) fn page(app: News, post: Post, wide: bool) -> impl Piece {
    let offset = app.reader_scroll.with(|states| states[&post]);
    if wide {
        return content(post, offset)
            .overlay_aligned(
                Alignment::TopTrailing,
                actions(app, post, true)
                    .padding(Insets::new(0., 8., 0., 8.))
                    .background(surface_color())
                    .corner_radius(8.)
                    .padding(Insets::new(0., 0., 0., 16.)),
            )
            .any();
    }
    column((
        when(
            move || offset.at_start() || offset.backward(),
            move || header(app),
        ),
        content(post, offset),
        row((actions(app, post, false), spacer()))
            .spacing(0.)
            .padding(Insets::new(0., 4., 0., 4.))
            .align(VAlign::Center)
            .height(80.)
            .grow(Dimension::Width)
            .background(container()),
    ))
    .spacing(0.)
    .grow(Dimension::Both)
    .background(surface_color())
    .any()
}
