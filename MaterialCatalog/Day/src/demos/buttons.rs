use super::*;
use catalog::ButtonIcon;

fn height(id: &str) -> f64 {
    if id.contains("XLarge") || id.contains("ExtraLarge") {
        136.
    } else if id.contains("Large") {
        96.
    } else if id.contains("Medium") {
        56.
    } else if id.contains("XSmall") {
        32.
    } else {
        40.
    }
}

// The standard Material button keeps its glyph and label small even when
// given a taller frame. Use Day's native button with sized passive content
// for the four AndroidX examples that specify both icon and container size.
#[cfg(feature = "material")]
fn sized_button(id: &str, title: Text) -> AnyPiece {
    let (glyph, font, gap, inset) = match id {
        "XSmallButtonWithIconSample" => (20., 14., 4., 12.),
        "MediumButtonWithIconSample" => (24., 16., 8., 24.),
        "LargeButtonWithIconSample" => (32., 24., 12., 48.),
        "XLargeButtonWithIconSample" => (40., 32., 16., 64.),
        _ => unreachable!(),
    };
    let fg = palette(0xffffff, 0x381e72);
    let vertical = (height(id) - glyph) / 2.;
    let content = row((
        vector(res::vectors::pencil).tint(fg).frame(glyph, glyph),
        label(title())
            .font(Font::System(font))
            .weight(if font > 16. {
                FontWeight::Regular
            } else {
                FontWeight::Medium
            })
            .color(fg)
            .id(day::id!(sample_button)),
    ))
    .align(VAlign::Center)
    .spacing(gap)
    .padding(Insets::new(vertical, inset, vertical, inset))
    .background(accent())
    .corner_radius(height(id) / 2.);
    button(title()).content(content).action(|| {}).any()
}

pub(super) fn sample(group: Group, id: &'static str) -> AnyPiece {
    let checked = Signal::new(false);
    let toggle = group == ToggleButtons || id.contains("Toggle");
    let mut b = if group == IconButtons {
        button(str::localized_description())
            .image(move || {
                if toggle && !checked.get() {
                    res::vectors::lock_outline
                } else {
                    res::vectors::lock
                }
            })
            .icon_only()
    } else {
        let (title, graphic) = catalog::sample_button(id);
        #[cfg(feature = "material")]
        if group == Buttons && matches!(graphic, ButtonIcon::Edit) && height(id) != 40. {
            return sized_button(id, title);
        }
        let b = button(title());
        match graphic {
            ButtonIcon::None => b,
            ButtonIcon::Edit => b.icon(Symbol::Edit),
            ButtonIcon::Heart => b.image(res::vectors::heart),
        }
    };
    b = if id.contains("Outlined") {
        b.bordered()
    } else if id.starts_with("Text") || (group == IconButtons && !id.contains("Filled")) {
        b.plain()
    } else if id.contains("Tonal") || id.contains("Elevated") {
        b
    } else {
        b.prominent()
    };
    if id.contains("Tinted") {
        b = b.icon_tint(accent());
    }
    if id.contains("XSmall") {
        b = b.compact();
    }
    if toggle {
        b = b.selected(checked);
    }
    // AndroidX uses empty onClick handlers on the non-toggle variants.
    let width = if group == IconButtons {
        height(id)
    } else if id.contains("XLarge") {
        260.
    } else if id.contains("Large") {
        196.
    } else if id.contains("Medium") {
        120.
    } else {
        0.
    };
    let sample = b
        .action(move || {
            if toggle {
                checked.set(!checked.get_untracked());
            }
        })
        .id(day::id!(sample_button))
        .min_width(width)
        .min_height(height(id));
    if group == IconButtons {
        sample.tooltip(str::localized_description()).any()
    } else {
        sample.any()
    }
}

pub(super) fn grouped(group: Group, id: &'static str) -> AnyPiece {
    let choice = Signal::new(0_usize);
    let vertical = id.contains("Vertical");
    let labels = if group == SegmentedButtons {
        if id.contains("SingleSelect") {
            return picker(
                choice,
                [(0, str::day_label()), (1, str::month()), (2, str::week())],
            )
            .segmented()
            .any();
        }
        vec![str::favorites(), str::trending(), str::saved()]
    } else if vertical {
        (1..=5).map(|i| str::numbered_button(i as i64)).collect()
    } else if id.contains("Connected") {
        vec![
            str::work(),
            str::restaurant(),
            str::coffee(),
            str::search_label(),
            str::home(),
        ]
    } else if id.contains("Custom") {
        vec![str::work(), str::restaurant(), str::home()]
    } else {
        (0..10).map(|i| str::number(i as i64)).collect()
    };
    if id.contains("SingleSelect") {
        return picker(choice, labels.into_iter().enumerate().collect::<Vec<_>>())
            .segmented()
            .grow(Dimension::Width)
            .any();
    }
    let actions = labels
        .into_iter()
        .enumerate()
        .map(|(i, text)| {
            let on = Signal::new(false);
            let mut b = button(text).compact();
            if vertical {
                b = b
                    .selected(move || choice.get() == i)
                    .action(move || choice.set(i));
            } else if id == "ButtonGroupSample" {
                b = b.prominent().action(|| {});
            } else {
                if group == SegmentedButtons {
                    b = b.icon([Symbol::Star, Symbol::Up, Symbol::Bookmark][i]);
                }
                b = b.selected(on).action(move || on.set(!on.get_untracked()));
            }
            b.any()
        })
        .collect::<Vec<_>>();
    if vertical {
        column(actions).spacing(2.).any()
    } else {
        row(actions)
            .spacing(2.)
            .fit(RowFit::Wrap { run_spacing: 4. })
            .any()
    }
}

pub(super) fn chips(id: &'static str) -> AnyPiece {
    let selected = Signal::new(false);
    if id.contains("Group") {
        let reflow = id.contains("Reflow");
        let mut chips = vec![if reflow {
            button(str::show_all())
                .icon(Symbol::Filter)
                .selected(selected)
                .action(move || selected.set(!selected.get_untracked()))
                .any()
        } else {
            menu_button(
                str::show_all(),
                (0..9)
                    .map(|i| menu_item(str::chip(i as i64)).action(|| {}))
                    .collect::<Vec<_>>(),
            )
            .icon(Symbol::Filter)
            .any()
        }];
        let labels: Vec<_> = if reflow {
            vec![
                str::blue(),
                str::yellow(),
                str::red(),
                str::orange(),
                str::black(),
                str::green(),
                str::white(),
                str::magenta(),
                str::gray(),
                str::transparent(),
            ]
        } else {
            (0..9).map(|i| str::chip(i as i64)).collect()
        };
        chips.extend(
            labels
                .into_iter()
                .map(|t| button(t).bordered().compact().action(|| {}).any()),
        );
        let line = row(chips).spacing(8.);
        return if reflow {
            line.fit(RowFit::Wrap { run_spacing: 8. }).any()
        } else {
            scroll(line)
                .horizontal()
                .height(56.)
                .grow(Dimension::Width)
                .any()
        };
    }
    let chip = if id.contains("Assist") {
        button(str::assist_chip())
            .icon(Symbol::Settings)
            .action(|| {})
    } else if id.contains("Input") {
        let b = button(str::input_chip())
            .selected(selected)
            .action(move || selected.set(!selected.get_untracked()));
        if id.contains("Avatar") || id.contains("Morphing") {
            b.image(res::vectors::person)
        } else {
            b
        }
    } else if id.contains("Filter") {
        return switch(
            move || selected.get(),
            move |on| {
                let mut b = button(str::filter_chip())
                    .selected(selected)
                    .compact()
                    .action(move || selected.set(!selected.get_untracked()));
                let both = id.contains("Elevated") && id.contains("Morphing");
                if *on {
                    b = b.icon(Symbol::Check);
                } else if id.contains("Leading") || both {
                    b = b.icon(Symbol::Home);
                }
                if !*on {
                    b = b.bordered();
                }
                row((
                    b,
                    (id.contains("Trailing") || both).then(|| {
                        button(str::filter_chip())
                            .icon(Symbol::Down)
                            .icon_only()
                            .plain()
                            .action(move || selected.set(!selected.get_untracked()))
                    }),
                ))
                .spacing(0.)
                .align(VAlign::Center)
            },
        )
        .any();
    } else {
        button(str::suggestion_chip()).action(|| {})
    };
    chip.bordered().compact().any()
}

pub(super) fn split(id: &'static str) -> AnyPiece {
    let on = Signal::new(false);
    let mut b = button(
        if id.contains("Large") || id.contains("Small") || id.contains("Medium") {
            str::label()
        } else if id.contains("WithIcon") {
            str::button_button()
        } else {
            str::my_button()
        },
    );
    if !id.contains("WithText") {
        b = b.icon(Symbol::Edit);
    }
    if id.contains("WithIcon") {
        b = b.icon_only();
    }
    if id.contains("Outlined") {
        b = b.bordered();
    } else if !id.contains("Tonal") && !id.contains("Elevated") {
        b = b.prominent();
    }
    let trailing = if id.contains("Dropdown") {
        menu_button(str::toggle_button(), menu_actions())
            .icon(Symbol::Down)
            .icon_only()
            .prominent()
            .any()
    } else {
        let mut t = button(str::toggle_button())
            .icon(move || if on.get() { Symbol::Up } else { Symbol::Down })
            .icon_only();
        if id.contains("Outlined") {
            t = t.bordered();
        } else if !id.contains("Tonal") && !id.contains("Elevated") {
            t = t.prominent();
        }
        t.action(move || {
            if !id.contains("UnCheckable") {
                on.set(!on.get_untracked())
            }
        })
        .any()
    };
    row((
        b.action(|| {}).min_height(height(id)),
        trailing.min_height(height(id)),
    ))
    .align(VAlign::Center)
    .spacing(2.)
    .any()
}

pub(super) fn floating(group: Group, id: &'static str) -> AnyPiece {
    let open = Signal::new(false);
    let menu = group == FloatingActionButtonMenu;
    let extended = group == ExtendedFloatingActionButton;
    let mut action = button(if menu {
        str::toggle_menu()
    } else if !extended {
        str::add()
    } else if id.contains("Large") {
        str::large_extended()
    } else if id.contains("Medium") {
        str::medium_extended()
    } else if id.contains("Small") {
        str::small_extended()
    } else {
        str::extended()
    })
    .plain()
    .action(move || {
        if menu {
            open.set(!open.get_untracked())
        }
    });
    if !id.contains("Text") {
        action = action.icon(move || {
            if open.get() {
                Symbol::Close
            } else {
                Symbol::Add
            }
        });
    }
    if !extended {
        action = action.icon_only();
    }
    let size = if id.contains("Large") {
        96.
    } else if id.contains("Medium") {
        80.
    } else if id.contains("Small") {
        40.
    } else {
        56.
    };
    let fab = action
        .min_height(size)
        .min_width(size)
        .padding(Insets::new(
            0.,
            if extended { 12. } else { 0. },
            0.,
            if extended { 12. } else { 0. },
        ))
        .background(palette(0xeaddff, 0x4f378b))
        .corner_radius(16.)
        .shadow(Shadow::new(Color::hex(0).with_alpha(0.18), 5.).offset(0., 3.));
    if !menu && !id.contains("Animated") {
        return fab.any();
    }
    let actions = when(
        move || open.get(),
        move || {
            let items = [
                str::reply(),
                str::reply_all(),
                str::forward(),
                str::snooze(),
                str::archive(),
                str::label(),
            ];
            column(
                items
                    .into_iter()
                    .map(|t| button(t).action(move || open.set(false)).any())
                    .collect::<Vec<_>>(),
            )
            .align(HAlign::Trailing)
        },
    );
    scroll(
        column(
            (0..100)
                .map(|i| label(str::list_item(i as i64)).padding(16.).any())
                .collect::<Vec<_>>(),
        )
        .align(HAlign::Leading)
        .grow(Dimension::Width),
    )
    .grow(Dimension::Both)
    .overlay_aligned(
        Alignment::BottomTrailing,
        column((actions, fab)).align(HAlign::Trailing).padding(16.),
    )
    .any()
}
