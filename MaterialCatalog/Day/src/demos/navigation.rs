use super::*;

fn heart() -> impl Piece {
    vector(res::vectors::heart)
        .tint(ink())
        .frame(24., 24.)
        .decorative()
}

pub(super) fn badge() -> AnyPiece {
    let items = (0..3)
        .map(|i| {
            let mark = if i == 0 {
                rectangle()
                    .fill(Color::hex(0xba1a1a))
                    .frame(6., 6.)
                    .corner_radius(3.)
                    .any()
            } else {
                label(if i == 1 {
                    str::badge_number()
                } else {
                    str::badge_large()
                })
                .font(Font::System(11.))
                .color(Color::hex(0xffffff))
                .padding(Insets::new(1., 5., 1., 5.))
                .background(Color::hex(0xba1a1a))
                .corner_radius(9.)
                .any()
            };
            button(str::favorite())
                .plain()
                .icon(Symbol::Star)
                .icon_only()
                .action(|| {})
                .overlay_aligned(Alignment::TopTrailing, mark)
                .aligned(Alignment::Center)
                .grow(Dimension::Width)
                .any()
        })
        .collect::<Vec<_>>();
    row(items)
        .align(VAlign::Center)
        .height(80.)
        .grow(Dimension::Width)
        .background(card())
        .any()
}

fn tabs(id: &'static str) -> AnyPiece {
    let choice = Signal::new(1_i64);
    let scrolling = id.starts_with("Scrolling");
    let icon_only = matches!(id, "PrimaryIconTabs" | "SecondaryIconTabs");
    let items = (1..=if scrolling { 10 } else { 3 })
        .map(|i| {
            let t = if icon_only {
                str::favorite()
            } else if i == 1 && id == "LeadingIconTabs" {
                str::first_tab()
            } else if i == 2 && id == "LeadingIconTabs" {
                str::second_tab()
            } else if i % 3 == 0 && (!id.starts_with("Fancy")) {
                str::long_tab(i)
            } else {
                str::tab(i)
            };
            let mut b = button(t)
                .plain()
                .selected(move || choice.get() == i)
                .action(move || choice.set(i));
            if id.contains("Icon") {
                b = b.image(res::vectors::heart);
            }
            if icon_only {
                b = b.icon_only();
            }
            if scrolling {
                b.any()
            } else {
                b.grow(Dimension::Width).any()
            }
        })
        .collect::<Vec<_>>();
    let strip = if scrolling {
        scroll(row(items))
            .horizontal()
            .height(56.)
            .grow(Dimension::Width)
            .any()
    } else {
        row(items).grow(Dimension::Width).any()
    };
    let selected = label(move || {
        let n = choice.get();
        match id {
            "PrimaryTextTabs" => str::primary_tab(n),
            "SecondaryTextTabs" => str::secondary_tab(n),
            "TextAndIconTabs" => str::combined_tab(n),
            "LeadingIconTabs" => str::leading_tab(n),
            "ScrollingPrimaryTextTabs" => str::scroll_primary(n),
            "ScrollingSecondaryTextTabs" => str::scroll_secondary(n),
            "FancyTabs" => str::fancy_tab(n),
            "FancyIndicatorTabs" => str::indicator_tab(n),
            "FancyIndicatorContainerTabs" => str::transition_tab(n),
            "ScrollingFancyIndicatorContainerTabs" => str::scroll_fancy(n),
            _ => str::icon_tab(n),
        }
    });
    column((strip, divider(), selected.padding(16.)))
        .align(HAlign::Center)
        .spacing(0.)
        .grow(Dimension::Width)
        .any()
}

fn adaptive(id: &'static str) -> AnyPiece {
    let welcome = Signal::new(id.contains("Navigation"));
    let item = Signal::new(0_i64);
    switch(
        move || welcome.get(),
        move |intro| {
            if *intro {
                let options = [
                    (0, str::pop_scaffold()),
                    (1, str::pop_destination()),
                    (2, str::pop_content()),
                    (3, str::pop_latest()),
                ];
                return column((
                    id.contains("Navigation2").then(|| {
                        column((
                            title(str::back_behavior(), 22.),
                            picker(Signal::new(0), options).inline(),
                        ))
                    }),
                    button(if id.contains("Navigation3") {
                        str::go_list()
                    } else {
                        str::next()
                    })
                    .prominent()
                    .action(move || welcome.set(false)),
                ))
                .padding(16.)
                .any();
            }
            let list = column(
                (1..=3)
                    .map(|n| {
                        button(str::item(n))
                            .selected(move || item.get() == n)
                            .action(move || item.set(n))
                            .min_height(56.)
                            .grow(Dimension::Width)
                            .any()
                    })
                    .collect::<Vec<_>>(),
            )
            .spacing(8.)
            .grow(Dimension::Width);
            let supporting = id.contains("Supporting");
            let detail = column((
                label(move || {
                    if supporting {
                        str::my_content()
                    } else if item.get() == 0 {
                        str::no_selection()
                    } else {
                        str::item(item.get())
                    }
                })
                .font(Font::System(20.)),
                label(move || {
                    if supporting {
                        str::support_description()
                    } else if item.get() == 0 {
                        str::select_item()
                    } else {
                        str::item_description(item.get())
                    }
                })
                .grow(Dimension::Width),
            ))
            .spacing(16.)
            .padding(16.)
            .grow(Dimension::Width)
            .background(card());
            if day::size_class().unwrap_or_default().width >= WidthClass::Medium {
                row((list, detail)).spacing(8.).grow(Dimension::Width).any()
            } else {
                column((list, detail))
                    .spacing(8.)
                    .grow(Dimension::Width)
                    .any()
            }
        },
    )
    .any()
}

pub(super) fn navigation(group: Group, id: &'static str) -> AnyPiece {
    if group == Tabs {
        return tabs(id);
    }
    if group == Adaptive {
        return adaptive(id);
    }
    let selected = Signal::new(0_usize);
    let rail = group == NavigationRail;
    let drawer = group == NavigationDrawer;
    let suite = group == NavigationSuiteScaffold;
    let vertical = rail
        || drawer
        || (suite && day::size_class().unwrap_or_default().width >= WidthClass::Medium);
    let modal = id.contains("Modal") || id.contains("Dismissible");
    let open = Signal::new(!modal);
    let expanded = Signal::new(id.contains("Expanded"));
    let toggle = move || open.set(!open.get_untracked());
    let nav = when(
        move || open.get(),
        move || {
            let labels: &[Text] = if drawer {
                catalog::DRAWER
            } else if rail {
                &[str::home, str::search_label, str::settings]
            } else {
                &[str::songs, str::artists, str::playlists]
            };
            let items = labels
                .iter()
                .enumerate()
                .map(|(i, title)| {
                    let mut b = button(title())
                        .plain()
                        .selected(move || selected.get() == i)
                        .action(move || {
                            selected.set(i);
                            if modal {
                                open.set(false);
                            }
                        });
                    if !drawer {
                        b = if i == 1 || suite {
                            b.image(res::vectors::heart)
                        } else if i == 0 {
                            b.icon(Symbol::Home)
                        } else {
                            b.icon(Symbol::Star)
                        };
                    }
                    if vertical {
                        b.min_height(48.).any()
                    } else {
                        b.grow(Dimension::Width).any()
                    }
                })
                .collect::<Vec<_>>();
            if drawer {
                scroll(column(items).align(HAlign::Leading))
                    .width(162.)
                    .grow(Dimension::Height)
                    .background(card())
                    .any()
            } else if vertical {
                column((
                    id.contains("Wide").then(|| {
                        button(str::menu())
                            .image(res::vectors::menu)
                            .plain()
                            .icon_only()
                            .action(move || expanded.set(!expanded.get_untracked()))
                    }),
                    column(items),
                ))
                .spacing(10.)
                .padding(6.)
                .background(card())
                .aligned(if id.contains("Bottom") {
                    Alignment::Bottom
                } else {
                    Alignment::Top
                })
                .grow(Dimension::Height)
                .any()
            } else {
                row(items)
                    .align(VAlign::Center)
                    .spacing(0.)
                    .height(if id.contains("Short") { 64. } else { 80. })
                    .grow(Dimension::Width)
                    .background(card())
                    .any()
            }
        },
    );
    if group == NavigationBar {
        return column((
            id.contains("Horizontal")
                .then(|| label(str::horizontal_note()).padding(16.)),
            nav,
        ))
        .spacing(32.)
        .grow(Dimension::Width)
        .any();
    }
    let content = if drawer && modal {
        column((
            label(move || {
                if open.get() {
                    str::swipe_close()
                } else {
                    str::swipe_open()
                }
            }),
            button(str::click_open()).prominent().action(toggle),
        ))
        .any()
    } else if drawer {
        label(str::application_content()).any()
    } else if suite {
        column((
            label(move || {
                str::suite(str::Suite {
                    r#type: if vertical {
                        str::rail().format()
                    } else {
                        str::bar().format()
                    },
                    state: if open.get() {
                        str::visible().format()
                    } else {
                        str::hidden().format()
                    },
                })
            }),
            button(str::show_navigation()).prominent().action(toggle),
        ))
        .any()
    } else if modal {
        button(move || {
            str::rail_page(
                [str::home(), str::search_label(), str::settings()][selected.get()].format(),
            )
        })
        .action(toggle)
        .any()
    } else if id.contains("Responsive") || id.contains("Arrangements") {
        label(move || {
            str::rail_state(if expanded.get() {
                str::expanded().format()
            } else {
                str::collapsed().format()
            })
        })
        .any()
    } else {
        spacer().any()
    };
    let content = content.aligned(Alignment::Center).grow(Dimension::Both);
    if vertical {
        row((nav, content)).grow(Dimension::Both).any()
    } else {
        column((content, nav)).grow(Dimension::Both).any()
    }
}

fn icon(text: LocalizedText, symbol: Symbol) -> AnyPiece {
    button(text)
        .plain()
        .icon(symbol)
        .icon_only()
        .action(|| {})
        .any()
}

fn favorite() -> AnyPiece {
    button(str::add_favorite())
        .plain()
        .image(res::vectors::heart)
        .icon_only()
        .action(|| {})
        .any()
}

pub(super) fn bar(group: Group, id: &'static str) -> AnyPiece {
    if group == BottomAppBars {
        let actions = if id.contains("Overflow") {
            vec![
                icon(str::back(), Symbol::Back),
                icon(str::forward(), Symbol::Forward),
                icon(str::add(), Symbol::Add),
                icon(str::check(), Symbol::Check),
                icon(str::edit(), Symbol::Edit),
                favorite(),
                menu_button(str::more(), menu_actions())
                    .icon(Symbol::More)
                    .icon_only()
                    .any(),
            ]
        } else if id.contains("FAB") {
            vec![
                icon(str::check(), Symbol::Check),
                icon(str::edit(), Symbol::Edit),
                spacer().any(),
                button(str::add())
                    .prominent()
                    .icon(Symbol::Add)
                    .icon_only()
                    .any(),
            ]
        } else {
            vec![
                button(str::menu())
                    .image(res::vectors::menu)
                    .icon_only()
                    .plain()
                    .action(|| {})
                    .any(),
                spacer().any(),
            ]
        };
        return row(actions)
            .align(VAlign::Center)
            .spacing(0.)
            .height(80.)
            .grow(Dimension::Width)
            .background(card())
            .any();
    }
    if group == FloatingToolbars {
        let expanded = Signal::new(true);
        let vertical = id.contains("Vertical");
        let floating = switch(
            move || expanded.get(),
            move |visible| {
                let add = button(str::add())
                    .icon(Symbol::Add)
                    .icon_only()
                    .prominent()
                    .action(move || {
                        if id.contains("Expandable") {
                            expanded.set(!expanded.get_untracked())
                        }
                    })
                    .any();
                let mut items = if !*visible {
                    vec![add]
                } else if id.contains("Fab") {
                    vec![
                        button(str::person())
                            .image(res::vectors::person)
                            .icon_only()
                            .plain()
                            .action(|| {})
                            .any(),
                        icon(str::edit(), Symbol::Edit),
                        favorite(),
                        icon(str::more(), Symbol::More),
                        add,
                    ]
                } else {
                    vec![
                        icon(str::check(), Symbol::Check),
                        icon(str::edit(), Symbol::Edit),
                        add,
                        icon(str::download(), Symbol::Down),
                        favorite(),
                    ]
                };
                if id.contains("Overflow") {
                    items.push(icon(str::up(), Symbol::Up));
                }
                let strip = if vertical {
                    column(items).spacing(0.).any()
                } else {
                    row(items).spacing(0.).any()
                };
                strip.padding(8.).background(card()).corner_radius(28.)
            },
        );
        let anchor = if id.contains("Centered") {
            Alignment::Center
        } else if vertical {
            Alignment::Trailing
        } else {
            Alignment::Bottom
        };
        return scroll(label(str::lorem()).padding(16.).grow(Dimension::Width))
            .grow(Dimension::Both)
            .overlay_aligned(anchor, floating.padding(12.))
            .any();
    }
    let text = if id.starts_with("Medium") {
        str::medium_bar()
    } else if id.starts_with("Large") {
        str::large_bar()
    } else if id.starts_with("Custom") {
        str::expanded_bar()
    } else if id.starts_with("SimpleCenter") {
        str::centered_bar()
    } else if id.starts_with("Pinned") {
        str::top_bar()
    } else {
        str::simple_bar()
    };
    let title = column((
        label(text).font(Font::System(22.)),
        id.contains("Subtitle").then(|| label(str::subtitle())),
        id.contains("Custom")
            .then(|| label(str::expanded_subtitle())),
    ))
    .align(if id.contains("Center") {
        HAlign::Center
    } else {
        HAlign::Leading
    })
    .grow(Dimension::Width);
    let actions = if id.contains("Adaptive") {
        menu_button(
            str::more(),
            [
                str::attachment(),
                str::edit(),
                str::star(),
                str::snooze(),
                str::mark_unread(),
            ]
            .into_iter()
            .map(|t| menu_item(t).action(|| {}))
            .collect::<Vec<_>>(),
        )
        .icon(Symbol::More)
        .icon_only()
        .any()
    } else {
        favorite()
    };
    let bar = row((
        button(str::menu())
            .image(res::vectors::menu)
            .icon_only()
            .plain()
            .action(|| {})
            .any(),
        title,
        actions,
        id.starts_with("Pinned")
            .then(|| icon(str::star(), Symbol::Star)),
    ))
    .align(VAlign::Center)
    .min_height(64.)
    .grow(Dimension::Width);
    let numbers = (0..=75)
        .map(|i| label(str::number(i as i64)).any())
        .collect::<Vec<_>>();
    column((
        bar,
        scroll(
            column(numbers)
                .spacing(8.)
                .align(HAlign::Leading)
                .padding(16.)
                .grow(Dimension::Width),
        )
        .grow(Dimension::Both),
    ))
    .grow(Dimension::Both)
    .any()
}

fn static_list(id: &str) -> AnyPiece {
    let rows = match id {
        "LegacyOneLineListItem" => vec![(None, str::legacy_one(), None)],
        "LegacyTwoLineListItem" => vec![(None, str::legacy_two(), Some(str::secondary()))],
        "LegacyThreeLineListItemWithOverlineAndSupporting" => vec![(
            Some(str::legacy_overline()),
            str::three_line(),
            Some(str::secondary()),
        )],
        "LegacyThreeLineListItemWithExtendedSupporting" => {
            vec![(None, str::three_line(), Some(str::secondary_long()))]
        }
        _ => vec![
            (None, str::one_line(), None),
            (None, str::two_line(), Some(str::supporting())),
            (
                Some(str::overline()),
                str::three_line(),
                Some(str::supporting()),
            ),
            (None, str::another_three(), Some(str::supporting_long())),
        ],
    };
    let rows = rows
        .into_iter()
        .map(|(over, text, detail)| {
            let meta = id.starts_with("Legacy") && detail.is_some();
            let item = row((
                heart(),
                column((
                    over.map(|t| label(t).font(Font::System(12.))),
                    label(text).font(Font::System(16.)),
                    detail.map(|t| label(t).color(muted())),
                ))
                .align(HAlign::Leading)
                .spacing(2.)
                .grow(Dimension::Width),
                meta.then(|| label(str::meta())),
            ))
            .spacing(16.)
            .align(VAlign::Center)
            .padding(16.)
            .grow(Dimension::Width);
            if id.starts_with("Segmented") {
                item.background(card()).corner_radius(10.).any()
            } else {
                column((item, divider())).spacing(0.).any()
            }
        })
        .collect::<Vec<_>>();
    column(rows).spacing(2.).grow(Dimension::Width).any()
}

pub(super) fn list_rows(id: &'static str) -> AnyPiece {
    if id.starts_with("Legacy") || id.ends_with("ListItems") {
        return static_list(id);
    }
    if id.contains("Expansion") {
        let expanded = Signal::new(false);
        let children = (1..=3)
            .map(|i| {
                let checked = Signal::new(false);
                when(
                    move || expanded.get(),
                    move || {
                        labeled(
                            str::child(i as i64),
                            toggle(checked).style(ToggleStyle::Checkbox),
                        )
                        .padding(16.)
                        .background(card())
                    },
                )
                .any()
            })
            .collect::<Vec<_>>();
        return column((
            button(str::expand())
                .image(res::vectors::heart)
                .action(move || expanded.set(!expanded.get_untracked())),
            column(children),
        ))
        .padding(16.)
        .grow(Dimension::Width)
        .any();
    }
    let selection = Signal::new(0_i64);
    let mode = Signal::new(false);
    let rows = (1..=if id.contains("Segmented") { 4 } else { 3 })
        .map(|i| {
            let checked = Signal::new(false);
            let clicks = Signal::new(0_i64);
            let child = id.contains("Child");
            let long = id.contains("LongClick");
            let multi = id.contains("Multi");
            let single = id.contains("Single");
            let press = move || {
                if single {
                    selection.set(i)
                } else if multi || mode.get_untracked() {
                    checked.set(!checked.get_untracked())
                } else if !child {
                    clicks.set(clicks.get_untracked() + 1)
                }
            };
            let leading = if single {
                button(str::item(i))
                    .icon(move || {
                        if selection.get() == i {
                            Symbol::CircleFilled
                        } else {
                            Symbol::Circle
                        }
                    })
                    .plain()
                    .icon_only()
                    .selected(move || selection.get() == i)
                    .action(press)
                    .any()
            } else {
                switch(
                    move || multi || mode.get(),
                    move |editing| {
                        if *editing {
                            toggle(checked).style(ToggleStyle::Checkbox).any()
                        } else {
                            icon(str::home(), Symbol::Home)
                        }
                    },
                )
                .any()
            };
            let details = column((
                label(str::item(i)),
                label(if child {
                    str::trailing_action()
                } else if long {
                    str::long_click()
                } else {
                    str::additional_info()
                })
                .color(muted())
                .grow(Dimension::Width),
            ))
            .align(HAlign::Leading)
            .spacing(3.)
            .grow(Dimension::Width)
            .on_tap(press);
            let trailing = if child {
                favorite()
            } else if multi || single {
                heart().any()
            } else {
                label(move || str::number(clicks.get())).any()
            };
            let mut line = row((leading, details, trailing))
                .spacing(12.)
                .align(VAlign::Center)
                .padding(12.)
                .grow(Dimension::Width);
            if long {
                line = line.on_long_press(move |_| {
                    mode.set(!mode.get_untracked());
                    checked.set(mode.get_untracked());
                });
            }
            if id.contains("Segmented") {
                line.background(card()).corner_radius(8.).any()
            } else {
                column((line, divider())).spacing(0.).any()
            }
        })
        .collect::<Vec<_>>();
    column(rows).spacing(2.).grow(Dimension::Width).any()
}

pub(super) fn refresh(id: &str) -> AnyPiece {
    let pending = Signal::new(false);
    let count = Signal::new(15_i64);
    watch(
        move || pending.get(),
        move |&busy, _| {
            if busy {
                day::task(async move {
                    day::sleep(5000).await;
                    count.set(count.get_untracked() + 5);
                    pending.set(false);
                });
            }
        },
    );
    let header = if id.contains("Scaling")
        || id.contains("CustomState")
        || id.contains("LoadingIndicatorPull")
    {
        str::top_bar()
    } else {
        str::title()
    };
    let rows = switch(
        move || count.get(),
        move |n| {
            column(
                (1..=*n)
                    .rev()
                    .map(|i| label(str::item(i)).padding(16.).any())
                    .collect::<Vec<_>>(),
            )
            .align(HAlign::Leading)
            .grow(Dimension::Width)
        },
    );
    column((
        row((
            title(header, 22.),
            button(str::refresh())
                .plain()
                .icon(Symbol::Refresh)
                .icon_only()
                .action(move || pending.set(true)),
        ))
        .padding(12.)
        .grow(Dimension::Width),
        pull_to_refresh(pending, scroll(rows)).grow(Dimension::Both),
    ))
    .grow(Dimension::Both)
    .any()
}
