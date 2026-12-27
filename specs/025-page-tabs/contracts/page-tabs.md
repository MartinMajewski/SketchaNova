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

**Changed by [specification 027](../../027-page-tab-scroll-buttons/spec.md)** (FR-015 to FR-020).

| Input | Result |
|---|---|
| Click, or Enter or Space with the focus, on a tab without selection | The page shows and becomes selected. The selection of elements, sketches and groups clears. |
| Click on the selected tab, or press Enter with no other control in focus | The text field for the page name opens on the tab. |
| Command+Backspace (Control+Backspace on Windows and Linux) with a selected page | The question to delete the selected page opens. Cancel keeps the selection. Delete clears it. |
| Backspace or Delete without the command key | The page stays. |
| Click on the arrow of a tab, or right-click on the tab | The menu shows Rename with Enter and Delete with the command key and Backspace. |
| Click outside the selected tab | The page selection clears. The page menu, its arrow, the question and the scroll buttons keep the selection. |
| Rename | A text field on the tab. Enter accepts, Esc restores. |
| Delete | The question "Delete the page …?" with Delete and Cancel |
| Wheel or trackpad on the tabs | The tabs scroll |
| Click on Scroll back or Scroll forward ([specification 027](../../027-page-tab-scroll-buttons/spec.md)) | The next hidden tab on this side becomes visible. The active page does not change. |
| Click on Add page | A new page at the end becomes active |
| Click on the page list button | The list of all pages opens |
| Pointer on a tab with a shorter name | The tooltip shows the full name |

| State | Look |
|---|---|
| Selected | The shape of the active tab, soft accent fill, ice blue line at three sides with an inner glow, open to the card ([specification 027](../../027-page-tab-scroll-buttons/spec.md), FR-015) |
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
