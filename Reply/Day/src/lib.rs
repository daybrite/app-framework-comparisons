use day::prelude::*;
use res::{str, vectors};
use style as ui;

mod inbox;
mod mail;
mod navigation;
mod style;
mod thread;

day::resources!();
day::day_start!(options: res::window_options(), root);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Inbox,
    Articles,
    Direct,
    Groups,
}

impl Tab {
    fn title(self) -> LocalizedText {
        match self {
            Self::Inbox => str::tab_inbox(),
            Self::Articles => str::tab_article(),
            Self::Direct => str::tab_dm(),
            Self::Groups => str::tab_groups(),
        }
    }

    fn icon(self) -> VectorName {
        match self {
            Self::Inbox => vectors::inbox,
            Self::Articles => vectors::article,
            Self::Direct => vectors::chat_bubble_outline,
            Self::Groups => vectors::group,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Navigation {
    Bar,
    Rail,
    Drawer,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    nav: Navigation,
    dual: bool,
}

impl Layout {
    fn for_window(
        width: WidthClass,
        height: HeightClass,
        separating: bool,
        tabletop: bool,
    ) -> Self {
        let nav = if tabletop || height == HeightClass::Compact || width == WidthClass::Compact {
            Navigation::Bar
        } else if width >= WidthClass::Large {
            Navigation::Drawer
        } else {
            Navigation::Rail
        };
        Self {
            nav,
            dual: width >= WidthClass::Expanded || (width == WidthClass::Medium && separating),
        }
    }

    fn current() -> Self {
        let size = day::size_class().unwrap_or_default();
        let fold = day::fold();
        Self::for_window(
            size.width,
            size.height,
            fold.is_some_and(|f| f.separating),
            fold.is_some_and(|f| !f.vertical && f.posture == FoldPosture::HalfOpened),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThreadId(usize);
impl Route for ThreadId {
    fn key(&self) -> String {
        self.0.to_string()
    }
    fn from_key(key: &str) -> Option<Self> {
        let index = key.parse::<usize>().ok()?;
        (index < mail::MAIL.len()).then_some(Self(index))
    }
    fn title(&self) -> String {
        (mail::MAIL[self.0].subject)().format()
    }
}

#[derive(Clone, Copy)]
struct Inbox {
    tab: Signal<Tab>,
    opened: Signal<Option<ThreadId>>,
    selected: Signal<[bool; mail::MAIL.len()]>,
    threads: Signal<[[usize; 7]; mail::MAIL.len()]>,
    searching: Signal<bool>,
    query: Signal<String>,
    scroll: ScrollState,
    drawer: Signal<bool>,
}

impl Inbox {
    fn new() -> Self {
        Self {
            tab: Signal::new(Tab::Inbox),
            opened: Signal::new(None),
            selected: Signal::new([false; mail::MAIL.len()]),
            threads: Signal::new(mail::threads()),
            searching: Signal::new(false),
            query: Signal::new(String::new()),
            scroll: ScrollState::new(),
            drawer: Signal::new(false),
        }
    }
    fn select(self, id: usize) {
        self.selected.update(|ids| ids[id] = !ids[id]);
    }
    fn close_search(self) {
        self.searching.set(false);
        self.query.set(String::new());
    }
    fn open(self, id: usize) {
        self.close_search();
        self.opened.set(Some(ThreadId(id)));
    }
    fn navigate(self, tab: Tab) {
        self.close_search();
        self.drawer.set(false);
        self.tab.set(tab);
    }
    fn handle_back(self) {
        if self.drawer.get_untracked() {
            self.drawer.set(false);
        } else if self.searching.get_untracked() {
            self.close_search();
        } else if self.tab.get_untracked() != Tab::Inbox {
            self.navigate(Tab::Inbox);
        } else {
            self.opened.set(None);
        }
    }
}

pub fn root() -> impl Piece {
    let state = app_environment(Inbox::new);
    switch(Layout::current, move |layout| {
        navigation::page(state, *layout)
    })
    .grow(Dimension::Both)
    .background(ui::surface())
    .on_system_back(
        move || state.drawer.get() || state.searching.get() || state.tab.get() != Tab::Inbox,
        move || state.handle_back(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thread_routes_are_bounded_by_the_inbox() {
        for i in 0..mail::MAIL.len() {
            assert_eq!(ThreadId::from_key(&ThreadId(i).key()), Some(ThreadId(i)));
        }
        assert!(ThreadId::from_key(&mail::MAIL.len().to_string()).is_none());
        assert!(ThreadId::from_key("invalid").is_none());
    }

    #[test]
    fn back_closes_one_layer_and_keeps_selection() {
        let state = Inbox::new();
        state.select(2);
        state.open(4);
        state.navigate(Tab::Groups);
        state.drawer.set(true);
        state.handle_back();
        assert!(!state.drawer.get_untracked());
        assert_eq!(state.tab.get_untracked(), Tab::Groups);
        state.handle_back();
        assert_eq!(state.tab.get_untracked(), Tab::Inbox);
        assert_eq!(state.opened.get_untracked(), Some(ThreadId(4)));
        state.handle_back();
        assert_eq!(state.opened.get_untracked(), None);
        state.searching.set(true);
        state.query.set("test prefix".to_owned());
        state.handle_back();
        assert!(!state.searching.get_untracked());
        assert!(state.query.get_untracked().is_empty());
        assert!(state.selected.get_untracked()[2]);
        state.select(2);
        assert!(!state.selected.get_untracked()[2]);
    }

    #[test]
    fn phone_fold_tablet_and_tabletop() {
        let layout = |width, sep, table| Layout::for_window(width, HeightClass::Medium, sep, table);
        assert_eq!(
            layout(WidthClass::Compact, false, false),
            Layout {
                nav: Navigation::Bar,
                dual: false
            }
        );
        assert_eq!(
            layout(WidthClass::Medium, false, false),
            Layout {
                nav: Navigation::Rail,
                dual: false
            }
        );
        assert!(layout(WidthClass::Medium, true, false).dual);
        assert_eq!(
            layout(WidthClass::Expanded, false, false),
            Layout {
                nav: Navigation::Rail,
                dual: true
            }
        );
        assert_eq!(
            layout(WidthClass::Large, false, false).nav,
            Navigation::Drawer
        );
        assert_eq!(
            layout(WidthClass::Expanded, true, true).nav,
            Navigation::Bar
        );
    }
}
