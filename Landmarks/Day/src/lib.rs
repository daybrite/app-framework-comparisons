//! Landmarks from Apple's classic SwiftUI tutorials, implemented in Day.
use day::prelude::*;
use model::*;
use res::str;
use std::collections::HashSet;

mod activity;
mod featured;
#[cfg(all(feature = "uikit", target_os = "ios"))]
mod ios;
mod model;
mod places;
mod profile;

day::resources!();
day::day_start!(options: res::window_options(), root);

day::routes! {
    enum Tab {
        Featured => "featured" (res::str::featured()),
        List => "list" (res::str::list()),
    }
}

#[derive(Clone, Copy)]
struct App {
    favorites: Signal<HashSet<Id>>,
    only: Signal<bool>,
    profile: Signal<profile::Profile>,
    showing_profile: Signal<bool>,
}
#[derive(Clone, Copy)]
struct Browser {
    selected: Signal<Option<Id>>,
    position: ScrollState,
    app: App,
}
impl Browser {
    fn select(self, id: Id) {
        self.selected.set(Some(id));
    }
}

fn root() -> impl Piece {
    let app = App {
        favorites: Signal::new(defaults()),
        only: Signal::new(false),
        profile: Signal::new(profile::Profile::default()),
        showing_profile: Signal::new(false),
    };
    let featured = Browser {
        app,
        selected: Signal::new(None),
        position: ScrollState::new(),
    };
    let list = Browser {
        app,
        selected: Signal::new(None),
        position: ScrollState::new(),
    };
    nav(Signal::new(Tab::Featured))
        .style(NavStyle::Tabs)
        .items((
            item(Tab::Featured, str::featured())
                .icon(Symbol::Star)
                .page(move || browse(featured, true)),
            item(Tab::List, str::list())
                .icon(res::vectors::list)
                .page(move || browse(list, false)),
        ))
}

fn browse(browser: Browser, featured: bool) -> impl Piece {
    let wide = || {
        day::size_class()
            .is_some_and(|s| s.width >= WidthClass::Medium && s.height != HeightClass::Compact)
    };
    list_detail(
        browser.selected,
        move |layout| {
            let split = layout == DetailLayout::Split;
            if featured {
                featured::home(browser, split).any()
            } else {
                places::list(browser, split).any()
            }
        },
        move |id, _| places::detail(browser.app, *id),
    )
    .empty(|| {
        spacer()
            .grow(Dimension::Both)
            .overlay(label(str::select_landmark()))
    })
    .title(if featured {
        str::featured()
    } else {
        str::app_title()
    })
    .split_when(wide)
    .title_mode(move || {
        if wide() {
            NavTitleMode::Inline
        } else {
            NavTitleMode::Large
        }
    })
    .page_style(move |key| {
        if key.is_some() || (featured && !wide()) {
            PageStyle::new().background(SystemColor::Background)
        } else {
            PageStyle::new()
        }
    })
}

fn rule(left: f64, right: f64) -> impl Piece {
    spacer()
        .height(0.5)
        .grow(Dimension::Width)
        .background(SystemColor::Separator)
        .padding(Insets::new(0., left, 0., right))
}

#[derive(Clone, Copy)]
enum Glyph {
    Star,
    Favorite,
    Next,
    Expand,
    Collapse,
}
fn glyph(kind: Glyph) -> impl Piece {
    #[cfg(all(feature = "uikit", target_os = "ios"))]
    {
        ios::glyph(kind)
    }
    #[cfg(not(all(feature = "uikit", target_os = "ios")))]
    {
        let (symbol, tint) = match kind {
            Glyph::Star => (Symbol::Star, Ink::system(SystemColor::SecondaryText)),
            Glyph::Favorite => (Symbol::Star, Color::hex(0xffb300).into()),
            Glyph::Next => (Symbol::Forward, Ink::system(SystemColor::TertiaryText)),
            Glyph::Expand => (Symbol::Forward, Ink::system(SystemColor::Accent)),
            Glyph::Collapse => (Symbol::Down, Ink::system(SystemColor::Accent)),
        };
        image(day::ImageName::from(symbol)).tint(tint).decorative()
    }
}

#[cfg(test)]
mod tests;
