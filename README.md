# App framework comparisons

We rebuilt four of Apple’s and Google’s sample apps in Rust with [Day](https://daybrite.dev/docs/). Compare the screens and source code on iOS and Android, or go straight to the [release sizes and line counts](DAY-MOBILE.md).

| Study | Day · iOS | Reference | Day · Android |
| --- | --- | --- | --- |
| **[Landmarks](Landmarks/)**<br>Browse the landmarks, filter favorites and open a map alongside the gallery.<br>[SwiftUI](Landmarks/SwiftUI/) · [Day](Landmarks/Day/) | Day · iOS [![Landmarks in Day · iOS](Landmarks/screenshots/home-day-ios.png)](Landmarks/) | SwiftUI [![Landmarks in SwiftUI](Landmarks/screenshots/home-swiftui.png)](Landmarks/) | Day · Android [![Landmarks in Day · Android](Landmarks/screenshots/home-day-android.png)](Landmarks/) |
| **[Reply](Reply/)**<br>Search the inbox, select messages and read a conversation in a second pane.<br>[Jetpack Compose](Reply/JetpackCompose/) · [Day](Reply/Day/) | Day · iOS [![Reply in Day · iOS](Reply/screenshots/inbox-day-ios.png)](Reply/) | Jetpack Compose [![Reply in Jetpack Compose](Reply/screenshots/inbox-jetpackcompose.png)](Reply/) | Day · Android [![Reply in Day · Android](Reply/screenshots/inbox-day-android.png)](Reply/) |
| **[Jetnews](Jetnews/)**<br>Save a story, follow topics and try a failed refresh in the news feed.<br>[Jetpack Compose](Jetnews/JetpackCompose/) · [Day](Jetnews/Day/) | Day · iOS [![Jetnews in Day · iOS](Jetnews/screenshots/home-day-ios.png)](Jetnews/) | Jetpack Compose [![Jetnews in Jetpack Compose](Jetnews/screenshots/home-jetpackcompose.png)](Jetnews/) | Day · Android [![Jetnews in Day · Android](Jetnews/screenshots/home-day-android.png)](Jetnews/) |
| **[Scrumdinger](Scrumdinger/)**<br>Open a meeting, edit the attendees and choose a theme.<br>[SwiftUI](Scrumdinger/SwiftUI/) · [Day](Scrumdinger/Day/) | Day · iOS [![Scrumdinger in Day · iOS](Scrumdinger/screenshots/home-day-ios.png)](Scrumdinger/) | SwiftUI [![Scrumdinger in SwiftUI](Scrumdinger/screenshots/home-swiftui.png)](Scrumdinger/) | Day · Android [![Scrumdinger in Day · Android](Scrumdinger/screenshots/home-day-android.png)](Scrumdinger/) |

The [Material 3 catalog](MaterialCatalog/) compares individual controls. Browse [Day coverage for 317 examples](MaterialCatalog/COVERAGE.md) and [priorities for missing and partial components](MaterialCatalog/PRIORITIES.md). The four complete apps above have separate release measurements.

Each report opens with the original app and Day on the same platform. Use **All platforms** to add the other Day build, or **Day on iOS & Android** to compare just the two Day builds. The selector stays at the top as you scroll. On GitHub, expand **View Day on Android** or **View Day on iOS** beneath a comparison to see the additional screenshot.

See the [text and display size comparisons](DAY-LAYOUT.md), [Day development setup](DAY-DEVELOPMENT.md) and [Reply scrolling measurements](Reply/rendering/) for build and performance details.

## Run locally

Use Python 3.10 or newer. Run [scripts/compare](scripts/compare) from the repository root. For Day, install stable Rust and put a [Day checkout](https://github.com/daybrite/day) beside this repository or set `DAY_CHECKOUT` to its absolute path. The script builds the CLI from that checkout. See [development builds](DAY-DEVELOPMENT.md) for the dependency policy.

- **iOS** requires Apple silicon, Xcode 27, an iOS runtime and `rustup target add aarch64-apple-ios-sim` for Day. Boot an iPhone in Device Hub and get its UDID with `xcrun simctl list devices booted`.
- **Android** requires JDK 21, Android SDK platform 37.2, current command-line tools, platform-tools and an emulator. Set `ANDROID_HOME` and put `adb` on your path. Day also needs Gradle 9.7.1, an NDK, `cargo install cargo-ndk --locked` and `rustup target add aarch64-linux-android` on Apple silicon or `x86_64-linux-android` on x86 Linux.

```sh
scripts/compare build
scripts/compare launch Landmarks SwiftUI --device "$IOS_UDID"
scripts/compare launch Landmarks Day --device "$SECOND_IOS_UDID"
scripts/compare launch Reply JetpackCompose --device "$ANDROID_SERIAL"
scripts/compare launch Reply Day --device "$SECOND_ANDROID_SERIAL"
scripts/compare launch MaterialCatalog JetpackCompose --device "$ANDROID_SERIAL"
scripts/compare launch MaterialCatalog Day --device "$SECOND_ANDROID_SERIAL"
scripts/compare launch Jetnews
scripts/compare launch Scrumdinger
scripts/compare launch Landmarks Day --platform android
```

Omit the variant for the reference and Day in sequence. Omit the sample to run all five pairs. Launch defaults to a booted simulator or emulator and leaves the last app open. To install on physical Android hardware, specify its serial. With multiple devices, set `IOS_UDID` and `ANDROID_SERIAL`, or use `--device` for one platform. Use separate devices for side-by-side viewing. For Scrumdinger, follow the [initial data instructions](Scrumdinger/README.md#matching-the-screens).

## Reproduce CI

The [workflow](.github/workflows/comparisons.yml) runs the same command on each platform. Both jobs build and open all five Day ports. Android also runs three Compose references and iOS runs two SwiftUI references. The smoke check verifies that each process stays up. It uses one disposable device per platform and removes it on exit. The Android job needs an API 36 Google APIs image matching the host architecture. The iOS job uses an iPhone 17 simulator.

```sh
scripts/compare launch --platform ios --isolated
scripts/compare launch --platform android --isolated
```

On a Mac with both toolchains, use `scripts/compare launch --platform all --isolated` for the full run. To skip launches, use `scripts/compare build --platform all`.

## Edit and publish the reports

Each sample’s README supplies the report on GitHub and the [Astro site](https://daybrite.github.io/app-framework-comparisons/). Put original PNG or WebP captures in that sample’s `screenshots/` folder. Start each comparison with a level-two heading and a two-column Markdown table. Put the reference on the left and Day on the same platform on the right.

Immediately follow the table with a closed `<details>` block. Give it a `<summary>` naming the other Day platform and include just that platform’s image. Leave a blank line above and below the Markdown image so GitHub renders it inside the disclosure. See the [Reply README source](https://github.com/daybrite/app-framework-comparisons/blob/main/Reply/README.md?plain=1) for an example.

The landing page places the reference between Day on iOS and Day on Android. Each report uses the same three images for every view. Links with `?view=all` or `?view=day` open in the corresponding view. In **All platforms**, selecting a Day image opens it beside the reference. You can switch the Day platform inside the enlarged viewer.

Code excerpts stay side by side in all views. Put the framework name and source link above each fenced code block. For Day, link the exact lines you copied, as in [Scrumdinger’s Edit toolbar](Scrumdinger/Day/src/lib.rs#L362-L370). The site build checks the Rust against those lines after removing the shared indentation.

For a new screen, use a common stem such as `search` with `-jetpackcompose` or `-swiftui` for the reference and both `-day-ios` and `-day-android` for Day. Add the stem to the sample’s `screens` array in [the sample list](scripts/samples.json). This lets the build verify the order of the images. Single device captures can have descriptive names like `fold.png`.

For a new release comparison, follow the [measurement instructions](DAY-MOBILE.md#repeating-the-measurements) and update [the raw results](scripts/measurements.json), the summary table and the sample tables together. The site build checks the figures against the raw results.

Use Node 24 and run the site from the repository root.

```sh
npm ci
npm run dev
npm run build
npm run preview
```

The site build checks internal links, images and comparison tables. CI uses the versioned images as published evidence. Updating a study is a separate editorial step. Select **GitHub Actions** as the repository’s Pages source. The workflow deploys the static site from successful default-branch runs. Pull requests build and validate it without publishing.

## Attribution

Apple’s [Landmarks license](Landmarks/SwiftUI/LICENSE/LICENSE.txt) and [Scrumdinger license](Scrumdinger/SwiftUI/LICENSE/LICENSE.txt) cover the original samples and adapted materials. Google’s [Reply license](Reply/JetpackCompose/LICENSE) and [Jetnews license](Jetnews/JetpackCompose/LICENSE) accompany the samples. See their respective [Reply asset terms](Reply/JetpackCompose/ASSETS_LICENSE) and [Jetnews asset terms](Jetnews/JetpackCompose/ASSETS_LICENSE). The screenshots depict the original and adapted sample interfaces and retain those credits.
