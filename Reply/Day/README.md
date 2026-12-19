# Reply in Day

The [Reply sample](../JetpackCompose/) runs without a mail account or network service. Day builds native Material and UIKit views from the same Rust screen definitions.

See the [Day documentation](https://daybrite.dev/docs/), [release measurements](../../DAY-MOBILE.md) and [screens on iOS and Android](../).

## Build

Follow the [local Day build instructions](../../DAY-DEVELOPMENT.md) first.
Use the matching development CLI and a booted device.

```sh
day launch -t android-material --android-device "$DAY_SERIAL" --day-src "$DAY_CHECKOUT" --detach
day launch -t ios-uikit --ios-simulator "$IOS_UDID" --day-src "$DAY_CHECKOUT" --detach
```

## Implementation

- [Typography](src/style.rs) uses [semantic fonts](https://daybrite.dev/docs/reference/text)
  for senders, subjects and previews. The same presets apply in the inbox
  and the conversation. The system text size determines the line heights.
- [State](src/lib.rs) tracks selection, search, conversation, Back and
  window size. [Navigation](src/navigation.rs) uses icon-only destinations
  and Reply's thresholds for the bar, rail and drawer. A typed selection drives
  `list_detail`. On wide screens the first thread is a preview until the user
  selects one. A shared [`ScrollState`](https://daybrite.dev/docs/reference/scroll) keeps the inbox position across layout changes.
- [Inbox](src/inbox.rs) shows the 12 messages in a native scroll view.
  Tap a sender or long-press a card to select it. Search matches the start
  of a sender's full name or subject, ignoring case. The [search bar](https://daybrite.dev/docs/reference/searchfield)
  binds focus to the results popup. Its Back action clears the query.
  Submit dismisses results while keeping the text. The sender is a separately named native button with custom content.
- [Conversation](src/thread.rs) shows seven messages. [Mail](src/mail.rs)
  keeps the first thread in reference order and shuffles the rest once per
  launch. The [inbox](src/lib.rs) lives in [app scope](https://daybrite.dev/docs/explanation/state).
  Changing Android font or display size keeps the current selection, query and thread order
  until the process exits.
- [Colors](src/style.rs) use the reference's normal-contrast light and
  dark roles. Text metrics, system bars, keyboards and transitions vary
  by platform. Day uses the available fold posture to select the layout.

See the [walkthrough](../) and [scroll measurements](../PERFORMANCE.md).

## Credits

The Android Open Source Project, copyright 2022, supplies the sample data,
labels, color roles, icons and portraits under the
[Apache License 2.0](../JetpackCompose/LICENSE). The [English catalog](resource/locales/en/app.ftl)
adapts the sample strings and Kotlin providers. The [vectors](resource/vectors/)
preserve the original path data in SVG. [Portraits](resource/images/)
are copied unchanged. Day generates the typed resource accessors at build time.
The original [Day app icon](resource/icons/icon.svg) is © The Daybrite Project,
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
