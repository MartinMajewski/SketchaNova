# Implementation Plan: Copy and paste of sketch elements

**Branch**: `041-copy-paste-elements` | **Date**: 2026-12-29 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan and the change of FR-018 on 2026-12-29. Codex Astra 6.3 with low effort writes the code (user decision).

## Summary

Copy, the clipboard text and the insertion with new ids exist already. The feature adds a target for Paste, a new name rule and the menu entries. All code changes are in `ui-egui` (L5). There is no new dependency, file format, clipboard version, setting or icon.

## Constitution Check

All principles pass. A refused paste does not change the document (principle IV). Each new rule gets a test in the same crate (principle V).

## Change to the approved specification

**FR-018** was: only Paste on a group stays enabled, and all other refused cases disable the entry. The new text keeps Paste enabled for a locked sketch and for two or more selected containers also. Paste then shows its message.

Reason: with "Main menu: System", macOS handles `Cmd+V` for the menu entry. If the entry is disabled, the shortcut can show no message, and a macOS menu entry has no tooltip for the reason. One rule for all locations also needs less code.

## Design decisions

### Target and position (`crates/ui-egui/src/lib.rs`)

1. **One function for the target**: `paste_target(&Tab)` gives the sketch and the anchor element, or the reason for the refusal. It reads `selected_nodes`, then `selection`, then the active sketch (FR-001 to FR-004, FR-009, FR-010). `paste_into` calls it. Thus the shortcuts and all menus have the same result.
2. **Anchor**: the storage order in `Geometry::elements` is the order of the rows, back to front. For each selected element, the function takes its highest profile (`Geometry::profiles_of`), or the element itself. The anchor is the one with the highest position (FR-002).
3. **Position**: `Geometry::insert` stays as it is and adds the copies at the end. `paste_into` then moves this block with `rotate_right` to the position after the anchor. With no anchor, the block stays at the end, which is the first row of the sketch. The order of all other elements does not change.
4. **Refusal**: the check comes before `insert`, and `insert` is all or nothing. The present `Modal::Error` shows the message (FR-011). `clipboard` reads the text before it calls `paste_into`, so other text shows no message (FR-012).
5. **After the paste**: `paste_into` sets the selection, as now, and the active sketch. It opens the parents of the first new row and scrolls to it with the functions that a click on the canvas uses (FR-007).

### Names (`crates/ui-egui/src/lib.rs`)

6. **All new elements**: the new names go to the complete new block, not only to the rows that `insert` returns. This removes the present defect with composed profiles (FR-023).
7. **Rule**: remove one suffix "-copy" with decimal digits, if there is one. Then take the lowest number from 1 that is free on the page (FR-025, FR-026). A map keeps the next number of each name, so that a paste of many elements with one name stays fast.
8. **Drawing tools**: "Line 1-copy1" is not a name of the form "Line N". Thus copies do not change the numbers of new lines.

### Identities and constraints

9. **No code change**: `Geometry::insert` already gives new ids to points, elements and constraints and changes all references to them (FR-027 to FR-029). New tests prove it, also for a dimension with its position.

### Commands

10. **Edit menu**: `MenuAction` gets `Copy` and `Paste`. `MENUS` and the contract `menu-bar.md` change in the same commit. `apply` calls the present `copy` function or sends the present `RequestPaste` command. The text then comes back as a paste event, as for `Cmd/Ctrl+V`.
11. **Copy is not possible**: one function gives the reason: an active tool, no selected element, or only projected elements. `why_disabled` and the context menus use it. A copy with no elements does not go to the clipboard.
12. **Shortcuts in the window**: egui changes `Cmd/Ctrl+C` and `Cmd/Ctrl+V` into copy and paste events before the menu sees a key. The present path continues to operate.
13. **System menu**: `keys` gets C and V. During the edit of a text, Copy and Paste have no key and are disabled, as Undo and Redo are now. The text field thus gets the shortcut (FR-019). `run_menu_command` waits if the frame contains a paste event, so that a fast Undo after Paste stays in the correct sequence.
14. **Context menus**: one helper beside `delete_button` draws Copy and Paste for the canvas and the layer tree. `layers::show` returns `Option<canvas::Clip>` in place of `bool`, because `Clip` already has Copy, Paste and Delete.
15. **Planned ribbon command**: the canvas menu leaves out the ribbon command with the label Copy (FR-020). The catalogue does not change.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/lib.rs` | Target, position, names, menu actions, helper for the context menus |
| `crates/ui-egui/src/canvas.rs`, `layers.rs` | Copy and Paste in the context menus |
| `crates/ui-egui/src/menu_bar.rs`, `macos_menu.rs` | Edit menu, system menu keys |
| `specs/003-main-menu/contracts/menu-bar.md` | Edit menu |
| `specs/004-…/spec.md`, `specs/004-…/contracts/ui-changes.md`, `specs/022-…/spec.md`, `specs/037-…/spec.md` | References to this specification |
| `docs/architecture.md` | Paste target and name rule; the present text tells that Paste changes only duplicate names |

Research, a data model, a new contract and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Paste above the original, above a different element, above an element in a different sketch, into a sketch, with no selection, on a different page | FR-001, FR-003 to FR-005, DoD 1 to 3 and 5 |
| Selected part of one profile and of two profiles; the profile and its fill stay equal | FR-002 |
| Two or more selected elements; a selected projected element | Edge cases |
| Group, two containers, locked sketch, sketch in a locked group: the project, the selection and the clipboard stay; the next paste operates | FR-009 to FR-012, SC-005, DoD 4 |
| Names: two pastes, copy of a copy, profile with children, a different sketch, a very large number in the suffix, 1,000 random commands | FR-023, FR-025, FR-026, SC-006 |
| New ids, constraints and a dimension refer only to the copies; change and deletion of the original | FR-006, FR-027 to FR-029 |
| Profile: child sequence, fill, hole, only the profile is selected | FR-021, FR-022, FR-024 |
| Shortcut, two context menus and Edit menu give equal projects | FR-013 to FR-017, SC-003, DoD 6 and 7 |
| Disabled Copy with its reason; the clipboard stays | FR-018 |
| Text field with the focus in the two menu modes; Undo directly after Paste in the system menu | FR-019 |
| Canvas menu with one Copy entry | FR-020 |
| One Undo gives the project before the paste | FR-008, SC-004 |

Present tests with the old labels and the old name rule change with the specification.

## Checks in the app

Use a temporary copy of [Flange 01](../../assets/samples/README.md). Do the seven DoD items with the shortcuts, then items 1 to 5 with each menu. On macOS, repeat them with "Main menu: System". Take screenshots of the two context menus, the Edit menu and the message for a group.

## Work

Two phases with one worker:

1. Target, position and names (stories 1 to 3).
2. Menus (story 4), documents and references.

I examine each phase and build a local binary for the user after it. The author and the examiner are from different model families, so I propose no separate review.
