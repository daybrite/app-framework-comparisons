//! Day counterparts of the pinned AndroidX samples. Keep labels, example data,
//! initial state and composition in sync with the Kotlin sources.
use super::*;
use Group::*;
mod buttons;
mod forms;
mod navigation;

fn menu_actions() -> Vec<MenuEntry> {
    vec![
        menu_item(str::edit()).icon(Symbol::Edit).action(|| {}),
        menu_item(str::settings())
            .icon(Symbol::Settings)
            .action(|| {}),
        menu_separator(),
        menu_item(str::send_feedback())
            .icon(Symbol::Mail)
            .action(|| {}),
    ]
}

fn menus(id: &'static str) -> AnyPiece {
    if id.contains("Exposed") {
        let input = if id.contains("Editable") {
            let choices = Signal::new(
                catalog::VERSIONS
                    .iter()
                    .map(|s| s().format())
                    .collect::<Vec<_>>(),
            );
            combo_box(choices, Signal::new(String::new()))
                .grow(Dimension::Width)
                .any()
        } else {
            picker(
                Signal::new(0_usize),
                catalog::VERSIONS
                    .iter()
                    .take(5)
                    .enumerate()
                    .map(|(i, s)| (i, s()))
                    .collect::<Vec<_>>(),
            )
            .grow(Dimension::Width)
            .any()
        };
        return column((label(str::label()), input))
            .align(HAlign::Leading)
            .width(280.)
            .any();
    }
    let actions = if id.contains("Cascading") {
        let submenu = |name, labels: Vec<LocalizedText>| {
            sub_menu(
                name,
                labels
                    .into_iter()
                    .map(|s| menu_item(s).action(|| {}))
                    .collect::<Vec<_>>(),
            )
        };
        vec![
            submenu(
                str::text(),
                vec![str::bold(), str::italic(), str::underline()],
            ),
            submenu(
                str::align(),
                vec![str::left(), str::center(), str::right(), str::justify()],
            ),
            submenu(
                str::line_spacing(),
                vec![
                    str::single(),
                    str::line_115(),
                    str::line_15(),
                    str::double(),
                ],
            ),
        ]
    } else if id.contains("Grouped") {
        [str::edit(), str::settings(), str::home(), str::more()]
            .into_iter()
            .map(|s| {
                let checked = Signal::new(false);
                menu_item(s)
                    .checked(checked)
                    .action(move || checked.set(!checked.get_untracked()))
            })
            .collect()
    } else if id.contains("Scroll") {
        (1..=30)
            .map(|i| {
                menu_item(str::item(i as i64))
                    .icon(Symbol::Edit)
                    .action(|| {})
            })
            .collect()
    } else {
        menu_actions()
    };
    menu_button(str::menu(), actions)
        .plain()
        .icon(Symbol::More)
        .icon_only()
        .any()
}

fn gallery(id: &'static str) -> AnyPiece {
    use res::images;
    let assets = [
        images::carousel_image_1,
        images::carousel_image_2,
        images::carousel_image_3,
        images::carousel_image_4,
        images::carousel_image_5,
    ];
    let state = Signal::new(PagerState {
        order: (0..assets.len()).collect(),
        selected: 0,
        epoch: 1,
    });
    let all = Signal::new(false);
    let pages = assets
        .iter()
        .cloned()
        .map(|asset| {
            image(asset)
                .fill()
                .decorative()
                .grow(Dimension::Both)
                .corner_radius(20.)
                .any()
        })
        .collect();
    let gallery = pager(state, Signal::new(false), pages, move |i| {
        let mut s = state.get_untracked();
        if s.selected != i {
            s.selected = i;
            state.set(s);
        }
    })
    .height(205.)
    .grow(Dimension::Width);
    column((
        gallery,
        id.contains("ShowAll")
            .then(|| button(str::show_all_images()).action(move || all.set(true))),
        cover(all, move |_| {
            scroll(
                column(
                    assets
                        .iter()
                        .cloned()
                        .map(|asset| {
                            image(asset)
                                .fill()
                                .decorative()
                                .height(205.)
                                .grow(Dimension::Width)
                                .any()
                        })
                        .collect::<Vec<_>>(),
                )
                .spacing(12.),
            )
            .grow(Dimension::Both)
        })
        .sheet(),
    ))
    .spacing(8.)
    .grow(Dimension::Width)
    .any()
}

fn cards(id: &str) -> AnyPiece {
    let clickable = id.contains("Clickable");
    let mut card = label(if clickable {
        str::clickable()
    } else {
        str::card_content()
    })
    .aligned(Alignment::Center)
    .frame(180., 100.)
    .background(if id.contains("Outlined") {
        surface()
    } else {
        card()
    })
    .corner_radius(12.);
    if id.contains("Outlined") {
        card = card.border(muted(), 1.);
    }
    if id.contains("Elevated") {
        card = card.shadow(Shadow::new(Color::hex(0).with_alpha(0.2), 4.).offset(0., 2.));
    }
    if clickable {
        card = card
            .on_tap(|| {})
            .a11y(|a| a.role(Role::Button).label(str::clickable()));
    }
    card.any()
}

fn tooltip(id: &'static str) -> AnyPiece {
    let rich = id.contains("Rich");
    let manual = id.contains("Manual");
    let open = Signal::new(false);
    let help = if rich {
        str::permissions()
    } else if manual {
        str::add_list()
    } else {
        str::add_favorite()
    };
    let mut anchor = button(help.clone()).plain().icon_only();
    anchor = if rich {
        anchor.icon(Symbol::Info)
    } else if manual {
        anchor.icon(Symbol::Add)
    } else {
        anchor.image(res::vectors::heart)
    };
    let anchor = anchor
        .action(move || {
            if rich {
                open.set(true)
            }
        })
        .tooltip(help.clone())
        .popover(open, move || {
            if !rich {
                return label(help.clone()).padding(10.).any();
            }
            column((
                title(str::permissions(), 16.),
                label(str::permission_details()).grow(Dimension::Width),
                button(str::request_access())
                    .plain()
                    .action(move || open.set(false)),
            ))
            .align(HAlign::Leading)
            .spacing(6.)
            .padding(12.)
            .width(280.)
            .any()
        });
    column((
        anchor,
        manual.then(|| button(str::display_tooltip()).action(move || open.set(true))),
    ))
    .align(HAlign::Center)
    .spacing(12.)
    .any()
}

fn snackbar(id: &'static str) -> AnyPiece {
    let n = Signal::new(0_i64);
    let open = Signal::new(false);
    let custom = id.contains("Custom");
    let multiline = id.contains("Multiline");
    let coroutine = id.contains("Coroutines");
    let body = if custom {
        str::custom_demo()
    } else if multiline {
        str::multiline_demo()
    } else if coroutine {
        str::snackbar_demo()
    } else {
        str::body_content()
    };
    let show = button(str::show_snackbar()).action(move || {
        let count = n.get_untracked() + 1;
        n.set(count);
        if id.contains("Simple") {
            toast(str::snackbar(count));
        } else {
            open.set(true);
        }
    });
    let message = when(
        move || open.get(),
        move || {
            row((
                label(move || {
                    if multiline {
                        str::long_message()
                    } else {
                        str::snackbar(n.get())
                    }
                })
                .grow(Dimension::Width),
                (!multiline).then(|| {
                    button(move || {
                        if custom {
                            if n.get() % 2 == 1 {
                                str::error()
                            } else {
                                str::ok()
                            }
                        } else if coroutine {
                            str::action_on(n.get())
                        } else {
                            str::action()
                        }
                    })
                    .plain()
                    .action(move || open.set(false))
                }),
            ))
            .align(VAlign::Center)
            .padding(12.)
            .background(card())
            .corner_radius(8.)
            .grow(Dimension::Width)
            .on_tap(move || open.set(false))
        },
    );
    label(body)
        .aligned(Alignment::Center)
        .grow(Dimension::Both)
        .overlay_aligned(
            Alignment::BottomTrailing,
            column((show, message)).align(HAlign::Trailing).padding(16.),
        )
        .any()
}

fn progress_demo(group: Group, id: &str) -> AnyPiece {
    let loading = group == LoadingIndicators;
    if id.contains("Indeterminate") || (loading && !id.contains("Determinate")) {
        return spinner().large().any();
    }
    let value = Signal::new(if loading { 0. } else { 0.1_f64 });
    column((
        progress(value).grow(Dimension::Width),
        label(if loading {
            str::set_loading()
        } else {
            str::set_progress()
        })
        .padding(Insets::new(30., 0., 0., 0.)),
        slider(value).grow(Dimension::Width),
    ))
    .align(HAlign::Center)
    .spacing(0.)
    .width(300.)
    .any()
}

fn sliders(id: &str) -> AnyPiece {
    let value = Signal::new(0.0_f64);
    let bounds = if id.contains("Centered") {
        -50.0..=50.0
    } else if id == "SliderSample" {
        0.0..=1.0
    } else {
        0.0..=100.0
    };
    let mut control = slider(value).range(bounds);
    if id.contains("Steps") || id.contains("Vertical") {
        control = control.step(10.);
    }
    column((
        label(move || day::format_decimal(value.get(), 2)),
        control.grow(Dimension::Width),
    ))
    .align(HAlign::Leading)
    .spacing(0.)
    .padding(Insets::new(0., 16., 0., 16.))
    .grow(Dimension::Width)
    .any()
}

pub fn example(group: Group, id: &'static str) -> AnyPiece {
    let choice = Signal::new(0_usize);
    match group {
        Buttons | IconButtons | ToggleButtons => buttons::sample(group, id),
        Checkboxes | Switches => {
            let on = Signal::new(true);
            if group == Switches {
                return toggle(on)
                    .a11y(|a| {
                        a.label(if id.contains("Icon") {
                            str::demo_icon()
                        } else {
                            str::demo()
                        })
                    })
                    .any();
            }
            let check = toggle(on)
                .style(ToggleStyle::Checkbox)
                .a11y(|a| a.label(str::option_selection()));
            if id.contains("Text") {
                row((
                    check,
                    label(str::option_selection()).on_tap(move || on.set(!on.get_untracked())),
                ))
                .spacing(16.)
                .align(VAlign::Center)
                .padding(16.)
                .grow(Dimension::Width)
                .any()
            } else {
                check.any()
            }
        }
        RadioButtons => {
            if id.contains("Group") {
                picker(
                    choice,
                    [(0, str::calls()), (1, str::missed()), (2, str::friends())],
                )
                .inline()
                .grow(Dimension::Width)
                .any()
            } else {
                row([0, 1]
                    .map(|i| {
                        button(str::localized_description())
                            .plain()
                            .icon(move || {
                                if choice.get() == i {
                                    Symbol::CircleFilled
                                } else {
                                    Symbol::Circle
                                }
                            })
                            .icon_only()
                            .selected(move || choice.get() == i)
                            .action(move || choice.set(i))
                            .any()
                    })
                    .into_iter()
                    .collect::<Vec<_>>())
                .any()
            }
        }
        SegmentedButtons | ButtonGroups => buttons::grouped(group, id),
        Sliders => sliders(id),
        LoadingIndicators if id.contains("PullToRefresh") => navigation::refresh(id),
        ProgressIndicators | LoadingIndicators => progress_demo(group, id),
        DatePickers => forms::dates(id),
        TimePickers => forms::times(id),
        Dialogs => forms::dialogs(id),
        BottomSheets => forms::sheets(),
        TextFields => forms::field(id),
        SearchBars => forms::search(id),
        Menus => menus(id),
        Snackbars => snackbar(id),
        Tooltips => tooltip(id),
        SplitButtons => buttons::split(id),
        Badge => navigation::badge(),
        Adaptive
        | NavigationBar
        | NavigationDrawer
        | NavigationRail
        | NavigationSuiteScaffold
        | Tabs => navigation::navigation(group, id),
        TopAppBar | BottomAppBars | FloatingToolbars => navigation::bar(group, id),
        ExtendedFloatingActionButton | FloatingActionButtons | FloatingActionButtonMenu => {
            buttons::floating(group, id)
        }
        Carousel => gallery(id),
        Card => cards(id),
        Chips => buttons::chips(id),
        Lists => navigation::list_rows(id),
        PullToRefreshIndicators => navigation::refresh(id),
        Typography => {
            let custom = id.contains("Custom");
            column((
                label(if custom {
                    str::cursive_display()
                } else {
                    str::display_large()
                })
                .font(Font::System(57.)),
                label(if custom {
                    str::monospace_label()
                } else {
                    str::label_large()
                })
                .font(Font::System(14.))
                .weight(FontWeight::Semibold),
                label(if custom {
                    str::cursive_body()
                } else {
                    str::body_large()
                })
                .font(Font::System(16.)),
            ))
            .align(HAlign::Leading)
            .spacing(0.)
            .any()
        }
        ScrollField | Transitions => unreachable!("missing entries have no live control"),
    }
}
