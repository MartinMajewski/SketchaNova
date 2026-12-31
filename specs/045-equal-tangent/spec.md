# Feature Specification: Constraints Equal and Tangent

**Feature Branch**: `045-equal-tangent`

**Created**: 2026-12-31

**Status**: Implemented. The user approved the merge on 2026-12-31.

**Input**: User description (2026-12-31), from the questions about specification 044 (Polygon tool):

> Along the polygon constraint we might need to implement other general constraints, like the tangential constraint for the diameter of the enclosing/enclosed circle to work properly.

> […] deleting the constraint puts all publicly available constraints necessary to hold the polygon satisfied. The user can then manually delete constraint. Perhaps the tangential constraint is necessary for this feature after all?

## Clarifications

### Session 2026-12-31

- Q: In which sequence do we build Equal, Tangent and Polygon? → A: Equal and Tangent first. Polygon (specification 044) follows after the merge.

## Terms

This feature adds these terms to the [glossary](../../docs/glossary.md) after the approval.

| Term | Meaning |
|---|---|
| **Equal** | The constraint that keeps the lengths of two lines equal, or the radii of two circles or arcs. |
| **Tangent** | The constraint that keeps a line and a curve, or two curves, in contact at one point with the same direction. |

In this specification, a **curve** is a circle or an arc.

## Present state

The ribbon shows Equal and Tangent, but the commands are placeholders. A project file can already contain both constraints. They have no effect, and the constraint list shows "No effect yet".

## User Scenarios & Testing

### User Story 1 - Make lengths and radii equal (Priority: P1)

The user selects lines, or circles and arcs, and uses Equal.

**Why this priority**: The Polygon tool needs Equal in all cases.

**Independent Test**: Draw two lines with lengths of 20 mm and 35 mm. Use Equal. Both lines are 20 mm long. Drag an end of the first line: both lengths change together.

**Acceptance Scenarios**:

1. **Given** two selected lines, **When** the user clicks Equal, **Then** the second line gets the length of the first line. It keeps its direction, if the other constraints permit it.
2. **Given** two selected curves, **When** the user clicks Equal, **Then** the second curve gets the radius of the first curve. It keeps its centre, if the other constraints permit it.
3. **Given** more than two selected lines, or more than two selected curves, **When** the user clicks Equal, **Then** all of them get the size of the first selected element. This is one step.
4. **Given** no applicable selection, **When** the user clicks Equal, **Then** the command becomes the active tool. It asks for the first element and then for the second element. After the first click, only elements of the same type are available.
5. **Given** two equal lines, **When** the user changes the dimension of one line, **Then** the other line follows.

### User Story 2 - Make a line tangent to a curve (Priority: P1)

The user connects a line smoothly to a circle or an arc.

**Why this priority**: The Polygon tool needs it for the inner circle. Slots and round corners need it also.

**Independent Test**: Draw a circle with a radius of 10 mm and a line beside it. Use Tangent. The distance from the centre to the line is 10 mm. Drag the circle: the contact stays.

**Acceptance Scenarios**:

1. **Given** a selected line and a selected curve, **When** the user clicks Tangent, **Then** they touch each other. The second element moves, if the other constraints permit it. The radius does not change if a movement is sufficient.
2. **Given** a line that has a common end point with an arc, **When** the user adds Tangent, **Then** the contact is at this end point, and the transition is smooth.
3. **Given** a line on one side of a circle, **When** the user adds Tangent, **Then** the line stays on this side. A later drag does not move it to the other side.

### User Story 3 - Make two curves tangent (Priority: P1)

The user puts two circles or arcs in contact.

**Independent Test**: Draw two separate circles. Use Tangent. The distance between the centres is the sum of the radii. Draw a small circle inside a large circle and use Tangent: the distance is the difference of the radii.

**Acceptance Scenarios**:

1. **Given** two curves, **When** the user adds Tangent, **Then** the app selects the contact from outside or from inside that is nearer to the present position.
2. **Given** two tangent curves, **When** the user drags one of them, **Then** the type of the contact does not change.
3. **Given** two arcs with a common end point, **When** the user adds Tangent, **Then** the contact is at this end point.

### User Story 4 - See, refuse and delete (Priority: P1)

The user gets the same reactions as for the other constraints.

**Independent Test**: Give two lines the dimensions 20 mm and 35 mm. Use Equal. The app refuses it, and the two dimensions blink.

**Acceptance Scenarios**:

1. **Given** constraints that contradict Equal or Tangent, **When** the user adds it, **Then** the project does not change, and the warning names the constraints that prevent it.
2. **Given** a constraint that adds no new rule, **When** the user adds it, **Then** the app refuses it.
3. **Given** Equal or Tangent, **When** the user selects one of its elements, **Then** the canvas shows its symbol, and the constraint list has its row. Highlight and deletion are the same as for the other constraints.

### Edge Cases

- **A contact beyond the end of a line or outside the angle of an arc**: It is permitted. Tangent uses the infinite line and the full circle, as Coincident does.
- **Two circles with the same centre**: Tangent moves the second circle to the contact from inside. With equal radii, the app refuses the constraint, because the two circles would be identical.
- **A line through the centre of the circle**: The centre goes to the left side of the line, seen from the start to the end of the line.
- **A line that connects the two ends of the arc**: Such a line cannot be tangent to this arc. The app refuses the constraint with this reason.
- **A line and a curve, or two lines, for the wrong command**: Equal does not accept a line together with a curve. Tangent does not accept two lines. The prompt gives the accepted elements.
- **A solution would give a line without length or a curve without a radius**: The app refuses the change.
- **Locked or projected elements**: The other element moves. If it cannot, the app refuses the constraint with the reason.
- **The source of a projection moves, and a Tangent cannot follow**: The constraint becomes "Not satisfied". The app does not try it again with later changes of the source, because the geometry no longer shows the correct side. If the elements touch again, the constraint acts again. This is an exception to specification 033.
- **An older polygon element or a composed profile**: It is not accepted. The sides of a composed profile are accepted separately.
- **An old project with Equal or Tangent**: The project opens without a change of the geometry. If the geometry obeys the constraint, it now has an effect. If not, the list shows "Not satisfied".
- **A dimension on an element that Equal already fixes**: The rules for derived dimensions of specification 042 apply.
- **Join, Separate, copy, move and the deletion of an element**: The present rules for constraints apply.

## Requirements

### Functional Requirements

- **FR-001**: Equal MUST accept two lines or two curves. It MUST keep their lengths or their radii equal.
- **FR-002**: Tangent MUST accept a line and a curve, or two curves, in each sequence.
- **FR-003**: The solver MUST obey both constraints with the rules of specification 033 (FR-002, FR-004 to FR-011). Equal is satisfied if the difference is not more than 0.000001 mm. Tangent is satisfied if the distance error is not more than 0.000001 mm.
- **FR-004**: If the two elements of Tangent have a common end point, or Coincident connects their end points, the contact MUST be at this point. The cosine of the angle between the line and the radius at this point MUST NOT be more than 0.000001. For two curves, the same limit applies to the sine of the angle between the two radii.
- **FR-005**: For a new constraint, the first element MUST stay and the second element MUST change, if the other constraints permit it. Tangent MUST prefer a movement to a change of a radius.
- **FR-006**: Tangent MUST keep the side of the line and the type of the contact (outside or inside) in each later change.
- **FR-007**: A click on Equal with more than two applicable elements MUST add one constraint between the first element and each other element. This MUST be one step. If one of them fails, the project MUST NOT change.
- **FR-008**: Both commands MUST obey the rules of specification 033 for commands: FR-013 (selection and first choice), FR-016 (tool), FR-017 (step), FR-018 (refusal), FR-019 (target) and FR-025 (warning).
- **FR-009**: Both constraints MUST use the present symbols, list, highlight and deletion of specifications 036, 037 and 043.
- **FR-010**: Dimensions MUST treat a size that Equal or Tangent fixes as specified in specification 042. They become derived dimensions or act again.
- **FR-011**: Both commands MUST keep their location in the category Constrain and MUST get the status "Implemented". Lines MUST also show Equal and Tangent in the context menu, and curves MUST show Equal.
- **FR-012**: The app MUST open all existing projects without a change of the geometry.

### Changes to earlier specifications

- Specification 033: Equal and Tangent now have an effect. "No effect yet" stays for the other types.
- Specification 002: the status and the context menu of both commands change in the catalogue.

## Success Criteria

- **SC-001**: In 10,000 random sketches with new Equal and Tangent constraints, each result is correct in the limits of FR-003 and FR-004, or the project is unchanged.
- **SC-002**: In 10,000 random drags, no tangent line changes its side, and no contact changes between outside and inside.
- **SC-003**: Two lines, two arcs, four Tangent constraints and one Equal constraint make a slot that keeps its shape in 1,000 random drags.
- **SC-004**: A circle with 64 connected tangent lines and 63 Equal constraints follows a drag in less than 16 milliseconds for each picture on the reference computer. Specification 044 needs this.
- **SC-005**: The user adds each constraint to a selection with one click.

## Assumptions

- The project file already contains both types. The plan examines if the side and the type of the contact need a new stored value.
- The present icons of the two commands stay.
- These items are not in this feature: Parallel, Symmetric, Concentric, Midpoint, Equal for angles, Tangent to the older polygon element, a Tangent snap in the draw tools, and automatic constraints.
