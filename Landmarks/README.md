# Landmarks

Apple’s [SwiftUI tutorial](SwiftUI/) starts with a photograph of Turtle Rock and builds a guide to twelve landmarks. The [Day app](Day/) uses the same photographs and landmark records on iPhone, iPad and Android.

See [how the layout responds to larger and smaller text](../DAY-LAYOUT.md#landmarks).

## Release size and source code

| Implementation | Language | Code lines | iOS .app | Android APK |
| --- | --- | ---: | ---: | ---: |
| [SwiftUI](SwiftUI/) | Swift | 891 | 5.86 MiB | — |
| [Day](Day/) | Rust | 967 | 15.42 MiB | 14.88 MiB |

We measured the uncompressed arm64 iOS app bundle and the full Android APK with only `arm64-v8a` native libraries. The [line counts](../DAY-MOBILE.md#source-counts) exclude tests, previews, comments and blank lines. Shared Rust code counts once.

The size includes the bundled photographs, hike readings and landmark records. Each Day build includes its platform’s map integration. Map tiles fetched over the network are outside these measurements.

## Featured

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Featured](screenshots/home-swiftui.png) | ![Day · iOS · Featured](screenshots/home-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Featured](screenshots/home-day-android.png)

</details>

The featured photo spans the full width of the phone. Under it, each category has its own row of thumbnails. SwiftUI puts the carousel and rows in a list. Day groups the rows in a column and saves the [scroll position](https://daybrite.dev/docs/reference/scroll) when you open a landmark.

**SwiftUI** · [CategoryHome.swift](SwiftUI/Landmarks/Views/Categories/CategoryHome.swift#L15-L26)

```swift
NavigationSplitView {
    List {
        PageView(pages: modelData.features.map { FeatureCard(landmark: $0) })
            .listRowInsets(EdgeInsets())

        ForEach(modelData.categories.keys.sorted(), id: \.self) { key in
            CategoryRow(categoryName: key, items: modelData.categories[key]!)
        }
        .listRowInsets(EdgeInsets())
    }
    .listStyle(.inset)
    .navigationTitle("Featured")
```

**Day** · [featured.rs](Day/src/featured.rs#L129-L146)

```rust
pub(super) fn gallery(browser: Browser, wide: bool) -> impl Piece {
    let app = browser.app;
    scroll(
        column((
            carousel(),
            category(browser, Category::Lakes),
            category(browser, Category::Mountains),
            category(browser, Category::Rivers),
            profile::sheet(app),
        ))
        .spacing(0.)
        .grow(Dimension::Width)
        .padding(if wide {
            Insets::new(0., 16., 16., 16.)
        } else {
            Insets::ZERO
        }),
    )
```

## St. Mary Lake

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · St. Mary Lake](screenshots/page-swiftui.png) | ![Day · iOS · St. Mary Lake](screenshots/page-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · St. Mary Lake](screenshots/page-day-android.png)

</details>

Swipe left across Turtle Rock to see St. Mary Lake. Watch the page indicator below the caption. Apple’s `PageView` updates a binding when the page changes. The Day [pager](https://daybrite.dev/docs/reference/pager) uses the selected index to choose the photo and the active dot.

**SwiftUI** · [PageView.swift](SwiftUI/Landmarks/Views/PageView/PageView.swift#L10-L22)

```swift
struct PageView<Page: View>: View {
    var pages: [Page]
    @State private var currentPage = 0

    var body: some View {
        ZStack(alignment: .bottomTrailing) {
            PageViewController(pages: pages, currentPage: $currentPage)
            PageControl(numberOfPages: pages.count, currentPage: $currentPage)
                .frame(width: CGFloat(pages.count * 18))
                .padding(.trailing)
        }
        .aspectRatio(3 / 2, contentMode: .fit)
    }
```

**Day** · [featured.rs](Day/src/featured.rs#L83-L91)

```rust
pager(state, busy, pages, show)
    .grow(Dimension::Width)
    .aspect_ratio(1.5)
    .overlay_aligned(
        Alignment::BottomTrailing,
        row(dots).spacing(0.).padding(Insets::trailing(Space::L.points())),
    )
```

## Browsing the photo rows

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Browsing the photo rows](screenshots/scroll-swiftui.png) | ![Day · iOS · Browsing the photo rows](screenshots/scroll-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Browsing the photo rows](screenshots/scroll-day-android.png)

</details>

Scroll down to Rivers, then swipe across the row. The caption travels with its photo while the other rows stay put. Day wraps each photo and caption in a [button](https://daybrite.dev/docs/reference/buttons) named after the landmark.

**SwiftUI** · [CategoryItem.swift](SwiftUI/Landmarks/Views/Categories/CategoryItem.swift#L14-L24)

```swift
VStack(alignment: .leading) {
    landmark.image
        .renderingMode(.original)
        .resizable()
        .frame(width: 155, height: 155)
        .cornerRadius(5)
    Text(landmark.name)
        .foregroundStyle(.primary)
        .font(.caption)
}
.padding(.leading, 15)
```

**Day** · [featured.rs](Day/src/featured.rs#L98-L110)

```rust
button(place.name.as_str())
    .content(
        column((
            image(place.photo())
                .stretch()
                .decorative()
                .frame(155., 155.)
                .corner_radius(5.),
            label(place.name.as_str())
                .font(Font::Caption)
                .color(SystemColor::Accent),
        ))
        .align(HAlign::Leading)
```

## Landmark list

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Landmark list](screenshots/list-swiftui.png) | ![Day · iOS · Landmark list](screenshots/list-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Landmark list](screenshots/list-day-android.png)

</details>

Both rows start with the landmark’s 50-point photo. In Day, the name anchors the separator and the star follows the favorite set. The [list](https://daybrite.dev/docs/reference/list) opens a destination on a phone and updates the adjacent selection on a tablet.

> **iOS symbol [tweak](https://daybrite.dev/docs/reference/tweaks)**
>
> [The glyph helper](Day/src/ios.rs) configures the filled favorite star and the activity chart’s expand and collapse symbols. UIKit supplies the disclosure indicator in the phone list. The detail screen uses a [native star button](https://daybrite.dev/docs/reference/buttons) with a selection binding.

**SwiftUI** · [LandmarkRow.swift](SwiftUI/Landmarks/Views/Landmarks/LandmarkRow.swift#L14-L26)

```swift
HStack {
    landmark.image
        .resizable()
        .frame(width: 50, height: 50)
    Text(landmark.name)

    Spacer()

    if landmark.isFavorite {
        Image(systemName: "star.fill")
            .foregroundStyle(.yellow)
    }
}
```

**Day** · [places.rs](Day/src/places.rs#L27-L43)

```rust
fn listing(browser: Browser, id: Id) -> impl Piece {
    let l = id.place();
    let app = browser.app;
    let star = switch(
        move || app.favorites.with(|s| s.contains(&id)),
        |on| on.then(|| glyph(Glyph::Favorite).frame(22., 22.)),
    );
    row((
        image(l.photo()).stretch().decorative().frame(50., 50.),
        label(l.name.as_str())
            .separator_anchor()
            .grow(Dimension::Width),
        star,
    ))
    .spacing(Space::S)
    .grow(Dimension::Width)
}
```

## Favorites only

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Favorites only](screenshots/filter-swiftui.png) | ![Day · iOS · Favorites only](screenshots/filter-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Favorites only](screenshots/filter-day-android.png)

</details>

Switch on **Favorites only**. Turtle Rock, Chilkoot Trail and St. Mary Lake remain in their original order. Both implementations filter by landmark identity, so changing a favorite on its detail page updates the right row when you return.

**SwiftUI** · [LandmarkList.swift](SwiftUI/Landmarks/Views/Landmarks/LandmarkList.swift#L10-L18)

```swift
struct LandmarkList: View {
    @Environment(ModelData.self) var modelData
    @State private var showFavoritesOnly = false

    var filteredLandmarks: [Landmark] {
        modelData.landmarks.filter { landmark in
            (!showFavoritesOnly || landmark.isFavorite)
        }
    }
```

**Day** · [model.rs](Day/src/model.rs#L132-L138)

```rust
pub fn filtered(only: bool, favorites: &HashSet<Id>) -> Vec<Id> {
    landmarks()
        .iter()
        .filter(|l| !only || favorites.contains(&l.id))
        .map(|l| l.id)
        .collect()
}
```

## Turtle Rock and the map

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Turtle Rock and the map](screenshots/detail-swiftui.png) | ![Day · iOS · Turtle Rock and the map](screenshots/detail-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Turtle Rock and the map](screenshots/detail-day-android.png)

</details>

The round photograph straddles the bottom edge of the map. SwiftUI clips the image, adds a white stroke and casts a shadow. Day clips the [image](https://daybrite.dev/docs/reference/images) inside a second, slightly larger white circle so the shadow extends beyond the photograph.

Under the photo, the [Day layout](Day/src/places.rs) puts the title, park, divider and description in a column. Day adjusts the space between the divider and the heading as the font changes. One [standard inset](https://daybrite.dev/docs/reference/size-classes#default-spacing) sets all four margins.

The iOS apps use Apple Maps. Day on Android uses Google Maps with a [local Maps SDK key](Day/README.md#android). The coordinates are the same. Labels and terrain come from each map provider.

**SwiftUI** · [CircleImage.swift](SwiftUI/Landmarks/Views/Helpers/CircleImage.swift#L13-L20)

```swift
var body: some View {
    image
        .clipShape(Circle())
        .overlay {
            Circle().stroke(.white, lineWidth: 4)
        }
        .shadow(radius: 7)
}
```

**Day** · [places.rs](Day/src/places.rs#L91-L105)

```rust
let photo = image(l.photo())
    .decorative()
    .frame(246., 246.)
    .corner_radius(123.)
    .padding(4.)
    .surface(
        Surface::new()
            .fill(Color::WHITE)
            .corner_radius(127.)
            .shadow(Shadow::new(Color::rgba(0., 0., 0., 0.35), 14.)),
    );
column((map, spacer().height(130.)))
    .spacing(0.)
    .grow(Dimension::Width)
    .overlay_aligned(Alignment::Bottom, photo)
```

## Profile and badges

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Profile and badges](screenshots/profile-swiftui.png) | ![Day · iOS · Profile and badges](screenshots/profile-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Profile and badges](screenshots/profile-day-android.png)

</details>

Open the profile from Featured. The goal date follows the device clock. The three badges share a drawing, with different colors and captions. SwiftUI draws the badge from paths. Day paints it on a [canvas](https://daybrite.dev/docs/reference/canvas) and places the caption below.

**SwiftUI** · [ProfileSummary.swift](SwiftUI/Landmarks/Views/Profiles/ProfileSummary.swift#L27-L42)

```swift
VStack(alignment: .leading) {
    Text("Completed Badges")
        .font(.headline)

    ScrollView(.horizontal) {
        HStack {
            HikeBadge(name: "First Hike")
            HikeBadge(name: "Earth Day")
                .hueRotation(Angle(degrees: 90))
            HikeBadge(name: "Tenth Hike")
                .grayscale(0.5)
                .hueRotation(Angle(degrees: 45))
        }
        .padding(.bottom)
    }
}
```

**Day** · [activity.rs](Day/src/activity.rs#L4-L16)

```rust
pub(super) fn badge(index: usize, name: LocalizedText) -> impl Piece {
    // Precompute the two hue rotations for the fixed palettes.
    let (top, bottom, ink) = [
        (0xef78dd, 0xefac78, 0x4f4fbf),
        (0xe0963e, 0x6ad47d, 0xb9246c),
        (0xc98a92, 0xa8bc76, 0x633277),
    ][index];
    let art = canvas(move |draw, size| {
        let p = |x: f64, y: f64| Point::new(size.width * (0.084 + x * 0.832), size.height * y);
        let edge = PathBuilder::new()
            .move_to(p(0.95, 0.285))
            .line_to(p(0.6, 0.05))
            .quad_to(p(0.5, 0.), p(0.4, 0.05))
```

## Lonesome Ridge Trail

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Lonesome Ridge Trail](screenshots/chart-swiftui.png) | ![Day · iOS · Lonesome Ridge Trail](screenshots/chart-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Lonesome Ridge Trail](screenshots/chart-day-android.png)

</details>

Expand the hike and choose **Elevation**, **Heart Rate** or **Pace**. Each vertical bar covers the low and high readings for one sample. Both charts scale the values to the available height and keep a minimum height for short bars.

**SwiftUI** · [GraphCapsule.swift](SwiftUI/Landmarks/Views/Hikes/GraphCapsule.swift#L17-L30)

```swift
var heightRatio: CGFloat {
    max(CGFloat(magnitude(of: range) / magnitude(of: overallRange)), 0.15)
}

var offsetRatio: CGFloat {
    CGFloat((range.lowerBound - overallRange.lowerBound) / magnitude(of: overallRange))
}

var body: some View {
    Capsule()
        .fill(color)
        .frame(height: height * heightRatio)
        .offset(x: 0, y: height * -offsetRatio)
}
```

**Day** · [activity.rs](Day/src/activity.rs#L88-L104)

```rust
pub(super) fn ranges(metric: Metric) -> Vec<(f64, f64)> {
    let values = hike()
        .observations
        .iter()
        .map(|o| metric.range(o))
        .collect::<Vec<_>>();
    let low = values.iter().map(|r| r[0]).fold(f64::INFINITY, f64::min);
    let high = values
        .iter()
        .map(|r| r[1])
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (high - low).max(f64::EPSILON);
    values
        .into_iter()
        .map(|[a, b]| ((a - low) / span, ((b - a) / span).max(0.15)))
        .collect()
}
```

## Editing the profile

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Editing the profile](screenshots/edit-swiftui.png) | ![Day · iOS · Editing the profile](screenshots/edit-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Editing the profile](screenshots/edit-day-android.png)

</details>

Choose **Edit**. The username lines up with the values in the rows below it. The [text field](https://daybrite.dev/docs/reference/textfield) uses Day’s plain appearance and trailing alignment.

The [form](https://daybrite.dev/docs/reference/forms) pairs each label with its control and lets taller controls determine row height. The username now uses the system text color. Selecting a season opens a [picker](https://daybrite.dev/docs/reference/picker).

**SwiftUI** · [ProfileEditor.swift](SwiftUI/Landmarks/Views/Profiles/ProfileEditor.swift#L20-L31)

```swift
List {
    HStack {
        Text("Username")
        Spacer()
        TextField("Username", text: $profile.username)
            .foregroundStyle(.secondary)
            .multilineTextAlignment(.trailing)
    }

    Toggle(isOn: $profile.prefersNotifications) {
        Text("Enable Notifications")
    }
```

**Day** · [profile.rs](Day/src/profile.rs#L137-L142)

```rust
let form = form((section((
    labeled(str::username(), name),
    labeled(str::enable_notifications(), toggle(d.notifications)),
    labeled(str::seasonal_photo(), picker(d.season, seasons()).menu()),
    labeled(str::goal_date(), date),
)),))
.padded();
```

## Turning off notifications

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Turning off notifications](screenshots/before-swiftui.png) | ![Day · iOS · Turning off notifications](screenshots/before-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Turning off notifications](screenshots/before-day-android.png)

</details>

Turn off notifications and leave the editor open. SwiftUI copies the saved profile into a draft on entry. Day creates the draft when the [profile sheet](https://daybrite.dev/docs/reference/cover) switches into edit mode. The summary still reads from the saved profile.

**SwiftUI** · [ProfileHost.swift](SwiftUI/Landmarks/Views/Profiles/ProfileHost.swift#L10-L22)

```swift
struct ProfileHost: View {
    @Environment(\.editMode) var editMode
    @Environment(ModelData.self) var modelData
    @State private var draftProfile = Profile.default

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            HStack {
                if editMode?.wrappedValue == .active {
                    Button("Cancel", role: .cancel) {
                        draftProfile = modelData.profile
                        editMode?.animation().wrappedValue = .inactive
                    }
```

**Day** · [profile.rs](Day/src/profile.rs#L163-L173)

```rust
pub(super) fn sheet(app: App) -> impl Piece {
    cover(app.showing_profile, move |_| {
        let edit = Signal::new(false);
        switch(
            move || edit.get(),
            move |&editing| {
                let p = app.profile.get_untracked();
                let (buttons, content) = if editing {
                    let d = Draft::new(p);
                    let view = day::NativeRef::new();
                    let form = editor(d, &view);
```

## Reopening the profile

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Reopening the profile](screenshots/reopened-swiftui.png) | ![Day · iOS · Reopening the profile](screenshots/reopened-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Reopening the profile](screenshots/reopened-day-android.png)

</details>

Dismiss the sheet without pressing **Done**, then open the profile again. Look just below the username. The SwiftUI editor writes its draft on disappearance, so notifications read **Off**. Day saves only on **Done** and shows **On** after dismissal.

**SwiftUI** · [ProfileHost.swift](SwiftUI/Landmarks/Views/Profiles/ProfileHost.swift#L28-L38)

```swift
if editMode?.wrappedValue == .inactive {
    ProfileSummary(profile: modelData.profile)
} else {
    ProfileEditor(profile: $draftProfile)
        .onAppear {
            draftProfile = modelData.profile
        }
        .onDisappear {
            modelData.profile = draftProfile
        }
}
```

**Day** · [profile.rs](Day/src/profile.rs#L175-L187)

```rust
let top = row((
    button(str::cancel()).plain().action(move || {
        end_editing(&cancel_view);
        edit.set(false);
    }),
    spacer(),
    button(str::done()).plain().action(move || {
        end_editing(&view);
        app.profile.set(d.read());
        edit.set(false);
    }),
))
.grow(Dimension::Width);
```

## Featured on a tablet

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Featured on a tablet](screenshots/wide-swiftui.png) | ![Day · iOS · Featured on a tablet](screenshots/wide-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Featured on a tablet](screenshots/wide-day-android.png)

</details>

Open Featured in a wide window. The two tabs share the available width with the detail pane. Each tab keeps its own selection. Until a landmark is selected, the second pane asks you to choose one.

**SwiftUI** · [ContentView.swift](SwiftUI/Landmarks/Views/ContentView.swift#L18-L32)

```swift
var body: some View {
    TabView(selection: $selection) {
        CategoryHome()
            .tabItem {
                Label("Featured", systemImage: "star")
            }
            .tag(Tab.featured)

        LandmarkList()
            .tabItem {
                Label("List", systemImage: "list.bullet")
            }
            .tag(Tab.list)
    }
}
```

**Day** · [lib.rs](Day/src/lib.rs#L61-L70)

```rust
nav(Signal::new(Tab::Featured))
    .style(NavStyle::Tabs)
    .items((
        item(Tab::Featured, str::featured())
            .icon(Symbol::Star)
            .page(move || browse(featured, true)),
        item(Tab::List, str::list())
            .icon(res::vectors::list)
            .page(move || browse(list, false)),
    ))
```

## Silver Salmon Creek

| SwiftUI | Day · iOS |
| --- | --- |
| ![SwiftUI · Silver Salmon Creek](screenshots/lake-swiftui.png) | ![Day · iOS · Silver Salmon Creek](screenshots/lake-day-ios.png) |

<details>
<summary>View Day on Android</summary>

![Day · Android · Silver Salmon Creek](screenshots/lake-day-android.png)

</details>

Select Silver Salmon Creek in Lakes. The photo row stays visible while the map and description open beside it. The Day app uses [`list_detail` and page styles](https://daybrite.dev/docs/reference/navigation) for both widths. On a phone the same selection pushes a detail page.

**SwiftUI** · [CategoryRow.swift](SwiftUI/Landmarks/Views/Categories/CategoryRow.swift#L21-L32)

```swift
ScrollView(.horizontal, showsIndicators: false) {
    HStack(alignment: .top, spacing: 0) {
        ForEach(items) { landmark in
            NavigationLink {
                LandmarkDetail(landmark: landmark)
            } label: {
                CategoryItem(landmark: landmark)
            }
        }
    }
}
.frame(height: 185)
```

**Day** · [lib.rs](Day/src/lib.rs#L78-L94)

```rust
list_detail(
    browser.selected,
    move |layout| {
        let split = layout == DetailLayout::Split;
        if featured {
            featured::home(browser, split).any()
        } else {
            places::list(browser, split).any()
        }
    },
    move |id, _| places::detail(browser.app, *id),
)
.empty(|| {
    spacer()
        .grow(Dimension::Both)
        .overlay(label(str::select_landmark()))
})
```

## Featured on an iPad Air 2

On the physical iPad Air 2 running iPadOS 15.8.8, the system places the tabs at the bottom. The gallery opens on the left. The detail pane waits for a selection, as in the [tablet comparison](#featured-on-a-tablet).

![Day on iPad Air 2 in dark mode with Featured open and no selection](screenshots/hardware.png)

## Run the sample

Follow the [local setup instructions](../README.md#run-locally), then run these commands from the repository root. Use `--device` to select a simulator or emulator.

```sh
scripts/compare launch Landmarks SwiftUI
scripts/compare launch Landmarks Day --platform ios
scripts/compare launch Landmarks Day --platform android
```

## Provenance

Apple's [license](SwiftUI/LICENSE/LICENSE.txt) covers the original sample and
the materials adapted from it. The downloaded archive matched the SHA-512
checksum in Apple's tutorial metadata.

```text
fbbab822e9c4b4a6ca4584d303607faf706b1c9c3a4af9b9d70da56e5b1390f310f5c0d1ecb261191fbe579be9d426583ad37d7f2cbb06de672f52787d4ba869
```
