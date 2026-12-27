# Implementation Plan: Highlight the full row of a selection in the layer tree

**Branch**: `028-selected-row-highlight` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27. The user approved the addition for User Stories 2 to 4 on the same day. A blocked click does not open the tree.

## Summary

The layer tree already draws the selection look for a selected row. A closed row gets the same look if it contains a selected item.

## Constitution Check

All principles pass. Only `ui-egui` (L5) changes. There is no new dependency, no new colour and no change of the project file.

## Design decisions

1. **Marked parents**: for each frame, the tree collects the sketches of the selected elements, and the selected groups and sketches. While the Project tool is active, this set is empty.
2. **Sketch row**: it is marked if it is closed and in the set.
3. **Group row**: it is marked if it is closed and a node in it is in the set. The contents of a closed group have no rows, so only the outermost closed group is marked.
4. **Profile row**: it is marked if it is closed and one of its elements is selected.
5. **Look**: a marked row uses the fill and the glow of a selected row. A blue name changes to the light blue that a selected active sketch already has, because of the contrast.
6. **Selection**: the mark is separate from the selected state. Commands and assistive technology do not use it (FR-003, FR-004).

## Addition for User Stories 2 to 4

1. **Open the tree**: the click on the canvas opens the parents with the present function of the Project tool. It stores the row that the tree scrolls to one time.
2. **Closed row**: a plain click on a marked row only opens it.
3. **Plain click**: the canvas ignores the click if a line of an inactive sketch is below the pointer and no element of the active sketch reacts.
4. **Locks**: `sketchanova-doc` gets one function that finds the nearest locked element below the pointer. The tree walk gives the rows of the locks of its groups, its sketch and its profiles. A closed parent takes the place of a lock that it hides.
5. **Flash**: the tab stores the locks and the start time. During 1.5 seconds, a lock changes three times between the normal look and a dark lock on a red field. It is not in the project file.
6. **Red**: the present red `#FF3333` has a contrast of only 2.4:1 on the selection fill. A new theme colour `locked` with a lighter red has 3:1 or more on all row fills.
7. **Tests**: each scenario and each edge case gets a check with events.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/layers.rs` | The mark, the scroll, the red lock, the flash and the tests |
| `crates/ui-egui/src/canvas.rs` | The click, the opened parents and the tests |
| `crates/ui-egui/src/theme.rs` | The colour `locked` and its contrast test |
| `crates/ui-egui/src/lib.rs` | The temporary state in the tab |
| `crates/doc/src/lib.rs` | The search for the locked element |
| `specs/013-brand-theme-layer-boxes/spec.md` | A reference to this specification |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| A closed sketch, a closed group and a closed profile get the fill, and an open parent does not | FR-001 |
| A hover on a different sketch keeps both looks | FR-002 |
| The set of selected groups and sketches stays empty, and the row does not report a selection | FR-003, FR-004 |
| The closed rows stay closed | FR-005 |
