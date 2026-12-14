//! Day Canvas versions of the sample's badge paths and range graphs.
use super::*;

pub(super) fn badge(index: usize, name: LocalizedText) -> impl Piece {
    // Precompute the two hue rotations for the fixed palettes.
    let (top, bottom, ink) = [
        (0xef78dd, 0xefac78, 0x4f4fbf),
        (0xe0963e, 0x6ad47d, 0xb9246c),
        (0xc98a92, 0xa8bc76, 0x633277),
    ][index];
    let art = canvas(move |draw, size| {
        let p = |x: f64, y: f64| Point::new(size.width * (0.084 + x * 0.832), size.height * y);
        let edge = PathBuilder::new()
            .move_to(p(0.95, 0.285))
            .line_to(p(0.6, 0.05))
            .quad_to(p(0.5, 0.), p(0.4, 0.05))
            .line_to(p(0.05, 0.285))
            .quad_to(p(0., 0.335), p(0., 0.385))
            .line_to(p(0., 0.615))
            .quad_to(p(0., 0.665), p(0.05, 0.715))
            .line_to(p(0.4, 0.95))
            .quad_to(p(0.5, 1.), p(0.6, 0.95))
            .line_to(p(0.95, 0.715))
            .quad_to(p(1., 0.665), p(1., 0.615))
            .line_to(p(1., 0.385))
            .quad_to(p(1., 0.335), p(0.95, 0.285))
            .close()
            .build();
        draw.fill(
            edge,
            LinearGradient::new(
                UnitPoint::TOP,
                UnitPoint::new(0.5, 0.6),
                [(0., Color::hex(top)), (1., Color::hex(bottom))],
            ),
        );
        let mut path = PathBuilder::new();
        for i in 0..8 {
            let (sin, cos) = (std::f64::consts::FRAC_PI_4 * f64::from(i)).sin_cos();
            let rot = |x: f64, y: f64| {
                let u = (x - 0.5) * 0.35;
                let v = (y - 0.85) * 0.35;
                Point::new(
                    (0.5 + u * cos - v * sin) * size.width,
                    (0.5 + u * sin + v * cos) * size.height,
                )
            };
            path = path
                .move_to(rot(0.5, 0.03))
                .line_to(rot(0.274, 0.336))
                .line_to(rot(0.5, 0.213))
                .line_to(rot(0.726, 0.336))
                .close()
                .move_to(rot(0.5, 0.273))
                .line_to(rot(0.274, 0.396))
                .line_to(rot(0.03, 0.72))
                .line_to(rot(0.97, 0.72))
                .line_to(rot(0.726, 0.396))
                .close();
        }
        draw.fill(path.build(), Color::hex(ink).with_alpha(0.5));
    });
    column((art.frame(100., 100.), label(name).font(Font::Caption))).spacing(4.)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Metric {
    Elevation,
    Heart,
    Pace,
}
impl Metric {
    fn range(self, o: &Observation) -> [f64; 2] {
        match self {
            Self::Elevation => o.elevation,
            Self::Heart => o.heart_rate,
            Self::Pace => o.pace,
        }
    }
    fn color(self) -> Color {
        Color::hex(match self {
            Self::Elevation => 0x8e8e93,
            Self::Heart => 0xb35959,
            Self::Pace => 0x796bb3,
        })
    }
}
pub(super) fn ranges(metric: Metric) -> Vec<(f64, f64)> {
    let values = hike()
        .observations
        .iter()
        .map(|o| metric.range(o))
        .collect::<Vec<_>>();
    let low = values.iter().map(|r| r[0]).fold(f64::INFINITY, f64::min);
    let high = values
        .iter()
        .map(|r| r[1])
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (high - low).max(f64::EPSILON);
    values
        .into_iter()
        .map(|[a, b]| ((a - low) / span, ((b - a) / span).max(0.15)))
        .collect()
}
fn chart(metric: Metric) -> impl Piece {
    let bars = ranges(metric);
    canvas(move |draw, size| {
        let gap = size.width / 120.;
        let step = (size.width + gap) / bars.len() as f64;
        let width = step - gap;
        for (i, &(bottom, height)) in bars.iter().enumerate() {
            let rect = Rect::new(
                i as f64 * step,
                (1. - bottom - height) * size.height,
                width,
                height * size.height,
            );
            draw.fill(Shape::RoundedRect(rect, width / 2.), metric.color());
        }
    })
}
fn breakdown() -> impl Piece {
    let selection = Signal::new(Metric::Elevation);
    let metric = move |m: Metric, title: LocalizedText| {
        label(title)
            .font(Font::Subheadline)
            .color(move || {
                if selection.get() == m {
                    SystemColor::SecondaryText
                } else {
                    SystemColor::Accent
                }
            })
            .padding(Insets::new(10., 0., 10., 0.))
            .background(Color::CLEAR)
            .on_tap(move || selection.set(m))
            .a11y(|a| a.role(Role::Button))
    };
    column((
        switch(
            move || selection.get(),
            |&m| chart(m).height(200.).grow(Dimension::Width),
        ),
        row((
            metric(Metric::Elevation, str::elevation()),
            metric(Metric::Heart, str::heart_rate()),
            metric(Metric::Pace, str::pace()),
        ))
        .spacing(25.),
    ))
    .spacing(6.)
    .grow(Dimension::Width)
}
pub(super) fn recent() -> impl Piece {
    let open = Signal::new(false);
    let summary = column((
        label(hike().name.as_str())
            .font(Font::Headline)
            .weight(FontWeight::Semibold),
        label(str::kilometers(hike().distance)),
    ))
    .align(HAlign::Leading)
    .spacing(3.)
    .grow(Dimension::Width);
    let action = switch(
        move || open.get(),
        |&on| glyph(if on { Glyph::Collapse } else { Glyph::Expand }).frame(32., 32.),
    )
    .padding(12.)
    .background(Color::CLEAR)
    .on_tap(move || open.update(|v| *v = !*v))
    .a11y(|a| a.role(Role::Button).label(str::graph()));
    column((
        row((chart(Metric::Elevation).frame(50., 30.), summary, action))
            .align(VAlign::Center)
            .spacing(8.)
            .grow(Dimension::Width),
        switch(move || open.get(), |&on| on.then(breakdown)),
    ))
    .spacing(8.)
    .grow(Dimension::Width)
}
