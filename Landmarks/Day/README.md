# Landmarks in Day

This version of the [classic Landmarks tutorial](../SwiftUI/) uses UIKit and Apple Maps on iOS, and Material and Google Maps on Android.

See the [Day documentation](https://daybrite.dev/docs/), [release measurements](../../DAY-MOBILE.md) and [screens on iOS and Android](../).

## Build and run

Follow the [local Day build instructions](../../DAY-DEVELOPMENT.md).

### iOS

Run from this directory with Xcode and a simulator or device identifier.

```sh
day launch -t ios-uikit --ios-simulator "$IOS_UDID" --day-src "$DAY_CHECKOUT" --detach
day launch -t ios-uikit --ios-device "$IPHONE_UDID" --day-src "$DAY_CHECKOUT" --detach
```

Device builds require a local development certificate and a provisioning
profile covering `dev.daybrite.landmarks.day` and the device. The Air 2 runs
iPadOS 15 and uses the classic device tools. For that device, package the
signed app under `Payload/LandmarksDay.app` with no extra resource files and
use `ideviceinstaller` and `idevicedebug --detach` on the paired device.

### Android

Use an emulator with Google Play services. Set `ANDROID_SERIAL` to its
identifier from `adb devices`, then run from this directory.

```sh
day launch -t android-material --android-device "$ANDROID_SERIAL" --day-src "$DAY_CHECKOUT" --detach
```

Without a key, open a landmark and tap **Open in Google Maps** to see its
coordinates in Google Maps. To display the interactive map in the detail
page, enable Maps SDK for Android and restrict the key to the package
`dev.daybrite.landmarks.day` and the SHA-1 fingerprint of the signing
certificate used for the build.

Create `platform/android/AndroidManifest.xml` in this directory, enter
the key in the empty value below, and rebuild. Git ignores this local
manifest. Avoid putting keys in the generated Gradle project under `build/`
because Day regenerates that project.

```xml
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application>
        <meta-data android:name="com.google.android.geo.API_KEY"
                   android:value="" />
    </application>
</manifest>
```

## Implementation

- [Navigation](src/lib.rs) keeps independent selections for Featured and List.
  A compact window pushes a native detail and uses a collapsing navigation title.
  A regular window keeps the sidebar and selected landmark side by side.
- [Featured](src/featured.rs) uses Day’s native [pager](https://daybrite.dev/docs/reference/pager), a gradient overlay, and
  horizontal scroll views. Rotating the three page identities after a swipe
  makes the last page adjacent to the first.
- [Landmarks](src/places.rs) shares a set of favorite IDs with both tabs.
  `day-piece-map-apple` on iOS and `day-piece-map-google` on Android use
  the same coordinates and initial camera from the sample.
  The photo clips inside a separate white surface that casts its shadow.
- [Profile](src/profile.rs) uses a sheet and a draft with Done and Cancel.
  [Activity](src/activity.rs) draws the badges and the elevation, heart rate
  and pace charts on [Day Canvas](https://daybrite.dev/docs/reference/canvas) using the sample's first hike.
- [UIKit details](src/ios.rs) use a [tweak](https://daybrite.dev/docs/reference/tweaks)
  for the filled star and chart symbols. The [list](https://daybrite.dev/docs/reference/list)
  owns activation, disclosure and separator placement. The detail star stays mounted as
  its selected state changes. A [form](https://daybrite.dev/docs/reference/forms)
  lays out the profile editor and the username keeps the platform text color.

The sample keeps changes in memory. Both tabs use [`list_detail`](https://daybrite.dev/docs/reference/navigation) with a native
UIKit split on larger windows. Each tab has its own scroll state.
The graphs change without the SwiftUI spring animation. The badge colors
approximate the source hue filters. The profile editor commits with Done.
Dismissing the sheet mid-edit discards the draft. Map detail depends on the
device, viewport and availability of the platform's map service.

## Assets and attribution

Copyright © 2023 Apple Inc. The original sample's [license](../SwiftUI/LICENSE/LICENSE.txt)
applies to the photos, launcher icon, JSON data, adapted messages, and badge
and chart designs. The 15 JPEGs, icon and two data files are byte-for-byte
copies with filenames for Day's [generated resources](src/model.rs).
The [English Fluent catalog](resource/locales/en/app.ftl) supplies the controls
and accessibility labels. Original list and profile vectors carry their
CC-BY-SA-4.0 notices in [resource/vectors](resource/vectors/).
