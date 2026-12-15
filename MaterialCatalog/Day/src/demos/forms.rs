use super::*;

fn check(text: LocalizedText, checked: Signal<bool>) -> impl Piece {
    let name = text.clone();
    row((
        toggle(checked)
            .style(ToggleStyle::Checkbox)
            .a11y(move |a| a.label(name.clone())),
        label(text).on_tap(move || checked.set(!checked.get_untracked())),
    ))
    .align(VAlign::Center)
    .spacing(10.)
}

fn connected() -> AnyPiece {
    let first = Signal::new(false);
    let last = Signal::new(false);
    let field = |error: Signal<bool>, name: Text, invalid: Text| {
        column((
            text_field(Signal::new(String::new()))
                .placeholder(move || if error.get() { invalid() } else { name() })
                .grow(Dimension::Width),
            when(
                move || error.get(),
                || label(str::invalid()).color(palette(0xba1a1a, 0xffb4ab)),
            ),
        ))
        .align(HAlign::Leading)
    };
    column((
        field(first, str::first_name, str::first_invalid),
        field(last, str::last_name, str::last_invalid),
        check(str::first_error(), first),
        check(str::last_error(), last),
    ))
    .align(HAlign::Leading)
    .width(280.)
    .any()
}

pub(super) fn field(id: &'static str) -> AnyPiece {
    if id.contains("Connected") {
        return connected();
    }
    if id.contains("TextArea") {
        return text_area(Signal::new(str::lorem().format()))
            .placeholder(str::label())
            .height(120.)
            .width(280.)
            .any();
    }
    let initial = id.contains("Initial");
    let value = Signal::new(if initial {
        str::initial().format()
    } else {
        String::new()
    });
    let password = id.contains("Password");
    let hidden = Signal::new(true);
    let icons = id.contains("Icons");
    let error = id.contains("Error");
    let prefix = id.contains("Prefix");
    let show_hint = Signal::new(false);
    let focused = Signal::new(false);
    let hint = move || {
        if password {
            str::password()
        } else if error {
            if value.get().encode_utf16().count() > 10 {
                str::username_error()
            } else {
                str::username()
            }
        } else if id.contains("Placeholder") {
            if show_hint.get() || focused.get() {
                str::email_example()
            } else {
                str::email()
            }
        } else if prefix && (show_hint.get() || focused.get()) {
            str::domain()
        } else if id.contains("Transform") {
            str::phone()
        } else {
            str::label()
        }
    };
    let mut input = text_field(value).placeholder(hint);
    if password {
        input = input.secure(hidden);
    }
    if id.contains("Outlined") {
        input = input.outlined();
    }
    if icons {
        input = input.leading_icon(res::vectors::heart);
    }
    if id.contains("HideKeyboard") {
        input = input.on_submit(move || focused.set(false));
    }
    if initial {
        let select = Trigger::new();
        input = input.select(select, || ..);
        watch(
            move || focused.get(),
            move |&active, _| {
                if active {
                    select.notify()
                }
            },
        );
    }
    let show_affixes =
        move || prefix && (show_hint.get() || focused.get() || !value.get().is_empty());
    column((
        (prefix || id.contains("Placeholder")).then(|| check(str::show_placeholder(), show_hint)),
        row((
            when(show_affixes, || label(str::prefix())),
            input.focused(focused).grow(Dimension::Width),
            when(show_affixes, || label(str::suffix())),
            icons.then(|| {
                button(str::clear())
                    .plain()
                    .icon(Symbol::Close)
                    .icon_only()
                    .action(move || value.set(String::new()))
            }),
            password.then(|| {
                button(move || {
                    if hidden.get() {
                        str::show_password()
                    } else {
                        str::hide_password()
                    }
                })
                .image(res::vectors::visibility)
                .icon_only()
                .plain()
                .selected(move || !hidden.get())
                .action(move || hidden.set(!hidden.get_untracked()))
            }),
        ))
        .spacing(2.)
        .align(VAlign::Center)
        .grow(Dimension::Width),
        error.then(|| {
            row((
                when(
                    move || value.get().encode_utf16().count() > 10,
                    || label(str::too_long()).color(palette(0xba1a1a, 0xffb4ab)),
                ),
                spacer(),
                label(move || str::limit(value.get().encode_utf16().count() as i64)),
            ))
            .grow(Dimension::Width)
        }),
        id.contains("Supporting").then(|| {
            label(str::supporting_text())
                .color(muted())
                .grow(Dimension::Width)
        }),
    ))
    .align(HAlign::Leading)
    .spacing(6.)
    .width(280.)
    .any()
}

pub(super) fn search(id: &'static str) -> AnyPiece {
    let q = Signal::new(String::new());
    let active = Signal::new(false);
    let results = switch(
        move || active.get(),
        move |expanded| {
            if !*expanded && id.contains("Simple") {
                return column(()).any();
            }
            let rows = if *expanded {
                (0..10)
                    .map(|i| {
                        column((
                            button(str::suggestion(i as i64))
                                .plain()
                                .icon(Symbol::Star)
                                .action(move || {
                                    q.set(str::suggestion(i as i64).format());
                                    active.set(false);
                                }),
                            label(str::additional_info()).color(muted()),
                        ))
                        .align(HAlign::Leading)
                        .padding(8.)
                        .any()
                    })
                    .collect::<Vec<_>>()
            } else {
                (0..100)
                    .map(|i| label(str::search_text(i as i64)).padding(16.).any())
                    .collect()
            };
            scroll(column(rows).align(HAlign::Leading).grow(Dimension::Width))
                .grow(Dimension::Both)
                .any()
        },
    );
    column((
        search_field(q)
            .placeholder(str::search_label())
            .focused(active)
            .grow(Dimension::Width),
        results.grow(Dimension::Both),
    ))
    .padding(12.)
    .grow(Dimension::Both)
    .any()
}

pub(super) fn dialogs(id: &'static str) -> AnyPiece {
    let show = move || {
        day::task(async move {
            let basic = id.starts_with("Basic");
            let mut dialog = alert(if basic {
                str::dialog_text()
            } else {
                str::title()
            });
            if !basic {
                dialog = dialog
                    .message(if id.contains("Icon") {
                        str::dialog_text()
                    } else {
                        str::dialog_default()
                    })
                    .cancel(str::dismiss());
            }
            dialog.button(str::confirm(), ()).present().await;
        });
    };
    show();
    button(str::open_dialog()).prominent().action(show).any()
}

pub(super) fn sheets() -> AnyPiece {
    let skip = Signal::new(false);
    let half = Signal::new(false);
    let large = Signal::new(false);
    let sheet = |open: Signal<bool>| {
        let rows = (0..25)
            .map(|i| {
                row((
                    vector(res::vectors::heart).frame(24., 24.).decorative(),
                    label(str::item(i as i64)),
                ))
                .spacing(16.)
                .padding(14.)
                .any()
            })
            .collect::<Vec<_>>();
        scroll(
            column((
                button(str::hide_sheet())
                    .prominent()
                    .action(move || open.set(false)),
                text_field(Signal::new(String::new()))
                    .placeholder(str::text_field())
                    .grow(Dimension::Width),
                column(rows).align(HAlign::Leading).grow(Dimension::Width),
            ))
            .spacing(8.)
            .padding(16.)
            .grow(Dimension::Width),
        )
        .grow(Dimension::Both)
    };
    column((
        check(str::skip_partial(), skip),
        button(str::show_sheet()).prominent().action(move || {
            if skip.get_untracked() {
                large.set(true)
            } else {
                half.set(true)
            }
        }),
        cover(half, move |_| sheet(half)).half_sheet(),
        cover(large, move |_| sheet(large)).large_sheet(),
    ))
    .align(HAlign::Center)
    .spacing(4.)
    .any()
}

pub(super) fn dates(id: &'static str) -> AnyPiece {
    let basic = id == "DatePickerSample";
    let input = id.contains("Input");
    let date = Signal::new(if basic {
        DayDate::new(2020, 1, 4).unwrap()
    } else {
        DayDate::today_local()
    });
    let timestamp = move || {
        let ms = (date.get().to_epoch_days() * 86_400_000).to_string();
        if input {
            str::entered_date(ms)
        } else {
            str::selected_date(ms)
        }
    };
    if id.contains("Dialog") {
        let open = Signal::new(true);
        return column((
            button(str::category_datepickers()).action(move || open.set(true)),
            cover(open, move |_| {
                column((
                    date_picker(date).inline(),
                    row((
                        button(str::cancel())
                            .plain()
                            .action(move || open.set(false)),
                        button(str::ok()).plain().action(move || {
                            open.set(false);
                            toast(timestamp());
                        }),
                    )),
                ))
                .padding(16.)
            })
            .sheet(),
        ))
        .any();
    }
    let mut calendar = date_picker(date);
    if !input {
        calendar = calendar.inline();
    }
    if id.contains("Selectable") {
        calendar = calendar.min(DayDate::new(2023, 1, 1).unwrap());
    }
    scroll(
        column((
            calendar,
            label(timestamp),
            basic.then(|| {
                button(str::today())
                    .prominent()
                    .action(move || date.set(DayDate::today_local()))
            }),
        ))
        .align(HAlign::Center)
        .padding(16.)
        .spacing(8.)
        .grow(Dimension::Width),
    )
    .grow(Dimension::Both)
    .any()
}

pub(super) fn times(id: &'static str) -> AnyPiece {
    let time = Signal::new(DayTime::from_seconds_of_day(0));
    if id.contains("Uncontained") {
        return time_picker(time).inline().any();
    }
    let title = if id.contains("Scroll") {
        str::set_scroll()
    } else if id.contains("Vibrant") && id.contains("Switchable") {
        str::set_switchable()
    } else if id == "VibrantTimeInputSample" {
        str::set_input()
    } else {
        str::set_time()
    };
    let open = Signal::new(false);
    column((
        button(title).prominent().action(move || open.set(true)),
        cover(open, move |_| {
            column((
                time_picker(time).inline(),
                row((
                    button(str::cancel())
                        .plain()
                        .action(move || open.set(false)),
                    button(str::ok()).plain().action(move || {
                        open.set(false);
                        toast(str::entered_time(time.get_untracked().to_string()));
                    }),
                )),
            ))
            .align(HAlign::Center)
            .padding(16.)
        })
        .sheet(),
    ))
    .any()
}
