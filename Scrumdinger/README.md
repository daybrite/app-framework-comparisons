# Scrumdinger

[Apple’s Scrumdinger tutorial](SwiftUI/) follows a team from scheduling a daily scrum to timing each speaker. The [Day implementation](Day/) starts with Apple’s preview data. To see the same three teams in SwiftUI, [enter them once](#matching-the-screens).

## Release size and source code

| Implementation | Language | Code lines | iOS .app | Android APK |
| --- | --- | ---: | ---: | ---: |
| [SwiftUI](SwiftUI/) | Swift | 911 | 1.48 MiB | — |
| [Day](Day/) | Rust | 1,132 | 9.33 MiB | 9.34 MiB |

We measured the uncompressed arm64 iOS app bundle and the full Android APK with only `arm64-v8a` native libraries. The [line counts](../DAY-MOBILE.md#source-counts) exclude tests, previews, comments and blank lines. Shared Rust code counts once.

The Swift count includes Apple’s three tutorial packages. The Day app includes its Rust sample data. Apple’s app uses SwiftData, speech transcription and a speaker-change sound. The Day version saves records locally and runs without microphone access.

## Daily Scrums

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Daily Scrums](screenshots/home-swiftui.png) | ![Day · iOS · Daily Scrums](screenshots/home-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Daily Scrums](screenshots/home-day-android.png)

</details>

Each colored row shows a team, an attendee count and the meeting length. Scroll up to collapse the large title. SwiftUI uses a navigation link for the row. Day places the artwork inside a [button](https://daybrite.dev/docs/reference/buttons) and sets the [title mode](https://daybrite.dev/docs/reference/navigation) on the navigation stack.

**SwiftUI** · [ScrumsView.swift](SwiftUI/Scrumdinger/Views/ScrumsView.swift#L14-L20)

```swift
List(scrums) { scrum in
    NavigationLink(destination: DetailView(scrum: scrum)) {
        CardView(scrum: scrum)
    }
    .listRowBackground(scrum.theme.mainColor)
}
.navigationTitle("Daily Scrums")
```

**Day** · [lib.rs](Day/src/lib.rs#L190-L200)

```rust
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
```

## The Design meeting

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · The Design meeting](screenshots/design-swiftui.png) | ![Day · iOS · The Design meeting](screenshots/design-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · The Design meeting](screenshots/design-day-android.png)

</details>

Open **Design** to find the meeting length, theme, attendees and history. **Edit** sits in the iPhone toolbar and in the Android overflow menu. The same Rust action opens the editor on either platform.

**SwiftUI** · [DetailView.swift](SwiftUI/Scrumdinger/Views/DetailView.swift#L58-L69)

```swift
.navigationTitle(scrum.title)
.toolbar {
    Button("Edit") {
        isPresentingEditView = true
    }
}
.sheet(isPresented: $isPresentingEditView) {
    NavigationStack {
        DetailEditView(scrum: scrum)
            .navigationTitle(scrum.title)
    }
}
```

**Day** · [lib.rs](Day/src/lib.rs#L434-L443)

```rust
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
```

## Editing a meeting

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Editing a meeting](screenshots/edit-swiftui.png) | ![Day · iOS · Editing a meeting](screenshots/edit-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Editing a meeting](screenshots/edit-day-android.png)

</details>

Move the slider to change the meeting length in whole minutes. The label updates alongside the thumb. Enter a name in **New Attendee** to enable the add button.

> **iOS symbol [tweak](https://daybrite.dev/docs/reference/tweaks).** [The symbol helper](Day/src/ios.rs#L46) sets the size and weight of SF Symbols, including the small filled plus next to **New Attendee**. The [add button](Day/src/editor.rs#L217) now uses [`Button::content`](https://daybrite.dev/docs/reference/buttons) and `.enabled()`. It no longer reconfigures a UIKit button. Day’s [navigation](https://daybrite.dev/docs/reference/navigation) and [text field](https://daybrite.dev/docs/reference/textfield) APIs control title sizes and field appearance.

**SwiftUI** · [DetailEditView.swift](SwiftUI/Scrumdinger/Views/DetailEditView.swift#L45-L48)

```swift
Slider(value: $lengthInMinutesAsDouble, in: 5...30, step: 1) {
    Text("Length")
}
.accessibilityValue("\(String(format: "%.0f", lengthInMinutesAsDouble)) minutes")
```

**Day** · [editor.rs](Day/src/editor.rs#L146-L153)

```rust
slider(minutes)
    .range(5.0..=30.0)
    .step(1.0)
    .a11y(move |a| {
        a.label(res::str::length())
            .value(res::str::minutes(minutes))
    })
    .grow(Dimension::Width),
```

## Adding a scrum

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Adding a scrum](screenshots/new-swiftui.png) | ![Day · iOS · Adding a scrum](screenshots/new-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Adding a scrum](screenshots/new-day-android.png)

</details>

Tap **+** on Daily Scrums. The new draft starts with an empty title, five minutes and the Sky theme. Both implementations use the same form for new and existing meetings. Day creates a draft each time the [sheet](https://daybrite.dev/docs/reference/cover) opens.

**SwiftUI** · [DetailEditView.swift](SwiftUI/Scrumdinger/Views/DetailEditView.swift#L23-L31)

```swift
init(scrum: DailyScrum?) {
    let scrumToEdit: DailyScrum
    if let scrum {
        scrumToEdit = scrum
        isCreatingScrum = false
    } else {
        scrumToEdit = DailyScrum(title: "", attendees: [], lengthInMinutes: 5, theme: .sky)
        isCreatingScrum = true
    }
```

**Day** · [editor.rs](Day/src/editor.rs#L101-L107)

```rust
cover(open, move |_| {
    let draft = id.map(|id| scrums.read(id)).unwrap_or_else(|| Scrum {
        title: String::new(),
        minutes: 5.,
        attendees: vec![],
        rgb: SKY,
    });
```

## Choosing a theme

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Choosing a theme](screenshots/theme-swiftui.png) | ![Day · iOS · Choosing a theme](screenshots/theme-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Choosing a theme](screenshots/theme-day-android.png)

</details>

Tap the color beside **Theme**. Apple’s [picker](SwiftUI/Scrumdinger/Views/ThemePicker.swift) shows the color names on their own backgrounds. Day builds each option from a swatch and a checkmark. Choosing a color updates the draft and returns to the form.

**SwiftUI** · [ThemePicker.swift](SwiftUI/Scrumdinger/Views/ThemePicker.swift#L12-L18)

```swift
Picker("Theme", selection: $selection) {
    ForEach(Theme.allCases) { theme in
        ThemeView(theme: theme)
            .tag(theme)
    }
}
.pickerStyle(.navigationLink)
```

**Day** · [editor.rs](Day/src/editor.rs#L71-L88)

```rust
button(name)
    .content(rows::item(
        row((
            swatch(rgb, true).grow(Dimension::Width),
            icon(Icon::Check, false)
                .opacity(move || if theme.get() == rgb { 1. } else { 0. }),
        ))
        .spacing(21.)
        .grow(Dimension::Width),
        58.333,
        (i > 0).then_some(20.),
    ))
    .selected(move || theme.get() == rgb)
    .action(move || {
        theme.set(rgb);
        path.set(vec![]);
    })
    .grow(Dimension::Width)
```

## Pixel differences on iPhone

The SwiftUI and Day captures of Daily Scrums differ on 0.18% of pixels below the status bar. The meeting screens also reflect the attendee order. SwiftData returned names in a different sequence from the preview array used in Day.

| Screen | Full screen below status bar | Focus area in points | Focus area |
| --- | ---: | ---: | ---: |
| Daily Scrums | 0.18% | 62–482 | 0.36% |
| Design | 2.08% | 62–400 | 2.05% |
| Edit Design | 2.29% | 62–399 | 2.27% |
| New Scrum | 1.00% | 62–462 | 2.03% |
| Theme | 3.15% | 62–852 | 3.04% |

Each SwiftUI and Day iPhone image is 1206 × 2622 pixels. We compared the original RGB values without scaling or alignment. A pixel counts once if any channel differs by more than 12 out of 255. Both regions span the full width. The first row starts at 62 points. The last row falls just before the end of the focus area, or 874 points for the full screen. Multiply these coordinates by three for pixels. The Design and Edit focus areas end above the attendee names. The Android captures use a different display and are shown for visual comparison only.

## Run the sample

Follow the [local setup instructions](../README.md#run-locally), then run these commands from the repository root. Use `--device` to select a simulator or emulator.

```sh
scripts/compare launch Scrumdinger SwiftUI
scripts/compare launch Scrumdinger Day --platform ios
scripts/compare launch Scrumdinger Day --platform android
```

## Matching the screens

A new installation of Apple's app starts empty. For a side-by-side recording,
use **+** in SwiftUI to enter the following scrums once. These are
[Apple's preview values](SwiftUI/Scrumdinger/Preview%20Content/DailyScrum+Sample.swift)
in the title order used by the app. Day starts with these values on a fresh install.

| Scrum | Minutes | Theme | Attendees |
| --- | ---: | --- | --- |
| App Dev | 5 | Orange | Katie, Gray, Euna, Luis, Darla |
| Design | 10 | Yellow | Cathy, Daisy, Simon, Jonathan |
| Web Dev | 5 | Poppy | Chella, Chris, Christina, Eden, Karla, Lindsey, Aga, Chad, Jenn, Sarah |

Use the same iPhone model, iOS release, language, appearance and text size.
Start on **Daily Scrums**, open **Web Dev**, scroll to **History**, then go
back. This sequence compares typography, card layout, scrolling and navigation
without requiring the meeting timer. For SwiftUI and Day, also compare
**Design → Edit → Theme**, then cancel the draft to keep the two data sets
unchanged.

## Attribution

Apple's project and the preview data and theme colors adapted from it are
covered by [Apple's license](SwiftUI/LICENSE/LICENSE.txt).
Original Daybrite resource files, including the English catalogs and Day icon,
are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
