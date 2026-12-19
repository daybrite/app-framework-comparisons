# Jetnews in Day

This Rust adaptation of [Google’s Jetnews](../JetpackCompose/) uses Material on Android and UIKit on iOS. Both versions read the same articles and illustrations.

See the [Day documentation](https://daybrite.dev/docs/), [release measurements](../../DAY-MOBILE.md) and [screens on iOS and Android](../).

## Build

Follow the [local Day build instructions](../../DAY-DEVELOPMENT.md) first.
Launch on an ARM64 emulator or Apple silicon simulator from this directory.

```sh
day launch -t android-material --android-device "$ANDROID_SERIAL" --day-src "$DAY_CHECKOUT" --detach
day launch -t ios-uikit --ios-simulator "$IOS_UDID" --day-src "$DAY_CHECKOUT" --detach
```

For measurements add `--profile release` to the Android build and sign the APK
with a local test key. The CLI prints the build path.

## Where the behavior lives

- The [reading session](src/lib.rs) lives in [app scope](https://daybrite.dev/docs/explanation/state).
  Changing Android font or display size keeps selections and bookmarks without
  starting another request. The fifth request still produces the sample error.
  Closing the process clears this state.
- [Feed](src/feed.rs) implements the lead story, recommendations, horizontal
  cards, history, gestures, pull to refresh and expanded search. Search
  submission clears the field and displays the same placeholder as Google’s
  sample. The search input uses an [outlined field](https://daybrite.dev/docs/reference/textfield)
  with a leading icon. The [bookmark](src/style.rs) changes its vector and
  tint on a single native [button](https://daybrite.dev/docs/reference/buttons).
- [Reader](src/reader.rs) maps the article blocks and inline marks onto native
  text, opens the system share sheet and adapts the toolbar to available
  width. The like, text settings and feedback actions follow the demo.
- [Interests](src/interests.rs) groups 10 topics, nine people and nine
  publications. [Navigation](src/navigation.rs) uses [`list_detail`](https://daybrite.dev/docs/reference/navigation) for a
  native phone stack and two panes on wider screens. Each story has its own
  [scroll state](https://daybrite.dev/docs/reference/scroll). The feed uses stable IDs for each story and a resizable lead image. The drawer can be opened from the icon or a horizontal
  gesture on the compact toolbar.
- [Typography and color](src/style.rs) use the reference's type scale and
  bundled Montserrat faces. The Android implementation reads semantic
  wallpaper colors when available. [Material text presets](https://daybrite.dev/docs/reference/text) keep the full line height of the original theme. The heading helper uses `.balanced()` for Android headlines.

Day mounts the feed and each article in scroll views. Compose uses lazy lists.
The comparison covers the in-app feed, reader and interests screens. The Kotlin
line count also includes Google’s launcher widget and deep-link handling.

## Data and licenses

The [article data](resource/assets/posts.json), interest lists, images, glyphs,
and original app messages come from the Android Open Source Project’s
[JetNews](https://github.com/android/compose-samples/tree/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews),
under [Apache 2.0](../JetpackCompose/LICENSE). The original six post objects and 127
paragraph records were evaluated from the Kotlin fixtures. The export converts
Kotlin UTF-16 markup offsets to Rust UTF-8 byte offsets and bounds them to
the paragraph. [Post IDs](src/model.rs) preserve the duplicate stories and
alias behavior. Android VectorDrawable paths were converted to SVG. The
launcher icon adapts the Jetnews glyph with a distinct colored background.
App-owned strings use the [Fluent catalog](resource/locales/en/app.ftl).

Both font binaries in `resource/fonts/` are covered by the [SIL Open Font
License 1.1](../JetpackCompose/ASSETS_LICENSE). Montserrat Regular is unchanged.
The original Montserrat Medium file is registered as **Jetnews Medium**
to give the two weights distinct Day resource symbols. Only the internal
name records were changed. The original font copyright and license metadata
are retained. See [Google’s asset notice](../JetpackCompose/ASSETS_LICENSE).
