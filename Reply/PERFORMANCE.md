# Reply inbox scrolling on Android

On December 13, 2026, Day had more janky frames in four of six paired
release trials. Its render thread used more scheduled CPU time per rendered
frame in **all six pairs**. Those trials covered a whole scroll sequence.

**For fling scrolling, see the [rendering investigation](rendering/).**
Separating the time after lift-off changed the diagnosis. The early fling
had similar frame cadence in both apps. Day kept drawing after the cards
stopped moving. Wheel input through the emulator showed a separate issue.

## What the measurements show

Each value is the median of six trial results. Jank is Android's
`dumpsys gfxinfo` **Janky frames** count divided by total rendered frames.
Frame times are the percentiles reported by the same command. CPU values
come from Perfetto scheduling events. They measure work on a virtual CPU,
including the effects of host scheduling.

| Inbox metric | Compose | Day |
| --- | ---: | ---: |
| Janky frames | 9.1% | 26.5% |
| Median frame time | 21 ms | 22.5 ms |
| 95th percentile frame time | 41 ms | 48 ms |
| 99th percentile frame time | 55 ms | 73 ms |
| Main thread CPU per rendered frame | 2.12 ms | 0.84 ms |
| RenderThread CPU per rendered frame | 2.85 ms | 4.26 ms |
| 95th percentile UI wait in `postAndWait` | 14.1 ms | 25.9 ms |
| 95th percentile `Record View#draw()` | 1.55 ms | 0.50 ms |

[All 12 trials](release-scroll.csv) are in run order. Every adjacent pair
compares the two apps. Each app went first three times.
The **median paired difference** was 5.1 percentage points more jank and
1.07 ms more RenderThread CPU per frame for Day. The two independent
medians in the table give a larger apparent jank gap because the host load
changed over the run. Across all trials Android flagged 159 of 1,291 frames
for Compose and 250 of 1,204 for Day.

The traces show inexpensive main-thread recording in Day and longer waits
for rendering work. The median of trial p95 times in `dequeueBuffer` was
33.2 ms for Day and 27.7 ms for Compose. Both apps can wait on the emulator
graphics pipeline. Elapsed slices overlap and should never be added together.
This trace cannot isolate a particular shader, view or GPU operation.

### A diagnostic build

The only source change in a temporary copy was removing
`.scroll_offset(state.offset)` from [inbox.rs](Day/src/inbox.rs).
This also left the Compose button permanently extended. With the same
gestures in fixed, normal, normal, fixed order, the fixed version showed
30.3% and 29.4% jank. Stock Day showed 26.1% and 26.2%.
The [four diagnostic runs](offset-scroll.csv) do not show an improvement
from dropping the callback. Keep the interaction while testing other costs.

### Sources of uncertainty

- Both packages ran sequentially on the **same** API 36 arm64 Pixel 7 AVD,
  1080 × 2400, 420 dpi, 60 Hz, dark theme, four virtual CPUs, 2 GB RAM,
  Android Emulator OpenGL ES translation on an Apple M1 Max. Both release
  builds had `DEBUGGABLE` absent. The Android debug key signed both for
  local installation. Day used published 0.8.1 crates and the release Rust
  profile. Compose used its upstream R8 release configuration.
- The Mac was under heavy, variable load. Trial 2 had a 1.63 s
  `DrawFrame` and ended with a selected email after a swipe. It remains
  in the data. Excluding its entire pair leaves Day with more jank in
  three of five pairs and higher RenderThread CPU in five of five.
  Android's 9 s trace and the gfxinfo reset window are separate, so CPU
  normalization is approximate, especially in a stalled run.
- Scroll physics, scheduling and flings can change the final list offset.
  Each run uses the same input sequence, but travel distance can vary. Compare the saved before and after images with each trial.
  A physical device is needed to estimate the effect on users' phones.

## Reproduce

From this directory, build both apps. The example assumes the standard
local Android debug keystore and SDK Build Tools 36.0.0. Use an emulator
dedicated to this test, with the dimensions and density above.

```sh
(cd JetpackCompose && ./gradlew :app:assembleDebug :app:assembleRelease)
(cd Day && cargo metadata --locked --format-version 1 > /dev/null && day build -t android-material --profile release)
mkdir -p build
"$ANDROID_HOME/build-tools/36.0.0/apksigner" sign \
  --ks "$HOME/.android/debug.keystore" --ks-key-alias androiddebugkey \
  --ks-pass pass:android --out build/day-release.apk \
  Day/build/android/app/build/outputs/apk/release/app-release-unsigned.apk
adb -s "$SERIAL" install -r JetpackCompose/app/build/outputs/apk/release/app-release.apk
adb -s "$SERIAL" install -r build/day-release.apk
bash tools/scroll.sh "$SERIAL" build/bench \
  compose day day compose day compose compose day compose day day compose
python3 tools/scroll_report.py --processor /path/to/trace_processor build/bench > build/results.csv
```

The [driver](tools/scroll.sh) restarts each app, warms it with one down/up
cycle and resets frame stats. It measures two more cycles of 1,125 px
swipes lasting 620 ms apiece with 420 ms pauses. It captures a
[Perfetto trace](tools/scroll.cfg) per run. Leave the display unlocked
and avoid interacting with the emulator during a trial.

The [report script](tools/scroll_report.py) needs Python 3.10+ and
Perfetto trace processor (tested with v59.1). The [SQL](tools/scroll.sql)
reports scheduled CPU totals, draw counts and elapsed slice percentiles
in milliseconds. Raw system traces and screen captures belong under the
ignored `build/` directory. Review them locally before sharing.
