# Design decisions for specification 036

## Shape icons

The user chose option A in the [design study](preview.html). Use the same 18-point icon area for both states.
The source for [Line](../../assets/icons/phosphor/line-segment.svg) uses a filled path. A stroke dash attribute cannot interrupt this fill.

Apply transparent gaps to the white mask in [scene_tree_icons.rs](../../crates/ui-egui/src/scene_tree_icons.rs) before texture creation.
Use distances along the shaft for Line. Keep both end points.
For closed outlines, use equal angular intervals around the centre. For Arc, use intervals along its visible sweep.
For Point at 18 pixels or less, use at most two opposite one-pixel cuts. Keep the centre clear.
For a composed profile, interrupt the outer contour and preserve the inner loop. Apply gaps to the outer shapes of the generic fallback.
Use the construction flag for every role. The document validator permits a construction profile.
Scale all four premultiplied white channels together. An alpha-only change leaves bright edges under linear interpolation.
Check the actual gaps for each role at the smallest size. Adjust the mask per role if a gap removes a corner or an end.
Use the normal tint after this step. Separate SVG files would duplicate the shapes and require a second set of assets.

## Constraint attachment

[Geometry::constraints_of](../../crates/sketch/src/model.rs) defines attachment for Properties. It searches all constraints for one element.
A call for each tree row would repeat this search. Use the existing [Index](../../crates/sketch/src/index.rs) inside the sketch crate to resolve point users.
Return owned counts before the tree takes mutable references to names and locks.
Compare the results with Properties in tests. A permanent cache would need invalidation after edits, transfers and Undo.

The current `Index::constraint_state` falls back to `Geometry::constraint_state` before the active set exists.
In [solver.rs](../../crates/sketch/src/solver.rs), line and curve references can then call the linear `Geometry::element` search.
Route these lookups through `Index::element` for the tree and canvas bulk queries. Do not build solver classes to read counts.
Keep the existing satisfaction logic as the single source of truth.

## Selection and warnings

[Page::sketches](../../crates/doc/src/lib.rs) supplies effective visibility. Its result has no parent path.
Walk the page tree once for selected nodes. Do not infer the selection from open rows or the highlight of a closed parent.
[The canvas](../../crates/ui-egui/src/canvas.rs) already expands element selections with `with_members`.
Keep this path for selected profiles. A sketch selection must never create an element selection or extra control points.

[Marks](../../crates/ui-egui/src/constraint_marks.rs) already chooses one anchor per constraint and checks the pointer against each painted box.
Remove the extra owner under the pointer. Keep the tooltip hit test and the separate warning path.
Use the warning target for refusal causes. A matching identifier in another sketch must never cause a flash.
The existing refusal test in [lib.rs](../../crates/ui-egui/src/lib.rs) clears the selection and still expects both causes.

## Placement limits

Store the sketch and constraint identifiers with each symbol. Resolve the tooltip text only for the symbol under the pointer.
Use the control positions that the canvas actually displays. A parent selection alone has no control points.
Keep the 22-point grid. Exclude cells outside the clip, under the warning or in conflict with displayed controls.
Track free columns by row. Find the nearest free column in the current row before the next row in the existing search order.
Remove occupied cells and empty rows. Stop placement when no free cell remains. Keep the full eligible set for the next layout.
Test many anchors at the same position as well as many offscreen anchors.

## Selected row contrast

The theme colours give contrast ratios of 2.17 and 2.41 against `T.accent_soft` for the normal and warning bars.
Against `T.panel`, the ratios are 4.68 and 5.20. A one-point surround preserves the canvas colours and exceeds the 3.0 target.
