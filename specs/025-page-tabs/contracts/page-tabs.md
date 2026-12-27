# Contract: Page tabs and view bar

## Layout

```text
[Project A x] [Project B x] [+]                project tabs
 ribbon
┌─────────┐
│Bracket v│ Pattern v  Empty v    [list][+]    page tabs, 34 points
│         └──────────────────────────────┐
│ LAYERS               [+group] [+sketch] │    layer card
│ …                                      │
└────────────────────────────────────────┘
[- 76% + Fit 100%] | [grid] [5 mm v] [snap grid] [snap points]        X  Y
```

## Page tabs

| Input | Result |
|---|---|
| Click, or Enter or Space with the focus, on a tab | The page shows |
| Click on the active tab | No change |
| Click on the arrow of a tab, or right-click on the tab | Menu with Rename and Delete for this page |
| Rename | A text field on the tab. Enter accepts, Esc restores. |
| Delete | The question "Delete the page …?" with Delete and Cancel |
| Wheel or trackpad on the tabs | The tabs scroll |
| Click on Scroll back or Scroll forward ([specification 027](../../027-page-tab-scroll-buttons/spec.md)) | The next hidden tab on this side becomes visible. The active page does not change. |
| Click on Add page | A new page at the end becomes active |
| Click on the page list button | The list of all pages opens |
| Pointer on a tab with a shorter name | The tooltip shows the full name |

| State | Look |
|---|---|
| Active | Card fill, border at three sides, ice blue line at the upper edge, bright SemiBold name |
| Not active | No fill, quiet name |
| Pointer or focus | The look of other quiet buttons |
| Disabled (Project tool) | Dimmed, tooltip "Stop the active tool first." |

## View bar

| Control | Icon | Accessible name and tooltip |
|---|---|---|
| Grid | grid-four | Grid |
| Snap to the grid | commands/snap-grid | Snap grid |
| Snap to points | commands/snap-points | Snap points, and the present note about the placeholder |
