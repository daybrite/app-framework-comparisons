use day::prelude::*;
use scrum_sample::SCRUMS;
use serde::{Deserialize, Serialize};

mod editor;
#[cfg(all(feature = "uikit", target_os = "ios"))]
mod ios;
mod meeting;
mod rows;

day::resources!();
day::day_start!(options: res::window_options(), root);

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Scrum {
    title: String,
    attendees: Vec<String>,
    minutes: f64,
    rgb: u32,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Meeting {
    date: u64,
    attendees: Vec<String>,
}

impl Meeting {
    fn title(&self) -> String {
        #[cfg(all(feature = "uikit", target_os = "ios"))]
        let title = ios::meeting_date(self.date);
        #[cfg(not(all(feature = "uikit", target_os = "ios")))]
        let title = day::format_date(self.date as f64, day::DateFields::YearMonthDay);
        title
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Record {
    scrum: Scrum,
    history: Vec<Meeting>,
}

impl Record {
    fn new(scrum: Scrum) -> Self {
        Self {
            scrum,
            history: vec![],
        }
    }
}

// Sort the visible indices only. Both collections are append-only, so
// renaming a scrum never redirects a page to a different meeting.
#[derive(Clone, Copy)]
struct Scrums(Signal<Vec<Record>>);

impl Ambient for Scrums {
    fn create() -> Self {
        const KEY: &str = "scrumdinger.scrums.v1";
        let initial = day::prefs::get(KEY)
            .and_then(|contents| serde_json::from_str(&contents).ok())
            .unwrap_or_else(Self::samples);
        let store = Self(Signal::new(initial));
        watch(
            move || store.0.with(|records| serde_json::to_string(records).ok()),
            |json, _| {
                if let Some(json) = json {
                    day::prefs::set(KEY, json);
                }
            },
        );
        store
    }
}

impl Scrums {
    fn samples() -> Vec<Record> {
        SCRUMS
            .into_iter()
            .map(|sample| {
                Record::new(Scrum {
                    title: sample.title.into(),
                    attendees: sample.attendees.iter().map(|&name| name.into()).collect(),
                    minutes: f64::from(sample.minutes),
                    rgb: sample.rgb,
                })
            })
            .collect()
    }

    fn ordered_ids(self) -> Vec<usize> {
        self.0.with(|scrums| {
            let mut ids: Vec<_> = (0..scrums.len()).collect();
            ids.sort_by(|&a, &b| scrums[a].scrum.title.cmp(&scrums[b].scrum.title));
            ids
        })
    }

    fn read(self, id: usize) -> Scrum {
        self.0.with(|all| all[id].scrum.clone())
    }

    fn save(self, id: Option<usize>, value: Scrum) {
        self.0.update(|all| match id {
            Some(id) => all[id].scrum = value,
            None => all.push(Record::new(value)),
        });
    }

    fn record(self, id: usize, date: u64) {
        self.0.update(|all| {
            let record = &mut all[id];
            record.history.push(Meeting {
                date,
                attendees: record.scrum.attendees.clone(),
            });
        });
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Detail(usize),
    Meeting(usize),
    History(usize, usize),
}

impl Route for Page {
    fn key(&self) -> String {
        match self {
            Self::Detail(id) => id.to_string(),
            Self::Meeting(id) => format!("meeting-{id}"),
            Self::History(id, index) => format!("history-{id}-{index}"),
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Scrums::ambient().0.with_untracked(|all| {
            if let Some(key) = key.strip_prefix("history-") {
                let (id, index) = key.split_once('-')?;
                let (id, index) = (id.parse::<usize>().ok()?, index.parse::<usize>().ok()?);
                all.get(id)?.history.get(index)?;
                return Some(Self::History(id, index));
            }
            if let Some(key) = key.strip_prefix("meeting-") {
                let id = key.parse().ok()?;
                return all.get(id).map(|_| Self::Meeting(id));
            }
            let id = key.parse().ok()?;
            all.get(id).map(|_| Self::Detail(id))
        })
    }

    fn title(&self) -> String {
        match *self {
            Self::Detail(id) => Scrums::ambient().0.with(|all| all[id].scrum.title.clone()),
            Self::Meeting(_) => String::new(),
            Self::History(id, index) => Scrums::ambient()
                .0
                .with(|all| all[id].history[index].title()),
        }
    }
}

type Path = Signal<Vec<Page>>;

pub fn root() -> impl Piece {
    Scrums::scoped(home)
}

fn home(scrums: Scrums) -> impl Piece {
    let path = Signal::new(Vec::<Page>::new());
    // This catches both the back button and an interactive swipe back. Aborted
    // gestures leave the path unchanged and must not log another session.
    watch(
        move || path.with(|p| p.last().copied()),
        move |new, old| {
            if let Some(Some(Page::Meeting(id))) = old
                && old != Some(new)
            {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default();
                scrums.record(*id, now.as_secs());
            }
        },
    );
    let adding = Signal::new(false);
    let order = Memo::new(move || scrums.ordered_ids());
    let cards = each(
        items(move || order.get(), |id: &usize| *id),
        move |slot: ItemSlot<usize, usize>| {
            let id = slot.key();
            switch(
                move || scrums.read(id),
                move |scrum| card(scrum, id, path, order),
            )
        },
    );
    let list = column((
        column((cards,))
            .spacing(0.0)
            .corner_radius(26.0)
            .grow(Dimension::Width),
        editor::sheet(scrums, None, adding),
    ))
    .spacing(0.0)
    .grow(Dimension::Width)
    .padding(Insets::new(0., 16., 20., 16.));
    let page = scroll(list).always_bounce().toolbar(
        toolbar_button(day::id!(new_scrum), res::str::new_scrum())
            .icon(Symbol::Add)
            .placement(ToolbarPlacement::Primary)
            .action(move || adding.set(true)),
    );
    nav_stack(path, page)
        .title(res::str::daily_scrums())
        .title_mode(NavTitleMode::Large)
        .page_style(|page| match page {
            Some(Page::Detail(_) | Page::History(_, _)) => {
                PageStyle::new().title_mode(NavTitleMode::Large)
            }
            Some(Page::Meeting(_)) => PageStyle::new()
                .title_mode(NavTitleMode::Inline)
                .background(SystemColor::Background),
            None => PageStyle::new(),
        })
        .destination(move |page: &Page| match *page {
            Page::Detail(id) => detail(scrums, id, path).any(),
            Page::Meeting(id) => meeting::view(scrums.read(id)).any(),
            Page::History(id, index) => scrums
                .0
                .with_untracked(|records| meeting::history(&records[id].history[index]).any()),
        })
}

#[derive(Clone, Copy)]
enum Icon {
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    AddAttendee {
        enabled: bool,
    },
    People,
    Clock,
    Disclosure,
    Timer,
    Calendar,
    Elapsed,
    Remaining,
    MicOff,
    Forward,
    Length,
    Palette,
    Person,
    History,
    Check,
}

fn icon(kind: Icon, light: bool) -> impl Piece {
    let (width, height) = match kind {
        Icon::People => (32., 17.),
        Icon::Clock => (14., 14.),
        Icon::Disclosure => (10., 15.),
        Icon::Elapsed | Icon::Remaining => (15., 20.),
        Icon::Forward => (24., 18.),
        Icon::MicOff => (35., 35.),
        Icon::Check => (18., 20.),
        _ => (24., 24.),
    };
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    let glyph = ios::symbol(kind, light);
    #[cfg(not(all(feature = "uikit", target_os = "ios")))]
    let glyph = {
        use res::vectors;
        let asset = match kind {
            Icon::People => vectors::people,
            Icon::Clock | Icon::Length => vectors::clock,
            Icon::Disclosure => vectors::chevron,
            Icon::Timer => vectors::timer,
            Icon::Calendar | Icon::History => vectors::calendar,
            Icon::Elapsed => vectors::elapsed,
            Icon::Remaining => vectors::remaining,
            Icon::MicOff => vectors::mic_off,
            Icon::Forward => vectors::next,
            Icon::Palette => vectors::palette,
            Icon::Person => vectors::person,
            Icon::Check => vectors::check,
        };
        let ink: day::Ink = match kind {
            Icon::People
            | Icon::Clock
            | Icon::Elapsed
            | Icon::Remaining
            | Icon::Forward
            | Icon::MicOff => Color::hex(if light { 0xffffff } else { 0 }).into(),
            Icon::Disclosure => SystemColor::TertiaryText.into(),
            _ => SystemColor::Accent.into(),
        };
        vector(asset).tint(ink).decorative()
    };
    glyph.frame(width, height)
}

fn card(scrum: &Scrum, id: usize, path: Path, order: Memo<Vec<usize>>) -> impl Piece + use<> {
    let title = scrum.title.clone();
    let count = scrum.attendees.len() as i64;
    let minutes = scrum.minutes;
    let rgb = scrum.rgb;
    let light = editor::uses_white_text(rgb);
    let ink = Color::hex(if light { 0xffffff } else { 0 });
    let content = row((
        column((
            label(title.clone()).font(Font::Headline).color(ink),
            row((
                icon(Icon::People, light).padding(Insets::new(0., -4., 0., 4.)),
                label(res::str::number(count))
                    .font(Font::Caption)
                    .color(ink),
                spacer(),
                label(move || res::str::number(minutes).format())
                    .font(Font::Caption)
                    .color(ink),
                icon(Icon::Clock, light),
            ))
            .spacing(8.0)
            .grow(Dimension::Width),
        ))
        .spacing(6.333)
        .align(HAlign::Leading)
        .grow(Dimension::Width),
        icon(Icon::Disclosure, light),
    ))
    .align(VAlign::Center)
    .spacing(26.)
    .padding(Insets::new(30.667, 36., 28.667, 22.))
    .grow(Dimension::Width);
    // SwiftUI aligns the separator with the first caption, after the
    // people icon. The last card can change when a scrum is renamed.
    let divider = spacer()
        .height(1.)
        .grow(Dimension::Width)
        .background(SystemColor::Separator.with_alpha(0.12))
        .opacity(move || {
            if order.with(|ids| ids.last() == Some(&id)) {
                0.
            } else {
                1.
            }
        })
        .padding(Insets::new(0., 76., 0., 20.));
    let artwork = column((content, divider))
        .spacing(0.)
        .grow(Dimension::Width)
        .background(Color::hex(rgb));
    button(title)
        .content(artwork)
        .action(move || path.set(vec![Page::Detail(id)]))
        .a11y(move |a| {
            a.value(move || {
                res::str::card_summary(res::str::CardSummary { count, minutes }).format()
            })
        })
        .grow(Dimension::Width)
}

fn detail(scrums: Scrums, id: usize, path: Path) -> impl Piece {
    let editing = Signal::new(false);
    let info = switch(
        move || scrums.read(id),
        move |scrum| {
            let attendees = scrum
                .attendees
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    rows::item(
                        rows::symbol_label(Icon::Person, label(name.clone())),
                        52.,
                        (i > 0).then_some(60.),
                    )
                })
                .collect::<Vec<_>>();
            let start = button(res::str::start_meeting())
                .content(rows::item(
                    row((
                        rows::symbol_label(
                            Icon::Timer,
                            label(res::str::start_meeting())
                                .font(Font::Headline)
                                .color(SystemColor::Accent),
                        ),
                        spacer(),
                        icon(Icon::Disclosure, false),
                    ))
                    .grow(Dimension::Width),
                    52.,
                    None,
                ))
                .action(move || path.update(|p| p.push(Page::Meeting(id))))
                .grow(Dimension::Width);
            column((
                rows::group(
                    res::str::meeting_info(),
                    (
                        start,
                        rows::item(
                            row((
                                rows::symbol_label(Icon::Length, label(res::str::length())),
                                spacer(),
                                label(res::str::minutes(scrum.minutes)),
                            ))
                            .grow(Dimension::Width),
                            52.,
                            Some(60.),
                        ),
                        rows::item(
                            row((
                                rows::symbol_label(Icon::Palette, label(res::str::theme())),
                                spacer(),
                                editor::swatch(scrum.rgb, false),
                            ))
                            .grow(Dimension::Width),
                            58.333,
                            Some(60.),
                        ),
                    ),
                ),
                rows::group(res::str::attendees(), attendees),
                history_section(scrums, id, path),
            ))
            .spacing(rows::SECTION_GAP)
            .grow(Dimension::Width)
        },
    );
    let page = scroll(rows::inset(
        column((info, editor::sheet(scrums, Some(id), editing)))
            .spacing(0.)
            .grow(Dimension::Width),
    ))
    .always_bounce();
    page.toolbar(
        toolbar_button(day::id!(edit_scrum), res::str::edit()).action(move || editing.set(true)),
    )
}

fn history_section(scrums: Scrums, id: usize, path: Path) -> impl Piece {
    let entries = switch(
        move || scrums.0.with(|all| all[id].history.len()),
        move |&count| {
            if count == 0 {
                return rows::item(
                    rows::symbol_label(Icon::History, label(res::str::no_meetings())),
                    52.,
                    None,
                )
                .any();
            }
            let rows = (0..count)
                .rev()
                .map(|index| {
                    let title = move || scrums.0.with(|all| all[id].history[index].title());
                    button(title)
                        .content(rows::item(
                            row((
                                rows::symbol_label(Icon::Calendar, label(title)),
                                spacer(),
                                icon(Icon::Disclosure, false),
                            ))
                            .grow(Dimension::Width),
                            52.,
                            (index + 1 < count).then_some(60.),
                        ))
                        .action(move || path.update(|p| p.push(Page::History(id, index))))
                        .grow(Dimension::Width)
                })
                .collect::<Vec<_>>();
            column(rows).spacing(0.).grow(Dimension::Width).any()
        },
    );
    rows::group(res::str::history(), (entries,))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserting_before_a_card_keeps_its_route_and_duration() {
        let scrums = Scrums(Signal::new(Scrums::samples()));
        let original = scrums.ordered_ids();
        let id = original[0];
        let original_title = scrums.read(id).title;
        let new_id = original.len();

        // Synthetic meeting title sorts before Apple's sample data.
        scrums.save(
            None,
            Scrum {
                title: "A".into(),
                minutes: 15.,
                attendees: Vec::new(),
                rgb: 0,
            },
        );
        let sorted = scrums.ordered_ids();
        assert_eq!(sorted[0], new_id);
        assert_eq!(&sorted[1..], original);

        scrums.0.update(|all| all[id].scrum.minutes = 20.);
        assert_eq!(scrums.read(id).title, original_title);
        assert_eq!(scrums.read(new_id).minutes, 15.);
    }

    #[test]
    fn renaming_reorders_cards_without_changing_saved_meeting_attendees() {
        let scrums = Scrums(Signal::new(Scrums::samples()));
        let id = scrums.ordered_ids()[1];
        let original = scrums.read(id);
        let mut draft = original.clone();
        scrums.record(id, 100);
        // Synthetic draft. Opening a sheet and typing never changes a live card.
        draft.title = "A".into();
        draft.attendees = vec!["First".into(), "Second".into()];
        draft.minutes = 25.;
        draft.rgb = 0xa51377;
        assert!(scrums.read(id) == original);
        scrums.save(Some(id), draft.clone());
        scrums.record(id, 200);
        let data = scrums
            .0
            .with(|records| serde_json::to_string(records).unwrap());
        let restored = Scrums(Signal::new(serde_json::from_str(&data).unwrap()));
        assert_eq!(restored.ordered_ids()[0], id);
        assert!(restored.read(id) == draft);
        restored.0.with(|records| {
            let history = &records[id].history;
            assert_eq!(history.len(), 2);
            assert_eq!(history[0].attendees, original.attendees);
            assert_eq!(history[1].attendees, draft.attendees);
            assert_eq!(history[1].date, 200);
        });
    }
}
