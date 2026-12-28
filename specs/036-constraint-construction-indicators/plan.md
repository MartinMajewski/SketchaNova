# Implementation plan for constraint and construction indicators

**Branch** `036-constraint-construction-indicators` · **Date** 2026-12-28 · **Status** Approved on 2026-12-28 at `ccb31cd`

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

1. In `crates/sketch/src/index.rs`, add a query for counts by element and constraint state. Use the existing point users.
   In `solver.rs`, let the current satisfaction checks use indexed element lookup for bulk queries.
   Preserve the equations, tolerances and single-constraint results. Test parity for every constraint kind.
2. Compare the result with `Geometry::constraints_of` for direct, repeated and shared references. Cover unsupported and unsatisfied constraints.
3. In `crates/ui-egui/src/layers.rs`, calculate the counts once inside the open sketch branch of `sketch_ui`. Release the index before mutable row access.
4. Pass the same summary to the top-level row and each copy under a profile. Use the element style for the icon variant.
5. In `scene_tree_icons.rs`, include the dashed variant in the texture key with the source and pixel size. Keep the solid path for all other callers.
   Apply the [mask rules](research.md) to all four premultiplied channels. Test the smallest Point separately.
6. In `layers.rs`, share the element icon and bar layout between `row_label` and `rename_field`. Keep the state tint on the icon. Use the [bar background](contracts/interface.md) independently of the tint.
   Preserve truncation, lock space, trailing controls and hit areas.
7. Append counts to the row tooltip. Keep the existing tree tool messages. Test narrow rows, repeated members, Rename and updates after Undo.
   Update the Helper texture expectation. Check the icon position against the reserved gap in `Panel::image`.

### Story 2 · Canvas

1. In `crates/ui-egui/src/canvas.rs`, traverse `Page.layers` with an inherited selection flag. Collect sketch IDs in a set. Skip this traversal if elements have priority or no node has a selection.
   In `lib.rs`, clear `selected_nodes` when `apply_constraint` installs the completed element selection, before history capture.
   Keep the selection on refusal. Test the first frame after success and the selection after Redo.
2. Retain the current visibility and preview filters. Pass the sketch scope or the result of `with_members` to `Marks::add`.
   Also process the warning target sketch if the warning has causes, even with no ordinary selection.
   Pass causes only to the sketch that matches `w.target.sketch_id`. Merge both paths before placement.
3. Keep the selection for geometry highlights and control points separate. A parent selection must never create edit handles.
4. In `constraint_marks.rs`, collect visible anchors once per sketch. Iterate its constraints once. Use one shared placement pass across sketches.
   Reserve space only for displayed controls. Use the indexed state query and defer reference names until the pointer enters a symbol.
   Apply the [placement limits](research.md) to avoid repeated searches of a full viewport.
5. Remove `mark_owner` and the obsolete `Tab.mark_hover` state in `lib.rs`. Keep geometry hover, Properties highlights, symbol tooltips and refusal feedback.
6. Test nested and overlapping selections, hidden participants, shared points, profile members and warning dismissal. Check the symbol counts in the validation guide.
7. Update `docs/architecture.md` and cross-reference 036 from the superseded hover rule in specification 033.

## Verification and limits

Run the [validation guide](quickstart.md) after implementation. Check the smallest icon size before acceptance.
A dense sketch can exceed the available space for symbols. Preserve the existing collision rules and test a crowded view.
Count eligible, clipped and unplaced symbols separately in tests. Report any unplaced symbol before acceptance.
Zoom must reveal symbols when enough space becomes available. Do not change attachment counts to resolve a placement limit.

## Complexity tracking

No exception to the constitution is necessary. No permanent cache of constraint counts or new project data is necessary.
