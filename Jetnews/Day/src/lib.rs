//! Jetnews in Day. The reading session survives activity recreation.
use day::prelude::*;
use model::*;
use res::{str, vectors as v};
use std::collections::{HashMap, HashSet};
use style::*;
mod feed;
mod interests;
mod model;
mod navigation;
mod reader;
mod style;
day::resources!();
day::day_start!(options: res::window_options(), root);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Topics,
    People,
    Publications,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Interest {
    Topic(usize, usize),
    Person(usize),
    Publication(usize),
}
#[derive(Clone, Copy)]
struct News {
    drawer: Signal<bool>,
    interests: Signal<bool>,
    tab: Signal<Tab>,
    selected: Signal<HashSet<Interest>>,
    saved: Signal<HashSet<&'static str>>,
    opened: Signal<Option<Post>>,
    feed_scroll: ScrollState,
    reader_scroll: Signal<HashMap<Post, ScrollState>>,
    query: Signal<String>,
    ready: Signal<bool>,
    refreshing: Signal<bool>,
    attempt: Signal<u32>,
    failed: Signal<bool>,
}
fn toggle<T: Copy + Eq + std::hash::Hash + 'static>(set: Signal<HashSet<T>>, key: T) {
    set.update(|items| {
        if !items.insert(key) {
            items.remove(&key);
        }
    });
}
impl News {
    fn new() -> Self {
        Self {
            drawer: Signal::new(false),
            interests: Signal::new(false),
            tab: Signal::new(Tab::Topics),
            selected: Signal::new(HashSet::new()),
            saved: Signal::new(HashSet::new()),
            opened: Signal::new(None),
            feed_scroll: ScrollState::new(),
            reader_scroll: Signal::new(posts().map(|post| (post, ScrollState::new())).collect()),
            query: Signal::new(String::new()),
            ready: Signal::new(false),
            refreshing: Signal::new(false),
            attempt: Signal::new(0),
            failed: Signal::new(false),
        }
    }
    fn back(self) {
        if self.drawer.get_untracked() {
            self.drawer.set(false)
        } else if self.interests.get_untracked() {
            self.interests.set(false)
        } else {
            self.opened.set(None)
        }
    }
    fn navigate(self, interests: bool) {
        self.drawer.set(false);
        self.interests.set_if_changed(interests);
    }
    fn begin(self) -> u32 {
        self.failed.set(false);
        self.refreshing.set_if_changed(true);
        let request = self.attempt.get_untracked() + 1;
        self.attempt.set(request);
        request
    }
    fn complete(self, request: u32) {
        if self.attempt.get_untracked() != request {
            return;
        }
        self.refreshing.set(false);
        self.failed.set(request.is_multiple_of(5));
        if !self.failed.get_untracked() {
            self.ready.set_if_changed(true);
        }
    }
    fn refresh(self) {
        let request = self.begin();
        day::task(async move {
            day::sleep(800).await;
            self.complete(request);
            if self.failed.get_untracked() {
                day::sleep(10000).await;
                if self.attempt.get_untracked() == request {
                    self.failed.set(false);
                }
            }
        });
    }
}

pub fn root() -> impl Piece {
    let app = app_environment(|| {
        let app = News::new();
        app.refresh();
        app
    });
    switch(
        || day::size_class().unwrap_or_default().width,
        move |size| navigation::page(app, *size),
    )
    .grow(Dimension::Both)
    .background(surface_color())
    .on_system_back(
        move || {
            app.drawer.get()
                || app.interests.get()
                || (day::size_class().is_some_and(|s| s.width >= WidthClass::Expanded)
                    && app.opened.get().is_some())
        },
        move || app.back(),
    )
}

#[cfg(test)]
mod tests;
