# Jetnews

[Google’s Jetnews](JetpackCompose/) combines a news feed, an article reader and a list of interests. The [Day version](Day/) reuses the articles and illustrations. Try saving a story in the feed, then open it to see the same bookmark in the reader.

See [how the layout responds to larger and smaller text](../DAY-LAYOUT.md#jetnews).

## Release size and source code

| Implementation | Language | Code lines | iOS .app | Android APK |
| --- | --- | ---: | ---: | ---: |
| [Jetpack Compose](JetpackCompose/) | Kotlin | 5,070 | — | 3.84 MiB |
| [Day](Day/) | Rust | 1,201 | 10.51 MiB | 9.86 MiB |

We measured the uncompressed arm64 iOS app bundle and the full Android APK with only `arm64-v8a` native libraries. The [line counts](../DAY-MOBILE.md#source-counts) exclude tests, previews, comments and blank lines. Shared Rust code counts once.

Google writes the article text in [Kotlin](JetpackCompose/app/src/main/java/com/example/jetnews/data/posts/impl/PostsData.kt), so those lines count toward the Kotlin total. Day loads the same stories from a [JSON resource](Day/resource/assets/posts.json). The JSON contributes to both Day package sizes.

## The lead story

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · The lead story](screenshots/home-jetpackcompose.png) | ![Day · Android · The lead story](screenshots/home-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · The lead story](screenshots/home-day-ios.png)

</details>

The compass illustration sets the width of the first story. Compose crops the image to its bounds. Day makes the [image](https://daybrite.dev/docs/reference/images) resizable, fills a 180‑unit frame and rounds the corners. The headline wraps below it.

> **Android headline tweak.** Compose specifies `LineBreak.Heading`. Day’s [heading helper](Day/src/style.rs#L116-L130) uses a [native tweak](https://daybrite.dev/docs/reference/tweaks) to call `TextView.setBreakStrategy` with Android’s balanced strategy. It redistributes words across long headings. The app uses Day’s [text styles](https://daybrite.dev/docs/reference/text) for size and line limits.

**Jetpack Compose** · [PostCardTop.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/home/PostCardTop.kt#L52-L61)

```kotlin
val imageModifier = Modifier
    .heightIn(min = 180.dp)
    .fillMaxWidth()
    .clip(shape = MaterialTheme.shapes.large)
Image(
    painter = painterResource(post.imageId),
    contentDescription = null, // decorative
    modifier = imageModifier,
    contentScale = ContentScale.Crop,
)
```

**Day** · [feed.rs](Day/src/feed.rs#L13-L21)

```rust
pub(super) fn hero(post: Post) -> impl Piece {
    image(post.art())
        .resizable()
        .fill()
        .decorative()
        .height(180.)
        .grow(Dimension::Width)
        .corner_radius(8.)
}
```

## Saving an article

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Saving an article](screenshots/saved-jetpackcompose.png) | ![Day · Android · Saving an article](screenshots/saved-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Saving an article](screenshots/saved-day-ios.png)

</details>

Tap the bookmark beside “A Little Thing about Android Module Paths”. The story stays closed. Day keeps the same [button](https://daybrite.dev/docs/reference/buttons) in the row and updates its vector, color, accessible name and selection when the saved set changes. Both apps keep bookmarks in memory.

**Jetpack Compose** · [JetnewsIcons.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/utils/JetnewsIcons.kt#L41-L59)

```kotlin
fun BookmarkButton(isBookmarked: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val clickLabel = stringResource(
        if (isBookmarked) R.string.unbookmark else R.string.bookmark,
    )
    IconToggleButton(
        checked = isBookmarked,
        onCheckedChange = { onClick() },
        modifier = modifier.semantics {
            // Use a custom click label that accessibility services can communicate to the user.
            // We only want to override the label, not the actual action, so for the action we pass null.
            this.onClick(label = clickLabel, action = null)
        },
    ) {
        Icon(
            painter = if (isBookmarked) painterResource(R.drawable.ic_bookmark) else painterResource(R.drawable.ic_bookmark_outline),
            contentDescription = null, // handled by click label of parent
        )
    }
}
```

**Day** · [style.rs](Day/src/style.rs#L147-L169)

```rust
pub(super) fn bookmark(app: News, post: Post) -> impl Piece {
    let id = post.id();
    let saved = move || app.saved.with(|s| s.contains(id));
    button(move || {
        if saved() {
            str::unbookmark().format()
        } else {
            str::bookmark().format()
        }
    })
    .image(move || {
        if saved() {
            v::bookmark
        } else {
            v::bookmark_outline
        }
    })
    .icon_only()
    .plain()
    .icon_tint(move || if saved() { primary() } else { ink() })
    .selected(saved)
    .action(move || toggle(app.saved, id))
}
```

## Popular on Jetnews

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Popular on Jetnews](screenshots/popular-jetpackcompose.png) | ![Day · Android · Popular on Jetnews](screenshots/popular-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Popular on Jetnews](screenshots/popular-day-ios.png)

</details>

Scroll down to **Popular on Jetnews**, then swipe sideways through its cards. Compose adds horizontal scrolling to a row. Day places a horizontal [scroll view](https://daybrite.dev/docs/reference/scroll) inside the vertical feed. Moving through the cards leaves the feed at the same height.

**Jetpack Compose** · [HomeScreens.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/home/HomeScreens.kt#L517-L530)

```kotlin
Row(
    modifier = Modifier
        .horizontalScroll(rememberScrollState())
        .height(IntrinsicSize.Max)
        .padding(horizontal = 16.dp),
    horizontalArrangement = Arrangement.spacedBy(8.dp),
) {
    for (post in posts) {
        PostCardPopular(
            post,
            navigateToPost,
        )
    }
}
```

**Day** · [feed.rs](Day/src/feed.rs#L115-L132)

```rust
fn carousel(app: News) -> impl Piece {
    let cards = POPULAR
        .map(|post| tile(app, post))
        .into_iter()
        .collect::<Vec<_>>();
    column((
        txt(str::home_popular_section_title(), Type::Title).padding(16.),
        scroll(
            row(cards)
                .align(VAlign::Top)
                .spacing(8.)
                .padding(Insets::new(0., 16., 0., 16.)),
        )
        .horizontal()
        .grow(Dimension::Width),
        spacer().height(16.),
        divider_line(),
    ))
```

## Reading an article

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Reading an article](screenshots/article-jetpackcompose.png) | ![Day · Android · Reading an article](screenshots/article-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Reading an article](screenshots/article-day-ios.png)

</details>

Open “Redesigning the Android Studio Logo”. The illustration appears again above the author and story. The reader lays out paragraphs from the article data and places its actions along the bottom of a phone screen.

**Jetpack Compose** · [PostContent.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/post/PostContent.kt#L97-L110)

```kotlin
fun LazyListScope.postContentItems(post: Post) {
    item {
        PostHeaderImage(post)
        Spacer(Modifier.height(defaultSpacerSize))
        Text(post.title, style = MaterialTheme.typography.headlineLarge)
        Spacer(Modifier.height(8.dp))
        if (post.subtitle != null) {
            Text(post.subtitle, style = MaterialTheme.typography.bodyMedium)
            Spacer(Modifier.height(defaultSpacerSize))
        }
    }
    item { PostMetadata(post.metadata, Modifier.padding(bottom = 24.dp)) }
    items(post.paragraphs) { Paragraph(paragraph = it) }
}
```

**Day** · [reader.rs](Day/src/reader.rs#L81-L99)

```rust
let mut blocks = vec![
    feed::hero(post).any(),
    heading(story.title.as_str(), Type::Headline)
        .grow(Dimension::Width)
        .padding(Insets::new(16., 0., 8., 0.))
        .any(),
    txt(story.subtitle.as_str(), Type::Caption)
        .grow(Dimension::Width)
        .padding(Insets::new(0., 0., 16., 0.))
        .any(),
    metadata.any(),
];
blocks.extend(story.paragraphs.iter().map(|p| paragraph(p).any()));
scroll(
    column(blocks)
        .align(HAlign::Leading)
        .spacing(0.)
        .padding(Insets::new(0., 16., 0., 16.))
        .grow(Dimension::Width),
```

## A failed refresh

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · A failed refresh](screenshots/retry-jetpackcompose.png) | ![Day · Android · A failed refresh](screenshots/retry-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · A failed refresh](screenshots/retry-day-ios.png)

</details>

Pull down four times after the initial load, waiting for each refresh to finish. The sample repository fails every fifth request. The stories remain visible, and **Retry** starts another request. Day tracks the [request number](Day/src/lib.rs#L83-L110) so an older response cannot replace newer content.

**Jetpack Compose** · [HomeScreens.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/home/HomeScreens.kt#L358-L373)

```kotlin
val refreshState = rememberPullToRefreshState()
PullToRefreshBox(
    isRefreshing = loading,
    onRefresh = onRefresh,
    content = { content() },
    state = refreshState,
    indicator = {
        Indicator(
            modifier = modifier
                .align(Alignment.TopCenter)
                .padding(),
            isRefreshing = loading,
            state = refreshState,
        )
    },
)
```

**Day** · [feed.rs](Day/src/feed.rs#L173-L182)

```rust
let feed = scroll(
    column(sections)
        .align(HAlign::Leading)
        .spacing(0.)
        .grow(Dimension::Width),
)
.scroll_state(app.feed_scroll);
pull_to_refresh(app.refreshing, feed.grow(Dimension::Both))
    .on_refresh(move || app.refresh())
    .grow(Dimension::Both)
```

## Home and Interests

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Home and Interests](screenshots/drawer-jetpackcompose.png) | ![Day · Android · Home and Interests](screenshots/drawer-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Home and Interests](screenshots/drawer-day-ios.png)

</details>

Open the menu at the top left. The drawer highlights Home and offers Interests below it. Tapping outside closes the drawer. On a larger screen the destinations move to the rail at the left of the feed.

**Jetpack Compose** · [AppDrawer.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/AppDrawer.kt#L60-L75)

```kotlin
JetNewsLogo(
    modifier = Modifier.padding(horizontal = 28.dp, vertical = 24.dp),
)
navigationItems.forEach { navigationItem ->
    key(navigationItem.navKey) {
        NavigationDrawerItem(
            label = { Text(stringResource(id = navigationItem.labelResourceId)) },
            icon = { Icon(painterResource(navigationItem.iconResourceId), null) },
            selected = currentTopLevelKey == navigationItem.navKey,
            onClick = {
                navigate(navigationItem.navKey)
                closeDrawer()
            },
            modifier = Modifier.padding(NavigationDrawerItemDefaults.ItemPadding),
        )
    }
```

**Day** · [navigation.rs](Day/src/navigation.rs#L109-L129)

```rust
fn drawer(app: News) -> impl Piece {
    let brand = row((glyph(v::jetnews_logo, primary(), 24.), wordmark(ink())))
        .align(VAlign::Center)
        .spacing(8.)
        .padding(Insets::new(24., 28., 24., 28.));
    let list = column((
        brand,
        destination(app, false, false),
        destination(app, true, false),
        spacer(),
    ))
    .spacing(0.)
    .align(HAlign::Leading)
    .grow(Dimension::Both)
    .max_width(360.)
    .background(panel());
    let dismiss = rectangle()
        .fill(Color::hex(0).with_alpha(0.32))
        .grow(Dimension::Both)
        .on_tap(move || app.drawer.set(false))
        .a11y(|a| a.role(Role::Button).label(str::close_drawer()));
```

## Following topics

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Following topics](screenshots/followed-jetpackcompose.png) | ![Day · Android · Following topics](screenshots/followed-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Following topics](screenshots/followed-day-ios.png)

</details>

Follow Jetpack Compose and both entries named Kotlin. One Kotlin entry belongs to Android and one to Programming. Both samples track the section as well as the topic, so you can unfollow one without changing the other.

**Jetpack Compose** · [SelectTopicButton.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/interests/SelectTopicButton.kt#L37-L57)

```kotlin
fun SelectTopicButton(modifier: Modifier = Modifier, selected: Boolean = false) {
    val icon = if (selected) painterResource(R.drawable.ic_check) else painterResource(R.drawable.ic_add)
    val iconColor = if (selected) {
        MaterialTheme.colorScheme.onPrimary
    } else {
        MaterialTheme.colorScheme.primary
    }
    val borderColor = if (selected) {
        MaterialTheme.colorScheme.primary
    } else {
        MaterialTheme.colorScheme.onSurface.copy(alpha = 0.1f)
    }
    val backgroundColor = if (selected) {
        MaterialTheme.colorScheme.primary
    } else {
        MaterialTheme.colorScheme.onPrimary
    }
    Surface(
        color = backgroundColor,
        shape = CircleShape,
        border = BorderStroke(1.dp, borderColor),
```

**Day** · [interests.rs](Day/src/interests.rs#L69-L84)

```rust
fn option(app: News, choice: Interest, text: Name) -> impl Piece {
    let followed = move || app.selected.with(|s| s.contains(&choice));
    let badge = switch(followed, |selected| {
        let (asset, fg, bg) = if *selected {
            (v::check, on_primary(), primary())
        } else {
            (v::add, primary(), on_primary())
        };
        glyph(asset, fg, 20.)
            .padding(8.)
            .background(bg)
            .corner_radius(18.)
    });
    let picture = image(res::images::placeholder_1_1)
        .fill()
        .decorative()
```

## The feed on a tablet

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · The feed on a tablet](screenshots/wide-jetpackcompose.png) | ![Day · Android · The feed on a tablet](screenshots/wide-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · The feed on a tablet](screenshots/wide-day-ios.png)

</details>

With the navigation rail visible, the feed occupies a 334‑unit column. The rest of the window initially says “Select a post”. Day uses [list and detail navigation](https://daybrite.dev/docs/reference/navigation). Its [search field](Day/src/feed.rs#L137-L152) asks for an outline and a leading vector. Material draws the focus stroke and places the magnifier. UIKit uses a rounded field.

**Jetpack Compose** · [HomeScreens.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/home/HomeScreens.kt#L120-L136)

```kotlin
entry<HomeKey>(
    metadata = ListDetailScene.list(
        ListDetailScene.ListConfiguration(
            modifier = Modifier.width(334.dp),
            detailPlaceholder = {
                Surface(modifier = Modifier.fillMaxSize()) {
                    Box(contentAlignment = Alignment.Center) {
                        Text(
                            stringResource(R.string.home_detail_placeholder),
                            style = MaterialTheme.typography.labelLarge,
                        )
                    }
                }
            },
        ),
    ),
) {
```

**Day** · [navigation.rs](Day/src/navigation.rs#L141-L155)

```rust
fn home(app: News, wide: bool) -> impl Piece {
    list_detail(
        app.opened,
        move |mode| feed::page(app, mode == DetailLayout::Split),
        move |post, mode| reader::page(app, *post, mode == DetailLayout::Split),
    )
    .split_when(move || wide)
    .list_width(334.)
    .empty(|| {
        txt(str::home_detail_placeholder(), Type::Label)
            .aligned(Alignment::Center)
            .grow(Dimension::Both)
    })
    .page_style(|_| PageStyle::new().content_only())
}
```

## Article controls on a tablet

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Article controls on a tablet](screenshots/reading-jetpackcompose.png) | ![Day · Android · Article controls on a tablet](screenshots/reading-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Article controls on a tablet](screenshots/reading-day-ios.png)

</details>

Select the lead story. You can still see the other headlines beside it. The actions move from the bottom of the phone to the top of the reading pane. Day keeps a separate [scroll position](https://daybrite.dev/docs/reference/scroll) for each article.

**Jetpack Compose** · [PostScreen.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/post/PostScreen.kt#L346-L358)

```kotlin
private fun PostTopBar(isFavorite: Boolean, onToggleFavorite: () -> Unit, onSharePost: () -> Unit, modifier: Modifier = Modifier) {
    Surface(
        shape = RoundedCornerShape(8.dp),
        border = BorderStroke(Dp.Hairline, MaterialTheme.colorScheme.onSurface.copy(alpha = .6f)),
        modifier = modifier.padding(end = 16.dp),
    ) {
        Row(Modifier.padding(horizontal = 8.dp)) {
            FavoriteButton(onClick = { /* Functionality not available */ })
            BookmarkButton(isBookmarked = isFavorite, onClick = onToggleFavorite)
            ShareButton(onClick = onSharePost)
            TextSettingsButton(onClick = { /* Functionality not available */ })
        }
    }
```

**Day** · [reader.rs](Day/src/reader.rs#L157-L169)

```rust
let offset = app.reader_scroll.with(|states| states[&post]);
if wide {
    return content(post, offset)
        .overlay_aligned(
            Alignment::TopTrailing,
            actions(app, post, true)
                .padding(Insets::new(0., 8., 0., 8.))
                .background(surface_color())
                .corner_radius(8.)
                .padding(Insets::new(0., 0., 0., 16.)),
        )
        .any();
}
```

## Topics in two columns

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Topics in two columns](screenshots/grid-jetpackcompose.png) | ![Day · Android · Topics in two columns](screenshots/grid-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Topics in two columns](screenshots/grid-day-ios.png)

</details>

Open Interests in a wide window. Android and Programming still appear as section headings. The topic rows now share the width in pairs, while each follow button stays with its own label.

**Jetpack Compose** · [InterestsScreen.kt](JetpackCompose/app/src/main/java/com/example/jetnews/ui/interests/InterestsScreen.kt#L496-L513)

```kotlin
val topPaddingPx = topPadding.roundToPx()
val itemSpacingPx = itemSpacing.roundToPx()
val itemMaxWidthPx = itemMaxWidth.roundToPx()

// Number of columns to display on the screen. This is harcoded to 2 due to
// the design mocks, but this logic could change in the future.
val columns = if (outerConstraints.maxWidth < multipleColumnsBreakPointPx) 1 else 2
// Max width for each item taking into account available space, spacing and `itemMaxWidth`
val itemWidth = if (columns == 1) {
    outerConstraints.maxWidth
} else {
    val maxWidthWithSpaces = outerConstraints.maxWidth - (columns - 1) * itemSpacingPx
    (maxWidthWithSpaces / columns).coerceIn(0, itemMaxWidthPx)
}
val itemConstraints = outerConstraints.copy(maxWidth = itemWidth)

// Keep track of the height of each row to calculate the layout's final size
val rowHeights = IntArray(measurables.size / columns + 1)
```

**Day** · [interests.rs](Day/src/interests.rs#L103-L123)

```rust
fn group(app: News, items: &[Name], id: impl Fn(usize) -> Interest, two: bool) -> impl Piece {
    let mut rows = Vec::new();
    for (n, chunk) in items.chunks(if two { 2 } else { 1 }).enumerate() {
        if two {
            let first = option(app, id(n * 2), chunk[0]).grow(Dimension::Width);
            let second = match chunk.get(1) {
                Some(name) => option(app, id(n * 2 + 1), *name)
                    .grow(Dimension::Width)
                    .any(),
                None => spacer().grow(Dimension::Width).any(),
            };
            rows.push(
                row((first, second))
                    .spacing(4.)
                    .grow(Dimension::Width)
                    .max_width(904.)
                    .any(),
            );
        } else {
            rows.push(option(app, id(n), chunk[0]).any());
        }
```

## Galaxy Z Fold5 split screen

On the unfolded Fold5, each app had an 898-pixel pane. Both lead images began 42 pixels from the edge and measured 814 × 473 pixels. Each window was narrow enough to show the [phone layout](#the-lead-story).

![Jetpack Compose on the left and Day on Android on the right in split screen on a Galaxy Z Fold5](screenshots/fold.png)

## Run the sample

Follow the [local setup instructions](../README.md#run-locally), then run these commands from the repository root. Use `--device` to select a simulator or emulator.

```sh
scripts/compare launch Jetnews JetpackCompose
scripts/compare launch Jetnews Day --platform android
scripts/compare launch Jetnews Day --platform ios
```

## Reference provenance

The reference comes from
[android/compose-samples, JetNews at 924e1b5](https://github.com/android/compose-samples/tree/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews),
the same revision used for [Reply](../Reply/). The Kotlin source, resources and
Android tests are unchanged. The original minified APK crashed during
WorkManager startup. Two local [R8 keep rules](JetpackCompose/app/proguard-rules.pro)
preserve the Room database classes. The reference includes its Gradle wrapper,
the two images linked by its README, the [repository license](JetpackCompose/LICENSE)
and [asset terms](JetpackCompose/ASSETS_LICENSE). The upstream fallback signing key
and IDE configuration are excluded.

The reference passed four Android instrumentation tests. The Day port passed
six Rust tests, strict Clippy, an Android release build and an iOS Simulator
build. The screenshot pairs compare Android release builds in English and
dark mode. The comparison covers the in-app experience. The separate Glance
widget, external deep links and process restoration remain outside the Day port.
