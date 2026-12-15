# Scrumdinger in Day

This Rust version of [Apple’s sample](../SwiftUI/) uses UIKit on iOS and Material on Android. Both versions share the meeting data, timer and editor.

See the [Day documentation](https://daybrite.dev/docs/), [release measurements](../../DAY-MOBILE.md) and [screens on iOS and Android](../).

## Run on iOS

Follow the [local Day build instructions](../../DAY-DEVELOPMENT.md). Run from this directory.

```sh
day launch -t ios-uikit --ios-simulator "Scrumdinger - Day" --day-src "$DAY_CHECKOUT" --detach
```

Replace the simulator name with the name or UDID of your booted device.
[Day.toml](Day.toml) lists both supported targets. Day generates the Xcode host under
`build/` using the checked-in [iOS runner](platform/ios/). Plain Cargo tests
use the mock backend.

## Run on Android

Use the same local Day CLI with the Android SDK, NDK, a JDK and a running
ARM64 emulator. Check the emulator serial with `adb devices`. Replace
`emulator-5580` below with that serial to target just that device.

```sh
rustup target add aarch64-linux-android
day launch -t android-material --android-device emulator-5580 --day-src "$DAY_CHECKOUT" --detach
```

Both targets share the Rust views and meeting state. The stack assigns large
titles to Detail and History, and an inline title to Meeting with [`page_style`](https://daybrite.dev/docs/reference/navigation).
The editor uses plain Day fields. The Android build
uses the `material` Cargo feature. In [lib.rs](src/lib.rs), the `mod ios;`
declaration requires both the `uikit` feature and an iOS target. Android
compiles the alternative branches, including [vector icons](resource/vectors/)
in place of SF Symbols. [Cargo.toml](Cargo.toml) also limits the app's
UIKit and Objective-C dependencies to iOS. Each installation has its own
saved data. On Android, look in the top-right overflow menu for **Edit**.

## Try the comparison

- Scroll **Daily Scrums** up and down. The large title collapses and returns.
  Open **Design** to see a second expanding title and the themed detail rows.
- Tap **Edit**, change the title and duration, select a color on the **Theme**
  page, and add an attendee. Swipe left across a name to reveal **Delete**.
  **Cancel** discards the draft. **Done** updates the detail and the sorted card.
- Use **+** on the home screen to create a scrum with the same editor.
- Tap **Start Meeting**. The timer divides the meeting among the attendees.
  Advance to the next speaker and go back to record a dated history entry.
  Open it to see the attendee list as it was at meeting time.

The app starts with [Apple's sample scrums](SampleData/src/lib.rs).
Day stores changes and meeting history as JSON in the app's preferences.
Relaunching keeps them. Use a fresh simulator for a clean comparison without
erasing someone else's edits. Apple's shipping tutorial starts empty and
uses SwiftData. The Day sample runs without microphone access, speech
transcription or a speaker-change sound.

## Source guide

[lib.rs](src/lib.rs) owns navigation and saved records. [editor.rs](src/editor.rs)
builds both sheets and the color choices. A [native list](https://daybrite.dev/docs/reference/list)
owns the colored destinations. [Forms](https://daybrite.dev/docs/reference/forms)
supply grouped sections in the editor and meeting details. [rows.rs](src/rows.rs)
pairs a symbol with a caption. [meeting.rs](src/meeting.rs) draws the timer and
displays history. [ios.rs](src/ios.rs) holds the SF Symbol [tweak](https://daybrite.dev/docs/reference/tweaks)
and iOS formatting helpers. The Add Attendee button uses the native Add icon.
The English [Fluent catalog](resource/locales/en/app.ftl) supplies generated string accessors.

The themes and sample model follow [Apple's license](../SwiftUI/LICENSE/LICENSE.txt).
Original resource files carry CC BY-SA 4.0 notices.
