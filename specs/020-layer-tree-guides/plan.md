# Implementation Plan: Layer tree guide lines and row actions

**Branch**: `020-layer-tree-guides` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-23. Stop after each story for the user test.

## Summary

The layers panel gets one function that paints a guide line, a new row sequence and one rule for a click on a parent. The code of the count button goes away. The drop depth follows the pointer movement and not the pointer position.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No new crate. `Cargo.lock` does not change. |
| Storage | None. The open states stay in `Tab.expanded_layers` and `Tab.closed_groups`. The project file does not change. |
| Tests | Unit tests in `layers.rs` with the existing `Panel` test helper. Screenshots of Flange 01 and Mounting plate. |
| Performance | One line and its glow for each open parent. This is a small number of rectangles in each frame. |
| Constraints | Colours only from `theme.rs`. No panic paths. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. No model value changes. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. All code is in L5. |
| IV. Never crash | Pass. No new input and no new panic path. |
| V. Tested logic, lean code | Pass. The change removes the count button and the double-click branches. It adds no module. |
| VI. Clean-room | Pass. No borrowed material. |

## Design decisions

The [research](research.md) contains the reasons.

1. **Click rule**: one small function gives the new open state from "selected" and "open". The group, layer and profile rows use it.
2. **Guide line**: the panel paints the line after the children, when the lower edge of the last row is known. `theme.rs` gets one function for the vertical glow.
3. **Indent**: the root inset (4 points) and the level step (12 points) become two constants. Today, one constant has both functions.
4. **Row**: `row_box` puts the grip before the contents. All rows use `name_and_trailing`, with the eye at the right end.
5. **Drop depth**: the start depth of the dragged row plus one level for each full 12 points of horizontal movement.
6. **Accessibility**: the row reports its open state to the screen reader through the AccessKit node of egui.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/layers.rs` | Decisions 1 to 6 and their tests |
| `crates/ui-egui/src/theme.rs` | The glow of a vertical line in a class colour |
| `crates/ui-egui/src/lib.rs` | Only the test that makes a `LayerDrag`, because it gets the start depth |
| `docs/architecture.md` | One line about the guide lines and the row click |
| Specs 007, 011, 015, 017 and 019 | A "Changed by specification 020" note in each `spec.md` |

Documents: [research.md](research.md), [contracts/layers-panel.md](contracts/layers-panel.md) and [quickstart.md](quickstart.md). A `data-model.md` is not necessary, because no data changes.

## Delivery sequence after approval

1. **Story 2**: the row click and the plain count.
2. **Story 3**: the grip, the eye and the drop depth.
3. **Story 1**: the indent and the guide lines.
4. **Verification**: all workspace checks, the quickstart and the screenshots.

Story 1 is last, because the indent and the drop depth use the same step. Each story gets one commit and one local build for the user test.

## Work distribution

I do this work without Orca workers. The production change is in one file, so parallel work gives no advantage. The risk is low, because no project data changes format.

## Risks

| Risk | Action |
|---|---|
| Many tests use the count button, a double-click or the grip at the right. | Change a test only if the specification changes its behaviour. Name the changed tests in the commit. |
| The larger indent leaves less space for names. | Check four levels at the minimum window size (SC-004). |
| A user double-clicks a closed parent from habit. It opens and closes. | This is the approved rule. Examine it in the user test of Story 2. |

## Complexity Tracking

No principle is violated.
