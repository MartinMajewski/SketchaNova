# Feature Specification: Rectangle tool

**Feature Branch**: `035-rectangle-tool`

**Created**: 2026-12-28

**Status**: Implemented. The user approved the merge on 2026-12-28.

**Input**: User description (2026-12-28): "Start Rectangle", stopped for the constraint solver (specification 033), and continued after it.

## Clarifications

### Session 2026-12-28

- Q: What does the tool create? → A: Four connected lines with Horizontal and Vertical constraints.
- Q: Does it also create a composed profile? → A: Always. The setting "Create a profile when an outline closes" does not apply.
- Q: Which ways to draw? → A: Two opposite corners.

## Terms

This feature adds no term to the [glossary](../../docs/glossary.md). "Rectangle" is the name of the tool. Its result is a composed profile.

## Present state

The ribbon shows Rectangle, but the command is a placeholder. The user can draw four lines and add the constraints. The solver then keeps the right angles.

## User Scenarios & Testing

### User Story 1 - Draw a rectangle with two clicks (Priority: P1)

The user clicks one corner and then the opposite corner.

**Why this priority**: This is the function of the tool.

**Independent Test**: Start Rectangle. Click (10, 10) mm and (50, 30) mm. The active sketch has one composed profile with four lines, 40 mm wide and 20 mm high.

**Acceptance Scenarios**:

1. **Given** an editable active sketch, **When** the user starts Rectangle, **Then** the ribbon marks it, and the prompt asks for the first corner.
2. **Given** the first corner, **When** the user moves the pointer, **Then** the canvas shows the rectangle with its width and its height in the unit of the project. The project does not change.
3. **Given** the preview, **When** the user clicks the opposite corner, **Then** the app adds the rectangle. Rectangle stays active and asks for the next first corner.
4. **Given** a new rectangle, **When** the user looks at the layer tree, **Then** it shows one row "Rectangle" with four lines below it.

### User Story 2 - Change a rectangle (Priority: P1)

The user changes the size and the look of the rectangle.

**Why this priority**: The rectangle must stay a rectangle.

**Independent Test**: Draw a rectangle and drag one corner. The opposite corner stays, and all angles stay 90 degrees.

**Acceptance Scenarios**:

1. **Given** a rectangle, **When** the user drags a corner, **Then** the two adjacent corners follow, and the opposite corner stays.
2. **Given** a rectangle, **When** the user selects a fill in the properties panel, **Then** the rectangle shows it. A new rectangle has no fill.
3. **Given** a rectangle, **When** the user deletes one constraint, **Then** the related edge can turn.
4. **Given** a rectangle, **When** the user dissolves its profile, **Then** the four lines and their constraints stay.

### User Story 3 - Precise positions and connections (Priority: P1)

The user puts the corners on the grid or on existing geometry.

**Why this priority**: Precision is the purpose of the application.

**Independent Test**: Draw a line. Start a rectangle on its end. Drag this end. The rectangle follows and stays a rectangle.

**Acceptance Scenarios**:

1. **Given** Snap grid or Snap points is on, **When** the user clicks a corner, **Then** the rules of Line apply to both corners.
2. **Given** "Connect to existing points" is on, **When** a clicked corner is on an existing end point, **Then** the rectangle uses this end point.
3. **Given** the setting is off, **When** the user clicks an existing point, **Then** the rectangle has its own point at this position.

### User Story 4 - Cancel and correct (Priority: P1)

The user removes a corner, stops the tool or removes the rectangle.

**Why this priority**: The tool must obey the common rules.

**Independent Test**: Click a corner and press Escape two times. The project does not change.

**Acceptance Scenarios**:

1. **Given** a first corner, **When** the user presses Escape or right-clicks the canvas, **Then** the corner goes away. The next Escape stops the tool.
2. **Given** a completed rectangle, **When** the user uses Undo, **Then** the full rectangle goes away in one step.
3. **Given** a first corner, **When** the user uses Undo, **Then** only the corner goes away.

### Edge Cases

- **The second corner has the same X or the same Y as the first corner**: The app adds nothing. The first corner stays, and the prompt asks for a different position.
- **The two clicked corners are ends of existing geometry**: The rectangle uses both points. Existing elements do not change.
- **A clicked corner is an end of projected geometry**: Only the position applies, as for Line.
- **A corner that the user did not click is on an existing point**: The rectangle gets its own point. Join can connect them.
- **A failure of one part**: The app adds nothing and gives the reason.
- **A locked, hidden or missing active sketch, and a change of the tool, the sketch, the page or the project**: The rules of Circle apply (specification 030, FR-009).

## Requirements

### Functional Requirements

- **FR-001**: Rectangle MUST add four lines with four common end points from two clicks on opposite corners. The sides MUST be parallel to the axes.
- **FR-002**: The two sides that are parallel to X MUST each have a Horizontal constraint, and the other two sides MUST each have a Vertical constraint.
- **FR-003**: The four lines MUST be one composed profile with the name "Rectangle" and no fill. This MUST NOT depend on the setting for automatic profiles.
- **FR-004**: The full rectangle MUST be one step with the name "Rectangle". If a part fails, the project MUST NOT change, and the app MUST give the reason.
- **FR-005**: After the first click, the canvas MUST show a preview with the width and the height. A preview MUST NOT change the project.
- **FR-006**: The snap rules of Line (specification 019, FR-002) and the setting "Connect to existing points" (specification 030, FR-011 to FR-013) MUST apply to both clicked corners.
- **FR-007**: A width or a height of 0.001 mm or less MUST NOT make a rectangle, because Join uses this distance for "the same position".
- **FR-008**: The tool MUST stay active after each rectangle. Escape, a right-click, Undo, the prompts and the rules for the target MUST be the same as for Circle.
- **FR-009**: Rectangle MUST be available in the category Draw, at its present location.

## Success Criteria

- **SC-001**: n rectangles need 2n clicks and one start of the tool.
- **SC-002**: With Snap grid on, all corners are exact in the project file.
- **SC-003**: After a drag of a corner, the rectangle has no gap, and all angles are 90 degrees.
- **SC-004**: After each cancellation, the project has no new point, element or constraint.

## Assumptions

- The project file format does not change.
- The width and the height do not have dimensions that control them. The constraint Distance is a later feature.
- A rectangle from the centre, a rotated rectangle, a square and rounded corners are separate features.

## Change from specification 037

[Specification 037](../037-constraint-list/spec.md) gives new rectangles and their sides numbered names in each sketch.
