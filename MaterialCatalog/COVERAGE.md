# Material 3 coverage

Generated from [the pinned AndroidX registry](JetpackCompose/upstream/Components.kt) and [the Day example implementations](Day/src/demos.rs). See [assessment method and priorities](README.md).

Built-in 40 | Composed 80 | Partial 161 | Missing 36

## Adaptive

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ListDetailPaneScaffoldSample` | Partial | The example changes pane layout with window width. It omits hinge placement and the AndroidX navigation stack. |
| `ListDetailPaneScaffoldSampleWithExtraPane` | Missing | No third pane with independent placement or levitation in the two-pane Day layout. |
| `ListDetailPaneScaffoldSampleWithExtraPaneLevitatedAsDialog` | Missing | No third pane with independent placement or levitation in the two-pane Day layout. |
| `SupportingPaneScaffoldSample` | Partial | The example changes pane layout with window width. It omits hinge placement and the AndroidX navigation stack. |
| `SupportingPaneScaffoldSampleWithExtraPaneLevitatedAsBottomSheet` | Missing | No third pane with independent placement or levitation in the two-pane Day layout. |
| `ListDetailWithNavigation2Sample` | Partial | The example changes pane layout with window width. It omits hinge placement and the AndroidX navigation stack. |
| `ListDetailWithNavigation3Sample` | Partial | The example changes pane layout with window width. It omits hinge placement and the AndroidX navigation stack. |

## Badge

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `NavigationBarItemWithBadge` | Composed | A dot and two count labels overlay star buttons. Placement uses app layout. |

## Bottom App Bar

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `SimpleBottomAppBar` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `BottomAppBarWithFAB` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `BottomAppBarWithOverflow` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `ExitAlwaysBottomAppBar` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitAlwaysBottomAppBarSpacedAround` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitAlwaysBottomAppBarSpacedBetween` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitAlwaysBottomAppBarSpacedEvenly` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitAlwaysBottomAppBarFixed` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitAlwaysBottomAppBarFixedVibrant` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |

## Bottom Sheet

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ModalBottomSheetSample` | Partial | Half and large covers present a field and scrolling items. Detents, drag behavior and backdrop dismissal depend on the toolkit. |
| `SimpleBottomSheetScaffoldSample` | Missing | No persistent sheet scaffold with draggable anchors and coordinated nested scrolling. |
| `BottomSheetScaffoldNestedScrollSample` | Missing | No persistent sheet scaffold with draggable anchors and coordinated nested scrolling. |

## Buttons

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ButtonSample` | Built-in | Native button with the sample’s label and optional icon. The reference tap has no side effect. |
| `ButtonWithAnimatedShapeSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `SquareButtonSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `SmallButtonSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `ElevatedButtonSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `ElevatedButtonWithAnimatedShapeSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `FilledTonalButtonSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `FilledTonalButtonWithAnimatedShapeSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `OutlinedButtonSample` | Built-in | Native button with the sample’s label and optional icon. The reference tap has no side effect. |
| `OutlinedButtonWithAnimatedShapeSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `TextButtonSample` | Built-in | Native button with the sample’s label and optional icon. The reference tap has no side effect. |
| `TextButtonWithAnimatedShapeSample` | Partial | Native button with the nearest style or size. Day does not expose the matching Material shape, elevation or motion tokens. |
| `ButtonWithIconSample` | Built-in | Native button with the sample’s label and optional icon. The reference tap has no side effect. |
| `XSmallButtonWithIconSample` | Partial | Android sizes the pencil, label and pill with custom Day button content. UIKit uses its native button and symbol. These sizes are not built-in Day presets. |
| `MediumButtonWithIconSample` | Partial | Android sizes the pencil, label and pill with custom Day button content. UIKit uses its native button and symbol. These sizes are not built-in Day presets. |
| `LargeButtonWithIconSample` | Partial | Android sizes the pencil, label and pill with custom Day button content. UIKit uses its native button and symbol. These sizes are not built-in Day presets. |
| `XLargeButtonWithIconSample` | Partial | Android sizes the pencil, label and pill with custom Day button content. UIKit uses its native button and symbol. These sizes are not built-in Day presets. |

## Button Groups

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ButtonGroupSample` | Composed | Independent buttons share a row or column. No connected shape animation or automatic overflow. |
| `ButtonGroupWithCustomItemSample` | Composed | Independent buttons share a row or column. No connected shape animation or automatic overflow. |
| `SingleSelectConnectedButtonGroupSample` | Built-in | A segmented picker owns exclusive selection. |
| `MultiSelectConnectedButtonGroupSample` | Composed | Independent buttons share a row or column. No connected shape animation or automatic overflow. |
| `VerticalButtonGroupSample` | Composed | Independent buttons share a row or column. No connected shape animation or automatic overflow. |

## Card

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `CardSample` | Composed | A rounded container supplies fill, border, shadow and optional tap handling. |
| `ClickableCardSample` | Composed | A rounded container supplies fill, border, shadow and optional tap handling. |
| `ElevatedCardSample` | Composed | A rounded container supplies fill, border, shadow and optional tap handling. |
| `ClickableElevatedCardSample` | Composed | A rounded container supplies fill, border, shadow and optional tap handling. |
| `OutlinedCardSample` | Composed | A rounded container supplies fill, border, shadow and optional tap handling. |
| `ClickableOutlinedCardSample` | Composed | A rounded container supplies fill, border, shadow and optional tap handling. |

## Carousel

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `HorizontalMultiBrowseCarouselSample` | Partial | Swipe between the same images in a pager. It lacks Material keylines, resizing and partially visible neighbors. |
| `HorizontalUncontainedCarouselSample` | Partial | Swipe between the same images in a pager. It lacks Material keylines, resizing and partially visible neighbors. |
| `HorizontalCenteredHeroCarouselSample` | Partial | Swipe between the same images in a pager. It lacks Material keylines, resizing and partially visible neighbors. |
| `CarouselParallaxScrollEffectRowSample` | Missing | No matching per-item carousel transform or parallax grid. |
| `CarouselParallaxScrollEffectHorizontalGridSample` | Missing | No matching per-item carousel transform or parallax grid. |
| `FadingHorizontalMultiBrowseCarouselSample` | Missing | No matching per-item carousel transform or parallax grid. |
| `CarouselWithShowAllButtonSample` | Partial | Swipe between the same images in a pager. It lacks Material keylines, resizing and partially visible neighbors. |

## Checkboxes

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `CheckboxSample` | Built-in | Native Boolean toggle with checkbox style. Android shows a checkbox and UIKit shows a switch. |
| `CheckboxWithTextSample` | Built-in | Native Boolean toggle with checkbox style. Android shows a checkbox and UIKit shows a switch. |
| `CheckboxRoundedStrokesSample` | Partial | The toolkit controls stroke shape. UIKit uses a switch. |
| `TriStateCheckboxSample` | Missing | A Day toggle binds a Boolean. It cannot represent the mixed state of a parent checkbox. |
| `TriStateCheckboxRoundedStrokesSample` | Missing | A Day toggle binds a Boolean. It cannot represent the mixed state of a parent checkbox. |

## Chips

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `AssistChipSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `ElevatedAssistChipSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `FilterChipSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `FilterChipWithCornerMorphingSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `ElevatedFilterChipSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `ElevatedFilterChipWithCornerMorphingSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `FilterChipWithLeadingIconSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `FilterChipWithTrailingIconSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `FilterChipWithCustomSpacingSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `InputChipSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `InputChipWithAvatarSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `InputChipWithCornerMorphingSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `SuggestionChipSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `ElevatedSuggestionChipSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `ChipGroupSingleLineSample` | Composed | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |
| `ChipGroupReflowSample` | Partial | Buttons compose the chips and selection. Groups use horizontal scrolling or row wrapping. Material roles, avatar treatment and motion differ. |

## Date pickers

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `DatePickerSample` | Built-in | One date drives an inline calendar or the platform’s compact chooser. |
| `DatePickerDialogSample` | Built-in | One date drives an inline calendar or the platform’s compact chooser. |
| `DatePickerWithDateSelectableDatesSample` | Partial | Native date selection supports min and max. No explicit text mode or arbitrary disabled-day predicate here. |
| `DateInputSample` | Partial | Native date selection supports min and max. No explicit text mode or arbitrary disabled-day predicate here. |
| `DateRangePickerSample` | Missing | No single calendar with two endpoints, range highlighting and range selection. |

## Dialogs

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `AlertDialogSample` | Built-in | Native alert with confirmation and cancellation. |
| `AlertDialogWithIconSample` | Partial | The alert exposes a title, message and actions. Its native layout omits custom dialog content. |
| `BasicAlertDialogSample` | Partial | The alert exposes a title, message and actions. Its native layout omits custom dialog content. |

## Extended FAB

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ExtendedFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `SmallExtendedFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `MediumExtendedFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `LargeExtendedFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `ExtendedFloatingActionButtonTextSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `SmallExtendedFloatingActionButtonTextSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `MediumExtendedFloatingActionButtonTextSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `LargeExtendedFloatingActionButtonTextSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `AnimatedExtendedFloatingActionButtonSample` | Partial | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `SmallAnimatedExtendedFloatingActionButtonSample` | Partial | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `MediumAnimatedExtendedFloatingActionButtonSample` | Partial | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `LargeAnimatedExtendedFloatingActionButtonSample` | Partial | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |

## Floating action buttons

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `FloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `LargeFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `AnimatedFloatingActionButtonSample` | Partial | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `MediumFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |
| `SmallFloatingActionButtonSample` | Composed | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |

## FAB Menu

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `FloatingActionButtonMenuSample` | Partial | A floating button uses a rounded surface and shadow. The app owns expansion and placement. Material motion is absent. |

## Floating Toolbar

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ExpandableHorizontalFloatingToolbarSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `OverflowingHorizontalFloatingToolbarSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `ScrollableHorizontalFloatingToolbarSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `ExpandableVerticalFloatingToolbarSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `OverflowingVerticalFloatingToolbarSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `ScrollableVerticalFloatingToolbarSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `HorizontalFloatingToolbarWithFabSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `CenteredHorizontalFloatingToolbarWithFabSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `HorizontalFloatingToolbarAsScaffoldFabSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `VerticalFloatingToolbarWithFabSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |
| `CenteredVerticalFloatingToolbarWithFabSample` | Partial | An app-positioned action strip supports expansion. It lacks scroll coupling and automatic overflow. |

## Icon buttons

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `IconButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `TintedIconButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `IconToggleButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `FilledIconButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `FilledIconToggleButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `FilledTonalIconButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `FilledTonalIconToggleButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `OutlinedIconButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `OutlinedIconToggleButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `OutlinedIconToggleButtonWithAnimatedShapeSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `XSmallNarrowSquareIconButtonsSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `MediumRoundWideIconButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `LargeRoundUniformOutlinedIconButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |

## Lists

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `StandardListItems` | Composed | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `SegmentedListItems` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `ClickableListItemSample` | Composed | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `ClickableListItemWithClickableChildSample` | Composed | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `SingleSelectionListItemSample` | Composed | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `MultiSelectionListItemSample` | Composed | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `ListItemWithModeChangeOnLongClickSample` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `SingleSelectionSegmentedListItemSample` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `MultiSelectionSegmentedListItemSample` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `SegmentedListItemWithExpansionSample` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `LegacyOneLineListItem` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `LegacyTwoLineListItem` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `LegacyThreeLineListItemWithOverlineAndSupporting` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |
| `LegacyThreeLineListItemWithExtendedSupporting` | Partial | Rows combine selections, text and actions. The app owns interaction modes and spacing. Material list tokens differ. |

## Loading indicators

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `LoadingIndicatorSample` | Partial | A spinner or progress bar provides feedback. Material’s morphing polygon and container are absent. |
| `ContainedLoadingIndicatorSample` | Partial | A spinner or progress bar provides feedback. Material’s morphing polygon and container are absent. |
| `DeterminateLoadingIndicatorSample` | Partial | A spinner or progress bar provides feedback. Material’s morphing polygon and container are absent. |
| `DeterminateContainedLoadingIndicatorSample` | Partial | A spinner or progress bar provides feedback. Material’s morphing polygon and container are absent. |
| `LoadingIndicatorPullToRefreshSample` | Partial | A spinner or progress bar provides feedback. Material’s morphing polygon and container are absent. |

## Menus

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `MenuSample` | Built-in | Native menu, nested submenu or exposed picker. |
| `GroupedMenuSample` | Partial | Native menu or editable picker with toolkit-managed filtering, section layout and scroll position. |
| `MenuWithCascadingMenusSample` | Built-in | Native menu, nested submenu or exposed picker. |
| `MenuWithScrollStateSample` | Partial | Native menu or editable picker with toolkit-managed filtering, section layout and scroll position. |
| `ExposedDropdownMenuSample` | Built-in | Native menu, nested submenu or exposed picker. |
| `EditableExposedDropdownMenuSample` | Partial | Native menu or editable picker with toolkit-managed filtering, section layout and scroll position. |
| `MultiAutocompleteExposedDropdownMenuSample` | Missing | No token-aware multi-selection autocomplete in the standard picker. |

## Navigation bar

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ShortNavigationBarSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `ShortNavigationBarWithHorizontalItemsSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `NavigationBarSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |

## Navigation drawer

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ModalNavigationDrawerSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `PermanentNavigationDrawerSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `DismissibleNavigationDrawerSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |

## Navigation rail

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `WideNavigationRailResponsiveSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `ModalWideNavigationRailSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `DismissibleModalWideNavigationRailSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `WideNavigationRailCollapsedSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `WideNavigationRailExpandedSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `WideNavigationRailArrangementsSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `NavigationRailSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `NavigationRailBottomAlignSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |

## Navigation Suite Scaffold

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `NavigationSuiteScaffoldSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |
| `NavigationSuiteScaffoldCustomConfigSample` | Composed | App-managed destinations and selection use rows and columns as in Reply. No built-in Material suite or drawer gestures. |

## Progress indicators

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `LinearProgressIndicatorSample` | Built-in | Native progress bar or activity spinner. |
| `LinearWavyProgressIndicatorSample` | Partial | Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable. |
| `IndeterminateLinearProgressIndicatorSample` | Partial | Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable. |
| `IndeterminateLinearWavyProgressIndicatorSample` | Partial | Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable. |
| `CircularProgressIndicatorSample` | Partial | Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable. |
| `CircularWavyProgressIndicatorSample` | Partial | Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable. |
| `IndeterminateCircularProgressIndicatorSample` | Built-in | Native progress bar or activity spinner. |
| `IndeterminateCircularWavyProgressIndicatorSample` | Partial | Day has a determinate bar and an indeterminate spinner. This exact track style or shape is unavailable. |

## Pull-to-Refresh Indicator

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `PullToRefreshSample` | Built-in | Native pull gesture and refresh state. The platform owns the indicator and pull physics. |
| `PullToRefreshWithLoadingIndicatorSample` | Partial | Native pull gesture and refresh state. The platform owns the indicator and pull physics. |
| `PullToRefreshScalingSample` | Partial | Native pull gesture and refresh state. The platform owns the indicator and pull physics. |
| `PullToRefreshSampleCustomState` | Partial | Native pull gesture and refresh state. The platform owns the indicator and pull physics. |
| `PullToRefreshViewModelSample` | Partial | Native pull gesture and refresh state. The platform owns the indicator and pull physics. |
| `PullToRefreshCustomIndicatorWithDefaultTransform` | Partial | Native pull gesture and refresh state. The platform owns the indicator and pull physics. |

## Radio buttons

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `RadioButtonSample` | Composed | Two icon buttons share an exclusive selection. They lack the native radio group role. |
| `RadioGroupSample` | Built-in | An inline picker binds one selection. The platform chooses the indicator. |

## Scroll field

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ScrollFieldSample` | Missing | No editable scroll field with snapping, overshoot and fling physics. |
| `TimeScrollFieldSample` | Missing | No editable scroll field with snapping, overshoot and fling physics. |
| `UnitScrollFieldSample` | Missing | No editable scroll field with snapping, overshoot and fling physics. |
| `OvershootScrollFieldSample` | Missing | No editable scroll field with snapping, overshoot and fling physics. |
| `FlingScrollFieldSample` | Missing | No editable scroll field with snapping, overshoot and fling physics. |

## Search bars

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `SimpleSearchBarSample` | Built-in | Native search with the sample’s ten suggestions. The app supplies the results layout and does not reproduce Material scaffold motion. |
| `FullScreenSearchBarScaffoldSample` | Partial | Native search with the sample’s ten suggestions. The app supplies the results layout and does not reproduce Material scaffold motion. |
| `DockedSearchBarScaffoldSample` | Partial | Native search with the sample’s ten suggestions. The app supplies the results layout and does not reproduce Material scaffold motion. |

## Segmented Button

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `SegmentedButtonSingleSelectSample` | Built-in | A segmented picker binds a single selection. |
| `SegmentedButtonMultiSelectSample` | Composed | Multiple selected buttons. The segmented picker itself binds one selection. |

## Sliders

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `SliderSample` | Built-in | A native slider binds one value. The optional step snaps the value in Day. |
| `StepsSliderSample` | Built-in | A native slider binds one value. The optional step snaps the value in Day. |
| `SliderWithCustomThumbSample` | Partial | The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis. |
| `SliderWithCustomTrackAndThumbSample` | Partial | The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis. |
| `SliderWithTrackIconsSample` | Partial | The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis. |
| `CenteredSliderSample` | Partial | The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis. |
| `VerticalSliderSample` | Partial | The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis. |
| `VerticalCenteredSliderSample` | Partial | The standard horizontal slider demonstrates one value. No equivalent custom track, centered origin or vertical axis. |
| `RangeSliderSample` | Missing | The range sets limits for one value. No two independently accessible thumbs or paired-value binding. |
| `StepRangeSliderSample` | Missing | The range sets limits for one value. No two independently accessible thumbs or paired-value binding. |
| `RangeSliderWithCustomComponents` | Missing | The range sets limits for one value. No two independently accessible thumbs or paired-value binding. |

## Snackbars

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ScaffoldWithSimpleSnackbar` | Built-in | Day’s toast presents a short Material snackbar on Android and platform feedback on iOS. |
| `ScaffoldWithIndefiniteSnackbar` | Partial | The app composes the message and any action. Day’s toast has no action, duration control or result queue. |
| `ScaffoldWithCustomSnackbar` | Partial | The app composes the message and any action. Day’s toast has no action, duration control or result queue. |
| `ScaffoldWithCoroutinesSnackbar` | Partial | The app composes the message and any action. Day’s toast has no action, duration control or result queue. |
| `ScaffoldWithMultilineSnackbar` | Partial | The app composes the message and any action. Day’s toast has no action, duration control or result queue. |

## Split Button

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `FilledSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `SplitButtonWithUnCheckableTrailingButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `SplitButtonWithDropdownMenuSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `TonalSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `ElevatedSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `OutlinedSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `SplitButtonWithTextSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `SplitButtonWithIconSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `XSmallFilledSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `MediumFilledSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `LargeFilledSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |
| `ExtraLargeFilledSplitButtonSample` | Composed | Adjacent primary and secondary actions share a row. There is no unified split-button geometry or interaction state. |

## Switches

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `SwitchSample` | Built-in | The native switch binds a Boolean. Its thumb artwork belongs to the platform. |
| `SwitchWithThumbIconSample` | Partial | The native switch binds a Boolean. Its thumb artwork belongs to the platform. |

## Tabs

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `PrimaryTextTabs` | Composed | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `PrimaryIconTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `SecondaryTextTabs` | Composed | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `SecondaryIconTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `TextAndIconTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `LeadingIconTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `ScrollingPrimaryTextTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `ScrollingSecondaryTextTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `FancyTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `FancyIndicatorTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `FancyIndicatorContainerTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |
| `ScrollingFancyIndicatorContainerTabs` | Partial | A selection row changes the caption. Longer strips scroll horizontally. Selected-tab reveal and indicator motion differ. |

## Text fields

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ExpressiveTextFieldSample` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedTextFieldSample` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveTextFieldWithIcons` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedTextFieldWithIcons` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveTextFieldWithPlaceholder` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedTextFieldWithPlaceholder` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveTextFieldWithPrefixAndSuffix` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedTextFieldWithPrefixAndSuffix` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveTextFieldWithSupportingText` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedTextFieldWithSupportingText` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveTextFieldWithErrorState` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedTextFieldWithErrorState` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressivePasswordTextField` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveOutlinedPasswordTextField` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `ExpressiveConnectedTextFieldsSample` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `SimpleTextFieldSample` | Built-in | Native editable field, secure field or multi-line editor. |
| `TextFieldWithInitialValueAndSelection` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `SimpleOutlinedTextFieldSample` | Built-in | Native editable field, secure field or multi-line editor. |
| `OutlinedTextFieldWithInitialValueAndSelection` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `TextFieldWithTransformations` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `TextFieldWithIcons` | Built-in | Native editable field, secure field or multi-line editor. |
| `TextFieldWithPlaceholder` | Built-in | Native editable field, secure field or multi-line editor. |
| `TextFieldWithPrefixAndSuffix` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `TextFieldWithErrorState` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `TextFieldWithSupportingText` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `DenseTextFieldContentPadding` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `PasswordTextField` | Built-in | Native editable field, secure field or multi-line editor. |
| `TextFieldWithHideKeyboardOnImeAction` | Partial | The native editor uses app-composed decorations and validation where needed. Material label motion, affix layout and input transformations differ. |
| `TextArea` | Built-in | Native editable field, secure field or multi-line editor. |

## Time Picker

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `TimePickerSample` | Built-in | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `TimeInputSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `TimePickerSwitchableSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `VibrantTimePickerSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `VibrantTimeInputSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `VibrantTimePickerSwitchableSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `VibrantTimePickerScrollSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |
| `UncontainedTimePickerSample` | Partial | Native time picker. Dial, keyboard and scrolling modes depend on the platform. |

## ToggleButtons

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `ToggleButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `ElevatedToggleButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `FilledTonalToggleButtonSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `OutlinedToggleButtonSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `ToggleButtonWithIconSample` | Built-in | A native button exposes a symbol, accessible title and optional selected state. |
| `ToggleButtonWithButtonSizeSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `XSmallToggleButtonWithIconSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `MediumToggleButtonWithIconSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `LargeToggleButtonWithIconSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |
| `XLargeToggleButtonWithIconSample` | Partial | Native icon or selection action. Exact shape, sizing and state motion depend on the toolkit. |

## Tooltips

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `PlainTooltipSample` | Built-in | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithManualInvocationSample` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCaret` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCaretBelowAnchor` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCaretLeftOfAnchor` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCaretRightOfAnchor` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCaretStartOfAnchor` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCaretEndOfAnchor` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `PlainTooltipWithCustomCaret` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `RichTooltipSample` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `RichTooltipWithManualInvocationSample` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `RichTooltipWithCaretSample` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |
| `RichTooltipWithCustomCaretSample` | Partial | The anchor has native text help. Rich and manual variants use a popover. Caret placement and dismissal follow the toolkit. |

## Top app bar

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `SimpleTopAppBar` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `SimpleTopAppBarWithAdaptiveActions` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `SimpleTopAppBarWithSubtitle` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `SimpleCenterAlignedTopAppBar` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `SimpleTopAppBarWithSubtitleAndCenterAligned` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `PinnedTopAppBar` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `PinnedTopAppBarWithPreScrolledLazyColumn` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `PinnedTopAppBarWithReversedLazyGrid` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `EnterAlwaysTopAppBar` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `EnterAlwaysTopAppBarWithReverseScrolling` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitUntilCollapsedMediumTopAppBar` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitUntilCollapsedMediumFlexibleTopAppBar` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `MediumFlexibleTopAppBarWithSubtitleAndCenterAligned` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `ExitUntilCollapsedLargeTopAppBar` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `ExitUntilCollapsedLargeFlexibleTopAppBar` | Missing | No equivalent nested-scroll connection for this app bar’s collapse, offset or reveal behavior. |
| `LargeFlexibleTopAppBarWithSubtitleAndCenterAligned` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |
| `CustomTwoRowsTopAppBar` | Composed | A pinned row combines title and actions. The app owns spacing, placement and overflow. |

## Transitions

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `HorizontalSharedAxisTransitionSample` | Missing | No equivalent Material shared-axis or fade-through transition preset. Day supports lower-level animation. |
| `FadeThroughTransitionSample` | Missing | No equivalent Material shared-axis or fade-through transition preset. Day supports lower-level animation. |

## Typography

| AndroidX example | Day | Behavior and limits |
|---|---|---|
| `TypographySample` | Partial | System text at several weights and sizes. The Material type scale and custom font are not reproduced. |
| `TypographyCustomFontFamilySample` | Partial | System text at several weights and sizes. The Material type scale and custom font are not reproduced. |
