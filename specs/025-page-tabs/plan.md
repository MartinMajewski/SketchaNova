# Implementation Plan: Page tabs on the layer panel and clear snap icons

**Branch**: `025-page-tabs` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27. Stop after each step for the user test.

## Summary

A new module draws the page tabs directly above the layer card. The tabs and the card are in one egui area, so the active tab can join the card. The bottom card loses the pages and gets the name view bar. Two new drawings replace the two magnets.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No change |
| Storage | No change. The project file and the preferences stay the same. |
| Tests | Events on the full application at 960 × 600 and 1440 × 900 points, with 1, 3 and 30 pages |
| Performance | The tabs measure only the page names, one time for each frame |
| Constraints | No panic paths. Colours only from `theme.rs`. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. No geometry changes. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. Only `ui-egui` (L5) changes. |
| IV. Never crash | Pass. The active page can be missing for one frame; the tabs then show no active tab. |
| V. Tested logic, lean code | Pass. The width memory and the scroll code of the bottom card go away. |
| VI. Clean-room | Pass. The two icons are original drawings. |

## Design decisions

The [research](research.md) contains the reasons.

1. **Location**: `card_layout` lowers the layer card by 34 points and gives this space to the tabs. The Properties card stays at its position.
2. **One surface**: the tabs, the card and the join are in the area of the layer card. After the card, the active tab paints a short piece over the border.
3. **Corner**: if the active tab touches the left corner of the card, this corner is square. If not, it stays round.
4. **Widths**: the names give the exact width of each tab in the same frame. The page list button shows only if the sum is too large. No value comes from the last frame.
5. **Overflow**: a horizontal scroll area has the tabs. Add page and the page list button are to its right, at fixed positions.
6. **Scroll to the active tab**: each change of the active page, the project or the panel width asks for it.
7. **List**: a normal popup menu of the application, with a check mark at the active page and a scroll area.
8. **Look**: the active tab has the card fill, the card border at three sides, and the ice blue line at its upper edge. The active project tab has this line at its lower edge. Both lines thus point away from the content of the panel, and the levels stay different.
9. **View bar**: `page_strip.rs` becomes `view_bar.rs`. Its content is zoom, grid, snap and coordinates.
10. **Icons**: `snap-grid.svg` and `snap-points.svg` in `assets/icons/commands/`. The two Phosphor magnets go away if nothing else uses them.

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/page_tabs.rs` (new) | The tabs, Add page, the page list, Delete This Page |
| `crates/ui-egui/src/view_bar.rs` (from `page_strip.rs`) | Without pages; icon buttons with tooltips and accessible names |
| `crates/ui-egui/src/cards.rs` | The space of the tabs; a card with a square corner |
| `crates/ui-egui/src/lib.rs` | Calls, and the extended test of the hit areas |
| `crates/ui-egui/src/scene_tree_icons.rs` | The two new icons |
| `assets/icons/commands/` | Two new drawings |
| `crates/ui-egui/src/glossary.rs`, `docs/glossary.md` | Page tab, view bar |
| `docs/architecture.md`, specs 001, 004 and 017, `docs/defects/page-strip-overlap.md` | The new locations |

Documents: [research.md](research.md), [contracts/page-tabs.md](contracts/page-tabs.md) and [quickstart.md](quickstart.md). A data model is not necessary, because no data changes.

## Delivery sequence after approval

| Step | Content | Reason for the position |
|---|---|---|
| 1 | Story 3: the two icons and the icon buttons | It is independent and gives the space |
| 2 | Stories 1 and 2: the page tabs, the list and the view bar | The pages must never be missing, so the move is one step |
| 3 | Independent review, verification and documents | Before the merge approval |

Steps 1 and 2 are small and touch the same card. They get one commit each, and one common local build for the user test.

## Work distribution

I implement steps 1 and 2 myself. An Orca worker of a different model family reviews the result before the merge.

## Risks

| Risk | Action |
|---|---|
| The layer tree is short at 960 × 600 points. | 34 points is the full loss. Examine it in the user test. |
| A click on the empty space beside the tabs could go to the canvas. | The area takes it, as for the other cards. A test checks it. |
| The user looks for the pages at the old position. | Add page and the menu keep their names, and Help > Glossary explains the page tab. |
