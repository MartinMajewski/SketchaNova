# Feature Specification: Circle tool

**Feature Branch**: `030-circle-tool`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description (2026-12-27):

> Start implementing all sketching tools. […] After this, implement the Circle tool.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds no term.

## Present state

The ribbon shows Circle, but the command is a placeholder. A project can already contain circles. The user can select a circle, drag its centre and its circumference, and set its radius in the properties panel.

## User Scenarios & Testing

### User Story 1 - Draw a circle with two clicks (Priority: P1)

The user clicks the centre and then a position on the circumference.

**Why this priority**: This is the function of the tool.

**Independent Test**: Start Circle. Click (50, 50) mm and (60, 50) mm. The active sketch has one circle with a radius of 10 mm.

**Acceptance Scenarios**:

1. **Given** an editable active sketch, **When** the user starts Circle, **Then** the ribbon marks Circle and the canvas asks for the centre.
2. **Given** a centre, **When** the user moves the pointer, **Then** the canvas shows the preview of the circle with its diameter. The project does not change.
3. **Given** the preview, **When** the user clicks a different position, **Then** the app adds one circle through this position. Circle stays active and asks for the centre of the next circle.
4. **Given** a new circle, **When** the user saves and opens the project, **Then** the circle has the same centre and radius.

### User Story 2 - Use precise positions (Priority: P1)

The user puts the centre and the circumference on the grid or on existing geometry.

**Why this priority**: Precision is the purpose of the application.

**Independent Test**: Draw two circles with the same centre. Switch Snap points and Snap grid on and off.

**Acceptance Scenarios**:

1. **Given** Snap grid is on, **When** the user clicks, **Then** the position is the nearest grid intersection.
2. **Given** Snap points is on, **When** the user clicks within 6 screen points of the end point of a line or an arc, **Then** the position is this end point. A mark shows it before the click.
3. **Given** Snap points is on, **When** the user clicks near the centre of a circle, an arc or a polygon, **Then** the position is this centre. Circles with a common centre thus need no grid.
4. **Given** a new circle at the position of an existing point, **When** the user moves the existing element, **Then** the new circle stays at its position.

### User Story 3 - Cancel and correct (Priority: P1)

The user removes an incorrect centre or stops the tool without a change of the project.

**Why this priority**: The tool must obey the same rules as Line.

**Independent Test**: Click a centre and press Escape two times. The first Escape removes the centre. The second Escape stops the tool.

**Acceptance Scenarios**:

1. **Given** a centre, **When** the user presses Escape or right-clicks the canvas, **Then** the preview goes away and Circle asks for a centre.
2. **Given** no centre, **When** the user presses Escape or right-clicks the canvas, **Then** Circle stops.
3. **Given** a centre, **When** the user uses Undo, **Then** only the centre goes away. If there is no centre, Undo removes the last circle.
4. **Given** a locked or hidden active sketch, **When** the user starts Circle, **Then** the app reacts as for Line (specification 005, FR-003 and FR-004).

### Edge Cases

- **Second click on the centre**: The app adds no circle and asks for a different position.
- **Failure of a circle**: The project does not change, the app gives the reason, and the centre stays.
- **Pan or zoom with a centre**: The centre stays at its position in the sketch.
- **Change of the tool, the active sketch, the page or the project**: Circle stops. The preview goes away.
- **Pointer over a card or outside the canvas**: The preview does not show.

## Requirements

### Functional Requirements

- **FR-001**: Circle MUST add a circle to the active sketch from two clicks: the centre and a position on the circumference.
- **FR-002**: After the first click, the canvas MUST show a preview of the circle and its diameter in the unit of the project. A preview MUST NOT change the project.
- **FR-003**: Snap grid and Snap points MUST apply to both clicks. Snap points has priority.
- **FR-004**: For Circle, Snap points MUST also use the centres of the visible circles, arcs and polygons of the active sketch.
- **FR-005**: A new circle MUST have its own centre point. It MUST NOT share a point with a different element.
- **FR-006**: Escape or a right-click MUST first remove the centre and then stop the tool. A right-click MUST NOT open the context menu.
- **FR-007**: Each circle MUST be one step with the name "Circle". The tool MUST stay active after each circle.
- **FR-008**: A radius of zero MUST NOT make a circle. If the app cannot add a circle, the project MUST NOT change, and the app MUST give the reason.
- **FR-009**: The rules of Line for the start of the tool, for locked and hidden sketches and for a change of the target MUST also apply to Circle.
- **FR-010**: The prompt MUST show the next action and the effect of Escape for each state.

## Success Criteria

- **SC-001**: n circles need 2n clicks and one start of the tool.
- **SC-002**: With Snap grid on, the centre and the radius are exact in the project file.
- **SC-003**: After each cancellation, the project has no new point and no new element.

## Assumptions

- The user sets an exact radius in the properties panel. Input of numbers during the drawing is a separate feature for all draw tools.
- Other constructions, for example a circle through three points, are separate features.
- A new circle has the standard style and no fill. The setting for automatic profiles applies only to Line and Join (specification 019, FR-041).
- Line does not get the snap to centres with this feature.
