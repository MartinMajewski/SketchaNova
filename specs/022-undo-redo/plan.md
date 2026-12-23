# Implementation Plan: Undo and redo

**Branch**: `022-undo-redo` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-23. Stop after each step for the user test.

## Summary

The history keeps full copies of the project, one for each step. One place at the end of each frame compares the project with the last copy. If the project is different and the action is complete, this place records a step. All current and future actions thus get undo without own code.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No external crate. The new workspace crate `sketchanova-engine` changes `Cargo.lock`. Run the licence script. |
| Storage | None. The history is only in memory. The project file does not change. |
| Tests | Unit tests in `engine` and `ui-egui`. One random test for SC-001. One release test for SC-003 and SC-004. |
| Performance | With 10 000 elements, one copy takes 0.22 ms and 1.8 MB. One comparison takes 0.05 ms (release build). |
| Constraints | No panic paths. No egui below L5. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. Undo restores a copy. It does not calculate an inverse change. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. This specification needs L4. `engine` depends only on `doc` and `sketch`. |
| IV. Never crash | Pass. An empty history gives "no step". |
| V. Tested logic, lean code | Pass. No command types and no inverse functions. |
| VI. Clean-room | Pass. No borrowed material. |

## Design decisions

The [research](research.md) contains the reasons.

1. **Full copies**: `History` in `crates/engine` keeps the current copy and one more copy for each step, to a maximum of 100 steps. The oldest step goes away first.
2. **One place records**: the application compares the project after all panels and after the update of the projections. It waits while a pointer button is down or a text field has the focus.
3. **Text edit before a click**: if a click ends a text edit and also starts a command, the application records two steps.
4. **Names**: a command gives its own name, for example "Join". For all other changes, `engine` finds the name from the difference of the two copies, for example "Hide". The [contract](contracts/edit-menu.md) contains all names.
5. **Page and selection**: each step keeps the page and the selection from before and after the action.
6. **Shortcuts**: the application does not take the keys while a text field has the focus. The field then uses its own undo function.
7. **Deletion**: the three question windows and their code go away. The function that makes the warning text becomes a counter of lost projections.
8. **Unsaved mark**: it keeps the comparison with the saved copy, because this comparison is fast and correct after Undo. It ignores the next free id.

## Project Structure

| File | Change |
|---|---|
| `crates/engine/` (new) | `History`, the names from a difference, and their tests |
| `Cargo.toml`, `crates/ui-egui/Cargo.toml`, `Cargo.lock` | The new crate |
| `crates/ui-egui/src/lib.rs` | History in `Tab`, the recording, Undo, Redo, the names of commands, deletion without questions |
| `crates/ui-egui/src/menu_bar.rs` | Edit menu, entry text with the step name, shortcuts |
| `crates/ui-egui/src/line_tool.rs` | Undo of the first point |
| `docs/architecture.md`, specs 003, 004, 012, 019 and 021 | L4 and "Changed by specification 022" notes |

Documents: [research.md](research.md), [data-model.md](data-model.md), [contracts/edit-menu.md](contracts/edit-menu.md) and [quickstart.md](quickstart.md).

## Delivery sequence after approval

| Step | Content | Reason for the position |
|---|---|---|
| 1 | Story 1: history, Edit menu, shortcuts | All other steps use it |
| 2 | Story 2: limits of a step and names | It needs the recording |
| 3 | Story 3: page and selection | It needs the steps |
| 4 | Story 4: deletion without questions | It is safe only after Undo operates |
| 5 | Independent review, verification and documents | Before the merge approval |

Each step gets one commit and one local build for the user test.

## Work distribution

I implement steps 1 to 4 myself, because they change the same files in sequence.
An error in this feature can destroy data of the user. Thus an Orca worker of a different model family reviews it before the merge. The worker reads the code and does not change it.

## Risks

| Risk | Action |
|---|---|
| Two actions become one step, or one action becomes two steps. | Tests for each type of action in FR-001. Examine it in the user test of step 2. |
| Tool or window data points to an item that Undo removed. | Undo is disabled for Project, Insert and windows. The Line tool checks its layer in each frame. |
| Very large projects need much memory. | 100 steps with 10 000 elements need approximately 180 MB. A `shortcut:` comment gives the limit and the upgrade. |
| Undo changes the project while a text field has the focus. | A test with a focused name field and a focused number field. |

## Complexity Tracking

No principle is violated.
