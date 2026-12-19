# Text and display sizes

We compared 34 pairs of launch screens on December 15, 2026. For each pair we used the same device, orientation, appearance and text setting. The checks focus on legibility, wrapping and which controls stay reachable.

The iOS examples below show the iPhone 12 mini at Extra Small and the largest accessibility size. Android uses 85% and 200% text at the same 420 dpi display setting. The [test procedure](#test-procedure) includes the intermediate sizes and separate display tests.

## Landmarks

The photo stays the same size while the caption below it grows. At the third accessibility size, the old 185-point strip clipped “Silver Salmon Creek”. The [Day gallery](Landmarks/Day/src/featured.rs) now lets the horizontal scroll view measure the tile, including the caption. At the maximum setting the caption is readable in Day. The SwiftUI sample clips the lower part of that caption on the mini.

| SwiftUI · Extra Small | Day · Extra Small |
| --- | --- |
| ![Landmarks in SwiftUI at Extra Small](layout/Landmarks-SwiftUI-small.png) | ![Landmarks in Day at Extra Small](layout/Landmarks-Day-small.png) |

| SwiftUI · Maximum | Day · Maximum |
| --- | --- |
| ![Landmarks in SwiftUI at Maximum](layout/Landmarks-SwiftUI-large.png) | ![Landmarks in Day at Maximum](layout/Landmarks-Day-large.png) |

## Scrumdinger

The [people and clock symbols](Scrumdinger/Day/src/lib.rs) now follow the scale of the caption next to them. The card grows to fit. At the largest setting, the navigation title truncates in both apps on the mini. Apple’s card wraps the two-digit attendee count. Day keeps the digits together, with little space left between the count and duration.

| SwiftUI · Extra Small | Day · Extra Small |
| --- | --- |
| ![Scrumdinger in SwiftUI at Extra Small](layout/Scrumdinger-SwiftUI-small.png) | ![Scrumdinger in Day at Extra Small](layout/Scrumdinger-Day-small.png) |

| SwiftUI · Maximum | Day · Maximum |
| --- | --- |
| ![Scrumdinger in SwiftUI at Maximum](layout/Scrumdinger-SwiftUI-large.png) | ![Scrumdinger in Day at Maximum](layout/Scrumdinger-Day-large.png) |

## Reply

At 200%, “Package shipped!” stays on one line. The preview wraps to two in both apps. [Day’s inbox](Reply/Day/src/inbox.rs) puts the measured search bar before the list, so the first message starts below the field even as it grows. The floating Compose action can cover part of the last visible message. Scrolling brings it into view.

| Jetpack Compose · 85% | Day · 85% |
| --- | --- |
| ![Reply in Jetpack Compose at 85%](layout/Reply-JetpackCompose-small.png) | ![Reply in Day at 85%](layout/Reply-Day-small.png) |

| Jetpack Compose · 200% | Day · 200% |
| --- | --- |
| ![Reply in Jetpack Compose at 200%](layout/Reply-JetpackCompose-large.png) | ![Reply in Day at 200%](layout/Reply-Day-large.png) |

## Jetnews

At 200% the lead headline and the next story wrap at nearly the same words. The artwork keeps its height and the article rows get taller. Farther down, the [popular stories](Jetnews/Day/src/feed.rs) now size their titles and horizontal scroller from their content. The two-line headline limit still applies.

| Jetpack Compose · 85% | Day · 85% |
| --- | --- |
| ![Jetnews in Jetpack Compose at 85%](layout/Jetnews-JetpackCompose-small.png) | ![Jetnews in Day at 85%](layout/Jetnews-Day-small.png) |

| Jetpack Compose · 200% | Day · 200% |
| --- | --- |
| ![Jetnews in Jetpack Compose at 200%](layout/Jetnews-JetpackCompose-large.png) | ![Jetnews in Day at 200%](layout/Jetnews-Day-large.png) |

## Test procedure

- **iOS 27.2** on iPhone 12 mini and iPhone 17 simulators, in light appearance. We used Extra Small, Large (the default), XXXL, Accessibility XL and Accessibility XXXL (the maximum). Both simulators ran the same two reference apps and the corresponding Day builds. The two screen widths test available space. They do not simulate the Display Zoom preference.
- **Android 16** on a 1080 × 2400 emulator, in dark appearance. We used font scales 0.85, 1.0, 1.3 and 2.0 at 420 dpi. At the default font scale we also tested 357 and 504 dpi, then 1.3 at 504 dpi. The last setting combines larger type with less room. At 504 dpi the viewport is about 343 dp wide. At 357 dpi it is about 484 dp wide.
- **Content** came from the bundled samples. For Scrumdinger we populated the simulator’s SwiftData store once with Apple’s preview records and reinstalled the unmodified reference binary. To repeat this manually, [enter the three scrums](Scrumdinger/README.md#matching-the-screens) on each simulator first.
- **Scope** covers portrait launch screens after changing settings and relaunching. In Jetnews we also scrolled to Popular in both versions at 200%. The gallery and inbox walkthroughs in the individual reports use standard text. We did not test every route, locale, screen reader, hot settings change or hardware display mode.

Build the [four ports and references](README.md) with the local Day checkout. On dedicated booted test devices, run [the capture script](scripts/capture-layouts.py) once for each simulator and emulator. Pass a new output directory each time.

```sh
python3 scripts/capture-layouts.py ios "$SIMULATOR_UDID" build/scale-ios
python3 scripts/capture-layouts.py android "$EMULATOR_SERIAL" build/scale-android
```

The script installs the apps and restores the text and display settings it changes on exit. It leaves the apps installed. Use English, portrait orientation, the desired Android appearance and fresh app data. Check for permission prompts and loading screens before accepting any capture. Review complete lines of text, the first and last visible controls, and whether the next row starts below its predecessor. Any intended truncation should match the content policy for that element.

## Changing settings while the app runs

Use `--live` to exercise a mounted screen. The script opens each app once at the default
text size, visits the settings above and returns to the default. Compare the files ending
in `-start.png` and `-return.png` with the intermediate sizes and a separate cold run.
The driver checks that the process stays alive. Android may recreate an activity in the
same process. Use English on Android so the driver can recognize the first inbox message
or news article before capturing the opening screen.

```sh
python3 scripts/capture-layouts.py ios "$SIMULATOR_UDID" build/live-ios --live
python3 scripts/capture-layouts.py android "$EMULATOR_SERIAL" build/live-android --live
```

For a separate check on Android, tap the first sender’s photo in Day Reply or bookmark the
first recommendation in Day Jetnews. Increase display size, increase font size, then restore
each setting in the same order. The selection checkmark or filled bookmark should remain
visible throughout. The capture script leaves the launch screens untouched for comparison.

These files stay under `build/`. The screenshots used by this site remain separate.
Day's [layout tests](https://github.com/daybrite/day/tree/main/apps/conformance#layout-comparisons)
measure the text and spacing of a small fixture against SwiftUI and Jetpack Compose.
The full screens here also show list reuse, navigation bars, images and controls.

## Comparing two Day builds

To check a framework change against an earlier capture, add `--day-only` to either
command above. This skips installation and launch of the reference apps, so a fresh
simulator needs no SwiftData setup. Build the Day apps again after changing the
framework. Use separate output directories and compare files with the same names,
device model, system version, and appearance.

- **Scrumdinger** uses the toolkit's standard content padding. Check the labels and
  icons together as the card grows. In the editor, compare the shape of the grouped
  section and the alignment of its rows within the same iOS version.
- **Landmarks** uses the same padding around the featured content. Check where the
  captions wrap and how much room the gallery gives them.
- **Reply** reserves the same leading space for the magnifier and the back button.
  Focus the search field and dismiss it. The text should stay at the same horizontal
  position. The app still chooses the bar's background and outer margins.
- **Jetnews** uses standard padding for headlines and story rows. Compare the first
  headline, the first bookmark and the start of the next story at each setting.

See [Day's layout guide](https://daybrite.dev/docs/reference/size-classes) for the
difference between automatic spacing and an explicit gap.
