# Contract: Icons and hand cursors

Spec: FR-018, FR-019, FR-025 to FR-032, SC-008, SC-009. Research: Decisions 1 to 4, 10.

## Icon files

Phosphor Icons `@phosphor-icons/core` 2.1.1, MIT, in `assets/icons/phosphor/`. Each file has `fill="#fff"` in place of `currentColor` and a source comment. `assets/icons/phosphor/LICENSE` holds the MIT text.

| Use | File | Replaces |
|---|---|---|
| Show toggle, on | `eye.svg` | `👁` |
| Show toggle, off | `eye-slash.svg` | `–` |
| Lock toggle, on | `lock.svg` | `🔒` |
| Lock toggle, off | `lock-open.svg` | `·` |
| Canvas lock badge (spec 012 FR-014) | `lock.svg` | `🔒` |
| Add layer, new project tab | `plus.svg` | `+` |
| Close project tab | `x.svg` | `×` |
| Card drag handle, row grab area | `dots-six-vertical.svg` | `⠿`, painted dots |
| Group row | `folder.svg` | `scene-tree/group.svg` |
| Layer row | `file.svg` | `scene-tree/layer.svg` |
| Generic geometry | `shapes.svg` | `scene-tree/geometry.svg` |
| Point | `dot-outline.svg` | `scene-tree/point.svg` |
| Line | `line-segment.svg` | `scene-tree/line.svg` |
| Circle | `circle.svg` | `scene-tree/circle.svg` |
| Polygon | `hexagon.svg` | `scene-tree/polygon.svg` |
| Arc | `scene-tree/arc.svg`, redrawn: view box `0 0 256 256`, `stroke-width="16"`, round caps and joins | old 16-unit arc |
| Hand cursors | `hand.svg`, `hand-grabbing.svg`, `hand-pointing.svg` and the `fill` weight `hand-fill.svg`, `hand-grabbing-fill.svg`, `hand-pointing-fill.svg` | system cursors |

The disclosure pill text `+k` and `−` stays text. It is a count, not a glyph.

## Icon behaviour

- Each icon is a `16 × 16` point texture through the spec 008 path, tinted with the row or control colour from theme tokens (FR-028).
- An icon button has its tooltip text as its accessible name. Tests find a control by the tooltip or by its icon role, not by a glyph string.
- The ribbon and the tool cursor badges use the same textures through `command_texture` (FR-026).

## Hand cursors

| Frame output cursor | Painted icon | Hot spot (256 grid) |
|---|---|---|
| `CursorIcon::PointingHand` | `hand-pointing` | `(116, 16)` |
| `CursorIcon::Grab` | `hand` | `(128, 128)` |
| `CursorIcon::Grabbing` | `hand-grabbing` | `(128, 128)` |
| each other icon | none: the system cursor stays (FR-032) | |

- Size: `20 × 20` points. Top left = pointer − hot spot × `20 / 256`.
- Layers: the `fill` weight in `PointerColours.fill`, then the `regular` weight in `PointerColours.outline` on top.
- The app sets `CursorIcon::None` for the frame and paints on `LayerId::new(Order::Debug, "hand cursor")`.
- If the pointer is not in the window, the app paints nothing and keeps the frame cursor.

## Pointer colours (FR-030, FR-031)

| Platform | Source | On error |
|---|---|---|
| macOS | `defaults read com.apple.universalaccess cursorFill` and `… cursorOutline`, one time at start | black fill, white outline |
| Windows, Linux | none | black fill, white outline |

Parser input: lines `key = value;` for the keys `red`, `green`, `blue`, `alpha`. A value can have quotes. Each value is a number from `0` to `1`. All four keys are necessary. Else the result is `None` and the fallback applies for that colour.
