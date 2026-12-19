# Material 3 catalog

Compare [Jetpack Compose](JetpackCompose/) and [Day](Day/) across 42 categories and 317 examples. The [coverage table](COVERAGE.md) lists each example, the closest Day implementation and the remaining differences.

## Try the same control

Open **Buttons → Medium Button With Icon**. Both examples show a pencil followed by “Label”. The [catalog generator](catalog.py) reads the label and icon from [AndroidX’s buttons](JetpackCompose/upstream/samples/ButtonSamples.kt) and [toggle buttons](JetpackCompose/upstream/samples/ToggleButtonSamples.kt). Their ordinary tap actions are empty in the reference. Toggle buttons change selection.

![Medium Button With Icon in Compose and Day on the Android 16 emulator](screenshots/button.png)

The [Day button examples](Day/src/demos/buttons.rs) use native controls. For the four Android buttons with explicit pencil and label sizes, the app supplies the button’s content and dimensions. UIKit uses its own title and edit symbol. These examples remain Partial because standard Day buttons lack the corresponding size presets.

Open **Sliders → Steps Slider** and drag each thumb to 70. Both controls snap to multiples of ten. Android’s Compose slider draws the intermediate ticks. The Day example rounds the bound value on the step grid.

![Stepped sliders in Compose and Day in Android split screen](screenshots/steps.png)

**Jetpack Compose** · [SliderSamples.kt](JetpackCompose/upstream/samples/SliderSamples.kt)

```kotlin
val sliderState = rememberSliderState(
    steps = 9,
    trackRange = 0f..100f,
)
```

**Day** · [demos.rs](Day/src/demos.rs#L360-L363)

```rust
let mut control = slider(value).range(bounds);
if id.contains("Steps") || id.contains("Vertical") {
    control = control.step(10.);
}
```

Open **Range Slider** in the same category. The Compose example has two independently draggable thumbs. Day’s `.range()` sets the bounds for one thumb. The Day page identifies the missing behavior and leaves out the control.

![The Compose range slider beside Day’s explanation of the missing control](screenshots/range.png)

## Browse the catalog

Search by category, example title or AndroidX function name. On Day, search for **Missing**, **Partial**, **Composed** or **Built-in** to narrow the list by implementation. Previous and Next move through the full category. Tap the status between them for implementation details. Missing examples display the explanation directly. Use the appearance menu in Day or the theme button in Compose to choose system, light or dark appearance.

![Compose on the left and Day on the right in split screen](screenshots/fold.png)

Day uses a [native navigation stack](Day/src/lib.rs) with two levels of destinations. Selecting a row pushes a category, then an example. UIKit supplies the list disclosure indicators, title bar and Back control. Previous and Next replace the example at the top of the stack, so Back returns directly to the list.

![The Day catalog on the iPad mini (5th generation) simulator running iPadOS 17.5](screenshots/ipad-index.png)

<details>
<summary>See the Buttons list and the Medium Button With Icon example on iPad</summary>

![The Buttons list in Day on iPad](screenshots/ipad-section.png)

![Medium Button With Icon in Day on iPad](screenshots/ipad-detail.png)

</details>

## How to read coverage

| Assessment | Meaning |
| --- | --- |
| Built-in | A public Day control performs the main interaction. Platform styling can differ. |
| Composed | App code combines existing pieces to provide the interaction. |
| Partial | A related control works, with an interaction, presentation or styling difference described in the row. |
| Missing | The defining behavior has no direct counterpart in this study. The app shows a gap description. |

These are source-based assessments of the [Day checkout](https://github.com/daybrite/day/tree/ccd76c48df4e069c9072a2c2505bd08e46e70e26). Related variants share a Day control and use the sample’s content and initial state where supported. A partial example can show only the common interaction. A missing entry can still be possible through custom drawing, native code or more app work. The counts measure examples, so a family with many style variants weighs more heavily. They do not establish full behavioral or accessibility parity.

The reference browser calls [AndroidX’s sample functions](JetpackCompose/upstream/samples/Examples.kt) in a standalone host. Scope covers Material 3, including expressive samples. Material 2, the upstream documentation viewer and the full theme editor are outside the study. See [reference changes](JetpackCompose/upstream/README.md) for the published API differences in two scroll fields and one adaptive pane.

## Suggested framework priorities

Start with actionable messages, accessible field errors and mixed selection, then add date and numeric ranges. The [prioritized Day component report](PRIORITIES.md) covers all 32 families with Missing or Partial examples. It estimates effort, identifies API changes and describes native alternatives on iOS, Android, desktop and web.

## Build and verify

Use the [repository setup](../README.md#run-locally) and a sibling Day checkout. From the comparison repository root, run the following commands.

```sh
python3 MaterialCatalog/catalog.py --check
scripts/compare build MaterialCatalog --platform all
scripts/compare launch MaterialCatalog JetpackCompose --device "$ANDROID_SERIAL"
scripts/compare launch MaterialCatalog Day --device "$ANDROID_SERIAL"
scripts/compare launch MaterialCatalog Day --platform ios --device "$IOS_UDID"
```

On an unfolded Galaxy Fold, open Compose and drag Day from the taskbar to the right edge. The two Android packages can coexist. The iOS launcher above targets a simulator. For a paired physical iPad, use a development profile for `dev.daybrite.materialcatalog` that includes that device.

```sh
cd MaterialCatalog/Day
day launch -t ios-uikit --day-src "$DAY_CHECKOUT" --ios-device "$IPAD_UDID" --detach
```

Older iPadOS versions can require the classic USB tools. Install the signed app packaged under `Payload/MaterialCatalogDay.app` with `ideviceinstaller`, then run `idevicedebug -u "$IPAD_UDID" --detach run dev.daybrite.materialcatalog`.

Run [the navigation test](Day/dayscript/navigation.yaml) with Day’s script runner to exercise list activation, native Back, button labels, search and the range-slider gap. The [generator](catalog.py) reads the pinned component and example registries. Run it without `--check` to refresh the [machine-readable inventory](coverage.json), report, generated source indexes and English resources after changing a classification.

The captures show real devices. The AndroidX samples and carousel resources retain their [Apache license](JetpackCompose/LICENSE). Original Daybrite strings and artwork are CC-BY-SA-4.0. The screenshots retain the credits for the depicted interfaces.
