# Release sizes and source code

The four samples produced twelve release builds. The SwiftUI apps run on iOS, the Jetpack Compose apps run on Android, and each Day project builds for both platforms.

## Results

| Sample | Implementation | Code lines | iOS .app | Android APK |
| --- | --- | ---: | ---: | ---: |
| [Landmarks](Landmarks/) | [SwiftUI](Landmarks/SwiftUI/) | 891 | 5.86 MiB | — |
| [Landmarks](Landmarks/) | [Day](Landmarks/Day/) | 967 | 15.42 MiB | 14.88 MiB |
| [Reply](Reply/) | [Jetpack Compose](Reply/JetpackCompose/) | 2,535 | — | 3.41 MiB |
| [Reply](Reply/) | [Day](Reply/Day/) | 886 | 8.88 MiB | 9.14 MiB |
| [Jetnews](Jetnews/) | [Jetpack Compose](Jetnews/JetpackCompose/) | 5,070 | — | 3.84 MiB |
| [Jetnews](Jetnews/) | [Day](Jetnews/Day/) | 1,179 | 10.51 MiB | 9.86 MiB |
| [Scrumdinger](Scrumdinger/) | [SwiftUI](Scrumdinger/SwiftUI/) | 911 | 1.48 MiB | — |
| [Scrumdinger](Scrumdinger/) | [Day](Scrumdinger/Day/) | 951 | 9.14 MiB | 9.29 MiB |

One MiB is 1,048,576 bytes. Compare sizes within a platform. Each sample uses its own assets and dependencies, and the apps differ in how they store data. For example, Jetnews ships article text in Kotlin in the reference app and in a JSON resource in Day. Scrumdinger’s Swift project includes a transcription library. Those choices affect the numbers.

## Package sizes

We rebuilt the eight Day packages on December 15, 2026 using a local development checkout based on [a9b83e9d](https://github.com/daybrite/day/tree/a9b83e9d). The four reference measurements are from December 14. Their sources are unchanged. The [raw measurements](scripts/measurements.json) include exact byte counts, the main executable size on iOS and the combined uncompressed native library size on Android.

- **iOS** uses the sum of the files inside the unsigned arm64 device `.app`, including resources and embedded frameworks. The measurement reads the Day app inside the IPA without counting ZIP compression. It excludes debug symbols outside the bundle. App Store download sizes depend on signing, compression and thinning.
- **Android** uses the entire release APK as produced by Gradle, including DEX files, assets, resources and native libraries. We restricted the build to `arm64-v8a` and checked every entry under `lib/` in each APK. The Compose projects sign their release builds with a local key. Day’s APKs are unsigned. These are package sizes before installation.
- **Simulators and emulators** supplied the screenshots. The size measurements come from separate release builds. The captures show the original reference apps and Day on both platforms. The operating system, keyboard, map service and available window size can all affect the result.

## Source counts

We recounted the Day sources for Reply and Jetnews on December 18 after the Android layout changes. The package sizes above are from the earlier release builds.

[The measurement script](scripts/measure.py) uses cloc 2.12 to count physical lines of application code. It excludes blank lines, comment-only lines, generated output, manifests, build tooling, test sources and previews. It counts imports and data declarations in application source. Bundled photos, JSON and translation files contribute to the package size only.

| Language | Included source |
| --- | --- |
| Rust | Each Day app’s `src` and Scrumdinger’s `SampleData/src`. Both platform branches count once. Test modules and test-only fixture loaders are removed before counting. |
| Swift | The app directory and the `Sources` of Scrumdinger’s ThemeKit, TimerKit and TranscriptionKit. Preview content and `#Preview` blocks are excluded. |
| Kotlin | `app/src/main` in each Compose project. Preview functions, preview annotations and their provider are excluded. Tests and instrumentation live in separate source sets. |

## Repeating the measurements

Run `python3 scripts/measure.py` from the repository root for source counts alone. The source filters match declarations in these samples. Check the filters when adding a language feature, test module or preview.

For package sizes, make two clean working copies with the same sample directories. Use the [local Day setup](DAY-DEVELOPMENT.md) in each. In the temporary iOS copy, run the following in each Day project. The local patch changes the lockfile in that copy.

```sh
day patch --local "$DAY_CHECKOUT"
day pack -t ios-uikit --no-sign
```

In each SwiftUI project, set `SAMPLE` to `Landmarks` or `Scrumdinger` for the Xcode scheme.

```sh
xcodebuild -scheme "$SAMPLE" -configuration Release -sdk iphoneos \
  -destination 'generic/platform=iOS' -derivedDataPath build \
  ARCHS=arm64 CODE_SIGNING_ALLOWED=NO build
```

In the Android copy, build each Day app with the single ABI set in the environment.

```sh
day patch --local "$DAY_CHECKOUT"
DAY_ANDROID_ABI=arm64-v8a day build -t android-material --profile release
```

In each temporary Compose project add `ndk { abiFilters.add("arm64-v8a") }` inside `android.defaultConfig` in `app/build.gradle.kts`. Run `./gradlew :app:assembleRelease`. Keep the original Gradle files in the comparison repository unchanged.

Back at the repository root, supply the two build roots to the script. Each root should contain the four sample folders. Run this command with the sources used to make the packages.

```sh
python3 scripts/measure.py --ios "$IOS_ROOT" --android "$ANDROID_ROOT"
```
