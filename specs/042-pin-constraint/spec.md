# Feature Specification: Pin constraint and reference dimensions

**Feature Branch**: `042-pin-constraint`

**Created**: 2026-12-30

**Status**: Draft. The user must approve this specification and its terms.

**Input**: User description (2026-12-30):

> Build a "Pin" constraint, that pins an element's vertex/point to its canvas location. Rotation around that point should still be possible, but movement is not. If a point is pinned and another becomes coincident to this pinned point, both behave like pinned points. Dimension constraints use a pinned point as reference/anker point.
>
> Important: Constraints behave in a first-come-first-serve manner. If two points are pinned before a measurement/dimension constraint is acted on those point, the dimension constraint cannot be applied as an acting constraint. It becomes a derived measurement label (value in parenthesis) that only displays the distance between those two points. same goes for angular dimensions.

## Clarifications

### Session 2026-12-30

- Q: When does a new dimension become a derived label? → A: Always when earlier constraints already fix its size. This includes pins, projected geometry and, for example, the second width of a rectangle.
- Q: A pin goes away, and the size of a derived label is free again. What occurs with the label? → A: It becomes an acting dimension with its present value.

## Terms

This feature adds these terms to the [glossary](../../docs/glossary.md). They need the approval of the user together with this specification.

| Term | Meaning | Note |
|---|---|---|
| **Pin** | The constraint that keeps a point at its position on the canvas. | Earlier name: Fix. |
| **Reference dimension** | A dimension that only shows a size, because other constraints already fix it. Its value is in parentheses. | Other names: derived dimension, derived label. |

The ribbon already uses the name "Reference Dimension" for this type of dimension. Thus this specification uses it for the "derived measurement label" of the user.

## Present state

The ribbon shows the command Fix as a placeholder. A project can store this constraint, but it has no effect. The only method to hold a point is the lock of an element, which holds all its points. The app refuses a dimension that adds no new rule, so the user cannot show the size of fixed geometry.

## User Scenarios & Testing

### User Story 1 - Pin a point (Priority: P1)

The user pins a point. The point stays at its position, and the geometry can turn around it.

**Why this priority**: A pin gives the drawing a fixed position. The other stories need it.

**Independent Test**: Draw a line. Start Pin and click its start point. Drag the end point: the line turns and the start point stays. Try to drag the start point: it does not move.

**Acceptance Scenarios**:

1. **Given** the tool Pin, **When** the user clicks an end of a line, **Then** this point gets a pin and no geometry moves.
2. **Given** a line with one pinned end and a length dimension, **When** the user drags the other end, **Then** the line turns around the pinned end and keeps its length.
3. **Given** a pinned point, **When** the user tries to drag it, **Then** it does not move, and the present lock reaction for a control point shows.
4. **Given** a circle with a pinned centre, **When** the user drags its circumference, **Then** the radius changes and the centre stays.
5. **Given** two connected lines with a common point, **When** the user pins this point, **Then** both lines can turn around it.
6. **Given** a pinned point, **When** the user deletes the pin in the constraint list, **Then** the point can move again.

### User Story 2 - Coincident with a pinned point (Priority: P1)

The user makes a point coincident with a pinned point. Both points then behave as pinned points.

**Why this priority**: The user requested this rule. Without it, a pin does not hold the connected geometry.

**Independent Test**: Pin the end of line A. Add Coincident between this point and an end of line B. Line B moves to line A. Now neither point can move, and each line can turn.

**Acceptance Scenarios**:

1. **Given** a pinned point and a free point, **When** the user adds Coincident in either click sequence, **Then** the free point moves to the pinned point.
2. **Given** these coincident points, **When** the user tries to drag one of them, **Then** neither point moves.
3. **Given** a chain of coincident points with one pin, **When** the user tries to drag a point of the chain, **Then** no point of the chain moves.
4. **Given** two points that are pinned at different positions, **When** the user adds Coincident, **Then** the app refuses it and names the two pins.
5. **Given** these coincident points, **When** the user deletes the Coincident constraint, **Then** only the point with its own pin stays pinned.

### User Story 3 - A dimension uses the pinned point as its anchor (Priority: P1)

The user adds a dimension to geometry with one pinned point. The pinned point stays, and the other part moves.

**Why this priority**: The user must know which part moves before a value changes.

**Independent Test**: Draw a line of approximately 47 mm and pin its end point. Add Distance with 50. The end point stays, and the start point moves.

**Acceptance Scenarios**:

1. **Given** two points of which the second is pinned, **When** the user adds Distance with a new value, **Then** the first point moves along the connection and the pinned point stays.
2. **Given** two lines with a common pinned point, **When** the user adds Angle with a new value, **Then** a line turns around the pinned point.
3. **Given** an acting dimension with one pinned part, **When** the user changes its value later, **Then** the same rule applies.

### User Story 4 - See the size of fixed geometry (Priority: P1)

The user adds a dimension to geometry whose size is already fixed. The app shows the size in parentheses.

**Why this priority**: The user marked this rule as important. The first constraints have priority, and the drawing can still show the size.

**Independent Test**: Pin both ends of a line of 50 mm. Add Distance. The canvas shows "(50.00)", and no value field opens. Both ends stay.

**Acceptance Scenarios**:

1. **Given** two pinned points, **When** the user adds Distance, **Then** a reference dimension shows their distance in parentheses, and no geometry moves.
2. **Given** two lines with four pinned ends, **When** the user adds Angle, **Then** a reference dimension shows the angle in parentheses, for example "(30.0°)".
3. **Given** a rectangle with an acting width, **When** the user adds a dimension to the opposite side, **Then** a reference dimension shows the same width. If the first width changes, its value follows.
4. **Given** a reference dimension, **When** the user double-clicks its text, **Then** no value field opens, and a notice tells the user that other constraints fix this size.
5. **Given** two points with an acting distance, of which one is pinned, **When** the user pins the second point, **Then** the distance stays an acting dimension, because it came first.
6. **Given** the geometry of scenario 5, **When** the user types a different distance, **Then** the app refuses it and names the pins that prevent it.

### User Story 5 - A reference dimension becomes acting (Priority: P2)

The user removes a constraint. The size of a reference dimension is free again, and the dimension now controls it.

**Why this priority**: The rule makes the behavior complete, but the first four stories are useful without it.

**Independent Test**: Use the line from User Story 4. Delete one pin. The label shows "50.00" without parentheses. Drag the free end: the length stays 50 mm.

**Acceptance Scenarios**:

1. **Given** a reference dimension between two pinned points, **When** the user deletes one pin, **Then** the dimension becomes acting with its present value, and no geometry moves.
2. **Given** scenario 1, **When** the user uses Undo one time, **Then** the pin and the reference dimension are back.
3. **Given** two reference dimensions for the same free size, **When** a deletion makes this size free, **Then** the older one becomes acting and the other one stays a reference dimension.

### Edge Cases

- **The point is already fixed**, for example by a coincident pinned point, two dimensions or a projection: The app refuses the pin, because it adds no new rule.
- **The element or the sketch is locked**: Pin is refused with the present lock reaction.
- **A dimension between two locked, but not pinned, elements**: The present refusal of specification 039 stays. A lock is a temporary state and not a constraint, so it does not make a reference dimension.
- **A dimension whose size is free, but whose typed value contradicts other constraints**: The present refusal with the blinking causes stays.
- **A point on a line**: A pin holds the point. The line can move and turn if the point stays on the line.
- **A polygon**: Only its centre accepts a pin. Its radius and its rotation can change.
- **An arc with three pinned points**: The arc cannot change. A dimension of its radius is a reference dimension.
- **A size of 0, for example the distance between two coincident pinned points**: The app refuses the dimension, as in specification 039.
- **The deletion of an element with a pinned point**: The pin goes away with the point. If a different element uses this point, the pin stays.
- **Separate at a pinned common point**: One point keeps the pin. The other points become free.
- **Copy and Paste of pinned geometry**: The copy has no pins. If it had pins, the user could not drag it away from the original.
- **Move to a different sketch**: The pins go with the points, because the position does not change.
- **The source of a projection moves, but a pin prevents the movement**: The pin stays. The constraint to the projection is "Not satisfied", as in specification 033.
- **A project from an earlier version contains the constraint Fixed**: On a point, it is now a pin at the present position. On an element, it stays in the file with the state "No effect yet".

## Requirements

### Functional Requirements

**Pin**

- **FR-001**: A pin MUST keep one point at its position on the canvas. All rules of specification 033 for drags, typed values, Join and refusals MUST apply.
- **FR-002**: A pin MUST NOT prevent a rotation around the point, or a change of a length, a radius or an angle.
- **FR-003**: Each point that is coincident with a pinned point MUST behave as a pinned point, also through a chain of Coincident constraints.
- **FR-004**: The command Pin MUST replace the placeholder Fix, at the same location in the category Constrain, with the same icon. The search MUST find it also with "fix", "lock" and "anchor".
- **FR-005**: The tool MUST accept a click on an end of a line, an end or the centre of an arc, the centre of a circle or a polygon, and a Point element. One click MUST add the pin.
- **FR-006**: If the selection contains only Point elements, the command MUST pin all of them immediately, as one step.
- **FR-007**: The common rules of the constraint tools MUST apply: the tool stays active, a prompt shows the next action, Escape stops the tool, and the element stays selected after success (specification 033, FR-016, FR-017 and FR-019).
- **FR-008**: The app MUST refuse a pin for a point that cannot move because of other constraints or a projection, and MUST give the reason.
- **FR-009**: The canvas and the constraint list MUST show a pin as they show the other constraints (specifications 036 and 037). The symbol MUST be beside the pinned point.
- **FR-010**: Paste MUST NOT add pins to the copy. A move to a different sketch MUST keep them.

**Dimensions**

- **FR-011**: If one part of a dimension is pinned and the other part can move, the pinned part MUST stay and the other part MUST move. This MUST NOT depend on the click sequence. It replaces the rule "the first part stays" of specification 039, FR-003, for this case.
- **FR-012**: If the earlier constraints and projections already fix the size, a new dimension MUST become a reference dimension. This applies to Distance, Radius / Diameter and Angle, and to all four dimension commands.
- **FR-013**: A constraint that the user adds later MUST NOT change an acting dimension into a reference dimension.
- **FR-014**: A reference dimension MUST NOT control the geometry, and MUST NOT be a cause of a refusal.
- **FR-015**: A reference dimension MUST always show the present size, with the sign and the unit of its type, in parentheses. Examples: "(50.00)", "(Ø 16.00)" and "(30.0°)".
- **FR-016**: The preview MUST show the parentheses before the user sets the position. The click MUST then add the reference dimension without a value field, as one step.
- **FR-017**: The user MUST be able to select the position, drag the text and delete a reference dimension as for each dimension. The user MUST NOT be able to type a value. A double-click MUST give the reason.
- **FR-018**: The constraint list MUST show the value of a reference dimension in parentheses and without a value field. Its tooltip MUST tell the user that it does not control the geometry. The constraint indicators in the layer tree MUST NOT count it.
- **FR-019**: If a change removes a constraint, an element, a projection or a connection, and the size of a reference dimension is then free, the dimension MUST become acting with its present value. No geometry MUST move. This MUST be a part of the same step.
- **FR-020**: If FR-019 applies to more than one reference dimension, the app MUST examine them from the oldest to the newest. Each one MUST become acting only if its size is still free.
- **FR-021**: If a reference dimension becomes acting because of a deletion, a notice MUST tell the user.

**Project file**

- **FR-022**: The project file MUST store pins and the difference between acting and reference dimensions. Projects of all earlier versions MUST open without a loss and without a change of the geometry.

### Changes to earlier specifications

- Specification 002: Pin replaces Fix and gets the status "Implemented".
- Specification 039, FR-012: a dimension that adds no new rule becomes a reference dimension. The app no longer refuses it. User Story 5 of that specification changes in the same way.
- Specification 039, FR-003: a pinned part stays, also if it is the second part.
- Specification 041, FR-029: Paste does not copy pins.

### Key Entities

- **Pin**: a constraint with one point. The position is the position of the point.
- **Reference dimension**: a dimension with a mark that it only shows the size.

## Success Criteria

- **SC-001**: In 10,000 random sketches with pins and drags, each pinned point stays in 0.000001 mm of its position, and each satisfied constraint stays satisfied.
- **SC-002**: With one selected Point element, the user pins it with one click. For each other point, the user needs two clicks: the command and the point.
- **SC-003**: In each combination of pinned ends in User Stories 3 and 4, the click sequence does not change which part moves, or whether the dimension is acting.
- **SC-004**: After save and open, all pins and reference dimensions are equal.
- **SC-005**: All sample projects and all projects of earlier format versions open with equal geometry.
- **SC-006**: On a copy of [Flange 01](../../assets/samples/README.md), the user can pin the centres of two holes and see their distance in parentheses.
- **SC-007**: The speed goal of specification 033, SC-002, also applies to a sketch with 10 pins and 10 reference dimensions.

## Assumptions

- The user can pin a point, but not a full element. The lock of an element already holds all its points.
- Pins show only for the selection, as all other constraint symbols do.
- The anchor icon stays, because the ribbon already uses the push pin for its own pinned commands.
- These items are not part of this feature:
  - the command Reference Dimension, which stays "Coming later". A reference dimension appears only automatically
  - a typed position for a pin
  - automatic pins during the drawing
  - pins in the SVG export, as for all constraints
