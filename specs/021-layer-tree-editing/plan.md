# Implementation Plan: Edit items in the layer tree

**Branch**: `021-layer-tree-editing` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-23. Stop after each step for the user test.

## Summary

One selection model replaces the separate values for layers and groups. One function in `doc` deletes any set of items, or refuses the full deletion. One name field with the same rules serves the tree and the properties panel. The card width becomes an application preference.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No new crate. `Cargo.lock` does not change. |
| Storage | One new value in the application preferences: the width of the Layers card. The project file does not change. |
| Tests | Unit tests in `doc` and `ui-egui`. One random test for the deletion (SC-003). Screenshots of Flange 01 and Structure sample. |
| Performance | The deletion makes one copy of the page. The unsaved mark already compares the full project in each frame. |
| Constraints | No panic paths. Colours only from `theme.rs`. A refused deletion leaves the project unchanged. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. A deletion does not move the remaining geometry. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. The deletion rules are in L2 `doc`. The selection and the text fields are in L5. |
| IV. Never crash | Pass. The deletion works on a copy and gives a `Result`. A saved width is hostile input and has limits. |
| V. Tested logic, lean code | Pass. No new crate. No command engine: L4 comes with the undo specification. |
| VI. Clean-room | Pass. No borrowed material. |

## Design decisions

The [research](research.md) contains the reasons.

1. **Selection**: `Tab.selected_nodes` contains groups and layers. It replaces `selected_layers` and `selected_group`. `Tab.selection` keeps the sketch items. One function applies a click with its modifier and clears the other kind.
2. **Range**: the panel records the visible rows during the drawing. It applies a Shift-click after all rows are known.
3. **Deletion**: `Page::without` gives a copy of the page without the items, or the reason for the refusal. The warning compares both pages to get its numbers. Delete then replaces the page.
4. **Name**: `controls::name_field` keeps the old name while it has the focus. It applies the rules for Enter, Esc, spaces and an empty name.
5. **Properties**: a new view for one selected group or layer, and "N items selected" for more.
6. **Width**: a hit area of 12 points on the right card edge. `card_layout` gets the width that the window permits.

## Project Structure

| File | Change |
|---|---|
| `crates/doc/src/delete.rs` (new) | `Page::without` and its tests |
| `crates/doc/src/lib.rs` | The module and the access to the name of a group or a layer |
| `crates/ui-egui/src/lib.rs` | Selection state, Delete key, warning window, card width and its preference |
| `crates/ui-egui/src/layers.rs` | Clicks, range, context menu, text field in the row |
| `crates/ui-egui/src/properties.rs` | View of a group or a layer, name fields |
| `crates/ui-egui/src/controls.rs` | `name_field` |
| `crates/ui-egui/src/canvas.rs` | Command key, clear of the full selection, Delete in the context menu |
| `crates/ui-egui/src/cards.rs` | No grip mark, width limits, edge handle |
| `docs/architecture.md`, specs 002, 004, 010, 012, 015 and 020 | The new behaviour and "Changed by specification 021" notes |

Documents: [research.md](research.md), [data-model.md](data-model.md), [contracts/layer-tree.md](contracts/layer-tree.md) and [quickstart.md](quickstart.md).

## Delivery sequence after approval

| Step | Content | Reason for the position |
|---|---|---|
| 1 | Story 1: selection | Delete, Rename and Properties use it |
| 2 | Story 2: deletion | It has the highest risk, so it gets the longest test time |
| 3 | Story 3: names | It uses the context menu of step 2 |
| 4 | Stories 4 and 5: card width and title row | Independent and small |
| 5 | Independent review, verification and documents | Before the merge approval |

Each step gets one commit and one local build for the user test.

## Work distribution

I implement steps 1 to 4 myself, because they change the same files in sequence.
The deletion can destroy data of the user. Thus an Orca worker of a different model family reviews it before the merge. The worker reads the code and does not change it.

## Risks

| Risk | Action |
|---|---|
| A deletion removes more than the user expects. | The warning gives the numbers. The random test validates each result. An independent review examines the rules. |
| 86 places in `layers.rs` use the old selection values. | Step 1 changes only the selection. All existing tests must pass or have a rule of this specification for the change. |
| The user loses the selection of geometry with a click on a layer. | This is the approved rule FR-004. Examine it in the user test of step 1. |
| A text field in the tree receives Delete or Backspace. | The key deletes items only if no text field has the focus. A test checks this. |

## Complexity Tracking

No principle is violated.
