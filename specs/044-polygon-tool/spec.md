# Feature Specification: Polygon tool and polygon constraint

**Feature Branch**: `044-polygon-tool`

**Created**: 2026-12-31

**Status**: Implemented. The user approved the merge on 2026-12-31.

**Input**: User description (2026-12-31):

> Lets implement the next drawing tool

> (Answer) Connected lines with a polygon exclusive constraint that lists related, automatically created, geometrical elements (lines) and gives them lengths and angles related to the polygon center. The properties panel gives input fields for the polygon properties (e.g. the side count, diameter of the circle - polygon inside circle/circle inside the polygon) which transfers onto this exclusive constraint. The exclusive constraint is not part of the constraint menu. The constraint can be deleted which converts the lines to simple lines with coincident points. The vertices and sides of the polygon (with active polygon constraint) can be further constraint with other constraints, like vertical, horizontal, tangential to another curve, etc. Along the polygon constraint we might need to implement other general constraints, like the tangential constraint for the diameter of the enclosing/enclosed circle to work properly.

> (Answer) free, with a lock and a tooltip when the user tries to change the diameter indirectly but the polygon is locked. The lock feature should become a standard tool in the properties panel that can be activated into view or completely hidden depending if this lock feature is of value for that tool.

> (Answer) The inner/outer circle get a dimension constraint, that is normal when the polygon is not locked and shows a lock icon if it is locked. Clicking on the lock icon brings the user to the polygon's properties panel (selecting the polygon element) and flashes the lock button we talked earlier. The user can then lock/unlock the dimension constraint. The dimension constraint switches between normal and with lock icon. Moreover, deleting the constraint puts all publicly available constraints necessary to hold the polygon satisfied. The user can then manually delete constraint. Perhaps the tangential constraint is necessary for this feature after all?

**Depends on**: specification 045 (Equal and Tangent). Its merge comes before the plan of this feature.

## Clarifications

### Session 2026-12-31

- Q: Which drawing tool is next? → A: Polygon.
- Q: What does the tool create? → A: Connected lines with a polygon constraint that only this tool creates.
- Q: How does the user draw? → A: In two tool modes. The second click gives a corner or the middle of a side.
- Q: Where does the user set the number of sides? → A: In the properties panel and with the arrow keys.
- Q: When do we build the constraint Tangent? → A: Before this feature, together with Equal, as specification 045. This replaces an earlier answer. The constraints that replace the polygon constraint need both.
- Q: What happens after the deletion of the polygon constraint? → A: Normal constraints replace it and hold the polygon. The user can delete them separately. This replaces the earlier answer "simple lines".
- Q: What does the dimension of the circle do without a lock? → A: It follows the size. A new value sets the size, but only the lock holds it.
- Q: Does the diameter hold the size? → A: No. It is free, but the user can lock it. A tooltip explains the lock if the user tries to change the size indirectly.
- Q: What does the canvas show of the circle? → A: A real construction circle.

## Terms

This feature adds these terms to the [glossary](../../docs/glossary.md) after the approval.

| Term | Meaning |
|---|---|
| **Polygon constraint** | The constraint that keeps connected lines a regular polygon around a circle or in a circle. Only the Polygon tool creates it. |
| **Outer circle** | The circle through all corners of a regular polygon. |
| **Inner circle** | The circle that touches the middle of each side of a regular polygon. |
| **Polygon dimension** | The dimension on the canvas that shows the diameter of a polygon circle. It belongs to the polygon constraint. |
| **Value lock** | The button beside a value in the properties panel. It holds the value, so that no other change can change it. |

The two tool modes have the names **To Corner** and **To Side**. The **polygon circle** is the construction circle of one polygon. It is its outer circle or its inner circle.

"Regular" means that all sides have the same length and all angles between adjacent sides are equal.

## Present state

The ribbon shows Polygon, but the command is a placeholder. The app already has an older type of polygon: one element with a centre, a radius, a number of sides and a rotation. No tool creates it, but old projects can contain it. Its corners and sides do not accept constraints.

The commands Equal and Tangent are placeholders until specification 045 is complete. The polygon constraint itself does not need them. The constraints that replace it after its deletion need them.

## User Scenarios & Testing

### User Story 1 - Draw a regular polygon (Priority: P1)

The user clicks the centre and then a corner or the middle of a side.

**Why this priority**: This is the function of the tool.

**Independent Test**: Start Polygon with 6 sides in the mode To Corner. Click (50, 50) and (60, 50) mm. The active sketch has six connected lines, each 10 mm long, and a construction circle with a diameter of 20 mm.

**Acceptance Scenarios**:

1. **Given** an editable active sketch, **When** the user starts Polygon, **Then** the ribbon marks it, and the prompt asks for the centre.
2. **Given** a centre, **When** the user moves the pointer, **Then** the canvas shows the polygon, its circle, the diameter and the number of sides. The project does not change.
3. **Given** the mode To Corner, **When** the user clicks, **Then** a corner of the polygon is at this position, and the polygon circle is the outer circle.
4. **Given** the mode To Side, **When** the user clicks, **Then** the middle of a side is at this position, and the polygon circle is the inner circle.
5. **Given** the active tool, **When** the user presses the up or down arrow key or changes Sides in the properties panel, **Then** the number of sides changes by one or to the given number. The preview shows it immediately.
6. **Given** a completed polygon, **When** the user looks at the layer tree, **Then** it shows one row "Polygon 1" with its lines below it, and one row for the construction circle.
7. **Given** a completed polygon, **Then** the tool stays active and asks for the next centre.

### User Story 2 - The polygon stays regular (Priority: P1)

The user moves the polygon and adds constraints to its corners and sides.

**Why this priority**: The connection to other geometry is the reason for the lines and the constraint.

**Independent Test**: Draw a hexagon. Add Horizontal to one side. Drag a corner. The side stays horizontal, and the hexagon stays regular.

**Acceptance Scenarios**:

1. **Given** a polygon without a lock, **When** the user drags a corner, **Then** the centre stays, and the size and the rotation follow the pointer.
2. **Given** a polygon, **When** the user drags the centre, **Then** the polygon moves without a change of its size and rotation, if no other constraint prevents it.
3. **Given** a polygon, **When** the user adds Horizontal, Vertical, Coincident, Perpendicular, Pin or a dimension to its parts, **Then** the rules of these constraints apply, and the polygon stays regular.
4. **Given** a constraint that is impossible for a regular polygon, **When** the user adds it, **Then** the app refuses it. The polygon constraint blinks if it prevents the new constraint.
5. **Given** a side length from a dimension Distance, **When** the user changes this value, **Then** all sides and the circle follow.

### User Story 3 - Change the values of a polygon (Priority: P1)

The user selects a polygon and changes its values in the properties panel.

**Why this priority**: The user requested these fields. Exact sizes are the purpose of the application.

**Independent Test**: Select a hexagon. Set Sides to 8 and Diameter to 30 mm. The polygon has eight equal sides, and its circle has a diameter of 30 mm.

**Acceptance Scenarios**:

1. **Given** a selected polygon, one of its sides, its circle or its polygon constraint, **When** the user looks at the properties panel, **Then** it shows Sides, Circle and Diameter of the polygon.
2. **Given** these fields, **When** the user changes Diameter, **Then** the polygon gets this size around the same centre with the same rotation.
3. **Given** these fields, **When** the user changes Circle from Outer to Inner, **Then** the polygon does not move. The construction circle and Diameter change to the inner circle.
4. **Given** these fields, **When** the user increases Sides, **Then** the app adds sides. The centre, the circle and the direction of the first corner stay.
5. **Given** these fields, **When** the user decreases Sides, **Then** the last sides go away together with their constraints. A notice gives the number of removed constraints.
6. **Given** one of these changes, **When** the user uses Undo, **Then** the full change goes away in one step.

### User Story 4 - Lock the diameter (Priority: P1)

The user holds the diameter with the value lock.

**Why this priority**: The user requested the lock as a standard control of the properties panel.

**Independent Test**: Lock the diameter at 20 mm. Drag a corner away from the centre. The polygon turns, but its diameter stays 20 mm, and a tooltip gives the reason.

**Acceptance Scenarios**:

1. **Given** a new polygon, **When** the user looks at Diameter, **Then** an open value lock is beside the field.
2. **Given** a locked diameter, **When** the user drags a corner, **Then** the polygon only turns. If the pointer goes away from the circle, a tooltip at the pointer tells the user that the diameter is locked and where to unlock it.
3. **Given** a locked diameter, **When** the user adds a constraint that needs a different size, **Then** the app refuses it. The warning names the locked diameter.
4. **Given** a locked diameter, **When** the user types a new value in the field Diameter, **Then** the polygon gets this size, and the lock holds the new value.
5. **Given** a polygon without a lock, **When** the user drags a corner, **Then** the polygon dimension on the canvas shows the new diameter during the drag. A new value in this dimension sets the size.
6. **Given** a locked diameter, **When** the user looks at the polygon dimension, **Then** it shows a lock icon beside its value.
7. **Given** this lock icon, **When** the user clicks it, **Then** the app selects the polygon, the properties panel shows its values, and the value lock beside Diameter flashes. The click does not change the lock.
8. **Given** a field without a value lock, **When** the user looks at it, **Then** it shows no lock and no empty space for a lock.

### User Story 5 - Remove the polygon constraint (Priority: P1)

The user deletes the polygon constraint. Normal constraints then hold the polygon, and the user can delete each of them.

**Why this priority**: The user requested this conversion.

**Independent Test**: Delete the polygon constraint of a hexagon with an outer circle. The hexagon does not move, and a drag of a corner keeps it regular. Delete one Equal constraint. The polygon can then become irregular.

**Acceptance Scenarios**:

1. **Given** a polygon, **When** the user selects one of its parts, **Then** the constraint list shows the polygon constraint with its lines and its circle. The highlight rules of specification 043 apply.
2. **Given** the polygon constraint, **When** the user deletes it, **Then** no geometry moves. The constraints of FR-018 replace it, and the polygon is still regular after a drag.
3. **Given** these constraints, **When** the user deletes some of them, **Then** the related parts become free. The lines stay connected at their common end points.
4. **Given** a locked diameter, **When** the user deletes the polygon constraint, **Then** a normal dimension with the same value holds the circle.
5. **Given** the ribbon and the command search, **When** the user looks for the polygon constraint, **Then** no command creates it.

### User Story 6 - Precise positions, connections and correction (Priority: P1)

The user puts the polygon on existing geometry, or cancels it.

**Why this priority**: The common rules for draw tools must apply.

**Independent Test**: Draw a polygon with its centre on the end of a line. Drag this end. The polygon follows. Click a new centre and press Escape two times: the project does not change.

**Acceptance Scenarios**:

1. **Given** "Connect to existing points" is on, **When** the centre is on an existing point, **Then** the centre gets a Coincident constraint, as for Circle.
2. **Given** the setting is on and the mode To Corner, **When** the second click is on an existing point, **Then** this corner is connected to the point.
3. **Given** the setting is off, **When** the user clicks an existing point, **Then** only the position applies.
4. **Given** a centre, **When** the user presses Escape, right-clicks the canvas or uses Undo, **Then** the centre goes away. The next Escape or right-click stops the tool.
5. **Given** a completed polygon, **When** the user uses Undo, **Then** the lines, the circle and the constraints go away in one step.

### Edge Cases

- **The second click is on the centre**: The app adds nothing, keeps the centre and asks for a different position.
- **The number of sides is at its limit**: An arrow key has no effect at 3 and at 64. A typed number outside the limits becomes the nearest limit.
- **An arrow key while a text field has the focus**: The key belongs to the field. The number of sides does not change twice.
- **A second click on an existing point in the mode To Side**: Only the position applies.
- **An existing point is projected geometry**: The centre gets the Coincident constraint, as for Circle. A corner uses only the position, as for Line.
- **The user deletes one side or the polygon circle**: The polygon constraint also goes away. All other parts stay. The constraints of FR-018 that refer only to these parts replace it.
- **The user deletes the polygon dimension**: This is not possible separately, because it belongs to the polygon constraint. A message gives the reason.
- **An existing constraint already has the effect of a new one, after the deletion of the polygon constraint**: The app does not add the constraint a second time.
- **The user deletes the polygon row**: The lines, the circle and the constraints go away.
- **The user dissolves the profile or removes a side from it**: The lines and the polygon constraint stay.
- **The user copies the polygon row or moves it into a different sketch**: The circle goes with it, and the polygon constraint stays in effect. If the user copies or moves only some of the parts, the new parts have no polygon constraint. After a move, the parts that stay also lose it, and a notice tells the user. The rule for a deleted side applies to them.
- **Separate, or Join of two corners of one polygon**: Separate of a side removes the polygon constraint, as for a deleted side. The app refuses a Join that makes the polygon impossible.
- **Two pinned parts fix the size**: The diameter is fixed by other constraints. A new value is refused with the reason.
- **A dimension Radius / Diameter of the polygon circle and a locked diameter**: The rules of specification 042 apply. The dimension that is not necessary becomes a derived dimension.
- **More sides are impossible because of other constraints**: The app changes nothing and gives the reason.
- **A polygon part is locked in the layer tree**: The rules for locked elements apply. The value lock is a different function and does not change this state.
- **A locked, hidden or missing active sketch, and a change of the tool, the sketch, the page or the project**: The rules of Circle apply (specification 030, FR-009).

## Requirements

### Functional Requirements

**Tool**

- **FR-001**: Polygon MUST add a regular polygon to the active sketch from two clicks: the centre and a second position.
- **FR-002**: Polygon MUST have the tool modes To Corner and To Side, in this sequence. The rules for tool modes of specification 040 (FR-016 to FR-023) MUST apply. To Corner is the first mode.
- **FR-003**: The number of sides MUST be a whole number from 3 to 64. The first value MUST be 6. The app MUST keep the last value after a restart.
- **FR-004**: While the tool is active, the properties panel MUST show the field Sides. The up and down arrow keys MUST change this number by one while the pointer is on the canvas and no text field has the focus.
- **FR-005**: After the first click, the canvas MUST show a preview with the polygon, its circle, its diameter and its number of sides. The preview MUST be equal to the result of the next click and MUST NOT change the project.
- **FR-006**: The result MUST be connected lines with common end points, one construction circle, one polygon constraint and one composed profile without a fill. The names MUST follow the numbered names of specification 037, for example "Polygon 1". The setting for automatic profiles MUST NOT apply.
- **FR-007**: The full polygon MUST be one step with the name "Polygon". If a part fails, the project MUST NOT change, and the app MUST give the reason.
- **FR-008**: A distance of 0.001 mm or less between the two clicks MUST NOT make a polygon. The same limit MUST apply to the length of a side.
- **FR-009**: Snap grid and Snap points MUST apply to both clicks. The click for the centre MUST also use the centres of existing shapes. "Connect to existing points" MUST apply as in story 6.
- **FR-010**: The tool MUST stay active after each polygon. Escape, a right-click, Undo, the prompts and the rules for the target MUST be the same as for Circle.
- **FR-011**: Polygon MUST keep its location in the category Draw and MUST get the status "Implemented".

**Polygon constraint**

- **FR-012**: The polygon constraint MUST refer to the polygon circle and to all sides in their sequence. It MUST store which circle it uses, outer or inner.
- **FR-013**: While the constraint is active, the polygon MUST be regular, and the circle MUST be its outer or its inner circle. The sequence and the direction of the sides MUST NOT change.
- **FR-014**: The centre, the size and the rotation MUST stay free until a different constraint or the value lock fixes them.
- **FR-015**: The corners, the sides, the centre and the circle MUST accept each constraint that is available for points, lines and circles. The rules for refused constraints of specification 033 and for derived dimensions of specification 042 MUST apply.
- **FR-016**: Only the Polygon tool MUST create the constraint. Copy, Paste, Undo and the reader of project files can also produce it. The ribbon, the command search and the context menus MUST NOT have a command for it.
- **FR-017**: The constraint list and the canvas MUST show the constraint with its own icon. The user MUST be able to select and to delete it as each other constraint.
- **FR-018**: The deletion of the constraint MUST NOT move geometry. All lines, common end points, other constraints and the circle MUST stay. In the same step, the app MUST add these normal constraints:
  - Outer circle: each corner is Coincident with the circle, and all sides are Equal.
  - Inner circle: each side is Tangent to the circle, and all sides are Equal. With an even number of sides, one Angle between two adjacent sides is also necessary, because equal tangent sides can otherwise make a rhombus. One Equal is then left out, because it has no effect.
  - Locked diameter: one acting dimension with the same value.
- **FR-019**: If a part of the constraint goes away, the constraint MUST also go away. A change of Sides is the only exception. The constraints of FR-018 between the remaining parts MUST replace it.
- **FR-037**: The replacement MUST keep the polygon regular and MUST NOT contain a constraint without an effect. The user MUST be able to select and delete each of these constraints.

**Properties panel**

- **FR-020**: For the polygon row, a side, the polygon circle and the polygon constraint, the properties panel MUST show the same group "Polygon" with the fields Sides, Circle (Outer or Inner) and Diameter.
- **FR-021**: A change of Sides MUST keep the centre and the circle. With an outer circle, it MUST keep the first corner. With an inner circle, it MUST keep the direction of the first corner from the centre, because its distance depends on the number of sides. If another constraint prevents this, the polygon MUST turn around its centre by the smallest possible angle. It MUST keep the sides that remain, with their identities, styles and constraints. A removed side MUST take its constraints with it, and a notice MUST give their number.
- **FR-022**: A new side MUST have the style of the last side and MUST be a part of the same profile.
- **FR-023**: A change of Circle MUST NOT move a corner. A locked diameter MUST then hold the diameter of the new circle.
- **FR-024**: A change of Diameter MUST keep the centre. It MUST keep the rotation if no other constraint prevents it.
- **FR-025**: Each change of a field MUST be one step. If the change is impossible, the project MUST NOT change, and the app MUST give the reason.

**Value lock**

- **FR-026**: The value lock MUST be one common control of the properties panel. Each value field can show it or hide it. A field that hides it MUST NOT keep space for it.
- **FR-027**: In this feature, only Diameter of a polygon MUST show the value lock. All other fields MUST hide it.
- **FR-028**: A locked value MUST NOT change through a drag, a constraint or a change of other geometry. An input in its own field MUST change it, and the lock MUST stay on.
- **FR-029**: If a drag tries to change a locked diameter, the app MUST show a tooltip at the pointer during the drag. The tooltip MUST give the locked value and the location of the lock.
- **FR-030**: If a locked diameter prevents a constraint, the warning of specification 033 MUST name the locked diameter.
- **FR-038**: Each polygon circle MUST have a polygon dimension on the canvas. The rules of specification 039 for its position, its visibility and the input of its value MUST apply.
- **FR-039**: Without a lock, the polygon dimension MUST show the present diameter and MUST NOT hold it. It MUST look like a normal dimension, without parentheses. With a lock, it MUST show a lock icon.
- **FR-040**: A click on this lock icon MUST select the polygon row and MUST flash the value lock beside Diameter. It MUST NOT change the lock or the value.
- **FR-041**: The field Diameter, the polygon dimension and the value lock MUST always show the same value and the same state.
- **FR-031**: The value lock MUST have a tooltip, a state that does not depend only on the colour, and an operation with the keyboard. Its symbol and its text MUST make it different from the lock of the layer tree.
- **FR-032**: The project file MUST contain the state of the value lock. A change of the lock MUST be one step.

**Files and older polygons**

- **FR-033**: The project file and the clipboard MUST keep the polygon constraint. If the format changes, the app MUST continue to open all earlier formats.
- **FR-034**: The app MUST refuse a file with an incorrect polygon constraint, for example with a missing side or fewer than 3 sides. It MUST NOT crash.
- **FR-035**: The older polygon element MUST stay as it is in existing projects. The app MUST NOT convert it.
- **FR-036**: Copy and move of the full polygon row MUST include its circle and its polygon constraint. Paste MUST make a new, independent polygon.

### Key Entities

- **Polygon constraint**: The sides in their sequence, the polygon circle, the type of the circle (outer or inner) and the value lock of the diameter.
- **Polygon circle**: A usual circle with the setting Construction. Its centre is the centre of the polygon.

### Changes to earlier specifications

- Specification 004, FR-006: a new regular polygon is no longer one element. The older element stays readable.
- Specification 012: a drag of a corner obeys the polygon constraint.
- Specification 031, FR-002: a new polygon is a composed profile. The older element stays a natural profile.
- Specification 040: Polygon is the second tool with tool modes.

## Success Criteria

- **SC-001**: n polygons need 2n clicks and one start of the tool.
- **SC-002**: In 10,000 random polygons with 3 to 64 sides, all corners are on the outer circle and the middle of each side is on the inner circle, with a tolerance of 0.001 mm.
- **SC-003**: After 1,000 random drags of corners and centres, each polygon is still regular with the same tolerance.
- **SC-004**: A drag of a polygon with 64 sides shows each new position in less than 16 milliseconds on the reference computer of the user.
- **SC-005**: With a locked diameter, no drag and no added constraint changes the diameter by more than 0.001 mm.
- **SC-008**: For each number of sides from 3 to 64 and for both circles, the polygon is still regular after the deletion of its constraint and a drag of a corner, with a tolerance of 0.001 mm.
- **SC-006**: After each cancellation, the project has no new point, element or constraint.
- **SC-007**: After save and open, each polygon has the same geometry, constraints and lock state.

## Assumptions

- The user can see the older polygon element and the new polygon in one project. Both have the name "Polygon". The app does not convert the older element, because its corners are not points.
- The export does not contain the polygon circle if the option "Construction geometry" is off. This is the present default.
- A dimension on a side is available through the present commands. The field group does not show the side length.
- The feature needs new original icons for the two modes and the polygon constraint. `LICENSE-BRAND` already covers the folder `assets/icons/commands/`. The user examines the icons with the plan.
- These items are not in this feature: star polygons, round corners, a polygon from one side, and value locks for other fields.
