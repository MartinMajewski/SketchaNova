# Implementation Plan: Common highlight of a constraint in the list and on the canvas

**Branch**: `043-constraint-hover` | **Date**: 2026-12-30 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-30. Codex Astra writes the code.

## Summary

Each tab gets one value: the id of the constraint that glows, and the place of the pointer. The canvas and the constraint list both read and set it. The glow is the present blue `theme::glow`.

## Technical Context

- **Language**: Rust, the present workspace. No new dependency and no new file format.
- **Scope**: only `crates/ui-egui`.
- **Tests**: `cargo test --workspace`, screenshots of the app.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The feature does not change geometry. |
| II. Spec before code | Pass. The user approved the specification on 2026-12-30. |
| III. Layers | Pass. Only L5 changes. |
| IV. Never crash | Pass. An id that does not exist gives no glow. |
| V. Tested logic, lean code | Pass. One value in the tab and the present glow function. |
| VI. Clean-room | Pass. No external code or assets. |

## Decisions

1. **State**: `Tab.constraint_glow` is `Option<(Id, Place)>`. `Place` is `List` or `Canvas`. The id is sufficient, because ids are unique in a project. The value is not saved, and it is not a part of Undo.
2. **Sequence in a frame**: the canvas draws before the properties panel.
   - The canvas removes the value of the last frame. If the pointer is over a symbol or a dimension text, it sets the value with `Canvas`. If not, a value from the list makes the symbol glow.
   - The list draws the glow for a `Canvas` value in the same frame. If the pointer is over a row, it sets the value with `List`, and the row glows immediately.
   - If the value is different from the last frame, the app requests one more frame. The canvas thus follows the list in the next picture (SC-002).
3. **Canvas test**: `Marks::paint` and `Marks::paint_dimensions` already test the pointer for the tooltip. They return the constraint under the pointer. The test uses the same conditions as the glow: no drag, no open menu, no window, and no control point under the pointer. The tooltips keep their present conditions.
4. **Locked elements**: the test does not use the lock state. The conditions for a click or a drag of a dimension text do not change.
5. **Drawing on the canvas**: `theme::glow` around the box of the symbol, or around the text box of the dimension, 2 points outside. A hidden cause of a refusal gets no glow.
6. **Drawing in the list**: `theme::glow` around the row, after its contents. The row keeps its size.
7. **Related elements (FR-009)**: a row that glows adds its related elements to `constraint_hover`, also for a `Canvas` value. If no list shows, the canvas value adds them directly.
8. **Scrolling (FR-007)**: a row calls the present scroll function of egui one time, when a new `Canvas` value starts. A `List` value never scrolls.
9. **Selected dimension**: its properties use the same row function, so no additional code is necessary.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/lib.rs` | The state, the additional frame |
| `crates/ui-egui/src/{canvas,constraint_marks}.rs` | Pointer test, glow around symbols and texts |
| `crates/ui-egui/src/{constraint_list,properties}.rs` | Glow around the row, scrolling, related elements |
| `crates/ui-egui/src/tests/` | Tests |
| `docs/architecture.md`, specifications 036 and 037 | References |

## Tests

| Test | Requirement |
|---|---|
| Pointer over each part of a row: icon, value, button, X. The row and one symbol glow | FR-001, FR-003 |
| Pointer over a symbol, an acting and a derived dimension. The row glows in the same frame | FR-002, SC-002 |
| The same tests with a locked element, a locked sketch, a locked group and a projected element | FR-006, SC-003 |
| The rectangles of the rows and the symbols are equal with and without the glow. The state glow stays | FR-004, FR-005 |
| Long list: one scroll for a canvas start, none for the list | FR-007 |
| Two selected elements, a composed profile and a selected dimension | Edge cases |
| Drag, menu, window, control point and the dark phase of a blink give no glow | Edge cases |
| The constraint disappears with Undo | Edge case |
| No step and an equal SVG export | FR-010 |

## Risks

| Risk | Answer |
|---|---|
| The glow and the scrolling start each other again and again. | Only a new canvas value scrolls, and the pointer is then not over the list. |
| The blue glow covers the green or red state glow. | The glow is outside the symbol box. A test and a picture check this. |

## Work

One phase with its tests, commits and a local build for your test. Then a model of a different family does the review, and I ask for your merge approval.
