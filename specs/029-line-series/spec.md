# Feature Specification: Draw connected lines in a series

**Feature Branch**: `029-line-series`

**Created**: 2026-12-27

**Status**: Implemented. The user approved the merge on 2026-12-27.

**Input**: User description (2026-12-27):

> After the endpoint is selected, stay in the active line tool and use the last endpoint as a active starting point. The next click will select the next endpoint. goal is to create lines in succession without having to click on the last endpoint as start point all over again. A right click or pressing ESC will end the series of line drawings.

## Clarifications

### Session 2026-12-27

- Q: What does the first Escape or right-click do after some lines? → A: It ends the series. The tool stays active. A second Escape or right-click stops the tool.
- Q: What happens if a click closes the outline at the start point of the series? → A: The series ends. The tool stays active.

## Terms

This feature adds one term to the [glossary](../../docs/glossary.md):

- **Line series**: Connected lines that the Line tool draws one after the other. Each line starts at the end of the line before it.

## Present state

- Line stays active after each line, but it asks for a new first point (specification 005, FR-009).
- To continue an outline, the user must click the last end point again.
- Escape and a right-click stop the tool at each prompt.

## User Scenarios & Testing

### User Story 1 - Draw an outline with one click for each line (Priority: P1)

The user draws an outline from connected lines. After the first line, each click adds one more line.

**Why this priority**: This is the request of the user.

**Independent Test**: Start Line. Click four different positions. The sketch has three connected lines.

**Acceptance Scenarios**:

1. **Given** a completed line, **When** the user moves the pointer, **Then** the preview starts at the end point of this line.
2. **Given** a line series, **When** the user clicks a different position, **Then** the app adds one line. This line and the line before it use the same end point.
3. **Given** Snap points is off, **When** the series continues, **Then** the lines are also connected.
4. **Given** a line series, **When** the user looks at the canvas, **Then** the prompt asks for the next point and shows how to end the series.
5. **Given** a line series, **When** the user clicks the end point of a different element with Snap points on, **Then** the new line uses this end point and the series continues.

### User Story 2 - End the series (Priority: P1)

The user ends the series and can then start a new outline at a different position.

**Why this priority**: Without an end, the user cannot draw a second outline.

**Independent Test**: Draw two lines. Press Escape. Click two positions away from the first lines. The new line is not connected to the first lines.

**Acceptance Scenarios**:

1. **Given** a line series or a first point, **When** the user presses Escape or right-clicks the canvas, **Then** the preview goes away. All completed lines stay. Line stays active and asks for a first point.
2. **Given** Line asks for a first point, **When** the user presses Escape or right-clicks the canvas, **Then** Line stops.
3. **Given** a line series of two or more lines and Snap points on, **When** the user clicks the start point of the series, **Then** the last line closes the outline and the series ends. Line stays active and asks for a first point.
4. **Given** a line series, **When** the user drags with the right mouse button, **Then** the view moves and the series continues.

### User Story 3 - Correct the last line (Priority: P2)

The user sees an incorrect line and removes it without an end of the series.

**Why this priority**: One incorrect click must not stop the work on a long outline.

**Independent Test**: Draw three lines. Use Undo one time. Click a different position. The new line starts at the end of the second line.

**Acceptance Scenarios**:

1. **Given** a line series, **When** the user uses Undo, **Then** the last line goes away. The series continues from the start of this line.
2. **Given** Undo removed all lines of the series, **When** the user uses Undo again, **Then** the first point goes away (specification 022).

### Edge Cases

- **Click on the end of the last line**: The app adds no line and asks for a different point.
- **Click that repeats a line between two connected end points**: The app adds no line and gives the reason. The series continues from the same point.
- **Failure of a line**: The project does not change, the app gives the reason, and the series continues from the same point.
- **Move of the last end point by an edit**: The preview starts at the new position.
- **Deletion of the last line of the series**: The series continues as after Undo.
- **Redo**: The line comes back. The series ends, and Line asks for a first point.
- **Change of the tool, the active sketch, the page or the project**: Line stops as before. The completed lines stay.

## Requirements

### Functional Requirements

- **FR-001**: After each line, the Line tool MUST use the end point of this line as the first point of the next line.
- **FR-002**: Two adjacent lines of a series MUST be connected through one common end point. The setting Snap points MUST NOT change this rule.
- **FR-003**: Escape or a right-click on the canvas MUST end the series and MUST keep the tool active. If no point is set, the same input MUST stop the tool. A right-click MUST NOT open the context menu.
- **FR-004**: If a line connects to the start point of its series, the series MUST end and the tool MUST stay active.
- **FR-005**: Undo MUST remove only the last line, and the series MUST continue from the start of this line. Each line MUST stay one step.
- **FR-006**: If the app cannot add a line, the project MUST NOT change. The app MUST give the reason, and the series MUST keep its last point.
- **FR-007**: The prompt MUST show the next action and the effect of Escape for each state of the tool.

### Changes to earlier specifications

- Specification 005, FR-009 and the first assumption: the end of a line now starts the next line.
- Specification 005, FR-010: the first Escape removes the point or ends the series. The second Escape stops the tool.
- Specification 005, FR-013: a failed line no longer discards the first point.

## Success Criteria

- **SC-001**: An open outline of n connected lines needs n + 1 clicks.
- **SC-002**: After a drag of a corner of the outline, no gap is between the two adjacent lines.
- **SC-003**: The end of a series removes no completed line.

## Assumptions

- The lines of a series are independent elements. The app does not store the series in the project file.
- The command Polyline stays "coming later". It is for one element with many segments.
- With the setting for automatic profiles on, a closed outline gets a profile as before (specification 019, FR-041).

## Change from specification 037

[Specification 037](../037-constraint-list/spec.md) gives new lines numbered names in each sketch.
