# Data Model: Brand theme and Layers panel box refinements

This feature changes no project data. The file format stays at version 1. L0 to L3 do not change. All new values are L5 view state.

## `Tokens` (L5, `theme.rs`)

New fields: `danger`, `reference_fill`, `reference_edge`, `row_hover_fill`, `row_hover_edge` (`Color32`) and `widget_radius` (`u8`). Values: [contracts/theme-tokens.md](contracts/theme-tokens.md).

## `PointerColours` (L5, `hand_cursor.rs`)

| Field | Type | Default |
|---|---|---|
| `fill` | `Color32` | black |
| `outline` | `Color32` | white |

- Made one time in `SketchApp::new` (FR-031). Stored in `SketchApp`.
- Each colour falls back on its own if its read or parse fails.

## `Hand` (L5, `hand_cursor.rs`)

| Variant | From cursor | Icons | Hot spot (256 grid) |
|---|---|---|---|
| `Point` | `PointingHand` | `hand-pointing`, `hand-pointing-fill` | `(116, 16)` |
| `Open` | `Grab` | `hand`, `hand-fill` | `(128, 128)` |
| `Closed` | `Grabbing` | `hand-grabbing`, `hand-grabbing-fill` | `(128, 128)` |

`Hand::from_cursor(CursorIcon) -> Option<Hand>` gives `None` for every other cursor (FR-032).

## `Highlight` (L5, `layers.rs`)

| Value | When | Fill | Edge |
|---|---|---|---|
| `None` | default | none | `border` |
| `Reference` | the row is the hover layer or its outermost visible collapsed group (FR-006 to FR-008) | `reference_fill` | `reference_edge` |
| `RowHover` | the pointer is in the box and no drag is active (FR-020, FR-022) | `row_hover_fill` | `row_hover_edge` |

`RowHover` wins over `Reference` (FR-021). The depth border and the collapsed bottom border keep their widths and colours.

## `Role` (L5, `scene_tree_icons.rs`)

The current roles stay (`Group`, `Layer`, `Geometry`, `Point`, `Line`, `Circle`, `Arc`, `Polygon`). Their SVG sources change as in [contracts/icons-and-cursors.md](contracts/icons-and-cursors.md). New control roles: `Show`, `Hide`, `Lock`, `Unlock`, `Add`, `Close`, `Grip`. The hand icons are separate textures in `hand_cursor.rs`.
