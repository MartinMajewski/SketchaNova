# Implementation Plan: Select geometry for a projection in the layer tree

**Branch**: `024-project-selection` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-23. Stop after each step for the user test.

## Summary

The Project tool gets one set, the choice. Each part of the set contains its source sketch, so many sources are possible. The layer tree and the canvas change only this set and draw from it. They thus always show the same choice. The normal selection of the tree does not change.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No change |
| Storage | No change. The choice exists only while the tool is active. The project file and the format stay the same. |
| Tests | Unit tests of the tool without egui, tests of the tree and the canvas with events, one test of the full sequence, one time measurement |
| Performance | One pass over the page in each frame gives the state of all rows. Limit: 10 000 candidates in less than 0.2 s (SC-005). |
| Constraints | No panic paths. Colours only from `theme.rs`. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The projection uses the present exact function. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. The rules of the choice are in `project_tool.rs` without egui. `doc` does not change. |
| IV. Never crash | Pass. The tool works on a copy of the page. A failure changes nothing. |
| V. Tested logic, lean code | Pass. The tool loses the state "choosing" and its button. The range function of the tree is used again. |
| VI. Clean-room | Pass. No borrowed material. |

## Design decisions

The [research](research.md) contains the reasons.

1. **Choice**: `picked` becomes a set of (sketch, point or element). `source` and `choosing` go away.
2. **Tree clicks**: the rows send the same click information as today. While the Project tool is active, the panel gives it to the tool and not to the selection.
3. **Range**: the tool uses the present rule for the start of a range, with the gaps of specification 021. A row counts as selected if all its candidates are in the choice.
4. **Row states**: one function gives a state for each row: refused with a reason, none, some with a number, or all.
5. **Canvas**: the search for a candidate goes through all visible sources, the front sketch first. Points show only near the pointer or in the choice.
6. **Row look**: a check mark, a fill and an edge in the candidate colour. A parent with a part of the choice gets only the edge and the number, for example "2 of 3".
7. **Panel**: the target, one line for each source, the total, and the buttons Clear, Project and Cancel.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/project_tool.rs` | The choice, the click rules, the row states, the search on the canvas, the projection of many sources |
| `crates/ui-egui/src/layers.rs` | Clicks and looks of the rows while the tool is active |
| `crates/ui-egui/src/canvas.rs` | Candidates of all sources, points near the pointer |
| `crates/ui-egui/src/properties.rs` | The panel of the tool |
| `crates/ui-egui/src/lib.rs` | Start of the tool, cursor |
| `crates/ui-egui/src/theme.rs` | One new token: the fill of a chosen row |
| `crates/sketch/src/model.rs` | An order for `Ref`, so that it can be in a set |
| `docs/architecture.md`, `docs/glossary.md`, spec 004 and its contract | The new behaviour |

Documents: [research.md](research.md), [data-model.md](data-model.md), [contracts/project-tool.md](contracts/project-tool.md) and [quickstart.md](quickstart.md).

## Delivery sequence after approval

| Step | Content | Reason for the position |
|---|---|---|
| 1 | Stories 1 and 2: the choice, the tree and the canvas | Both use the same set. The tool is complete only with both. |
| 2 | Story 3: row states, tooltips, points near the pointer and the panel | It needs the choice |
| 3 | Independent review, verification and documents | Before the merge approval |

Steps 1 and 2 each get one commit and one local build for the user test.

## Work distribution

I implement steps 1 and 2 myself, because they change the same files in sequence.
An Orca worker of a different model family reviews the result before the merge. The projection writes into the drawing, but Undo and the check of each step protect it. The review thus has a normal size.

## Risks

| Risk | Action |
|---|---|
| Clicks in the tree change the normal selection or the active sketch. | A test compares both before and after each type of click. |
| Many candidates make the canvas full and difficult to read. | Thin lines, and points only near the pointer. Examine it in the user test of step 1. |
| The rules of the tree and of the tool become different later. | Both use the same function for the range and the same click types. |
| Large pages become slow. | A time measurement with 10 000 candidates in step 2. |

## Complexity Tracking

No principle is violated.
