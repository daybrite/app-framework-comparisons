use day::prelude::*;
use res::str;

mod catalog;
mod demos;
use catalog::{CATALOG, Group};

day::resources!();
day::day_start!(options: res::window_options(), root);

type Text = fn() -> LocalizedText;

struct Example {
    id: &'static str,
    title: Text,
    status: Text,
    note: Text,
    missing: bool,
}

struct Category {
    group: Group,
    title: Text,
    examples: &'static [Example],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Section(usize),
    Demo(usize, usize),
}

impl Route for Page {
    fn key(&self) -> String {
        match *self {
            Self::Section(i) => format!("section-{i}"),
            Self::Demo(i, j) => CATALOG[i].examples[j].id.to_owned(),
        }
    }
    fn from_key(key: &str) -> Option<Self> {
        if let Some(number) = key.strip_prefix("section-") {
            let i = number.parse().ok()?;
            return CATALOG.get(i).map(|_| Self::Section(i));
        }
        CATALOG.iter().enumerate().find_map(|(i, c)| {
            c.examples
                .iter()
                .position(|e| e.id == key)
                .map(|j| Self::Demo(i, j))
        })
    }
    fn title(&self) -> String {
        match *self {
            Self::Section(i) => (CATALOG[i].title)().format(),
            // UIKit already names the category in its native back button.
            Self::Demo(i, j) if cfg!(feature = "uikit") => {
                (CATALOG[i].examples[j].title)().format()
            }
            Self::Demo(i, _) => (CATALOG[i].title)().format(),
        }
    }
}

#[derive(Clone, Copy)]
struct Browser {
    path: Signal<Vec<Page>>,
    query: Signal<String>,
    theme: Signal<Option<bool>>,
}

impl Browser {
    fn appearance(self) -> ToolbarEntry {
        let choices = [
            (None, str::system()),
            (Some(false), str::light()),
            (Some(true), str::dark()),
        ];
        let items = choices
            .into_iter()
            .map(|(mode, text)| {
                menu_item(text)
                    .checked(move || self.theme.get() == mode)
                    .action(move || {
                        self.theme.set(mode);
                        day::set_appearance(mode);
                    })
            })
            .collect();
        toolbar_menu(day::id!(appearance), str::appearance(), items)
            .icon(Symbol::Auto)
            .placement(ToolbarPlacement::Primary)
    }

    // Previous and Next replace the example, keeping one Back step to its list.
    fn show(self, i: usize, j: usize) {
        self.path.set(vec![Page::Section(i), Page::Demo(i, j)]);
    }
}

fn palette(light: u32, dark: u32) -> Ink {
    Ink::adaptive(Color::hex(light), Color::hex(dark))
}

fn accent() -> Ink {
    palette(0x6750a4, 0xd0bcff)
}
fn surface() -> Ink {
    palette(0xfaf8ff, 0x131318)
}
fn card() -> Ink {
    palette(0xefedf6, 0x23232b)
}
fn ink() -> Ink {
    palette(0x1b1b24, 0xf0eef8)
}
fn muted() -> Ink {
    palette(0x555463, 0xcbcad6)
}

fn title(t: LocalizedText, size: f64) -> impl Piece {
    label(t)
        .font(Font::System(size))
        .weight(FontWeight::Semibold)
        .color(ink())
        .grow(Dimension::Width)
}

fn matches(c: &Category, e: &Example, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    let id = q.replace(' ', "");
    (c.title)().format().to_lowercase().contains(&q)
        || (e.status)().format().eq_ignore_ascii_case(&q)
        || { e.id.to_lowercase().contains(&id) || (e.title)().format().to_lowercase().contains(&q) }
}

fn home(browser: Browser) -> impl Piece {
    let results = switch(
        move || browser.query.get(),
        move |query| {
            let mut counts = Vec::with_capacity(CATALOG.len());
            for c in CATALOG {
                counts.push(if query.is_empty() {
                    c.examples.len()
                } else {
                    c.examples.iter().filter(|e| matches(c, e, query)).count()
                });
            }
            let rows: Vec<usize> = (0..counts.len()).filter(|&i| counts[i] != 0).collect();
            if rows.is_empty() {
                return label(str::empty()).color(muted()).padding(24.).any();
            }
            let counts = std::rc::Rc::new(counts);
            list(
                items(move || rows.clone(), |i: &usize| *i),
                move |slot: ItemSlot<usize, usize>| {
                    let counts = counts.clone();
                    list_item(move || (CATALOG[slot.key()].title)()).subtitle(move || {
                        let n = counts[slot.key()];
                        if n == 1 {
                            str::one_example()
                        } else {
                            str::examples(n as i64)
                        }
                    })
                },
            )
            .inset_grouped()
            .on_navigate(move |i| browser.path.set(vec![Page::Section(i)]))
            .id(day::id!(categories))
            .grow(Dimension::Both)
            .any()
        },
    );
    column((
        search_field(browser.query)
            .placeholder(str::search())
            .id(day::id!(filter))
            .grow(Dimension::Width)
            .padding(Insets::new(6., 12., 4., 12.)),
        results.grow(Dimension::Both),
    ))
    .spacing(0.)
    .grow(Dimension::Both)
}

fn section(browser: Browser, i: usize) -> AnyPiece {
    let c = &CATALOG[i];
    let q = browser.query.get_untracked();
    let rows: Vec<usize> = (0..c.examples.len())
        .filter(|&j| q.is_empty() || matches(c, &c.examples[j], &q))
        .collect();
    list(
        items(move || rows.clone(), |j: &usize| *j),
        move |slot: ItemSlot<usize, usize>| {
            list_item(move || (c.examples[slot.key()].title)())
                .subtitle(move || (c.examples[slot.key()].status)())
        },
    )
    .inset_grouped()
    .on_navigate(move |j| browser.show(i, j))
    .id(day::id!(examples))
    .grow(Dimension::Both)
    .any()
}

fn detail(browser: Browser, i: usize, j: usize) -> AnyPiece {
    let c = &CATALOG[i];
    let e = &c.examples[j];
    // Match the reference host's title and centered demo. Keep the assessment
    // available without displacing the control or modifying the sample.
    let status = label((e.status)())
        .id(day::id!(coverage_status))
        .weight(FontWeight::Semibold)
        .color(if e.missing {
            palette(0x9e351b, 0xffb397)
        } else {
            accent()
        });
    let demo = if e.missing {
        column((
            label(str::gap()).weight(FontWeight::Bold),
            label((e.note)()).grow(Dimension::Width),
        ))
        .spacing(8.)
        .padding(16.)
        .grow(Dimension::Width)
        .any()
    } else {
        demos::example(c.group, e.id)
    };
    let info = button(str::details())
        .content(row((status,)).padding(10.))
        .action(move || {
            day::task(async move {
                alert((e.status)())
                    .message((e.note)())
                    .button(str::close(), ())
                    .present()
                    .await;
            });
        });
    column((
        (!cfg!(feature = "uikit")).then(|| {
            label((e.title)())
                .font(Font::System(16.))
                .weight(FontWeight::Medium)
                .padding(Insets::new(13., 16., 17., 16.))
                .grow(Dimension::Width)
        }),
        divider(),
        demo.aligned(Alignment::Center).grow(Dimension::Both),
        divider(),
        row((
            button(str::previous())
                .plain()
                .enabled(j > 0)
                .action(move || browser.show(i, j.saturating_sub(1))),
            spacer(),
            info,
            spacer(),
            button(str::next())
                .plain()
                .enabled(j + 1 < c.examples.len())
                .action(move || {
                    if j + 1 < c.examples.len() {
                        browser.show(i, j + 1);
                    }
                }),
        ))
        .align(VAlign::Center)
        .padding(Insets::new(0., 8., 0., 8.))
        .grow(Dimension::Width),
    ))
    .spacing(0.)
    .grow(Dimension::Both)
    .any()
}

pub fn root() -> impl Piece {
    let browser = Browser {
        path: Signal::new(Vec::<Page>::new()),
        query: Signal::new(String::new()),
        theme: Signal::new(None),
    };
    nav_stack(browser.path, home(browser))
        .title(str::catalog())
        .title_mode(NavTitleMode::Large)
        .toolbar(browser.appearance())
        .page_style(|page| match page {
            Some(Page::Section(_)) => PageStyle::new().title_mode(NavTitleMode::Large),
            Some(Page::Demo(..)) => PageStyle::new().title_mode(NavTitleMode::Inline),
            None => PageStyle::new(),
        })
        .destination(move |page: &Page| {
            let content = match *page {
                Page::Section(i) => section(browser, i),
                Page::Demo(i, j) => detail(browser, i, j),
            };
            content.toolbar(browser.appearance())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn pinned_registry_and_routes() {
        assert_eq!(CATALOG.len(), 42);
        let mut ids = HashSet::new();
        for (i, c) in CATALOG.iter().enumerate() {
            assert!(!c.examples.is_empty());
            for (j, e) in c.examples.iter().enumerate() {
                assert!(ids.insert(e.id));
                for page in [Page::Section(i), Page::Demo(i, j)] {
                    assert_eq!(Page::from_key(&page.key()), Some(page));
                }
                if matches!(c.group, Group::ScrollField | Group::Transitions) {
                    assert!(e.missing);
                }
            }
        }
        assert_eq!(ids.len(), 317);
        assert_eq!(Page::from_key("section-42"), None);
        assert_eq!(Page::from_key("invalid"), None);
    }

    #[test]
    fn range_and_step_are_different_capabilities() {
        let sliders = CATALOG.iter().find(|c| c.group == Group::Sliders).unwrap();
        let missing = |id| {
            sliders
                .examples
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .missing
        };
        assert!(missing("RangeSliderSample"));
        assert!(!missing("StepsSliderSample"));
    }
}
