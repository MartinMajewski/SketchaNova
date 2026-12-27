# Implementation Plan: Draw connected lines in a series

**Branch**: `029-line-series` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27.

## Summary

`LineTool` keeps the lines of its series. The last line gives the start of the next line. The project file and the geometry functions do not change.

## Constitution Check

All principles pass. Only `ui-egui` (L5) changes. There is no new dependency, no new colour and no change of the project file.

## Design decisions

1. **State**: `LineTool` has the first point and the ids of the lines in the series. It does not keep a copy of their end points.
2. **Next start**: in each frame, `refresh` reads the end point of the last line from the sketch. A move, a Join or a Separate of this point thus needs no special code.
3. **Undo and deletion**: `refresh` first removes the ids of lines that do not exist any more. The line before them then gives the start. If no line is left, the first point gives the start. One function thus obeys FR-005 for Undo and for Delete.
4. **Common end point**: the next line gets the id of the end point, not its position. The setting Snap points has no effect on this id (FR-002).
5. **Failure**: `LineTool` adds a line to the series only after `Geometry::add_line` gives a result without an error (FR-006).
6. **Closed outline**: if the end point of the new line is the start point of the first line in the series, the series ends (FR-004). The comparison uses ids, so two points at the same position without a connection do not close the outline.
7. **Escape and right-click**: the application first ends the series or removes the first point. If the tool has no point, the application stops the tool (FR-003). The canvas code for the input does not change.
8. **Edit menu**: "Undo Point" shows only for a first point without a line. In a series, the menu shows "Undo Line".
9. **Redo**: Redo ends the series, because the restored line is not a part of the present series.

## Prompts

| State | Text |
|---|---|
| No point | Click the first point. Press Escape to stop Line. |
| First point | Click the second point. Press Escape to remove the first point. |
| Series | Click the next point. Press Escape or right-click to end the series. |
| Same position in the last two states | Click a different point. The part about Escape stays the same. |

## Project Structure

| File | Change |
|---|---|
| `crates/ui-egui/src/line_tool.rs` | State, `refresh`, prompts and unit tests |
| `crates/ui-egui/src/lib.rs` | Placement, Escape, Undo and tests |
| `crates/ui-egui/src/catalogue.rs`, `specs/002-ribbon-structure/contracts/command-catalogue.md` | Only if the description of Line changes |
| `docs/glossary.md`, `crates/ui-egui/src/glossary.rs` | The term "Line series" |
| `specs/005-line-tool/spec.md`, `docs/architecture.md` | A reference to this specification |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Four clicks give three lines, and adjacent lines have one common end point, with Snap points on and off | FR-001, FR-002 |
| Escape and a right-click end the series and then stop the tool. The lines stay | FR-003 |
| A click on the start point closes the outline and ends the series. An open outline does not end | FR-004 |
| Undo steps back through the series to the first point and then to no point. Delete of the last line does the same | FR-005 |
| A repeated line and a full id range keep the project and the last point | FR-006 |
| Each state has its prompt | FR-007 |
