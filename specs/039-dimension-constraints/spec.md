# Feature Specification: Dimension constraints

See [specification 044](../044-polygon-tool/spec.md) for the polygon dimension and its value lock.

**Feature Branch**: `039-dimension-constraints`

**Created**: 2026-12-28

**Status**: Implemented. The user approved this specification and its terms on 2026-12-28, and the merge on 2026-12-29.

**Input**: User description (2026-12-28):

> Start with the dimension constraints now.

## Clarifications

### Session 2026-12-28

- Q: Which commands does this feature contain? → A: Distance, Radius / Diameter, Angle, and the command Dimension that selects the type from the geometry.
- Q: How does the user enter the value? → A: A field opens at the geometry with the present value selected. Enter confirms. Escape adds no dimension.
- Q: When does the canvas show dimensions? → A: Only for the selection, as for the other constraint symbols.
- Q: Who decides the position of a dimension? → A: The user places it with a click and can drag it later. The project file stores the position and gets a new format version.

## Terms

This feature adds these terms to the [glossary](../../docs/glossary.md). They need the approval of the user together with this specification.

| Term | Meaning |
|---|---|
| **Dimension** | A constraint with a value: Distance, Radius / Diameter or Angle. |
| **Automatic label** | The label with the size of the one selected element. It does not control the geometry. |

## Present state

A project can store Distance, Radius and Angle, but the solver ignores them. The constraint list shows "No effect yet". The four commands in the category Constrain are placeholders. The canvas shows an automatic label for one selected element.

## User Scenarios & Testing

### User Story 1 - Set an exact size (Priority: P1)

The user gives a line, a circle, an arc or the distance between two parts an exact value. The geometry changes to this value and keeps it.

**Why this priority**: Exact sizes that control the geometry are the purpose of the app.

**Independent Test**: Draw a line of approximately 47 mm. Start Distance, click the line, click beside it, type 50 and press Enter. The line is 50 mm long. Drag its end: the length stays 50 mm.

**Acceptance Scenarios**:

1. **Given** the tool Distance, **When** the user clicks a line and then an empty position, **Then** a field opens at this position with the present length selected.
2. **Given** the open field, **When** the user types 50 and presses Enter, **Then** the line is 50 mm long. Its start point and its direction stay, if the other constraints permit it.
3. **Given** the open field, **When** the user presses Enter without a change, **Then** the dimension gets the present exact value, and the geometry does not move.
4. **Given** the open field, **When** the user presses Escape, **Then** the project does not change, and the tool stays active.
5. **Given** two points, or a point and a line, **When** the user adds Distance, **Then** the second part moves to the typed distance and stays on its present side.
6. **Given** a circle, **When** the user adds Radius / Diameter with the value 8, **Then** its diameter is 8 mm and its centre stays. For an arc, the value is the radius.
7. **Given** a rectangle from the Rectangle tool, **When** the user sets the length of one side, **Then** the shape stays a rectangle with this width.

### User Story 2 - Set an angle (Priority: P1)

The user sets the angle between two lines.

**Independent Test**: Draw two lines with one common end. Add Angle with 30. The second line turns, and the angle is 30 degrees.

**Why this priority**: Without Angle, the user can control only right angles.

**Acceptance Scenarios**:

1. **Given** two lines that are not parallel, **When** the user clicks both and moves the pointer, **Then** the preview shows the angle in which the pointer is: the angle between the lines or its supplement.
2. **Given** the typed value 30, **When** the user presses Enter, **Then** the second line turns around the common point, or else around its start point. It keeps its length, if the other constraints permit it.

### User Story 3 - One command for all types (Priority: P2)

The user starts Dimension and clicks geometry. The app selects the type.

**Why this priority**: It is faster, but the three separate commands already give the full function.

**Independent Test**: Use only Dimension to add a length, a diameter, a distance from a hole to an edge, and an angle.

**Acceptance Scenarios**:

1. **Given** the tool Dimension, **When** the user clicks the geometry in the table of FR-004, **Then** the preview shows the applicable type.
2. **Given** one selected line, **When** the user starts Dimension, **Then** this line is the first choice.

### User Story 4 - Change, move and delete a dimension (Priority: P1)

The user changes the value of a dimension later.

**Why this priority**: A value that the user cannot change does not help to adapt a drawing.

**Independent Test**: Select a line with the dimension 50 mm. Double-click the dimension, type 60 and press Enter. The line is 60 mm long. Undo restores 50 mm.

**Acceptance Scenarios**:

1. **Given** a visible dimension, **When** the user double-clicks its text, **Then** the same field opens.
2. **Given** the constraint list, **When** the user changes the value of a dimension there, **Then** the geometry changes in the same way.
3. **Given** a visible dimension, **When** the user drags its text, **Then** only the dimension moves. This is one step.
4. **Given** geometry with a dimension, **When** the user moves the geometry, **Then** the dimension moves with it.
5. **Given** the constraint list, **When** the user deletes a dimension there, **Then** the present dialog asks first. The geometry does not move.

### User Story 5 - Refuse a value that cannot apply (Priority: P1)

The user types a value that contradicts the other constraints.

**Why this priority**: A dimension with an incorrect value causes incorrect parts.

**Independent Test**: Give two sides of a triangle lengths of 40 mm and 20 mm. The app refuses 10 mm for the third side.

**Acceptance Scenarios**:

1. **Given** a contradiction, **When** the user confirms a new dimension, **Then** the project does not change. The warning names the constraints that prevent it, and these blink (specification 033, FR-025).
2. **Given** an existing dimension, **When** its new value contradicts other constraints, **Then** the old value and the geometry stay, and the same warning shows.
3. **Given** the text "abc", 0 or a negative number, **When** the user presses Enter, **Then** the field stays open and gives the reason.

### Edge Cases

- **An earlier project contains dimensions**: The geometry does not change when it opens. A dimension that agrees with the geometry controls it from now on. A different one is "Not satisfied" and has no effect until the user confirms its value again.
- **An earlier project contains a value outside FR-005, for example Distance 0**: It stays in the file and shows "No effect yet".
- **A dimension without a stored position**: The app puts it at a fixed distance from its geometry. A drag stores the position.
- **Two parallel lines**: Dimension and Distance set the distance from the start point of the second line to the first line. If no other constraint keeps the lines parallel, the second line can turn.
- **Two lines on the same infinite line**: The distance is 0, so the app refuses the choice and gives the reason.
- **The line of a point-to-line distance is shorter than the position of the point**: The distance is to the infinite line.
- **A full circle of an arc, and an arc in a profile**: Radius applies as for each arc. The ends stay connected.
- **A polygon**: Only its centre is available, as in specification 033.
- **Projected or locked geometry**: It can be a part of a dimension, but it does not move. If both parts cannot move, the app refuses the dimension.
- **The user types a radius in the properties panel, and a dimension controls it**: The app refuses the value and names the dimension.
- **Copy, move to a different sketch, and Insert**: A dimension goes with its geometry if all its parts go. Its value and its position stay.
- **The selected display unit is not millimetres**: The field and the dimension use the display unit. The project stores millimetres.
- **The dimension is outside the visible area**: It does not move into the view.
- **The project changes while the field is open, for example with a change of the page**: The field closes and adds nothing.

## Requirements

### Functional Requirements

**Solver**

- **FR-001**: The solver MUST obey Distance (two points, or a point and a line), Radius (a circle or an arc) and Angle (two lines). All rules of specification 033 for drags, locks, limits and refusals MUST apply.
- **FR-002**: A Distance or a Radius is satisfied if its error is not more than 0.000001 mm. An Angle is satisfied if its error is not more than 0.000001 radians.
- **FR-003**: A pinned point MUST stay in position, also on the second part (specification 042). If the other constraints permit it, a new or changed value MUST move the geometry as follows:
  - Length of a line: the start point and the direction stay.
  - Distance between two parts: the first part stays. The second part moves along the shortest connection and stays on its side.
  - Radius: the centre stays. An arc keeps its sweep angle.
  - Angle: the first line stays. The second line turns around the common point, or else around its start point, and keeps its length.

**Commands**

- **FR-004**: The tools MUST accept this geometry:

  | Click | Dimension | Distance | Radius / Diameter | Angle |
  |---|---|---|---|---|
  | One line | Length | Length | — | — |
  | Two points | Distance | Distance | — | — |
  | A point and a line | Distance | Distance | — | — |
  | Two parallel lines | Distance | Distance | — | — |
  | Two lines that are not parallel | Angle | — | — | Angle |
  | One circle | Diameter | — | Diameter | — |
  | One arc | Radius | — | Radius | — |
  | A circle or an arc, and a different part of this table | Distance from its centre | Distance from its centre | — | — |

- **FR-005**: A length, a radius and a diameter MUST be more than 0. An angle MUST be more than 0 and less than 180 degrees. The field MUST accept a point or a comma as the decimal sign.
- **FR-006**: The sequence MUST be: choose the geometry, click the position, confirm the value. If one part is chosen and a second part is possible, a click on applicable geometry MUST choose it. All other clicks MUST set the position. A preview MUST show the dimension at the pointer with the present value.
- **FR-007**: If the selection is applicable and complete, the command MUST start with the position. If the selection is one applicable element, it MUST be the first choice.
- **FR-008**: The field MUST show the present value with all its text selected. Enter MUST confirm it. An unchanged text MUST keep the present value without a rounding error. A click outside the field MUST confirm a valid value and MUST discard an invalid one.
- **FR-009**: Escape and a right-click MUST go back one level. In the field or during the placement, they MUST remove the present choice and change nothing. The next one stops the tool.
- **FR-010**: After success, the tool MUST stay active and MUST select the elements of the dimension, so that it is visible.
- **FR-011**: The new dimension and the change of the geometry MUST be one step. Each later change of the value or the position MUST be one step.
- **FR-012**: If the size is fixed, the app MUST add a derived dimension (specification 042). If a typed value contradicts other constraints, the app MUST show the warning of specification 033 and refuse the value.

**Display**

- **FR-013**: The canvas MUST show a dimension in place of its constraint symbol, with the same visibility rules (specification 036). A dimension that causes a refusal MUST show and blink, also without a selection.
- **FR-014**: Distance MUST have extension lines, a dimension line with arrows and the value. A diameter MUST have the sign "Ø" and a radius the sign "R". Angle MUST have an arc with arrows and the value in degrees.
- **FR-015**: Text and arrows MUST keep their size at each zoom. Dimensions MUST use the constraint colour. A dimension that is not satisfied MUST use the warning colour.
- **FR-016**: The text MUST show 2 decimals for lengths and 1 decimal for angles. If this hides a part of the value, the tooltip MUST show the exact value.
- **FR-017**: If a visible dimension gives the same size as the automatic label, the automatic label MUST NOT show.
- **FR-018**: In the Select state, a click on the text MUST select the dimension (specification 042). A double-click MUST select a derived dimension or open the field of an acting dimension. A drag of the text MUST move the dimension. The drag MUST NOT change the geometry, the value or the angle that the dimension measures. If the sketch or an element of the dimension is locked, both MUST be refused with the lock reaction.
- **FR-019**: The constraint list MUST show the value of each dimension in a field that the user can change. The other parts of the row do not change.
- **FR-020**: The SVG export MUST NOT contain dimensions.

**Project file**

- **FR-021**: The project file MUST store the position of a dimension relative to its geometry. It gets the next format version. Projects of all earlier versions MUST open without a loss.

**Ribbon**

- **FR-022**: Dimension, Distance, Radius / Diameter and Angle MUST keep their locations in the category Constrain and MUST get the status "Implemented". Reference Dimension stays "Coming later".

### Changes to earlier specifications

- Specification 033: Distance, Radius and Angle now control the geometry.
- Specification 036, FR-007 to FR-009: a dimension replaces the symbol of its constraint.
- Specification 037, FR-002: the row of a dimension also has the field for the value.
- Specification 004: the format version changes, and a constraint can have a position.

### Key Entities

- **Dimension**: a constraint with a value, the parts that it connects, and an optional position relative to these parts.

## Success Criteria

- **SC-001**: In 10,000 random sketches with random dimensions and drags, each result is correct in the limits of FR-002, or the project is unchanged.
- **SC-002**: A test sketch has 100 connected lines and 100 constraints, and 50 of these are dimensions. Its geometry follows a drag at 60 pictures each second on the reference Mac.
- **SC-003**: From a selected line, the user sets an exact length with two clicks, the number and Enter.
- **SC-004**: All sample projects and all projects of earlier format versions open with equal geometry.
- **SC-005**: On a copy of Flange 01, the user can set the diameter of a hole and its distance to a different hole. After save and open, the values and the positions are equal.

## Assumptions

- A circle always shows its diameter, and an arc always shows its radius. The user cannot change this in this feature.
- These items are not part of this feature:
  - horizontal and vertical distances between two points
  - distances to the edge of a circle
  - formulas, names and parameters in the value field
  - Reference Dimension
  - the constraints Parallel, Tangent, Equal, Symmetric and Fix
  - number input during the drawing of new geometry
