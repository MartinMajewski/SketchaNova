# Implementation Plan: Scroll buttons for the page tabs

**Branch**: `027-page-tab-scroll-buttons` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27.

## Summary

The tabs are already in a horizontal scroll area that can move a tab into view with an animation. The two buttons select the nearest tab that is not fully visible and use this function.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No change |
| Storage | No change. The position of the tabs stays temporary. |
| Tests | Events on the full application, with 1, 3, 10 and 30 pages |
| Constraints | No panic paths. Colours only from `theme.rs`. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. No geometry changes. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. Only `ui-egui` (L5) changes. |
| IV. Never crash | Pass. A stored tab number that does not exist any more has no effect. |
| V. Tested logic, lean code | Pass. The present scroll function does the movement. |
| VI. Clean-room | Pass. The two icons are from Phosphor 2.1.1 (MIT), as the present arrow. |

## Design decisions

1. **Space**: if the tabs do not fit, the row reserves four buttons of 28 points and the gaps. At 240 points, approximately 120 points stay for the tabs. The limit for long names follows from this space.
2. **Position**: Scroll back starts at the left edge of the card. The tabs start to its right. The left corner of the card thus stays round while the buttons show.
3. **Hidden tabs**: after the tabs are drawn, the row stores the nearest tab on each side that is not fully visible and the scroll position. If this result changes, the next frame shows the buttons correctly. At the start of the next frame, the row calculates the result again, because a deletion of pages can change it.
4. **Movement**: a button stores the number of its tab. The tab then scrolls into view with the present animation of egui (0.1 to 0.3 seconds).
5. **Hold**: the first step occurs when the user presses the button. After 0.4 seconds, a step follows each 0.2 seconds. A release does not add a step. Enter and Space make one step. A button with the keyboard focus keeps it at its end.
6. **Active tab**: the present rule scrolls it into view only after a change of the page, the project, its name or a width. Thus, it does not work against the buttons. If this change and a button occur in the same frame, the button has priority.
7. **Icons**: `caret-left.svg` and `caret-right.svg` from Phosphor.

## Addition for User Story 2

1. **State**: each project tab stores if its page is selected. It is not in the project file and makes no undo step. The properties panel already shows the page if nothing else is selected.
2. **End of the state**: `page_tabs.rs` clears it after a press outside the tab, its menu and the scroll buttons. `lib.rs` clears it after a selection, a tool, and a change of the page or the project.
3. **Keys**: they are beside the present code for the Delete key, with the same conditions for text fields, windows and drags. The page has priority for the command key with Backspace.
4. **Actions**: Rename and Delete use the present functions of the page menu, with the present lock rules and the present question.
5. **Look**: the tab of a selected page stays open to the card. It has a soft accent fill, the selection edge at three sides and a clipped glow (FR-015).
6. **Tests**: each scenario and each edge case of User Story 2 gets a check with events on the full application.

The class of the implementation is tactical. A different model reviews the result, and the coordinator evaluates the findings.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/page_tabs.rs` | The two buttons, the space and the scroll |
| `crates/ui-egui/src/scene_tree_icons.rs` | Two icons |
| `crates/ui-egui/src/lib.rs` | The selected page, the two keys and the tests |
| `crates/ui-egui/src/theme.rs`, `controls.rs`, `menu_bar.rs`, `ribbon.rs`, `canvas.rs` | Text space (FR-013) and shortcut texts (FR-021) |
| `crates/ui-egui/src/layers.rs`, `properties.rs`, `view_bar.rs` | The delete entry and menu space |
| `AGENTS.md`, `docs/architecture.md` | The design rules and the page tab row |
| `assets/icons/phosphor/`, `ATTRIBUTION.md` | Two files and the number of files |
| `crates/ui-egui/src/glossary.rs`, `docs/glossary.md` | Scroll back, Scroll forward |
| `specs/025-page-tabs/` | A reference to this specification, and the layout in the contract |

Research, a data model, contracts and a quickstart are not necessary. No data and no interface to other programs changes.

## Tests

| Test | Requirement |
|---|---|
| The buttons show only if the tabs do not fit | FR-001 |
| Clicks go from the last tab to the first tab, one by one. The page and the project do not change. | FR-002, FR-005, SC-001 |
| Hold continues, and the release adds no step | FR-003 |
| Each button is disabled at its end and keeps its position | FR-004, SC-002 |
| Enter operates a button | FR-007 |
| The hit areas do not overlap with 1, 3 and 30 pages, also at 240 points | FR-009, SC-003 |

## Delivery sequence after approval

1. Implement the feature with its tests and documents in one commit.
2. Do all checks, take screenshots and make a local build. Stop for the user test.
3. Merge only after the approval of the user.

The corrections of the review are in a second commit.

## Risks

| Risk | Action |
|---|---|
| Four buttons use much of a narrow panel. | At the standard width, two to three tabs stay visible. Examine it in the user test. |
