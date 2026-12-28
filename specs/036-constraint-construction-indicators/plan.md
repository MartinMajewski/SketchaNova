# Implementation plan for constraint and construction indicators

**Branch** `036-constraint-construction-indicators` · **Date** 2026-12-28 · **Status** Proposed

The user approved [specification 036](spec.md) on 2026-12-28.

## Summary

The tree answers two questions independently. The icon shows whether the element is construction geometry. A bar indicates attached constraints.
The canvas uses the actual selection to determine which constraint symbols to show.
Keep all display decisions separate from geometry edits.

## Technical context

- Use the existing Rust 2024 workspace and egui 0.37 on macOS, Windows and Linux.
- Add a read-only query to the sketch crate. Keep icon masks, colours, layout and selection scope in the UI crate.
- Use the current project format, solver and export paths. Add no dependencies or preferences.
- Test each change in its crate. Use Flange 01 and two constrained rectangles for the visual checks.
- For large sketches, avoid a full constraint search per row. Skip closed sketches in the tree. Reuse icon textures across rows and frames.

## Constitution check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | No model change | Only the UI uses screen points. |
| II. Spec before code | Specification approved | Wait for plan approval before tasks and code. |
| III. Layers | L1 and L5 only | L1 returns counts. Only L5 knows colours and icons. |
| IV. Never crash | No new file input | Use safe mask bounds and the current texture failure path. |
| V. Tests and scope | Two independent stories | Test counts, masks, scope, placement and warnings. |
| VI. Clean room | Use project assets | Apply gaps at display time. Keep the original SVG files and licence texts unchanged. |

If implementation requires a new or changed original icon asset, obtain approval for the brand licence before that change.

## Project structure

### Documentation

- [Research and alternatives](research.md)
- [Data model and transitions](data-model.md)
- [Interface contract](contracts/interface.md)
- [Validation guide](quickstart.md)

### Story 1 · Layer tree

1. In `crates/sketch/src/index.rs`, add a query for counts by element and constraint state. Use the existing state test and point users.
2. Compare the result with `Geometry::constraints_of` for direct, repeated and shared references. Cover unsupported and unsatisfied constraints.
3. In `crates/ui-egui/src/layers.rs`, calculate the counts once inside the open sketch branch of `sketch_ui`. Release the index before mutable row access.
4. Pass the same summary to the top-level row and each copy under a profile. Use the element style for the icon variant.
5. In `scene_tree_icons.rs`, include the dashed variant in the texture key with the source and pixel size. Keep the solid path for all other callers.
6. In `layers.rs`, share the element icon and bar layout between `row_label` and `rename_field`. Preserve truncation, lock space, trailing controls and hit areas.
7. Append counts to the row tooltip. Keep the existing tree tool messages. Test narrow rows, repeated members, Rename and updates after Undo.

### Story 2 · Canvas

1. In `crates/ui-egui/src/canvas.rs`, traverse `Page.layers` with an inherited selection flag. Collect sketch IDs in a set. Skip this traversal for an empty node selection.
2. Retain the current visibility and preview filters. For each eligible sketch, pass either all visible elements or the result of `with_members` to `Marks::add`.
3. Keep the selection for geometry highlights and control points separate. A parent selection must never create edit handles.
4. In `constraint_marks.rs`, collect visible anchors once per sketch. Iterate its constraints once. Use one shared placement pass across sketches.
5. Remove `mark_owner` and the obsolete `Tab.mark_hover` state in `lib.rs`. Keep geometry hover, Properties highlights, symbol tooltips and refusal feedback.
6. Test nested and overlapping selections, hidden participants, shared points, profile members and warning dismissal. Check the symbol counts in the validation guide.
7. Update `docs/architecture.md` and cross-reference 036 from the superseded hover rule in specification 033.

## Verification and limits

Run the [validation guide](quickstart.md) after implementation. Check the smallest icon size before acceptance.
A dense sketch can exceed the available space for symbols. Preserve the existing collision rules and test a crowded view.
If a visible symbol has no free position, record the case before acceptance. Do not silently drop constraints from the eligible set.

## Complexity tracking

No exception to the constitution is necessary. No permanent cache of constraint counts or new project data is necessary.
