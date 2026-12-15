# Building the mobile ports with Day

These ports use the native controls in a local Day checkout based on
`a9b83e9d`. Both the registry locks and the [workflow](.github/workflows/comparisons.yml)
pin at `ddf9f8ad` predate these APIs. Use the updated checkout for development.
Advance the workflow pin when a revision containing the controls is available,
then refresh registry locks after publication.

## Test with a local checkout

Run from the comparison repository on a Mac with stable Rust and rsync. Place
the Day checkout beside this repository or supply its path.

```sh
export DAY_CHECKOUT="$(cd ../day && pwd)"
bash scripts/check-day.sh --day-src "$DAY_CHECKOUT"
export PATH="$DAY_CHECKOUT/target/debug:$PATH"
```

The script builds the CLI, copies each project into a temporary directory,
applies Day's local patch there, checks the resolved sources, and runs formatting,
host tests and Clippy. The script prints the directory so you can inspect those
builds. Use the source directories for the platform commands below.
The CLI temporarily resolves the local Day checkout and restores the
registry lock after building. The [launcher](scripts/compare) serializes
builds of the same Day app to keep parallel invocations from reading a
temporary lock. Use the CLI built by this script. Older CLIs could pass the override to Cargo metadata and lose it
when cargo-ndk launched the Android compiler.

```sh
(cd Reply/Day && day build -t android-material --day-src "$DAY_CHECKOUT")
(cd Jetnews/Day && day build -t android-material --day-src "$DAY_CHECKOUT")
(cd Scrumdinger/Day && day build -t ios-uikit --day-src "$DAY_CHECKOUT")
(cd Landmarks/Day && day build -t ios-uikit --day-src "$DAY_CHECKOUT")
(cd Landmarks/Day && day build -t android-material --day-src "$DAY_CHECKOUT")
```

Use Xcode and the Apple silicon iOS Simulator target for UIKit. Install a JDK,
Android SDK, NDK, cargo-ndk and the ARM64 Android target for Material. All four
ports support both targets. Landmarks uses Apple Maps on iOS and
[Google Maps on Android](Landmarks/Day/README.md#android).

## What changed

| Port | Day APIs and behavior to check |
| --- | --- |
| [Scrumdinger](Scrumdinger/Day/) | Open Design. Check the large title after pushing, the inline Meeting title and the restored title after Back. Cancel a draft with the keyboard up. The native list owns the disclosure indicator and row color. Add a fifth attendee, then remove a middle entry. Check for gaps and confirm the editor stays mounted. |
| [Landmarks](Landmarks/Day/) | Check the Featured title over the custom background. Pick different landmarks in Featured and List on iPad. Each tab owns a selection. Check the star in both states and its accessible action name. |
| [Reply](Reply/Day/) | Scroll, open a message and go Back. Check the first visible card and Compose caption. Widen with nothing selected, then narrow again. Only explicit selections stay open. Tapping a sender selects separately from opening a message. |
| [Jetnews](Jetnews/Day/) | Check the 334-point list pane, 302 by 180 banner, feed return, Interests switch and per-article reader position. Repeated story aliases have distinct reader state. |

The [measurements](DAY-MOBILE.md) cover both Day targets. See the Day guides to
[buttons](https://daybrite.dev/docs/reference/buttons), [navigation](https://daybrite.dev/docs/reference/navigation) and [scroll state](https://daybrite.dev/docs/reference/scroll) for the APIs in the examples.

## Validation on December 15, 2026

All four Day apps built for both mobile targets. The 20 host tests and host
Clippy passed in copies patched to the local Day tree. We measured separate
[arm64 releases](DAY-MOBILE.md). The screenshots are from debug builds.
The iOS walkthrough exercised filtering and profile cancellation in Landmarks,
adding an attendee in Scrumdinger, toggling a bookmark in Jetnews and
searching and selecting mail in Reply. On Android, submitting “Ali” kept the
query and hid the results. Reopening and using the search bar’s back arrow
cleared it. The Android Landmarks captures show the Google Maps link available
without a Maps SDK key.

See [text and display sizes](DAY-LAYOUT.md) for the procedure, the paired
images and the limits of the layout checks. These are local developer checks.
The workflow still requires a Day revision containing these APIs.

## Earlier checks on Day 0.8.2

The following notes describe the previous development checkout. The
comparison apps passed 20 host tests (Reply 5, Jetnews 7, Scrumdinger 3,
Landmarks 5). Clippy passed for each supported app and target combination.
All four Day apps built and launched on both an ARM64 iPhone simulator
and an ARM64 Android emulator. Both SwiftUI samples and both Jetpack
Compose samples also launched on their respective platforms. These are
startup checks. The observations below come from earlier interactive runs.

- On an Android emulator, scroll each feed, capture the screen, open an item,
  press system Back and capture again. The before and after PNGs matched
  byte for byte for both Reply and Jetnews on this run. Compare the content
  area separately if the clock changes between captures.
- With Reply open, widen the emulator from 1080 by 2400 to 2560 by 2000
  physical pixels. The first message appeared beside the list. Narrowing
  showed the list. Selecting a different message before narrowing kept that
  message open. The same resize retained an explicitly opened Jetnews article.
  A sender tap toggled selection, a card long press selected once, and a drag
  scrolled without opening a conversation.
- Scrumdinger's iPhone UI test checked expansion, collapse, re-expansion,
  a large pushed title, the theme palette, Cancel and discarding a new draft.
  An Android run also checked the large detail title, compact meeting bar and
  Back through both screens. Landmarks UI tests exercised the gallery, profile, filter, detail and Back
  on an iPhone and the native columns in both tabs on an iPad. Screenshots
  showed the Featured title, one sidebar control and a visible favorite star.

These checks used local UI test harnesses. The repository script runs the
host tests. Repeat the manual steps above for UI validation. Physical fold
occlusion, interactive Back cancellation, screen-reader announcements and
hardware keyboard activation still need device checks. The debug checks
provide no release performance measurements.

## Release handoff

Publish the coordinated Day crates and matching CLI before updating consumer
locks. In each app directory, use a clean checkout without Cargo patches.
Resolve the Day package family together, keeping the manifest requirements at
`0.*`. Review changes to third-party crates, then run
`cargo metadata --locked --format-version 1` and check that external Day packages
use crates.io. Run `bash scripts/check-day.sh` without an override and repeat the
mobile builds with the matching published CLI and no source override. Only these
registry locks belong in the comparison repository. CI checks for dependency drift.
