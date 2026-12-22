# Interface contract — Preview 01.2

[Specification 015](../../015-interface-wide-oxanium/contracts/interface.md) extends the font and glow roles and moves the tree selection effect to the row.

All dimensions use logical points. All colours come from `theme.rs`.
Use the [specification](../spec.md) for the exact class colours and the [state rules](../data-model.md) for transitions.

## Class marks and labels · FR-001 to FR-004

| Corporate role | SketchCraft target |
| --- | --- |
| `color.class.group` | Folder icon |
| `color.class.layer` | File icon |
| `color.class.geometry` | All geometry type icons, generic shape and Draw |
| `color.class.constraint` | Constrain |
| `color.class.utility` | Measure and Check |

In `row_label`, keep the explicit tint for the name.
Give the icon the explicit tint if present. Otherwise use the class colour.
Retain the caller order of refusal and source.
The active layer colours only its name. Its icon keeps the class colour (changed on 2026-12-22).
Keep hidden geometry dim and lock controls independent.
Keep the existing selection response and click target.

Use a 19 × 4 rounded bar with a 7-point gap before the category name.
Include it inside the same menu button as the name and arrow.
Use the same label composition in all three modes.
Measure the actual caption, arrow, padding and mark together.
For expanded modes, use the larger of the command width and caption width.
Replace the single collapsed width estimate with measured category widths.
Include separators and spacing once. Keep the existing collapse order from the right.
If all categories collapse, keep every menu accessible at supported widths.

## Cards and tools · FR-005 to FR-009

Set `card` to `#15181C`. Keep `panel` at `#0F1114` for row backgrounds.
Retain the shared card look for menus and popups under specification 002.
Keep the 14-point radius and the translucent border.
Update the card assertion in `brand_values`. Preserve the existing canvas and row highlight checks.

Apply ribbon styling only inside `command_button`.
Use the same foreground and fill for texture atoms and text glyphs.
Preserve existing lock and Coming Later rules.
For an active tool, use `#C7EEFF` on `#2A3037`.
For hover alone, use `#1D2126` with normal text.
Do not change the global selection style.

## Font · FR-006, FR-010, FR-011 and FR-015

In `theme::fonts`, register the [verified static file](../research.md#font) in a named family.
Append the existing proportional fallback list after the new face.
Keep Arial and the default fonts in their current order.
Use the same font registration in test contexts.
Oxanium lacks the unsaved indicator (●). Keep the existing fallback for this character.
The embedded face supplies weight 600 without synthetic bold.

- Use 12 points, uppercase, 1.5-point letter spacing and `#C7EEFF` for LAYERS and PROPERTIES.
- Use 13 points and normal spacing for project names. Keep the current active and inactive text colours.
- Preserve the original accessible names, change indicator, close button, grip and tooltips.

Keep the font copyright and full OFL text with the asset and in the distribution notices.
Keep Arial external. Do not edit the generated third-party licence file.

## Selection · FR-008, FR-009 and FR-012 to FR-014

| Target | Edge | Glow |
| --- | --- | --- |
| Selected layer or geometry label | 1 point inside the label, `#9FE0FF` | Inward from all four edges |
| Active project tab | 2 points at the bottom, `#9FE0FF` | Upward only |

Use `#3DB3E6` at 60% source opacity with a 6-point blur reference.
Approximate the falloff with up to six inset bands of decreasing opacity.
Clip the bands to the widget and the parent clip rectangle.
Keep the centre fill at `#11506D` on selected labels.
Limit the bands to the available padding when content approaches the edge.

Reserve the background paint position before the label.
Use the response rectangle to place the fill, glow and edge behind the content.
Suppress the duplicate opaque selection fill locally. Keep the standard margins, focus cue and response.
Use the entire project tab frame for the lower line.
Keep its glow above the frame fill and below the text.
Do not add an interaction rectangle or a second selection state.

The outer row frame still owns depth, hover, reference and drag marks.
Keep page tabs, the sheet, text strokes and the pointer free of glow.
