# Implementation Plan: Highlight the full row of a selection in the layer tree

**Branch**: `028-selected-row-highlight` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27.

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

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/layers.rs` | The mark, its look and the tests |
| `specs/013-brand-theme-layer-boxes/spec.md` | A reference to this specification |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| A closed sketch, a closed group and a closed profile get the fill, and an open parent does not | FR-001 |
| A hover on a different sketch keeps both looks | FR-002 |
| The set of selected groups and sketches stays empty, and the row does not report a selection | FR-003, FR-004 |
| The closed rows stay closed | FR-005 |
