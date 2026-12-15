# Day component priorities from the Material 3 catalog

Start with actionable feedback, accessible field validation and mixed selection. These three improvements would take an estimated **17–28 engineering days** across Android and iOS. Each solves a common interaction problem while preserving existing Day call sites.

## What to fund first

1. **Give users a way to recover.** [Jetnews builds its own Retry overlay](../Jetnews/Day/src/feed.rs#L205-L230). A framework message with one action would also handle Undo, dismissal and timeouts consistently across apps.
2. **Make form errors accessible.** An app can put a label below an editor today. Day can do more by keeping the error associated with the native editor through focus changes, text scaling and screen-reader announcements.
3. **Represent partial selection.** A parent row needs to say when only some children are selected. The current Boolean binding loses that information. This is a small, well-defined test of native adaptation across every toolkit.
4. **Then add date and numeric ranges.** Budget another **22–36 days** for both. Start with dates because two standard iOS controls give a useful result immediately. Prototype the two-thumb interaction with VoiceOver before promising a single track on iOS.

For a Fold- or iPad-focused release, run the two-day navigation and sheet checks below before funding new containers. If a draft or selection is lost during a size change, prioritize that reproducible defect ahead of new controls.

## Scope and estimates

The [inventory](coverage.json) contains **36 Missing and 161 Partial examples across 32 of 42 families**. The other 120 examples are Built-in or Composed. Each family below links to its [individual assessments](COVERAGE.md) and appears once. Counts describe the demos at [Day ccd76c48](https://github.com/daybrite/day/tree/ccd76c48df4e069c9072a2c2505bd08e46e70e26) against the [pinned AndroidX samples](JetpackCompose/upstream/README.md). They do not predict how many rows a change would close.

Rank reflects the cost of a workaround, reuse across apps, accessibility risk and the quality of the iOS equivalent. For example, one missing date-range example warrants more investment than thirteen partial button variants.

**Days** are planning estimates for one engineer familiar with Day, covering the named scope in Rust, Android Material Views and UIKit, with a mock implementation, tests, documentation and a device pass. They assume the [iOS 15 deployment floor](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/swiftui.md) and existing bindings. The upper end allows for native bridge or accessibility work. Desktop and web follow separately. Estimates for later rows assume the earlier dependencies are available.

**API impact** describes the app-facing change. **Add** means a separate piece, type or helper. **Extend** means an opt-in change to an existing component with its current defaults preserved. **Reuse** means app or example work only. All proposed API names are illustrative. No breaking app migration is recommended.

## Priority 1 — unblock common tasks

| Family | Missing | Partial | Days | API impact and first deliverable |
| --- | ---: | ---: | ---: | --- |
| [Snackbars](COVERAGE.md#snackbars) | 0 | 4 | 5–8 | **Add** an actionable message presenter alongside `toast`. One optional action, duration policy, queue and a single completion result. |
| [Text fields](COVERAGE.md#text-fields) | 0 | 23 | 8–13 | **Extend** `TextField` with reactive supporting text, error, prefix and suffix. Keep validation rules in the app and affixes out of the bound value. |
| [Checkboxes](COVERAGE.md#checkboxes) | 2 | 1 | 4–7 | **Add** a mixed-state selection control. Keep `toggle(bool)` and its checkbox style intact. |
| [Date pickers](COVERAGE.md#date-pickers) | 1 | 2 | 10–16 | **Add** a date-range picker bound to one ordered pair of civil dates. Reuse min and max. **Extend** single-date constraints only as a separate follow-up. |
| [Sliders](COVERAGE.md#sliders) | 3 | 6 | 12–20 | **Add** a range slider with two values, shared limits and step. Keep `Slider.range()` as the bounds of one value. |

### Native behavior and acceptance checks

**Actionable messages.** Use Android’s [Snackbar](https://developer.android.com/reference/com/google/android/material/snackbar/Snackbar). On iOS, host a compact message and native button inside the current window, respecting the keyboard, tab bar and safe area. Keep a durable recovery action in the relevant view when necessary. This is a composed iOS presentation. The existing [Day toast](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/dialogs.md) stays text-only. Queue two messages, invoke Undo just as the first expires and dismiss the host. Each request must finish exactly once, including cancellation, without stealing focus.

**Fields.** Use [TextInputLayout](https://developer.android.com/reference/com/google/android/material/textfield/TextInputLayout) on Android. On iOS, use a native editor with accessory views and a wrapping label in the form row. Associate help and errors with the focused control. Verify large text, right-to-left layout, error clearing and that copying a number excludes its unit. Exercise [existing selection, submit, secure entry and icon support](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/crates/day-pieces/src/leaves.rs#L1467-L1618) in the demo first. Budget **10–18 additional days** only if a concrete formatter needs changes to editing, selection and input-method composition. Avoid rewriting the binding on each keystroke.

**Mixed selection.** Use [MaterialCheckBox](https://developer.android.com/reference/com/google/android/material/checkbox/MaterialCheckBox) on Android. On iOS, use a selectable row or button with a checkmark or dash and an explicit spoken value. A [UISwitch](https://developer.apple.com/documentation/uikit/uiswitch) still suits a Boolean setting. Derive off, mixed or on from the children. Activation requests select-all from mixed and clear-all from on. Test the announcement and action with VoiceOver and TalkBack, including disabled children.

**Date ranges.** Use Android’s [dateRangePicker](https://developer.android.com/reference/com/google/android/material/datepicker/MaterialDatePicker.Builder) and two labeled [UIDatePicker](https://developer.apple.com/documentation/uikit/uidatepicker) controls in an iOS form or sheet. Commit both endpoints together on Apply. Cancel leaves the previous pair intact. Test same-day ranges, leap days, locale changes and invalid endpoints. A highlighted continuous span would need more work than [multiple selection](https://developer.apple.com/documentation/uikit/uicalendarselectionmultidate). For arbitrary disabled dates, allow **5–9 extra days** for a shared rule and accessible validation. Specify when a backend can only reject on commit. Keep [single-date and time bindings](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/datepicker.md) unchanged.

**Numeric ranges.** Use Android’s [RangeSlider](https://developer.android.com/reference/com/google/android/material/slider/RangeSlider). UIKit’s [UISlider](https://developer.apple.com/documentation/uikit/uislider) is single-value. Budget for a custom two-thumb UIKit control with two independently adjustable accessibility elements and a fallback of paired native inputs. Each endpoint needs a stable name, focus order, current limits and step. Test overlapping thumbs, keyboard adjustment and right-to-left direction. Paired inputs provide the value model but leave the shared-track demo Partial. Defer custom thumb art, vertical orientation and centered tracks.

## Priority 2 — improve shared layouts and editing

**Spend two days on existing APIs first.** On the Fold and iPad, spend one day exercising [Day’s navigation layouts](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/navigation.md#list-and-detail) with [Reply’s navigation](../Reply/Day/src/navigation.rs) as a stress case. Test rotation, folding and resizing while a detail is selected. Spend one day testing the [demo’s scrolling bottom sheet](Day/src/demos/forms.rs#L243) using [`cover(...).half_sheet()`](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/cover.md). Compare the half and large presentations. Record which interactions still fail. These checks are separate from the implementation estimates.

| Family | Missing | Partial | Days | API impact and mobile adaptation |
| --- | ---: | ---: | ---: | --- |
| [Chips](COVERAGE.md#chips) | 0 | 8 | 7–12 | **Add** selectable or removable items using the existing wrapping row. Android gets Material chips. UIKit gets wrapping configuration buttons with distinct selection and removal actions. Start here if building token input. |
| [Menus](COVERAGE.md#menus) | 1 | 3 | 12–20 | **Add** a token editor with stable IDs, search text and suggestions alongside the [single-value combo box](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/combobox.md). Use Android autocomplete with removable chips and iOS [search tokens](https://developer.apple.com/documentation/uikit/uisearchtoken) for search, or a wrapping field for recipients. Keep menu scroll position toolkit-owned. |
| [Adaptive](COVERAGE.md#adaptive) | 3 | 4 | 15–25 | **Extend** layout with an optional supporting pane that can move into a sheet or inspector. Use fold bounds and native Back on Android, [split columns](https://developer.apple.com/documentation/uikit/uisplitviewcontroller) and compact pushes or presentations on iPad. Keep one selection and draft across moves. |
| [Bottom Sheet](COVERAGE.md#bottom-sheet) | 2 | 1 | 10–18 | **Extend** cover with requested and observed sheet position. **Add** a persistent panel only where content must stay interactive. Coordinate Android [BottomSheetBehavior](https://developer.android.com/reference/com/google/android/material/bottomsheet/BottomSheetBehavior) with the inner scroll view. Use [UIKit detents](https://developer.apple.com/videos/play/wwdc2021/10029/) or a split inspector on wide iPad. |
| [Lists](COVERAGE.md#lists) | 0 | 9 | 6–11 | **Extend** [list selection](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/list.md) with an opt-in editing mode if composition falls short. Android long-press and contextual actions map to iOS Edit, selectable rows and a toolbar. Provide an explicit entry point on both. |
| [Search bars](COVERAGE.md#search-bars) | 0 | 2 | 4–8 | **Add** a results host only if [`.searchable`](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/search.md) and [`search_field(...).bar(active)`](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/searchfield.md) cannot handle focus, cancel and restoration. Use expanded or docked Android results and navigation-integrated iOS search. |
| [Tabs](COVERAGE.md#tabs) | 0 | 10 | 6–10 | **Add** a local section selector with stable selection and overflow. Reuse horizontal scrolling. Android can scroll a tab strip. Use iOS segments for a few peers and a menu for many. Preserve destination navigation and document tabs. |
| [Top app bar](COVERAGE.md#top-app-bar) | 8 | 0 | 10–17 | **Extend** page chrome with an opt-in scroll source and collapse policy. Reuse [existing title modes](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/DESIGN.md#L3668-L3676). Coordinate Android app bars with the active list. Let UIKit manage large titles and the scroll edge. |
| [Bottom App Bar](COVERAGE.md#bottom-app-bar) | 6 | 0 | 4–7 | **Extend** the same policy to bottom actions after top bars. Support hide and reveal on Android. Allow a stable iOS toolbar when hiding removes essential actions. Keep tab navigation visible. |
| [Floating Toolbar](COVERAGE.md#floating-toolbar) | 0 | 11 | 5–9 | **Extend** [toolbar placement](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/toolbars.md) with a contextual preference after scroll work. Reuse command identity and overflow. Android may float the strip. UIKit can use a selection menu or bottom toolbar. |

**Scope limits.** Day already supports a [three-column sidebar, list and detail](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/navigation.md#the-content-list-three-panes) and [fold-aware layout](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/size-classes.md). The adaptive estimate covers independent supporting content, excluding a rewrite of the [proposed Android navigation backend](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/android-adaptive-navigation-proposal.md). The sheet estimate covers discrete positions and scroll handoff. Avoid exposing raw gesture offsets or requiring arbitrary heights on iOS 15.

**Checks that matter.** A single Back should close the frontmost destination once. Dragging a scrolled sheet should scroll its content before collapsing it at the boundary. Bars must restore after a cancelled gesture and remain reachable with large text. For tokens, test duplicate labels, stale suggestions, keyboard deletion and focus after removal.

## Priority 3 — implement when an app needs it

| Family | Missing | Partial | Days | API impact and mobile adaptation |
| --- | ---: | ---: | ---: | --- |
| [Scroll field](COVERAGE.md#scroll-field) | 5 | 0 | 7–12 | **Add** a bounded value picker only for repeated wheel entry. Use Android number picking and iOS picker wheels with an editable alternative. Try [a stepper or numeric field](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/stepper.md) first. Keep fling and overshoot native. |
| [Time Picker](COVERAGE.md#time-picker) | 0 | 7 | 3–6 | **Extend** `time_picker` with an input preference if keyboard entry is important. Android can offer clock or text. UIKit chooses an appropriate time editor. Honor 12/24-hour settings. |
| [Carousel](COVERAGE.md#carousel) | 3 | 4 | 8–14 | **Extend** [pager](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/pager.md) with visible neighbors and snapping where practical. Use Android snapping lists and iOS collection views. Preserve focus and selected item across resize. Defer parallax and fading grids. |
| [Progress indicators](COVERAGE.md#progress-indicators) | 0 | 6 | 3–6 | **Extend** [progress and spinner](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/progress.md) with a shape preference. Allow Android linear or circular rendering and iOS bar or activity indicator. Never discard a known fraction to satisfy a shape request. |
| [Tooltips](COVERAGE.md#tooltips) | 0 | 12 | 2–4 | **Reuse** [`.tooltip` and `.popover(open, content)`](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/dialogs.md) as in the [catalog](Day/src/demos.rs#L205). If repeated, **add** a help wrapper within this estimate. Use an anchored popup on Android and a popover or compact sheet on iOS. Make interactive help focusable and dismissible. |

## Defer Material-specific styling

These are estimates for **example work only**. The recommended framework budget for these rows is **zero days**. Ship a reusable component only when an app exposes a missing interaction.

| Family | Missing | Partial | Days | API impact and preferred example |
| --- | ---: | ---: | ---: | --- |
| [Buttons](COVERAGE.md#buttons) | 0 | 13 | 1–2 | **Reuse** native emphasis, disabled state and sizing. Let Material and UIKit choose corner shape and elevation. |
| [Icon buttons](COVERAGE.md#icon-buttons) | 0 | 7 | 0.5–1 | **Reuse** labeled icon actions. Check touch targets and spoken names on each platform. |
| [ToggleButtons](COVERAGE.md#togglebuttons) | 0 | 7 | 0.5–1 | **Reuse** selected buttons or segments. Verify that selection is announced independently of tint. |
| [Switches](COVERAGE.md#switches) | 0 | 1 | 0.5 | **Reuse** native switches. Put explanatory icons beside the label and leave the thumb to the system. |
| [Floating action buttons](COVERAGE.md#floating-action-buttons) | 0 | 1 | 1–2 | **Reuse** one primary command as an Android floating action and an iOS navigation or toolbar action. |
| [Extended FAB](COVERAGE.md#extended-fab) | 0 | 4 | 0.5–1 | **Reuse** that command with a visible title when space permits. Avoid requiring animated expansion. |
| [FAB Menu](COVERAGE.md#fab-menu) | 0 | 1 | 0.5–1 | **Reuse** a menu of named actions, anchored to the primary Android button or iOS toolbar item. |
| [Dialogs](COVERAGE.md#dialogs) | 0 | 2 | 1–2 | **Reuse** alerts for decisions and content-bearing covers for custom forms. On iPad use a form sheet or anchored popover. |
| [Loading indicators](COVERAGE.md#loading-indicators) | 0 | 5 | 0.5–1 | **Reuse** a spinner or determinate progress control with a status label. Keep polygon animation optional in the app. |
| [Pull-to-Refresh Indicator](COVERAGE.md#pull-to-refresh-indicator) | 0 | 5 | 1–2 | **Reuse** [native refresh](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/pullrefresh.md). Test cancellation and duplicate requests. Preserve platform pull physics. |
| [Transitions](COVERAGE.md#transitions) | 2 | 0 | 1–2 | **Reuse** native stack and modal motion on both platforms. Demonstrate local animation with reduced motion support. Exact Material presets remain missing. |
| [Typography](COVERAGE.md#typography) | 0 | 2 | 1–2 | **Reuse** [font support](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/fonts.md) and platform text roles. Demonstrate scaling and fallback before considering more theme tokens. |

## Desktop and web follow-through

For the first three features, reserve **3–6 more days per toolkit** for native mapping, focus and accessibility checks once the shared logic exists. For each range control, budget **2–4 more days per toolkit** for paired editors. These estimates exclude custom two-thumb tracks and calendar painting. Prefer a composed fallback that retains all values on day one, then invest in native refinements where apps use them.

| Toolkit | Mixed selection | Messages and validation | Ranges and adaptive layouts |
| --- | --- | --- | --- |
| AppKit | [Mixed-state checkbox](https://developer.apple.com/documentation/appkit/nsbutton/allowsmixedstate) | Window-local status with an action, inline form labels | Paired date or numeric editors, split views and inspectors |
| GTK | [Inconsistent check button](https://docs.gtk.org/gtk4/method.CheckButton.set_inconsistent.html), explicitly clear mixed state on activation | Reuse Day’s toast overlay with an action, labeled entries | Two calendar or spin controls, resizable panes |
| Qt | [Tri-state checkbox](https://doc.qt.io/qt-6/qcheckbox.html) with the shared activation rule | Inline message with button and field labels | Date edits, spin boxes and splitters |
| WinUI / XAML | [Indeterminate checkbox](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/checkbox) | Actionable information bar, inline validation | Paired date or number inputs, adaptive panes and command bars |
| Web DOM | [Indeterminate property](https://developer.mozilla.org/en-US/docs/Web/API/HTMLInputElement/indeterminate) set separately from checked state | Live status with a reachable action, `aria-invalid` and associated error text | Labeled inputs, responsive layout and [stable thumb focus order](https://www.w3.org/WAI/ARIA/apg/patterns/slider-multithumb/) |

For all five, favor persistent toolbars over scroll-dependent controls, visible keyboard commands for selection and an ordinary toggleable panel when dragging a sheet is awkward. Test keyboard-only operation and focus restoration after a resize. Record native and composed implementations separately in [Day’s coverage matrix](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/docs/coverage-matrix.md).

## Compatibility and release checks

- **Keep existing values and defaults stable.** [Toggle and slider](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/crates/day-pieces/src/leaves.rs#L1269-L1379) accept Boolean and scalar bindings. Separate constructors let apps opt into mixed or paired values without changing event meanings. A field with no error or affix should still lay out as it does today. A page without a scroll policy should keep its current navigation behavior.
- **Check the lower-level API separately.** New public fields on [Day props](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/crates/day-spec/src/lib.rs#L8544-L8580) can break Rust struct literals. Adding variants to [`Event`](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/crates/day-spec/src/lib.rs#L1131) or [`Cap`](https://github.com/daybrite/day/blob/ccd76c48df4e069c9072a2c2505bd08e46e70e26/crates/day-spec/src/lib.rs#L3717) can break exhaustive matches. Prefer composition or dedicated types with defaults. If a renderer needs a new public event or capability, review the versioning impact, update all toolkit matches and provide a migration example before release.
- **Test the contract and the demo separately.** Exercise state transitions in the mock, then check touch, keyboard, TalkBack and VoiceOver on the Fold and iPad. Run existing Boolean toggle, scalar slider, text field, toast and navigation examples unchanged. Reclassify only the [catalog entries](COVERAGE.md) whose defining behavior is demonstrated. Document remaining visual differences and platform fallbacks.
