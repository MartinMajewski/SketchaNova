# Implementation Plan: Move elements between sketches and profiles

**Branch**: `032-move-between-sketches` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-28.

## Summary

The page gets one function for each drag of elements. It works on a copy of the page and gives the new page together with the effects: the profiles that dissolve and the number of removed constraints. The user interface shows the message if a profile dissolves, and then it applies the result. The project file does not change its format.

## Constitution Check

All principles pass. `sketch` (L1), `doc` (L2) and `ui-egui` (L5) change. There is no new dependency, no new colour and no new icon.

## Design decisions

1. **One function for all moves**: `Page::moved(ids, request)` gives the new page and its effects, and it does not change the present page. `Page::without` for a deletion works in the same way. The request contains the dragged rows, each with the profile above it, and the target: the sketch, the profile if there is one, and the position.
2. **Sequence of the steps**: the function checks the locks, takes the elements out of their profiles, moves them to the target sketch, sets the drawing order, and adds them to the target profile. It then updates the projections. An error in one step refuses the complete move.
3. **Ids**: a moved element keeps its id. The selection, the names and the projections thus stay correct. A point that only moved elements use also keeps its id. For a common point, the elements that stay keep the old point, and the moved elements get a new one.
4. **Shared edge**: if a profile that stays uses a moved element, the element stays there. The moved part gets a copy with a new id.
5. **Projections**: a projection of a moved element gets the new source sketch. If this sketch is the sketch of the projection, or if a loop would occur, the source does not change. The projection then shows as lost, because its source is not there any more.
6. **Rule for a profile that loses elements**: one function in `sketch` applies FR-014 for the drag and for Remove from Profile. It first uses the present rule for the last closed shape. If the profile is still not closed, it goes away, and its elements go to its position in the drawing order. A deletion does not use this function.
7. **Order in a profile**: the drawing order is the sequence in the list of the sketch, as it is now. The rows show this sequence and not the sequence of the outline. The function for loops does not use this sequence, so the area does not change.
8. **Targets in the tree**: `DropTarget::Geometry` gets the profile and a mode: between two rows, or onto a closed or empty row. The upper and the lower quarter of a profile row mean "beside the profile", and the middle means "into the profile". This is the present rule for groups. For the last row of an open profile, the horizontal position of the pointer selects between "last in the profile" and "below the profile", also as for groups.
9. **Message**: a new `Modal` keeps the request and not the result. After the confirmation, the app calculates the move again, so a result can never be out of date. The buttons are **Dissolve and Move** or **Dissolve and Remove**, and **Cancel**.
10. **Refused target**: during the drag, the panel offers no target in a locked sketch or a locked profile. Other refusals show their reason as a notice after the release.
11. **Steps**: the drag has the step name "Move". The command keeps the name "Remove from Profile".

## Limits

- The refusal of a third edge at one end point shows only after the release, because the check during the drag would need a calculation in each frame.
- A closed sketch does not open during the drag. The element becomes its front element.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/profile.rs` | Rule for a profile that loses elements, order in a profile |
| `crates/sketch/src/transfer.rs` (new) | Take elements out of a sketch and put them into a different one, with ids, points and constraints |
| `crates/doc/src/move_elements.rs` (new) | `Page::moved`: checks, sequence of the steps, projections, effects |
| `crates/doc/src/lib.rs` | `remove_from_profile` uses the same effects |
| `crates/ui-egui/src/layers.rs` | Drag of a selection and of rows in a profile, targets, highlight |
| `crates/ui-egui/src/lib.rs` | Message, notice, step name, active sketch, selection |
| `docs/architecture.md`, specifications 011, 019 and 022 | References |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Move of one element, a selection and a composed profile, also into a closed, an empty and a hidden sketch | FR-001 to FR-004, FR-009 |
| Common points and constraints: both move, one moves; the number in the notice | FR-005, FR-006 |
| Projections: follow, lost in the same sketch, lost because of a loop | FR-007 |
| Locked source, target, element and profile: no change | FR-003, FR-008 |
| Order in a profile: the area and the holes do not change | FR-011 |
| Into a profile from the same and from a different sketch, and each refusal | FR-012 |
| Out of a profile: edge, bore, ring, open profile, shared edge, two profiles in one selection | FR-013, FR-014 |
| The message: confirm, Cancel and Escape, for the drag and for the command | FR-015 |
| Undo gives the equal project after each case | FR-008, SC-003 |
| A temporary random test: after each move, the project is valid, the shapes on the page are the same, and Undo gives the old project | SC-002, SC-003 |

After the implementation, an independent review by a different model examines the moves. The merge needs the user test and the approval of the user.
