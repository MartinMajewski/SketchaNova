# Feature Specification: Circle tool and connection to existing points

See [specification 044](../044-polygon-tool/spec.md) for the connection rules for the two clicks of the Polygon tool.

**Feature Branch**: `030-circle-tool`

**Created**: 2026-12-27

**Status**: Implemented. The user approved the merge on 2026-12-27.

**Changed by [specification 033](../033-constraint-solver/spec.md)**. The solver replaces the rule for coincident points in FR-014. If the solver finds a solution, the points can move.

**Input**: User description (2026-12-27):

> Start implementing all sketching tools. […] After this, implement the Circle tool.

> (Answer on 2026-12-27) We need a new properties entry for the active circle tool (applicable for all tools, also the line tool): A checkbox where the user can select if choosing an already existing point as starting point will apply the coincidence constraint on it automatically, or not.

## Clarifications

### Session 2026-12-27

- Q: Can Snap points use the centres of circles, arcs and polygons? → A: Yes, but only for Circle.
- Q: Does a new circle share its centre point with an existing point? → A: No. It has its own centre. The new checkbox specifies if a Coincident constraint connects the two points.

- Q: What does the checkbox create? → A: A line uses the common end point. A circle centre gets a Coincident constraint, and coincident points follow each other.
- Q: What is the first state of the checkbox? → A: On.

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
4. **Given** the setting of story 4 is off and a new circle is at the position of an existing point, **When** the user moves the existing element, **Then** the new circle stays at its position.

### User Story 3 - Cancel and correct (Priority: P1)

The user removes an incorrect centre or stops the tool without a change of the project.

**Why this priority**: The tool must obey the same rules as Line.

**Independent Test**: Click a centre and press Escape two times. The first Escape removes the centre. The second Escape stops the tool.

**Acceptance Scenarios**:

1. **Given** a centre, **When** the user presses Escape or right-clicks the canvas, **Then** the preview goes away and Circle asks for a centre.
2. **Given** no centre, **When** the user presses Escape or right-clicks the canvas, **Then** Circle stops.
3. **Given** a centre, **When** the user uses Undo, **Then** only the centre goes away. If there is no centre, Undo removes the last circle.
4. **Given** a locked or hidden active sketch, **When** the user starts Circle, **Then** the app reacts as for Line (specification 005, FR-003 and FR-004).

### User Story 4 - Select if a new shape connects to existing points (Priority: P1)

While a draw tool is active, the properties panel shows the checkbox **Connect to existing points**. The user decides if a click on an existing point only uses its position or also connects the new shape to it.

**Why this priority**: The user requested it for all draw tools.

**Independent Test**: Switch the checkbox on. Draw a circle with its centre on the end of a line. Drag the line end. The circle follows. Repeat the test with the checkbox off. The circle stays.

**Acceptance Scenarios**:

1. **Given** Line or Circle is active, **When** the user looks at the properties panel, **Then** it shows the name of the tool and the checkbox.
2. **Given** the checkbox is on, **When** the centre of a new circle is on an existing point, **Then** the app adds a Coincident constraint between the two points in the same step.
3. **Given** two points with a Coincident constraint, **When** the user moves one of them, **Then** the other point follows.
4. **Given** the checkbox is on, **When** the user clicks an end point with Line, **Then** the lines use one common end point, as before.
5. **Given** the checkbox is off, **When** the user clicks an existing point with Line or Circle, **Then** the new shape has its own point at the same position, without a constraint.
6. **Given** a line series, **When** the checkbox is off, **Then** the lines of the series are still connected to each other.

### Edge Cases

- **Second click of Circle on an existing point**: Only the position applies. A point on a circumference needs the constraint solver.
- **Existing point of a locked element or of a projection**: The constraint is possible. A drag of the new shape is then refused with the reason, because the other point cannot move.

- **Second click on the centre**: The app adds no circle and asks for a different position.
- **Failure of a circle**: The project does not change, the app gives the reason, and the centre stays.
- **Pan or zoom with a centre**: The centre stays at its position in the sketch.
- **Change of the tool, the active sketch, the page or the project**: Circle stops. The preview goes away. Undo and Redo are an exception: if they show a different page, the tool continues there without a point, as Line does (FR-009).
- **Pointer over a card or outside the canvas**: The preview does not show.

## Requirements

### Functional Requirements

- **FR-001**: Circle MUST add a circle to the active sketch from two clicks: the centre and a position on the circumference.
- **FR-002**: After the first click, the canvas MUST show a preview of the circle and its diameter in the unit of the project. A preview MUST NOT change the project.
- **FR-003**: Snap grid and Snap points MUST apply to both clicks. Snap points has priority.
- **FR-004**: For Circle, Snap points MUST also use the centres of the visible circles, arcs and polygons of the active sketch.
  [Specification 040](../040-arc-tool/spec.md), FR-011 and FR-012, extends this rule to the centre click of Arc.
  With connections on, the centre of either shape gets a Coincident constraint on a projected point.
- **FR-005**: A new circle MUST have its own centre point. It MUST NOT share a point with a different element. FR-012 specifies the connection.
- **FR-006**: Escape or a right-click MUST first remove the centre and then stop the tool. A right-click MUST NOT open the context menu.
- **FR-007**: Each circle MUST be one step with the name "Circle". The tool MUST stay active after each circle.
- **FR-008**: A radius of zero MUST NOT make a circle. If the app cannot add a circle, the project MUST NOT change, and the app MUST give the reason.
- **FR-009**: The rules of Line for the start of the tool, for locked and hidden sketches and for a change of the target MUST also apply to Circle.
- **FR-010**: The prompt MUST show the next action and the effect of Escape for each state.

- **FR-011**: While a draw tool is active, the properties panel MUST show the checkbox "Connect to existing points" and a short explanation. It MUST be one setting for all draw tools, and the app MUST keep it after a restart. It MUST be on by default.
- **FR-012**: With the setting on, a new end point of a line MUST use the existing end point (specification 019, FR-002). A new centre of a circle MUST get a Coincident constraint with the existing point.
- **FR-013**: With the setting off, a new shape MUST use only the position of an existing point.
- **FR-014**: If a point moves, all points with a Coincident constraint to it MUST move to the same position. If one of them cannot move, the app MUST refuse the move and give the reason.

### Changes to earlier specifications

- Specification 019, FR-002: the common end point now also needs the new setting.
- Specification 004: a Coincident constraint between two points now has an effect on the geometry. All other constraints wait for the constraint solver.

## Success Criteria

- **SC-001**: n circles need 2n clicks and one start of the tool.
- **SC-002**: With Snap grid on, the centre and the radius are exact in the project file.
- **SC-003**: After each cancellation, the project has no new point and no new element.

## Assumptions

- The user sets an exact radius in the properties panel. Input of numbers during the drawing is a separate feature for all draw tools.
- Other constructions, for example a circle through three points, are separate features.
- A new circle has the standard style and no fill. The setting for automatic profiles applies only to Line and Join (specification 019, FR-041).
- Line does not get the snap to centres with this feature.

## Change from specification 037

[Specification 037](../037-constraint-list/spec.md) gives new circles numbered names in each sketch.
