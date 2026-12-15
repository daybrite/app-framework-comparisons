# Reply

In [Google’s Reply sample](JetpackCompose/), Ali and Allison appear next to each other in the inbox. Tap a portrait to select a message or tap the subject to open it. The [Day app](Day/) uses the same mail and gestures on Android and iOS.

See [how the layout responds to larger and smaller text](../DAY-LAYOUT.md#reply).

## Release size and source code

| Implementation | Language | Code lines | iOS .app | Android APK |
| --- | --- | ---: | ---: | ---: |
| [Jetpack Compose](JetpackCompose/) | Kotlin | 2,535 | — | 3.41 MiB |
| [Day](Day/) | Rust | 921 | 8.88 MiB | 9.14 MiB |

We measured the uncompressed arm64 iOS app bundle and the full Android APK with only `arm64-v8a` native libraries. The [line counts](../DAY-MOBILE.md#source-counts) exclude tests, previews, comments and blank lines. Shared Rust code counts once.

The Kotlin and Rust totals both include the sample messages written in source. The avatar images contribute to the package sizes.

## Inbox

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Inbox](screenshots/inbox-jetpackcompose.png) | ![Day · Android · Inbox](screenshots/inbox-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Inbox](screenshots/inbox-day-ios.png)

</details>

Google’s [Jetpack Compose app](JetpackCompose/) uses a keyed `LazyColumn`. Day builds a column of twelve cards in a [scroll view](https://daybrite.dev/docs/reference/scroll). Each card has a stable ID, and the search bar stays above the messages as the list moves.

**Jetpack Compose** · [ReplyListContent.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/ReplyListContent.kt#L182-L198)

```kotlin
LazyColumn(
    modifier = modifier
        .fillMaxWidth()
        .padding(top = 80.dp),
    state = emailLazyListState,
) {
    items(items = emails, key = { it.id }) { email ->
        ReplyEmailListItem(
            email = email,
            navigateToDetail = { emailId ->
                navigateToDetail(emailId, ReplyContentType.SINGLE_PANE)
            },
            toggleSelection = toggleEmailSelection,
            isOpened = openedEmail?.id == email.id,
            isSelected = selectedEmailIds.contains(email.id),
        )
    }
```

**Day** · [inbox.rs](Day/src/inbox.rs#L194-L221)

```rust
pub(super) fn page(state: Inbox) -> impl Piece {
    let messages = MAIL
        .into_iter()
        .enumerate()
        .map(|(i, msg)| card(state, i, msg).wrapper_id(day::id!(inbox_message, i as u64)))
        .collect::<Vec<_>>();
    let list = scroll(
        column(messages)
            .spacing(8.)
            .padding(Insets::new(4., 16., 24., 16.))
            .grow(Dimension::Width),
    )
    .scroll_state(state.scroll)
    .grow(Dimension::Both)
    .overlay(when(
        move || state.searching.get(),
        move || {
            spacer()
                .grow(Dimension::Both)
                .background(Color::CLEAR)
                .on_tap(move || state.searching.set(false))
        },
    ))
    .overlay_aligned(Alignment::Top, suggestions(state));
    column((search(state), list))
        .spacing(0.)
        .grow(Dimension::Both)
}
```

## Selecting messages

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Selecting messages](screenshots/selection-jetpackcompose.png) | ![Day · Android · Selecting messages](screenshots/selection-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Selecting messages](screenshots/selection-day-ios.png)

</details>

Tap the portraits of Ali and Allison. Checkmarks replace their photos and the cards change color. A tap on the message body opens a conversation. The Day portrait has its own [button](https://daybrite.dev/docs/reference/buttons) and [accessibility label](https://daybrite.dev/docs/reference/accessibility) inside the card.

**Jetpack Compose** · [ReplyHomeViewModel.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/ReplyHomeViewModel.kt#L67-L73)

```kotlin
fun toggleSelectedEmail(emailId: Long) {
    val currentSelection = uiState.value.selectedEmails
    _uiState.value = _uiState.value.copy(
        selectedEmails = if (currentSelection.contains(emailId))
            currentSelection.minus(emailId) else currentSelection.plus(emailId),
    )
}
```

**Day** · [lib.rs](Day/src/lib.rs#L128-L130)

```rust
fn select(self, id: usize) {
    self.selected.update(|ids| ids[id] = !ids[id]);
}
```

## Searching for “Ali”

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Searching for “Ali”](screenshots/search-jetpackcompose.png) | ![Day · Android · Searching for “Ali”](screenshots/search-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Searching for “Ali”](screenshots/search-day-ios.png)

</details>

Type **Ali**. The suggestion is “Brunch this weekend?” from Ali Connors. The search compares the start of the full name or subject, ignoring case. “Allison” has a second L, so it drops out of the results.

> **Search without native tweaks**
>
> The [docked search bar](https://daybrite.dev/docs/reference/searchfield) keeps one editor mounted. The trailing slot holds the account photo. Back clears the query, while Submit closes the results and keeps the text. Reply chooses the matches and draws the popup.

**Jetpack Compose** · [ReplyAppBars.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/components/ReplyAppBars.kt#L117-L125)

```kotlin
SearchBar(
    state = searchBarState,
    inputField = inputField,
    modifier = modifier,
)
ExpandedDockedSearchBar(
    state = searchBarState,
    inputField = inputField,
) {
```

**Day** · [inbox.rs](Day/src/inbox.rs#L140-L151)

```rust
fn search(state: Inbox) -> impl Piece {
    search_field(state.query)
        .placeholder(str::search_emails())
        .bar(state.searching)
        .back(str::back_button(), move || state.close_search())
        .on_submit(move |_| state.searching.set(false))
        .trailing(ui::avatar(res::images::avatar_6, 32.))
        .background(ui::high())
        .corner_radius(28.)
        .padding(Insets::new(16., 16., 0., 16.))
        .grow(Dimension::Width)
}
```

## The Compose button while scrolling

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · The Compose button while scrolling](screenshots/scrolled-jetpackcompose.png) | ![Day · Android · The Compose button while scrolling](screenshots/scrolled-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · The Compose button while scrolling](screenshots/scrolled-day-ios.png)

</details>

Scroll toward older messages. The pencil stays in the lower corner while the **Compose** label disappears. Scroll back toward the top and the label returns. The Kotlin code observes the list. The Rust code reads direction and position from the same [`ScrollState`](https://daybrite.dev/docs/reference/scroll) that keeps the inbox in place.

**Jetpack Compose** · [ReplyListContent.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/ReplyListContent.kt#L119-L126)

```kotlin
    modifier = Modifier
        .align(Alignment.BottomEnd)
        .padding(16.dp),
    containerColor = MaterialTheme.colorScheme.tertiaryContainer,
    contentColor = MaterialTheme.colorScheme.onTertiaryContainer,
    expanded = emailLazyListState.lastScrolledBackward ||
        !emailLazyListState.canScrollBackward,
)
```

**Day** · [navigation.rs](Day/src/navigation.rs#L164-L178)

```rust
if !layout.dual && layout.nav == Navigation::Bar {
    screen
        .overlay_aligned(
            Alignment::BottomTrailing,
            when(
                move || !state.searching.get() && state.opened.get().is_none(),
                move || {
                    switch(
                        move || state.scroll.at_start() || state.scroll.backward(),
                        |extended| compose(*extended),
                    )
                    .padding(16.)
                },
            ),
        )
```

## Package shipped!

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Package shipped!](screenshots/thread-jetpackcompose.png) | ![Day · Android · Package shipped!](screenshots/thread-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Package shipped!](screenshots/thread-day-ios.png)

</details>

Open the first message. The thread contains seven messages, with sender details, body text and reply controls. The first conversation keeps the sample order. The reply buttons illustrate the layout and do not send mail.

**Jetpack Compose** · [ReplyEmailThreadItem.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/components/ReplyEmailThreadItem.kt#L109-L120)

```kotlin
Button(
    onClick = { /*TODO*/ },
    modifier = Modifier.weight(1f),
    colors = ButtonDefaults.buttonColors(
        containerColor = MaterialTheme.colorScheme.surfaceBright,
    ),
) {
    Text(
        text = stringResource(id = R.string.reply),
        color = MaterialTheme.colorScheme.onSurface,
    )
}
```

**Day** · [thread.rs](Day/src/thread.rs#L43-L52)

```rust
fn reply(title: LocalizedText) -> impl Piece {
    row((spacer(), ui::action(title.clone(), ui::text()), spacer()))
        .spacing(0.)
        .padding(Insets::new(10., 12., 10., 12.))
        .grow(Dimension::Width)
        .background(ui::bright())
        .corner_radius(22.)
        .a11y(move |a| a.role(Role::Button).label(title))
        .grow(Dimension::Width)
}
```

## Other mailboxes

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Other mailboxes](screenshots/tab-jetpackcompose.png) | ![Day · Android · Other mailboxes](screenshots/tab-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Other mailboxes](screenshots/tab-day-ios.png)

</details>

Choose the second destination in the bottom bar. Google’s sample displays its “Screen under construction” placeholder here. The Day app keeps that destination and its selected icon. Return to Inbox to continue reading.

**Jetpack Compose** · [ReplyNavigationComponents.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/navigation/ReplyNavigationComponents.kt#L238-L252)

```kotlin
    NavigationBar(modifier = Modifier.fillMaxWidth()) {
        TOP_LEVEL_DESTINATIONS.forEach { replyDestination ->
            NavigationBarItem(
                selected = currentDestination.hasRoute(replyDestination),
                onClick = { navigateToTopLevelDestination(replyDestination) },
                icon = {
                    Icon(
                        painter = painterResource(id = replyDestination.selectedIcon),
                        contentDescription = stringResource(id = replyDestination.iconTextId),
                    )
                },
            )
        }
    }
}
```

**Day** · [navigation.rs](Day/src/navigation.rs#L190-L205)

```rust
match layout.nav {
    Navigation::Bar => column((
        main,
        row(TABS
            .map(|tab| destination(state, tab, Navigation::Bar))
            .into_iter()
            .collect::<Vec<_>>())
        .spacing(0.)
        .align(VAlign::Center)
        .grow(Dimension::Width)
        .height(80.)
        .background(ui::container()),
    ))
    .spacing(0.)
    .grow(Dimension::Both)
    .any(),
```

## Inbox and conversation

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Inbox and conversation](screenshots/wide-jetpackcompose.png) | ![Day · Android · Inbox and conversation](screenshots/wide-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Inbox and conversation](screenshots/wide-day-ios.png)

</details>

In a wide window the first conversation appears beside the inbox. [`list_detail`](https://daybrite.dev/docs/reference/navigation) supplies a default detail until you choose a message. Narrow the window and only an explicit selection stays open.

**Jetpack Compose** · [ReplyListContent.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/ReplyListContent.kt#L92-L100)

```kotlin
    second = {
        ReplyEmailDetail(
            email = replyHomeUIState.openedEmail ?: replyHomeUIState.emails.first(),
            isFullScreen = false,
        )
    },
    strategy = HorizontalTwoPaneStrategy(splitFraction = 0.5f, gapWidth = 16.dp),
    displayFeatures = displayFeatures,
)
```

**Day** · [navigation.rs](Day/src/navigation.rs#L154-L163)

```rust
let screen = list_detail(
    state.opened,
    move |_| inbox::page(state),
    move |id, mode| thread::page(state, id.0, mode == DetailLayout::Split),
)
.empty(move || thread::page(state, 0, true))
.split_when(move || layout.dual)
.spacing(16.)
.page_style(|_| PageStyle::new().content_only())
.grow(Dimension::Both);
```

## Permanent navigation drawer

| Jetpack Compose | Day · Android |
| --- | --- |
| ![Jetpack Compose · Permanent navigation drawer](screenshots/drawer-jetpackcompose.png) | ![Day · Android · Permanent navigation drawer](screenshots/drawer-day-android.png) |

<details>
<summary>View Day on iOS</summary>

![Day · iOS · Permanent navigation drawer](screenshots/drawer-day-ios.png)

</details>

With enough room for a third column, the navigation rail becomes a drawer. Mailbox names sit beside their icons, and **Compose** moves into the drawer. Day checks the [window size and layout](https://daybrite.dev/docs/reference/navigation) when deciding which navigation controls to show.

**Jetpack Compose** · [ReplyNavigationComponents.kt](JetpackCompose/app/src/main/java/com/example/reply/ui/navigation/ReplyNavigationComponents.kt#L93-L102)

```kotlin
val navLayoutType = when {
    adaptiveInfo.windowPosture.isTabletop -> NavigationSuiteType.NavigationBar

    adaptiveInfo.windowSizeClass.isCompact() -> NavigationSuiteType.NavigationBar

    adaptiveInfo.windowSizeClass.isWidthAtLeastBreakpoint(WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND) &&
        windowSize.width >= 1200.dp -> NavigationSuiteType.NavigationDrawer

    else -> NavigationSuiteType.NavigationRail
}
```

**Day** · [lib.rs](Day/src/lib.rs#L63-L74)

```rust
let nav = if tabletop || height == HeightClass::Compact || width == WidthClass::Compact {
        Navigation::Bar
    } else if width >= WidthClass::Large {
        Navigation::Drawer
    } else {
        Navigation::Rail
    };
    Self {
        nav,
        dual: width >= WidthClass::Expanded || (width == WidthClass::Medium && separating),
    }
}
```

## Inbox scrolling on Android

The [release measurements](PERFORMANCE.md) cover a full scroll sequence. The [frame analysis](rendering/) separates the fling after lift-off from the drag and mouse-wheel input. The first part of the fling had similar frame timing in both apps on the test emulator.

## Run the sample

Follow the [local setup instructions](../README.md#run-locally), then run these commands from the repository root. Use `--device` to select a simulator or emulator.

```sh
scripts/compare launch Reply JetpackCompose
scripts/compare launch Reply Day --platform android
scripts/compare launch Reply Day --platform ios
```

## Source

The reference comes from
[android/compose-samples, Reply at 924e1b5](https://github.com/android/compose-samples/tree/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply).
Its Kotlin, resources, wrapper and build scripts are unchanged. This copy
includes the upstream [license](JetpackCompose/LICENSE), omits the fallback debug
keystore and links to the upstream README illustrations. Build a debug APK
once to create the usual local Android debug key before building a release
for the emulator. See also the [asset licenses](JetpackCompose/ASSETS_LICENSE).
