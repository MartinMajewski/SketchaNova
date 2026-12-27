# Interface state and transitions

The document model, file format, clipboard and preferences stay unchanged.
All new selection state belongs to the project tab in `crates/ui-egui/src/lib.rs`.

| State | Owner and validity | Transition |
| --- | --- | --- |
| Selected group | One optional group ID in the tab, valid on the current page | A group body click replaces the tree and geometry selection. Keep the active sketch unchanged. |
| Selected layers | Existing layer ID set | Preserve Command or Control toggles. A group ID must never enter this set or the layer menu. |
| Selected geometry | Existing element references | Preserve Shift selection and current activation rules. Clear the group ID on a new element selection. |
| Active sketch | Existing per-page layer ID | Only existing activation paths can change it. A selected group supplies no tool target. |
| Disclosure | Existing open layers and closed groups | A control click changes disclosure alone. Collapse hides descendant effects and preserves the underlying selection. |
| Grip capture | Existing drag state and press origin if necessary | Capture on grip press. Clear a multi-layer selection once a move starts. Release without movement leaves selection intact. |
| Row bounds | Current frame and visible node ID | Derive the box, controls and drop position from the same layout. Do not save geometry between frames. |
| Focus and glow | Current widget response and active state | Compute once per control. Remove a focus-only glow when focus moves. |

## Invariants

- A group selection excludes selected layers and elements. Existing layer and element selections can coexist when no group is selected.
- Clear the group on a replacement selection, a clear action, a page change or removal of the group. Check canvas, paste and layer menu paths.
- A tab switch preserves the state of each tab. Closing a tab discards its state.
- A collapsed group has the selection glow of a child, but it is not selected ([specification 028](../028-selected-row-highlight/spec.md), FR-001). It can still carry the existing reference cue.
- A group click closes obsolete layer menus. A context action must validate the current page and current layer IDs again.
- A group double-click performs disclosure. Avoid a second selection transition on the second click.
- Eye, lock and disclosure actions cannot create a row selection. Keep existing tool guards and inherited locks.
