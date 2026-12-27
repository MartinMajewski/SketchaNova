# Implementation Plan: Select an element of an inactive sketch

**Branch**: `026-select-inactive-element` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27.

## Summary

The canvas already finds the element below the pointer and the active sketch. This feature adds one query for the nearest unlocked element of the inactive sketches. If the user holds the command key, the canvas uses its result for the highlight and the click.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No change |
| Storage | No change. The active sketch and the selection are not in the project file. |
| Tests | Unit tests in `doc` and pointer events on the canvas in `ui-egui` |
| Performance | One more search for each frame, only while the pointer is on the canvas and no line of the active sketch is below it |
| Constraints | No panic paths. No new colour. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The tolerance stays 6 screen points, converted to millimetres. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. The query is in `doc` (L2) without egui. The key and the tooltip are in `ui-egui` (L5). |
| IV. Never crash | Pass. Each lookup gives an `Option`. |
| V. Tested logic, lean code | Pass. The present search and the present selection function do the work. |
| VI. Clean-room | Pass. No external source. |

## Design decisions

1. **Query**: `Page::pick_inactive` gives the nearest unlocked, visible element of the inactive sketches. It uses the same private search as `pick` and `hit`. `hit` stays for the name of a locked element.
2. **Priority**: the element below the pointer is the first result of this sequence (FR-005):
   1. A line of the active sketch.
   2. A line of an inactive sketch, if the user holds the command key and no tool is active.
   3. A fill of the active sketch.
3. **Highlight**: while the user holds the command key, the element of the inactive sketch gets the present highlight for the pointer. The user thus sees the target before the click. This needs no more code, because the drawing uses the same value.
4. **Click**: if the element is in an inactive sketch, the click replaces the selection, clears the selected groups and sketches, and changes the active sketch of the page. If not, the present rules apply.
5. **Right-click**: a right-click with the command key uses the same element. It thus also makes the sketch active, and the context menu applies to this element. A right-click without the key does not change.
6. **Control point**: an editable control point below the pointer keeps its priority. The canvas then gives no second line and no highlight for an inactive sketch.
7. **Key name**: the text uses the operating system that egui reports, as the shortcuts in the menus do. A test can thus check the text for macOS, Windows and Linux.
8. **Tooltip**: the present tooltip at the pointer gets the second line. If an element is available for the click, the first line is the name of its sketch.

### Rejected alternatives

- **Control on macOS**: it is the standard click for the context menu. The user selected Command.
- **`hit` without locked elements**: the user would lose the name of a locked sketch, which FR-007 keeps.

## Project Structure

| File | Change |
|---|---|
| `crates/doc/src/lib.rs` | `Page::pick_inactive` |
| `crates/doc/src/sample.rs` | Test for the query: inactive, active, locked and hidden |
| `crates/ui-egui/src/canvas.rs` | Priority, tooltip and click, with tests |
| `specs/004-datamodel-and-file-operations/spec.md` | FR-064, FR-065 and SC-012 refer to this specification |

Research, a data model, contracts and a quickstart are not necessary. No data and no interface to other programs changes, and the independent tests in the specification are sufficient.

## Tests

| Test | Requirement |
|---|---|
| A click with the command key changes the active sketch and replaces the selection. The project does not change. | FR-001, FR-002, FR-008 |
| A click without a key and a click with Shift only change nothing in the active sketch. | FR-003 |
| A locked or hidden element does not react. | FR-004 |
| A line of the active sketch wins. A line of an inactive sketch wins against a fill only with the command key. | FR-005 |
| The tooltip has the correct key for each system, and only the name for a locked element or an active tool. | FR-006, FR-007 |

## Delivery sequence after approval

1. Write the task list. Implement the query, the click and the tooltip in one commit, because the tooltip must not show without the function.
2. Run all checks and take a screenshot with Flange 01.
3. Make a local build for the user test. The merge follows only after the approval of the user.

I implement this feature myself, because it is small. The branch starts from `025-page-tabs`. Thus, merge 025 first.

## Risks

| Risk | Action |
|---|---|
| A correction from the review of 025 changes the same files. | Merge the new state of `025-page-tabs` into this branch before the final checks. |
| The tooltip covers geometry near the pointer. | It gets only one more line. Examine it in the user test. |
