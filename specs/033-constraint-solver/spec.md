# Feature Specification: Constraint solver for four constraints

**Feature Branch**: `033-constraint-solver`

**Created**: 2026-12-28

**Status**: Implemented. The user approved the merge on 2026-12-28.

**Changed by [specification 039](../039-dimension-constraints/spec.md)**. Distance, Radius and Angle now control the geometry.

**Input**: User description (2026-12-28):

> stop rectangle and implement a constraint solver first. Start with horizontal, vertical, coincident and a 90 degrees solver

> check how SolidCraft handles these constraints. Maybe you can take code over without rewriting it.

## Clarifications

### Session 2026-12-28

- Q: Which references does Coincident solve? → A: Two points, and a point on a line, a circle or an arc.
- Q: What occurs if a new constraint contradicts the others? → A: The app refuses it and gives the reason. It also refuses a constraint that adds no new rule.
- Q: How does the ribbon show Horizontal and Vertical? → A: One command. The app selects the direction that is nearer to the present direction of the line.
- Q: Where can the user see and delete constraints? → A: Symbols on the canvas beside the selected elements and the element under the pointer. The properties panel lists the constraints, each with a delete button.

### User test, 2026-12-28

- The user asked for the meaning of "Not satisfied" and gave this rule: "When I place a constraint the satisfaction should be enforced. […] The second line should be forced into a 90 degree position relative to the first one. If it cannot be forced, because of another constraint holding it back, a warning that the currently applied constraint cannot be applied should show. The constraint holding the current one back should blink."
- A command thus never adds a constraint that is not satisfied. FR-018 and FR-025 give the warning and the blinking symbols.
- "Not satisfied" is possible only without a command: in an old project, or if the source of a projection moves and the geometry cannot follow.

"A 90 degrees solver" is the constraint Perpendicular between two lines.

## Terms

This feature adds these terms to the [glossary](../../docs/glossary.md). They need the approval of the user together with this specification.

| Term | Meaning |
|---|---|
| **Constraint** | A rule that the geometry must obey, for example Horizontal. |
| **Coincident** | The constraint that keeps a point on a different point, a line, a circle or an arc. |
| **Perpendicular** | The constraint that keeps two lines at an angle of 90 degrees. |
| **Constraint symbol** | The small symbol on the canvas that shows a constraint. |

## Present state

A project can store constraints, but the app has no command that adds them. Only the Circle tool makes a Coincident constraint, and only Coincident between two points has an effect. The commands Horizontal / Vertical, Coincident and Perpendicular are placeholders. The properties panel lists constraints as text. The user cannot delete them there.

## User Scenarios & Testing

### User Story 1 - The geometry obeys its constraints (Priority: P1)

The user drags a point. All constraints that were correct before the drag stay correct.

**Why this priority**: This is the function of a solver. All other stories need it.

**Independent Test**: Open a project with four connected lines and the constraints of a rectangle. Drag one corner. The shape stays a rectangle.

**Acceptance Scenarios**:

1. **Given** a rectangle from four connected lines with two Horizontal and two Vertical constraints, **When** the user drags a corner, **Then** the corner is at the pointer, the opposite corner stays, and all angles stay 90 degrees.
2. **Given** a horizontal line, **When** the user drags one end up, **Then** the line stays horizontal.
3. **Given** a point on a circle, **When** the user drags the point, **Then** it slides along the circle, as near to the pointer as possible. The circle does not change.
4. **Given** a line end on a different line, **When** the user drags this different line, **Then** the end stays on it.
5. **Given** a geometry without constraints, **When** the user drags it, **Then** the result is the same as before this feature.
6. **Given** a drag, **When** the user uses Undo, **Then** the full drag is one step.

### User Story 2 - Add a constraint (Priority: P1)

The user selects a command in the category Constrain and then the geometry, or first the geometry and then the command.

**Why this priority**: Without the commands, the user cannot use the solver.

**Independent Test**: Draw two lines at approximately 80 degrees. Use Perpendicular. The angle is 90 degrees.

**Acceptance Scenarios**:

1. **Given** one or more selected lines, **When** the user clicks Horizontal / Vertical, **Then** each line gets the nearer direction. This is one step.
2. **Given** two selected lines, **When** the user clicks Perpendicular, **Then** the second line turns until the angle is 90 degrees, if the other constraints permit it.
3. **Given** no applicable selection, **When** the user clicks a command, **Then** the command becomes the active tool. The prompt names the next click, and the canvas highlights only geometry that the command accepts.
4. **Given** the active tool Coincident, **When** the user clicks a point and then a point, a line, a circle or an arc, **Then** the first point moves onto the second geometry.
5. **Given** a completed constraint, **When** the tool is active, **Then** it selects the elements of the completed constraint and stays active for the next constraint.
6. **Given** one click of two, **When** the user presses Escape or right-clicks the canvas, **Then** the first choice goes away. The next Escape stops the tool.

### User Story 3 - Refuse a constraint that cannot apply (Priority: P1)

The user adds a constraint that contradicts the others or adds nothing.

**Why this priority**: A sketch with a contradiction has no correct geometry.

**Independent Test**: Add Horizontal to two lines. Then add Perpendicular between them. The app refuses it and names the two Horizontal constraints.

**Acceptance Scenarios**:

1. **Given** constraints that contradict the new one, **When** the user adds it, **Then** the project does not change. A warning says that the new constraint cannot apply and names the constraints that prevent it. The symbols of these constraints blink on the canvas.
2. **Given** three right angles in a closed outline of four lines, **When** the user adds the fourth, **Then** the app refuses it, because the others already give this rule.
3. **Given** geometry that is locked or projected, **When** the new constraint needs a movement of it, **Then** the other geometry moves. If it cannot, the app refuses the constraint with the reason.

### User Story 4 - See and delete constraints (Priority: P2)

The user finds out why a line does not move as expected and deletes the constraint.

**Why this priority**: The effect of a constraint must not be a surprise. Undo is a temporary alternative.

**Independent Test**: Select a line with two constraints. The canvas shows two symbols. Delete one in the properties panel. The line moves freely in this direction again.

**Acceptance Scenarios**:

1. **Given** a selected element with constraints, **When** the user looks at the canvas, **Then** a symbol for each constraint is beside the element.
2. **Given** no selection, **When** the pointer is over an element, **Then** no ordinary symbols appear. [Specification 036](../036-constraint-construction-indicators/spec.md) replaces the original pointer rule.
3. **Given** a selected element, **When** the user clicks the delete button of a constraint in the properties panel, **Then** the constraint goes away, and the geometry does not move. This is one step.
4. **Given** a constraint in the list, **When** the pointer is over its row, **Then** the canvas highlights the other geometry of this constraint.

### Edge Cases

- **A project from an earlier version contains constraints that its geometry does not obey**: The project opens without a change of the geometry. These constraints have no effect, and the properties panel shows them as "Not satisfied".
- **A project contains other constraint types, for example Symmetric**: They have no effect, as before. The properties panel shows "No effect yet".
- **The source of a projection moves**: The geometry with constraints to the projection follows. If it cannot follow, it stays, and the constraint is "Not satisfied". The app tries again with each later change of the source.
- **A line at 45 degrees**: Horizontal / Vertical uses Horizontal.
- **A solution would give a line without length, or a circle without a radius**: The app refuses the change.
- **A drag to a position that the constraints do not permit**: The point goes as near to the pointer as the constraints permit. The drag does not stop with an error.
- **A point beyond the end of a line, or outside the angle of an arc**: Coincident keeps the point on the infinite line or the full circle. The point can thus be beyond the visible part.
- **A polygon**: Its centre is a point for Coincident. Its corners and edges do not accept constraints, because they are not points and lines of the sketch.
- **A selection from two sketches**: The command is not available. A constraint connects only geometry of one sketch.

## Requirements

### Functional Requirements

**Solver**

- **FR-001**: The solver MUST obey Horizontal and Vertical (one line, or two points), Coincident (two points, or a point and a line, a circle or an arc) and Perpendicular (two lines).
- **FR-002**: Each change of geometry MUST keep each constraint of FR-001 that was satisfied before the change. This applies to drags, typed values, Join, new projection positions and new constraints.
- **FR-003**: A constraint is satisfied if its error is not more than 0.000001 mm. For Perpendicular, the cosine of the angle between the lines MUST NOT be more than 0.000001.
- **FR-004**: The solver MUST move only geometry that is connected to the change through constraints or common points. It MUST prefer the smallest movement.
- **FR-005**: A radius MUST change only if the user changes it, or if the constraints permit no other solution.
- **FR-006**: Locked and projected geometry MUST NOT move.
- **FR-007**: During a drag, the point MUST follow the pointer as near as the constraints permit. If only locked or projected geometry prevents the movement, the present lock reaction MUST apply.
- **FR-008**: A typed value MUST be exact after the change. If the constraints do not permit it, the app MUST refuse the value and give the reason.
- **FR-009**: Geometry without satisfied constraints of FR-001 MUST move as before this feature. An arc in connected geometry with constraints MUST keep its ends on its circle. Its sweep angle MAY change if no solution with the present angle exists.
- **FR-010**: If the solver finds no solution, the project MUST NOT change.
- **FR-011**: The same project and the same input MUST always give the same result.

**Commands**

- **FR-012**: Horizontal / Vertical, Coincident and Perpendicular MUST be available in the category Constrain, at their present location.
- **FR-013**: If the selection is applicable, a click on the command MUST add the constraint immediately and MUST NOT start a tool. If not, the command MUST become the active tool. If the command accepts the one selected element as a part, this element MUST be the first choice of the tool (added after the user found [this defect](../../docs/defects/constraint-first-element.md)).
- **FR-014**: Horizontal / Vertical as a tool MUST accept a click on a line, or clicks on two points.
- **FR-015**: For a new constraint between two parts, the first part of Coincident and the second part of Perpendicular MUST move, if the constraints permit it. For Horizontal / Vertical, the start point of the line MUST stay, if the constraints permit it. For Perpendicular, the second line MUST keep its length and MUST turn around the point that it has in common with the first line, or else around its start point, if the constraints permit it.
- **FR-016**: The tools MUST obey the common rules: they stay active, Escape and a right-click go back one level, and a prompt shows the next action. After success, the tool MUST select the elements of the constraint so that their symbols stay visible. A partial choice or a refusal MUST keep the selection.
- **FR-017**: Each new or deleted constraint MUST be one step with the name of the command. All lines of one selection are one step.
- **FR-018**: The app MUST refuse a constraint that contradicts the others and MUST name the constraints of the conflict. It MUST also refuse a constraint that adds no new rule. If one line of a selection fails, no line gets the constraint. The text MUST separate the new constraint from the constraints that prevent it. If locked or projected geometry prevents it, the text MUST say this and name the elements. For a projection, the text MUST explain that a constraint can apply only if the projected geometry stays in position.
- **FR-019**: The tools MUST react to locked, hidden and missing active sketches as the draw tools do (specification 030, FR-009).

**Display**

- **FR-020**: [Specification 036](../036-constraint-construction-indicators/spec.md) replaces the original selection and pointer rules. The canvas MUST show one symbol per eligible constraint. Symbols MUST NOT cover each other or a control point of the element, and they MUST keep their size at each zoom.
- **FR-021**: The symbols MUST use the present icons of the commands and the constraint colour. A constraint that is not satisfied MUST have the warning colour and a tooltip with the reason.
- **FR-022**: The SVG export MUST NOT contain constraint symbols.
- **FR-023**: The properties panel MUST list each constraint with its name, its other parts, its state and a delete button. If the element or the sketch is locked, the button MUST be disabled with the reason.
- **FR-025** (added after the user test): If other constraints prevent a new constraint, a warning MUST show on the canvas. The symbols of these constraints MUST blink for 1.5 seconds, as a lock does (specification 028). They MUST show also if their elements are not selected. The warning and the symbols MUST stay until the next click, command, Escape or change of the project. If a locked element prevents the constraint, its lock in the layer tree MUST blink.
- **FR-024**: The text "Solver status: not implemented (mock)" MUST go away.

### Changes to earlier specifications

- Specification 004: constraints of FR-001 now control the geometry. A command does not add a constraint that conflicts.
- Specification 012: a drag now obeys the constraints of FR-001.
- Specification 019, FR-009: the fixed sweep angle has the exception of FR-009 of this specification.
- Specification 030, FR-014: the solver replaces the simple rule for coincident points. A move is no longer refused if the solver finds a solution.

### Key Entities

- **Constraint**: its type and the points or elements that it connects. The project file already contains it. The file format does not change.

## Success Criteria

- **SC-001**: A rectangle from four lines with four constraints keeps its right angles in 10,000 random drags, with an error in the limits of FR-003.
- **SC-002**: In a sketch with 100 connected lines and 100 constraints, the geometry follows a drag without a visible delay (60 pictures each second on the reference Mac).
- **SC-003**: All existing projects open with an equal picture.
- **SC-004**: In 10,000 random sketches with random new constraints, each result is correct in the limits of FR-003, or the project is unchanged.
- **SC-005**: A user adds each of the three commands to a selection with one click.

## Assumptions

- The core of the solver comes from SolidCraft (MIT or Apache-2.0), where the license and the clean-room rule permit it. [Origin record](research.md) contains the finding.
- These items are not part of this feature:
  - Parallel, Symmetric, Fix and all dimensions
  - automatic constraints during the drawing
  - the display of the remaining degrees of freedom
  - Remove Constraints and Constraint Status in the ribbon
- The Rectangle tool is the next feature. It will use Horizontal and Vertical.

## Change from specification 037

[Specification 037](../037-constraint-list/spec.md) replaces FR-023. The constraint list has symbols and buttons for related elements. A warning asks for confirmation before deletion.

## Change from specification 042

Pin holds a point in position. The solver ignores derived dimensions. See [specification 042](../042-pin-constraint/spec.md).

## Change from specification 045

[Specification 045](../045-equal-tangent/spec.md) adds Equal and Tangent to the solver and to the constraint tools.
The state "No effect yet" no longer applies to these two constraints.
