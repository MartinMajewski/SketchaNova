# Contract: controls

For the layer tree, the [contract of specification 020](../../020-layer-tree-guides/contracts/layers-panel.md) replaces the conflicting rows.

The colours are the roles in the [specification](../spec.md). All sizes are in points.

| Control | Size | Rest | Pointer over it | Selected or active | Disabled |
|---|---|---|---|---|---|
| Main button | 32 high | Ice fill, dark text | Lighter ice fill | Selection glow | Dim fill and text |
| Secondary button, list button | 30 high | Raised fill, control edge | Lighter text and edge | Selection glow | Dim text and edge |
| Field, number field | 30 high | Dark fill, control edge | Lighter edge | Focus glow | Dim text and edge |
| Checkbox | 18, row 30 | Dark fill, control edge | Lighter edge | Ice fill, dark check mark | Dim edge or fill |
| Value group | 30 high | One frame with the control edge | Lighter text | Selection fill for one value | Dim text |
| Icon button | 28 × 28 | Icon of 18 | Text colour | Selection glow | Dim icon |
| Ribbon button | 60 × 60, or 44 × 60 without a label | Icon of 24 in the class colour | Hover fill | State colour and glow | Dim icon and label |
| Menu row, search row | 30 high | Icon of 18 in the class colour | Hover fill | Selection glow | Dim icon and label |
| Layer row | 32 high | Icon of 18 | Hover fill and edge | Selection fill and glow | Not applicable |
| Count pill | 22 high, at the right end of the row beside the grip | Raised fill, control edge | Lighter text | Not applicable | Not applicable |
| Row grip | 22 wide, row high | Dim icon | Text colour | Not applicable | Dim icon and lock reason |
| Separator | 1 | Strong border | Not applicable | Not applicable | Not applicable |

## Rules

1. The hit area is the full size in the table. For a checkbox, it includes the label and the space between.
2. Each control keeps its accessible name, role and keyboard function.
3. A panel has a maximum of one main button: Export, Project, Insert or the safe action of a question.
4. A destructive action keeps the current red style.
5. A drawn arrow of 12 points replaces the character `▾`. A drawn pin replaces the characters `★` and `☆`.

## View menu

| Entry | State | Shortcut |
|---|---|---|
| Larger Interface | Disabled at 200 % or if the next size does not fit | `Cmd/Ctrl++` |
| Smaller Interface | Disabled at 80 % | `Cmd/Ctrl+-` |
| Standard Interface Size | Disabled at 100 % | `Cmd/Ctrl+0` |
