# Implementation Plan: Rectangle tool

**Branch**: `035-rectangle-tool` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-28, without a separate independent review.

## Summary

The common draw tool gets the kind Rectangle. `Geometry` gets one function that adds the lines, the constraints and the profile as one change. The solver of specification 033 does the rest. The project file does not change.

## Constitution Check

All principles pass. `sketch` (L1) and `ui-egui` (L5) change. There is no new dependency, colour, icon or setting.

## Design decisions

1. **New rectangle**: `Geometry::add_rectangle` gets the two clicked corners as `LineEnd`. It works on a copy and uses `add_line`, `add_constraint` and `create_profile`. On an error, it changes nothing, as `add_circle` does.
2. **Points**: the first line gets the clicked corner, new or shared. The next lines share the end of the line before them. The lines start at the first corner and go along X first.
3. **No solution is necessary**: the four corners already obey the constraints. The two corners that the user did not click are always new points, so the four constraints are independent. A check for a conflict or for a double rule is not necessary.
4. **Limit**: a width or a height of 0.001 mm (`SAME_MM`) or less is refused, because the profile would join the corners.
5. **Tool**: `DrawKind::Rectangle`. As for Circle, one element ends the series. `DrawTool::place` treats a second corner with the same X or the same Y as "a different point is necessary" and keeps the first corner. The setting for automatic profiles applies only to Line, as now.
6. **Snap**: the snap rules of Line, thus without centres.
7. **Preview**: the four edges with the look of the line preview, and two present dimension labels at the upper edge and at the right edge. They must not cover each other for a small rectangle. If one edge is shorter than its label on the screen, its label goes outside the rectangle.
8. **Tests that use Rectangle as a placeholder** use Arc.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/model.rs` | `add_rectangle` |
| `crates/ui-egui/src/draw_tool.rs` | Kind, second corner, prompts |
| `crates/ui-egui/src/{lib,canvas}.rs` | Placement, preview |
| `crates/ui-egui/src/catalogue.rs`, `specs/002-ribbon-structure/contracts/command-catalogue.md` | Rectangle becomes available (same commit) |
| `crates/ui-egui/src/ribbon.rs` | Placeholder tests |
| `docs/architecture.md`, `README.md` | References |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Each of the four directions of the second corner: exact corners, 4 points, 4 lines, 4 satisfied constraints, 1 profile, no fill | FR-001 to FR-003 |
| An error (full id range, a missing point, a zero size) changes nothing | FR-004, FR-007 |
| One step, one Undo, saved and opened project, active tool | FR-004, FR-008 |
| Preview with both labels, and no change of the project | FR-005 |
| First and second corner on an existing end, with the setting on and off, and on projected geometry | FR-006 |
| Second corner with an equal X or Y, Escape, right-click, Undo, locked and hidden sketch | FR-007, FR-008 |
| Drag of a corner, also of a rectangle that is connected to a line and to a second rectangle | SC-003 |
| Catalogue tests | FR-009 |

## Work

One phase with one worker, Codex Astra 6.3 with low effort. I examine the result. The feature is small and uses tested parts, so I propose no separate independent review.
