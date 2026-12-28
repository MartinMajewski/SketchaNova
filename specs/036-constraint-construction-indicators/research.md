# Design decisions for specification 036

## Shape icons

The user chose option A in the [design study](preview.html). Use the same 18-point icon area for both states.
The source for [Line](../../assets/icons/phosphor/line-segment.svg) uses a filled path. A stroke dash attribute cannot interrupt this fill.

Apply transparent gaps to the white mask in [scene_tree_icons.rs](../../crates/ui-egui/src/scene_tree_icons.rs) before texture creation.
Use distances along the shaft for Line. Keep both end points.
For closed outlines, use equal angular intervals around the centre. For Arc, use intervals along its visible sweep.
For Point, interrupt the ring and keep the centre clear.
Check the actual gaps for each role at the smallest size. Adjust the mask per role if a gap removes a corner or an end.
Use the normal tint after this step. Separate SVG files would duplicate the shapes and require a second set of assets.

## Constraint attachment

[Geometry::constraints_of](../../crates/sketch/src/model.rs) defines attachment for Properties. It searches all constraints for one element.
A call for each tree row would repeat this search. Use the existing [Index](../../crates/sketch/src/index.rs) inside the sketch crate to resolve point users.
Return owned counts before the tree takes mutable references to names and locks.
Compare the results with Properties in tests. A permanent cache would need invalidation after edits, transfers and Undo.

## Selection and warnings

[Page::sketches](../../crates/doc/src/lib.rs) supplies effective visibility. Its result has no parent path.
Walk the page tree once for selected nodes. Do not infer the selection from open rows or the highlight of a closed parent.
[The canvas](../../crates/ui-egui/src/canvas.rs) already expands element selections with `with_members`.
Keep this path for selected profiles. A sketch selection must never create an element selection or extra control points.

[Marks](../../crates/ui-egui/src/constraint_marks.rs) already chooses one anchor per constraint and checks the pointer against each painted box.
Remove the extra owner under the pointer. Keep the tooltip hit test and the separate warning path.
Use the active sketch for refusal causes only. A matching local identifier in another sketch must never cause a flash.
