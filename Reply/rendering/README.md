# What happens when the Reply inbox scrolls

The stock apps had **similar frame cadence during the first half-second of
a fling** on the same emulator. Day lost more deadlines as the list slowed
in one set of runs. Its scrollbar also kept drawing after the cards stopped.
The clearest repeatable difference came from **intermittent wheel input**.
The tests did not reproduce the severe sputter consistently during a
click-and-release fling.

These measurements follow the [initial release comparison](../PERFORMANCE.md).
The two tests answer different questions. The original `gfxinfo` totals
count every rendered frame in a trial. Here we also match each touch release
to frame timestamps and track the movement of the cards separately.

## Fling results

Both release APKs ran in turn on the same 60 Hz Pixel 7 emulator (5582).
The Android test used four 540 px swipes per trial, each lasting 110 ms
with 1.45 s to coast. The Mac test used seven mouse moves over 110 ms
followed by button release in the emulator window. Both tests alternated
directions. These were scripted inputs.

| Input and time relative to release | Compose app deadlines missed | Day app deadlines missed |
| --- | ---: | ---: |
| Android, finger down | 8 / 110 | 8 / 100 |
| Android, first 500 ms | 13 / 455 (2.9%) | 13 / 450 (2.9%) |
| Android, 500–1,000 ms | 6 / 347 (1.7%) | 14 / 361 (3.9%) |
| Android, 1,000–1,400 ms | no frames | 18 / 83 |
| Mac, finger down | 8 / 42 | 3 / 45 |
| Mac, first 500 ms | 2 / 223 | 1 / 227 |
| Mac, 500–1,000 ms | 1 / 72 | 1 / 161 |
| Mac, 1,000–1,400 ms | no frames | 7 / 59 |

[FrameTimeline results by phase](phases.csv) pool 16 Android flings and
eight Mac flings per app. A miss means FrameTimeline tagged the app's
frame with `App Deadline Missed`. The [whole-trial figures](fling_trials.csv)
use Android's separate `gfxinfo` counters. Avoid mixing the two measures.

### Did the displayed content pause?

For frames starting in the first 500 ms after release, we matched app frames
to SurfaceFlinger display frames and counted each distinct update once.
At 60 Hz, 25 ms is one and a half refresh intervals.

| Input | Compose gaps over 25 ms | Day gaps over 25 ms |
| --- | ---: | ---: |
| Android | 49 / 437 (11.2%) | 50 / 432 (11.6%) |
| Mac | 32 / 211 (15.2%) | 28 / 217 (12.9%) |

These [per-fling intervals](flings.csv) measure the emulator's display
pipeline. A display update can also contain a button or scrollbar animation.
For a separate check we tracked card positions in [Android recordings](motion.csv)
and sampled only the inbox strip of the [Mac emulator windows](windows.csv).
Day's original window (5580) had 15 gaps over 25 ms among 152 intervals
between visible changes, versus 33 of 136 for Day on 5582. The valid
Compose run on 5582 had 25 of 59. Trial 5 is excluded from this **window
check only** because four distinct gestures could not be recovered. With
one usable Compose window run, these data only establish that cadence varies.

The recordings also show that similar flicks can travel different distances.
A short flick delivers few input samples. More measurements of release
velocity and the resulting offset are needed to tell whether that explains
the reported sputter. A slow window update and a short fling feel different.

### What drew the extra frames?

The [Day inbox](../Day/src/inbox.rs) uses `scroll(column(...))`. In
`day-toolkit-material/java/dev/daybrite/day/bridge/DayBridge.java`,
`makeScroll` creates an Android `ScrollView`. For this unsnapped list the
vertical `fling` override delegates to `super.fling(velocityY)`. The
`ScrollTrack` watcher observes the position. It schedules at most one
pending offset notification with `postOnAnimation`. Android advances
the fling. The [Compose inbox](../JetpackCompose/app/src/main/java/com/example/reply/ui/ReplyListContent.kt)
uses `LazyColumn`.

A separate temporary release recorded the native offset on each
`onScrollChanged` call. We toggled only vertical scrollbar visibility in
show, hide, hide, show order. The Rust library was byte-identical to the
release app. The native scrollbar had a 400 ms delay and a 250 ms fade.

| Eight flings per configuration | Shown | Hidden |
| --- | ---: | ---: |
| Median time of last offset change | 871 ms | 867 ms |
| App misses through last change | 14 / 387 | 8 / 403 |
| App misses after last change, through 1.4 s | 9 / 48 | 0 / 26 |
| Frames starting 1–1.4 s after release | 27 | 0 |

The [control](indicator.csv) explains why whole-trial statistics penalize
Day even when the cards are stationary. The two runs with the indicator
visible varied from one to 13 misses during motion. Removing it would
change the UI and has no established benefit during the moving portion.

## Drag and wheel input

[Stock release trials](trials.csv) used the same emulator in Compose, Day,
Day, Compose order for each input. The percentages below include all frames
in each `gfxinfo` interval.

| Input | Compose jank, both runs | Day jank, both runs |
| --- | ---: | ---: |
| Android 620 ms swipe | 7.20%, 7.69% | 7.41%, 9.05% |
| Mac 620 ms click and drag | 4.98%, 4.63% | 7.69%, 4.96% |
| Mac one-line wheel steps | 14.85%, 14.66% | 26.56%, 31.25% |

The emulator translated six spaced Mac wheel steps into **six touch
downs, 37 moves and zero Android wheel events** per trial in each app.
Median move spacing was 69–77 ms versus 17–18 ms during dragging.
Separate video measurements estimated median nonzero card steps of
159 px in Day and 174 px in Compose on the wheel path, versus 24 px
and 26 px during dragging. Both apps received coarse input.

Compose rendered many additional frames between moves. Across the two
wheel trials Android counted 37 janky frames out of 128 for Day and 32
out of 217 for Compose. To narrow that comparison, we [matched UI callbacks
containing a move to rendered frames](by_input.csv). Day missed 28 of 64
app deadlines during wheel moves and Compose missed 18 of 72. During
drag moves the counts were 8 of 255 and 7 of 261 respectively.

Two factors reduced the available rendering time during wheel gestures.

- **Late starts.** For 13 of Day's 28 missed move frames, the UI callback
  began at or after the expected frame deadline. That happened on six of
  Compose's 18. Optimizing that frame's draw alone cannot recover this time.
- **Rendering cost.** The p95 elapsed time in RenderThread's
  `flush commands` for move frames was 13.36 and 15.83 ms in Day versus
  6.36 and 8.01 ms in Compose. A refresh takes 16.67 ms. Over the whole
  wheel trial the mean scheduled CPU per flush was 3.06–3.92 ms versus
  1.43–1.47 ms. Drag CPU ranges overlapped. These measurements locate
  a cost in command submission and leave the individual GPU operation
  unresolved.

**Direct Android wheel input is a separate case.** With
`adb shell input mouse scroll 470 1200 --axis VSCROLL,-1`, Day's native
`onGenericMotionEvent` moved the full 168 px in one recorded change.
Compose advanced through 16, 58, 102, 146 and 168 px in about 65 ms.
A temporary Day prototype spread the same distance across several frames.
The Mac event stream above bypassed that code path. A wheel animation
would have no effect on a touch fling.

## Rendering experiments

The Day scroll view contains 182 descendants for 12 cards, including 110
`DayFixed` containers, 48 text views and 24 image views. There are 36
rounded clips. Cards use nested background and corner-radius decorators.
Traces show about 29 `FillRectOp` slices per flush versus 16 in Compose.
These are Skia trace operations. GPU draw counts can differ.

The [55 diagnostic passes](variants.csv) used a temporary Java host with
the same release Rust library. Each pass moved the scroll view by 24 px
on each of 144 Choreographer ticks, reversing after 72. Missed intervals
count extra 16.67 ms periods between callbacks, rounded to the nearest
period. The pilot and combined tests were exploratory. The table gives
medians of four repeats per mode in the final series.

| Mode | RenderThread CPU per tick | Skia operations per flush | Missed intervals |
| --- | ---: | ---: | ---: |
| Unmodified rendering | 2.51 ms | 54.7 | 5.5 |
| Merge the card's background and rounded fill | 2.46 ms | 54.7 | 6 |
| Hardware layer per card | 2.31 ms | 34.0 | 7 |
| Keep cards mounted at zero opacity | 2.46 ms | 24.0 | 7 |
| Merge card and star fills and cache the shadow mask | 2.92 ms | 54.7 | 9.5 |

In the repeated baseline, 144 offset deliveries averaged 0.08–0.14 ms
each. There were only 16 `DayFixed` layout calls and 11 child placements
over a whole pass. Skipping offset delivery eliminated those calls in
the pilot and still lost 14 intervals, within the baseline range of 10–18.
This agrees with the earlier [offset experiment](../offset-scroll.csv).
Disabling clips exposed square corners. The evidence does not justify
forcing hardware layers, suppressing callbacks or removing clipping.

## Reproduce and interpret

Use the [release setup](../PERFORMANCE.md#reproduce) from the Reply directory
with a dedicated 1080 × 2400, 420 dpi, API 36 arm64 emulator. Then run

```sh
GESTURE=fling bash tools/scroll.sh "$SERIAL" build/fling \
  compose day day compose day compose compose day
for trace in build/fling/*.perfetto-trace; do
  echo "$trace"
  trace_processor query --format csv -f tools/fling.sql "$trace"
  trace_processor query --format csv -f tools/phases.sql "$trace"
done
```

Omit `GESTURE` to repeat the longer swipe. [render.sql](../tools/render.sql)
intersects scheduler and RenderThread slices and normalizes by flush count.
[by_input.sql](../tools/by_input.sql) uses the vsync token to match a UI
callback to a draw and FrameTimeline entry. A move callback is a proxy for
visible motion. The [fling](../tools/fling.sql) and [phase](../tools/phases.sql)
queries use the start of Android's `ACTION_UP` dispatch as time zero.
Tested with Perfetto v59.1.

The Mac tests used synthetic events sent to the emulator window, including
three single-line wheel events in each direction 650 ms apart. The video
estimates match vertical strips between 540 × 1200 frames and scale back
to phone pixels. Mac window samples count changes from 100 to 500 ms after
the first detected movement at 402 × 914 capture resolution. Capture
overhead, scaling and small sample sizes limit precision.

The [swipe crossover](crossover.csv) found Day jank of 17.33% on 5580 and
10.70% on 5582, versus 5.74% and 5.83% for Compose. Both Day installations
had the same APK hash. Host load varied and two trace queries were running
during the start of the Android fling series. No physical phone results
are included here.
