# Interface contract for revision 01.4

For the layer tree, the [contract of specification 020](../../020-layer-tree-guides/contracts/layers-panel.md) replaces the conflicting rows.

## Typography · FR-001 to FR-003, FR-008 and FR-009

Register the two static faces once per context in `theme.rs`. Register the same faces in tests without system fonts.
Keep the existing fallback families. Use Regular 400 for application text, values, canvas annotations, shortcuts and coordinate labels.
Use SemiBold 600 for headings, emphasized labels and project names. Preserve the 12-point side titles, 1.5-point tracking and 13-point project names.
Use the same metrics for ribbon layout and paint. Preserve symbol textures, native dialogs, stored text and geometry.
Keep the licence in About and update NOTICE and ATTRIBUTION.md for both weights.

## Control appearance · FR-004 to FR-009

| Control | Trigger | Boundary |
| --- | --- | --- |
| Active project | Active tab index | Existing 2-point lower line and upward glow |
| Workspace, ribbon tab, tool or page | Current value | Inside the active control |
| Checked control, toggle or list entry | Checked or selected state | Inside its visible box |
| Editable field or keyboard target | Current focus | Inside the field or target, plus the distinct focus outline |
| Selected tree item | Its own ID or element reference | One full indented box behind all controls |

Use the 014 edge token #9FE0FF at 1 point except for the project line.
Use #3DB3E6 at 60% source opacity with up to six inset bands. Clip at the widget and parent boundaries.
Preserve existing fills and foreground colours. Use one effect for combined selection and focus. Keep the focus outline.
Do not add glow for hover alone, disabled controls, text strokes, icons or sheet content.
A disabled child in a selected row retains its dim tint. The row can still have its own glow.
Preserve the active tool fill on hover. Keep destructive and warning cues legible.
Use a local paint slot behind content for owned controls. Suppress duplicate opaque fills locally.
For standard editors, keep the native response and caret. Apply inset bands within the clear frame margin if the editor owns its background.
Do not introduce a second clickable control for decoration.

## Layers · FR-010 to FR-015

1. Compute the left inset as 4 × (depth + 1) logical points from the same panel origin.
2. Keep the right edge fixed. Reserve the existing 18-point grip area. Truncate long names before controls lose space.
3. Remove permanent grey strips, horizontal rules, bottom bars and their click paths. Preserve the open button and child count.
4. Reserve the background before child paint. Use the actual box for fill, glow, clipping, hover and drop alignment.
5. Give the row body one stable keyboard target and accessible name. Include the type icon, label, metadata, gaps and padding.
6. Reserve all child control rectangles, including disabled ones. Exclude these rectangles and the indentation from body actions.
7. Keep control input above the row. Reject body actions if the press or release belongs to a reserved area.
8. Route body actions through the existing layer, geometry, context menu and tool checks. Keep double-click disclosure on eligible rows.
9. Follow the [state transitions](../data-model.md) for a group. Never collect descendants for group selection.
10. Align the temporary drop mark with the target inset. Preserve the 24-point horizontal depth decision and valid destinations.

Use a continuous #11506D selection fill and one inner glow. Remove the label-only selection paint.
Keep hover and reference edge cues visible at the perimeter. The temporary drop mark stays above the background.
Keep the existing refusal, candidate, active and hidden icon priorities.
Preserve class tints, keyboard operation and tooltips.
