# Feature Specification: Line tool

**Feature Branch**: `005-line-tool`

**Created**: 2026-12-14

**Status**: Implemented on 2026-12-14

**Changed by [specification 019](../019-sketch-profiles/spec.md)**, FR-002 and FR-003: with Snap points on, a click near an end point uses this end point again. It has priority over Snap grid. This changes FR-006, FR-009 and the assumptions about Snap points and geometry snap.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed after the user test on 2026-12-22**: Line stays active after each line. It stops if the user presses Escape, clicks the right mouse button, starts another tool or clicks the active draw tool again. This changes story 1, FR-009, FR-011, FR-013 and the first assumption.

**Changed by [specification 029](../029-line-series/spec.md)**: the end of a line starts the next line. The first Escape or right-click ends the series, and the second one stops the tool. This changes story 1, story 3, FR-009, FR-010, FR-013 and the first assumption.

**Input**: "a Line tool that creates geometry in the active sketch and uses the existing grid snap"

## User Scenarios & Testing

### User Story 1 - Place a line in the active sketch (Priority: P1)

The user wants to draw a straight line between two positions on the canvas. The user must see the result before the second click.

**Why this priority** — The user needs a line that remains part of the correct sketch after a save.

**Independent Test** — Open a saved project with two visible layers. Activate the second layer. Switch off Snap grid. Draw a line and reopen the project after a save.

**Acceptance Scenarios**

1. **Given** an editable layer, **when** the user starts Line, **then** the ribbon marks Line. The canvas asks for the first point and shows how to cancel.
2. **Given** an active Line tool, **when** the user clicks the canvas once, **then** the first point stays fixed. The prompt asks for the second point. The preview follows the cursor. The first click makes no project change.
3. **Given** the preview, **when** the user clicks a different position, **then** one line replaces the preview. The project tab shows a change. Line stays active and asks for the first point of the next line.
4. **Given** the saved line, **when** the user reopens the project and activates the second layer, **then** the user can select the line. Both points retain their positions. The first layer has no new geometry.

### User Story 2 - Place both points on the grid (Priority: P1)

The user needs precise positions without the need to place the pointer exactly on a grid intersection.

**Why this priority** — The cursor position must predict the position of each point.

**Independent Test** — Set the grid interval to 5 mm. Repeat the same two clicks with Snap grid on and off.

**Acceptance Scenarios**

1. **Given** Snap grid on, **when** the user clicks at (−6, 4) mm, **then** the first point is at (−5, 5) mm. The user clicks at (9, 11) mm. The second point is at (10, 10) mm.
2. **Given** Snap grid off, **when** the user repeats these clicks, **then** both points retain the exact click positions.
3. **Given** the first point at (−5, 5) mm, **when** the user switches Snap grid off, **then** the first point stays fixed. The preview ends at the free cursor position.
4. **Given** two clicks that snap to the same position, **when** the user makes the second click, **then** the tool requests a different second point. A subsequent click at a different grid intersection completes one line.

### User Story 3 - Cancel a line and protect the target sketch (Priority: P1)

The user needs to abandon a line without accidental changes to any sketch.

**Why this priority** — A partial line must never enter a different sketch or leave an extra point.

**Independent Test** — Start Line on a saved project. Cancel before and after the first click. Repeat the test with a change of layer.

**Acceptance Scenarios**

1. **Given** either point prompt, **when** the user presses Escape or clicks the right mouse button on the canvas, **then** Line stops. The preview disappears. The project retains its previous save status.
2. **Given** a preview, **when** the user starts another tool, **then** only the new tool stays active. No sketch gains a point or a line.
3. **Given** a preview, **when** the user changes the active layer, page or project, **then** Line stops. The next click cannot complete the previous line.
4. **Given** a lock on the active layer or a parent group, **when** the user finds Line, **then** the command is unavailable. The tooltip reads "The active layer is locked."
5. **Given** a hidden, unlocked layer, **when** the user chooses Line, **then** the application offers to show the layer. If the user accepts, the layer becomes visible and Line requests the first point. If the user cancels, the layer stays hidden and Line stays inactive.
6. **Given** a preview, **when** the user pans or zooms, **then** the first point stays fixed in the sketch. A click to dismiss a menu leaves the preview active.
7. **Given** a target that no longer permits edits, **when** the user attempts placement, **then** the application explains the refusal. No partial line remains.

### Edge Cases

- At a half interval, the cursor and the point use the grid coordinate farther from zero on that axis.
- If the user hides the grid, Snap grid still uses the selected interval.
- If the user changes the grid interval after the first click, only the second point uses the new interval.
- If the pointer leaves the canvas, the preview disappears. When the pointer returns, the preview resumes from the first point.
- If a parent group hides the layer, the offer to show the layer includes each hidden parent group.
- If the layer becomes hidden or locked during placement, Line stops. The layer change stays in effect.

## Requirements

### Functional Requirements

- **FR-001** — The application must keep Line at Sketching → Sketch → Draw. The ribbon and command search must start the same tool. The ribbon must mark only the active tool.
- **FR-002** — Line must target only the active layer's sketch on the current page of the active project. A prior selection must supply neither point.
- **FR-003** — A lock on the layer or any parent group must disable Line in the ribbon and command search. Both must show the reason from story 3. A lock takes priority over hidden status.
- **FR-004** — For a hidden target, the application must offer Show and Cancel before Line starts. Only Show may change visibility. If the target is unavailable or deactivated, the application must refuse placement and give the reason.
- **FR-005** — Line must prompt for each point and show the Escape action. Each primary click on the canvas must supply one position. A click over geometry must supply a position without a selection change.
- **FR-006** — With Snap grid on, Line must use the nearest grid intersection for each click. With Snap grid off, Line must use the pointer position. The cursor marker, page strip coordinates and preview must agree at the current display precision.
- **FR-007** — After the first click, Line must show a temporary segment from the first point to the cursor marker on the canvas. Pan and zoom must preserve the first point in the sketch. No preview may change the project or appear in a saved file.
- **FR-008** — If both positions coincide, Line must retain the first point and request a different second point. The project must stay unchanged.
- **FR-009** — On a valid second click, Line must add one visible, unlocked line with two new end points as one project change. Line must then stay active and request the first point of the next line. A click on the active draw tool in the ribbon must stop it. The user must be able to select, save and reopen the line like any other line.
- **FR-010** — Escape or a right-click on the canvas must cancel Line at either prompt. The right-click must leave the context menu closed. A right drag must still pan the view.
- **FR-011** — A change of tool or target must cancel Line. If the target loses edit access or visibility, Line must also cancel. Cancellation must remove the preview and discard both positions without a sketch change.
- **FR-012** — A pan, a zoom or a click on a control must never place a point. A click that dismisses a menu or window must never place a point.
- **FR-013** — If the application cannot add the line, it must give the reason and discard both positions. Line stays active. The project must retain its state from before the failed operation.

### Key Entities

- **Active sketch** — The sketch of the active layer. Each layer has its own sketch.
- **Line** — A finite straight segment between two distinct end points in one sketch.
- **Preview** — A temporary indication of the line that the next valid click will create.

## Success Criteria

### Measurable Outcomes

- **SC-001** — After activation, two valid canvas clicks create exactly one selectable line in the active sketch. All other sketches retain their geometry.
- **SC-002** — At two different zoom levels, all four end points in story 2, scenarios 1 and 2, match the specified positions.
- **SC-003** — In all cancellation and refusal scenarios, the number of new lines and new points is zero.
- **SC-004** — After a save and reopen, the line retains both end points and its original layer, page and project.
- **SC-005** — At each prompt, a user can identify the next point and the key to cancel from the canvas alone.

## Assumptions

- One activation can create more than one line. Each line needs two clicks. The end of a line does not start the next line automatically.
- The grid controls and cursor follow [specification 001](../001-ui-click-dummy/spec.md), FR-006. Snap points has no effect on Line.
- The lock rule in [specification 004](../004-datamodel-and-file-operations/spec.md), FR-069, supersedes the earlier offer to unlock a layer in [specification 002](../002-ribbon-structure/spec.md). The offer to show a hidden layer still applies.
- Line needs only one target sketch. The layer tree restrictions for Project and Insert from Sketch in specification 004, FR-070, remain specific to those tools.
- An explicit visibility change is separate from line placement. Cancellation leaves that change intact.
- Other layers serve as visual references. Projected geometry stays read-only. Line creates no links to geometry, even at identical coordinates.
- This feature excludes connected line sequences, geometry snap, automatic constraints and numeric entry.
