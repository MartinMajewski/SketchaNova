# Feature Specification: Geometry control points

See [specification 044](../044-polygon-tool/spec.md) for a drag of a polygon corner, centre or circumference.

**Feature Branch**: `012-geometry-control-points`

**Created**: 2026-12-17

**Status**: Implemented. The user approved this specification on 2026-12-17, including the circle midpoint and circumference radius point, and approved the lock symbol amendment on 2026-12-17.

**Changed by [specification 033](../033-constraint-solver/spec.md)**. A drag obeys the constraints in FR-001.

**Input**: User description: "When a geometry is selected the control points/vertices it consists of should be shown on the sketch. A line consists of the start and end point which should be visible as contrast rich dots on the sketch. Same goes for all other shapes we will implement in the future (a circle might consist of a midpoint, an n-side polygon has n vertices and a midpoint, etc.). The mouse pointer should sense if it hovers over such a control point/vertex and change its pointer shape plus activate context sensitive actions, like grab to move (the shape/geometry follows this change in real time). This grab to move/transform is part of this feature. Other possible actions might be dropping a vertex on another shape's vertex triggers a joining action etc. (not to be implemented now - just for context)"

**Changed by [specification 019](../019-sketch-profiles/spec.md)**, FR-009 to FR-011: if a change moves an end of an arc, the arc keeps its sweep angle and its other end. The centre and the radius follow. FR-019 of this specification stays in effect for the centre of an arc, and for an end of the arc itself if its opposite end is not connected.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-007: on the canvas, the command key adds or removes an element, as Shift does.

**Changed by [specification 022](../022-undo-redo/spec.md)**, FR-008: a drag of a control point is one step for Undo.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

## Clarifications

### Session 2026-12-17 (amendment after the implementation)

- Q: How does the user see why a control point cannot move? → A: Over a non-editable control point, the canvas shows the standard pointer with a lock symbol beside it (FR-014). The user asked for this after a test with the locked `Construction` layer of the `Mounting plate` sample.
- Q: Which cases show the lock symbol? → A: All non-editable cases of FR-024: a locked element, a locked layer, a locked layer group and projected geometry. A projection is locked to its source.
- Q: Does construction geometry have a special rule? → A: No. Only the lock state controls editability.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See the control points of selected geometry (Priority: P1)

The user selects geometry on the active sketch. The canvas shows the control points of each selected element as contrast-rich dots. The user sees which positions define the element and which positions the user can move.

**Why this priority**: The user must see a control point before the user can grab it. This story gives value alone, because it shows the positions that define each element.

**Independent Test**: Open a sketch with one point, one line, one circle, one arc and one regular polygon with 6 sides. Select each element, then select all five with Shift. Zoom in and out.

**Acceptance Scenarios**:

1. **Given** no selection, **When** the user looks at the canvas, **Then** the canvas shows no control points.
2. **Given** a sketch with a point, **When** the user selects the point, **Then** the canvas shows 1 control point at the position of the point.
3. **Given** a sketch with a line, **When** the user selects the line, **Then** the canvas shows 2 control points. They are at the start vertex and the end vertex.
4. **Given** a sketch with a circle, **When** the user selects the circle, **Then** the canvas shows 2 control points. One is at the midpoint. One is on the circumference at 0 degrees (the right side).
5. **Given** a sketch with an arc, **When** the user selects the arc, **Then** the canvas shows 3 control points. They are at the midpoint, the start vertex and the end vertex.
6. **Given** a regular polygon with 6 sides, **When** the user selects it, **Then** the canvas shows 7 control points. They are at the midpoint and at each corner vertex.
7. **Given** all five elements in the selection, **When** the user zooms in and out, **Then** each control point keeps the same screen size and stays at its model position.
8. **Given** a selection, **When** the user clears the selection, **Then** all control points disappear.

---

### User Story 2 - Find a control point with the pointer (Priority: P1)

The user moves the pointer onto a control point. The control point and the pointer shape tell the user that a grab action is available.

**Why this priority**: The user must know before the press that a drag moves a control point and does not change the selection.

**Independent Test**: Select a line. Move the pointer from empty canvas onto its start vertex, then away. Press and hold the primary mouse button on the start vertex, then release it without movement. Repeat on a line of a locked layer.

**Acceptance Scenarios**:

1. **Given** a selected, editable line, **When** the pointer moves onto the start vertex, **Then** the control point shows its hover state. The standard pointer changes to the open-hand cursor.
2. **Given** the hover state, **When** the pointer moves away from the control point, **Then** the hover state disappears. The standard pointer returns.
3. **Given** the hover state, **When** the user presses and holds the primary mouse button, **Then** the cursor changes to the closed-hand cursor. The cursor stays closed until the user releases the button or cancels the drag.
4. **Given** a press on a control point, **When** the user releases the button without movement, **Then** the geometry, the selection and the project change status stay the same.
5. **Given** a selected line of a locked layer, **When** the pointer moves onto a vertex, **Then** the control point shows the non-editable look. The standard pointer stays.
6. **Given** a selected line, **When** the pointer is over a card, a menu or a modal window above a control point, **Then** the control point shows no hover state. The control uses its usual cursor.

---

### User Story 3 - Grab a control point to move or transform an element (Priority: P1)

The user grabs a control point and moves the pointer. The element changes shape on each frame and follows the pointer. A release keeps the result as one project change.

**Why this priority**: This is the main value of the feature. The user can correct geometry directly on the canvas, without a redraw of the element.

**Independent Test**: Set the grid interval to 5 mm and switch Snap grid on. Grab each control point of each element type, move it and release it. Repeat one drag with Snap grid off. Repeat one drag and press `Esc` before the release.

**Acceptance Scenarios**:

1. **Given** a selected point, **When** the user drags its control point to (10, 5) mm and releases it, **Then** the point is at (10, 5) mm.
2. **Given** a selected line from (0, 0) mm to (20, 0) mm, **When** the user drags the end vertex to (20, 10) mm, **Then** the line ends at (20, 10) mm. The start vertex stays at (0, 0) mm.
3. **Given** a line and a second line that share the end vertex, **When** the user drags this vertex of the selected line, **Then** both lines follow the vertex on each frame. The two lines stay joined after the release.
4. **Given** a selected circle at (0, 0) mm with a radius of 10 mm, **When** the user drags the midpoint to (5, 5) mm, **Then** the midpoint moves to (5, 5) mm. The radius stays 10 mm.
5. **Given** the same circle, **When** the user drags the circumference point to (0, 15) mm, **Then** the radius becomes 15 mm. The midpoint stays at (0, 0) mm.
6. **Given** a selected arc, **When** the user drags the midpoint, **Then** the full arc moves with the midpoint. The radius, the start angle and the end angle stay the same.
7. **Given** a selected arc, **When** the user drags the start vertex, **Then** the start vertex follows the pointer. The radius and the start angle change. The end vertex stays on the end angle at the new radius.
8. **Given** a selected arc, **When** the user drags the end vertex, **Then** the end angle follows the direction from the midpoint to the pointer. The midpoint, the radius and the start vertex stay the same.
9. **Given** a selected regular polygon, **When** the user drags the midpoint, **Then** the polygon moves. The radius, the number of sides and the rotation stay the same.
10. **Given** a selected regular polygon, **When** the user drags a corner vertex, **Then** the grabbed corner follows the pointer. The radius and the rotation change. The midpoint and the number of sides stay the same.
11. **Given** Snap grid on with a 5 mm interval, **When** the user drags a line vertex to (12, 8) mm, **Then** the vertex moves to (10, 10) mm. The cursor marker and the page strip coordinates show (10, 10) mm.
12. **Given** Snap grid off, **When** the user drags the same vertex to (12, 8) mm, **Then** the vertex moves to (12, 8) mm.
13. **Given** a drag in progress, **When** the user presses `Esc` before the release, **Then** the drag stops. The element returns to its exact geometry from before the drag. The project change status is the same as before the drag.
14. **Given** a drag, **When** the user releases the button at a different position, **Then** the project tab shows a change. A save and a reopen keep the new geometry.
15. **Given** a drag, **When** the user releases the button at the start position, **Then** the project stays unchanged. The project change status is the same as before the drag.

---

### User Story 4 - Protect geometry that the user cannot edit (Priority: P2)

The user sees control points on locked or projected geometry. The user cannot move them by accident.

**Why this priority**: The lock rules and the projection rules of specification 004 must stay in effect. This story adds safety to stories 2 and 3.

**Independent Test**: Lock one element, lock one layer, lock one layer group and project one line into the active sketch. Select geometry from each case and try to drag each control point.

**Acceptance Scenarios**:

1. **Given** a selected element with the locked state, **When** the user drags one of its control points, **Then** the element stays unchanged. The project change status stays the same.
2. **Given** a selected element on a locked layer or in a locked layer group, **When** the user drags one of its control points, **Then** the element stays unchanged.
3. **Given** selected projected geometry, **When** the user drags one of its control points, **Then** the projected geometry stays unchanged.
4. **Given** any of these cases, **When** the pointer is on a control point, **Then** the control point shows the non-editable look. The open-hand cursor does not appear.
5. **Given** any of these cases, **When** the pointer is on a control point, **Then** a lock symbol shows beside the standard pointer. **When** the pointer moves away, **Then** the lock symbol disappears.
6. **Given** a construction line on an unlocked layer, **When** the user drags one of its control points, **Then** the line changes as in story 3.

---

### Edge Cases

- If the user drags a line vertex onto the opposite vertex, the line keeps its last valid state. A line of zero length never shows and never enters the project.
- If the user drags the circumference point of a circle onto the midpoint, the circle keeps its last valid positive radius.
- If the user drags a polygon corner onto the midpoint, the polygon keeps its last valid positive radius and rotation.
- If the user drags the start vertex of an arc onto the midpoint, the arc keeps its last valid radius and start angle. If the user drags the end vertex onto the midpoint, the arc keeps its last valid end angle.
- If the user drags an arc vertex so that the start angle and the end angle are equal, the arc keeps its last valid state.
- If two selected elements share one sketch point, the canvas shows one control point at that position. A drag moves the shared point once.
- If two different control points overlap on the screen, the pointer acts on the control point nearest to the pointer. If the distances are equal, the pointer acts on the control point of the element that the canvas draws on top.
- If a control point is on the curve of a selected element, the control point has priority over the curve for hover and press.
- If the pointer leaves the canvas during a drag, the drag continues. The element continues to follow the pointer. The release outside the canvas commits the drag.
- If the active layer, the page or the project changes during a drag, the application cancels the drag. The geometry returns to its state from before the drag.
- If a tool starts during a drag, the application cancels the drag first.
- If the source of a projection moves, the projected geometry in other sketches of the page follows the source on each frame of the drag.
- If the selected geometry has a dimension label, the label shows the current value on each frame of the drag.
- If Snap grid changes during a drag, the next pointer movement uses the new Snap grid state.
- If a selected element is hidden, the canvas shows no control points for it.
- If the pointer moves only a small distance after the press (less than the drag threshold), no geometry change occurs.
- With Snap grid on, a grab of a control point off the grid does not move it until the pointer moves past the drag threshold. Then the control point moves to the nearest grid intersection.

## Requirements *(mandatory)*

### Functional Requirements

#### Control point display

- **FR-001**: Each element type MUST define one fixed set of control points. A control point is a position of the element that the user can see and grab.
- **FR-002**: The control point sets MUST be these:
  - Point: 1 control point at the position of the point.
  - Line: 2 control points at the start vertex and the end vertex.
  - Circle: 2 control points at the midpoint and at the circumference point. The circumference point is on the circle at 0 degrees (the right side of the midpoint).
  - Arc: 3 control points at the midpoint, the start vertex and the end vertex. The start vertex and the end vertex are on the arc.
  - Regular polygon with `n` sides: `n + 1` control points at the midpoint and at each of the `n` corner vertices.
- **FR-003**: A future element type MUST define its control point set in its own specification. The display, hover, drag, cancel and lock rules of this specification MUST apply to it.
- **FR-004**: When one or more visible elements of the active sketch are selected, the canvas MUST show the control points of each selected element. This applies only while no tool accepts canvas input (the idle canvas state of specification 006).
- **FR-005**: The canvas MUST NOT show control points for elements that are not selected, for hidden elements, or for elements of layers that are not active.
- **FR-006**: Each control point MUST show as a dot with a fixed screen size at all zoom levels. The dot MUST stay legible on the sheet, on the grid, on the selection highlight and on the geometry colours.
- **FR-007**: The canvas MUST draw control points above all geometry and selection highlights of the sketch.
- **FR-008**: The canvas MUST show one control point for one sketch point, also when two or more selected elements share that point.
- **FR-009**: Control points of non-editable elements (FR-024) MUST show a non-editable look. The non-editable look MUST differ clearly from the editable look and from the hover state.

#### Hover and cursor feedback

- **FR-010**: When the pointer is within the picking tolerance of an editable control point, the control point MUST show a hover state. The picking tolerance is a fixed screen distance and does not change with the zoom.
- **FR-011**: The hover state MUST apply only on the canvas in the idle canvas state. Cards, menus and modal windows above the canvas MUST block the hover state.
- **FR-012**: While an editable control point has the hover state, the canvas MUST show the open-hand cursor in place of the standard pointer. This extends specification 006, FR-001.
- **FR-013**: While the user holds the primary mouse button on an editable control point, the canvas MUST show the closed-hand cursor. The cursor MUST change back when the drag ends or stops.
- **FR-014**: Over a non-editable control point, the canvas MUST show the standard pointer with a lock symbol beside it. This applies to all cases of FR-024. The lock symbol MUST stay inside the canvas and clear of cards, as in specification 006, FR-006. The lock symbol MUST disappear when the pointer leaves the control point.
- **FR-015**: A press on an editable control point MUST NOT change the selection. A control point MUST have priority over a curve or an element body at the same pointer position.

#### Drag to move or transform

- **FR-016**: A drag starts when the user holds the primary mouse button on an editable control point and moves the pointer past the drag threshold.
- **FR-017**: During a drag, the application MUST update the grabbed element on each frame. These items MUST also update on each frame:
  - each element that shares the moved sketch point,
  - each dimension label of the changed geometry,
  - each projection of the changed geometry on the page.
- **FR-018**: The drag position MUST follow the grid snap rule of specification 005, FR-006. With Snap grid on, the drag position is the nearest grid intersection. With Snap grid off, the drag position is the free pointer position. The cursor marker, the page strip coordinates and the moved control point MUST agree.
- **FR-019**: A drag MUST change the element as follows:
  - Point: the point moves to the drag position.
  - Line vertex: the grabbed vertex moves to the drag position. The opposite vertex stays at its position.
  - Circle midpoint: the midpoint moves to the drag position. The radius stays the same.
  - Circle circumference point: the radius becomes the distance from the midpoint to the drag position. The midpoint stays at its position.
  - Arc midpoint: the full arc moves with the midpoint. The radius and both angles stay the same.
  - Arc start vertex: the start vertex moves to the drag position. The radius and the start angle change. The end vertex stays on the end angle at the new radius.
  - Arc end vertex: the end angle becomes the direction from the midpoint to the drag position. The midpoint, the radius and the start vertex stay the same.
  - Polygon midpoint: the polygon moves to the drag position. The radius, the number of sides and the rotation stay the same.
  - Polygon corner vertex: the radius and the rotation change so that the grabbed corner is at the drag position. The midpoint and the number of sides stay the same.
- **FR-020**: If a drag position gives an invalid element, the element MUST keep its last valid state of the drag. These states are invalid:
  - a line of zero length,
  - a radius of 0 mm or less,
  - an angle at the exact midpoint (the angle has no value),
  - an arc with equal start and end angles.
- **FR-021**: A release of the primary mouse button MUST commit the drag as one project change. If the final geometry equals the geometry from before the drag, the project MUST stay unchanged.
- **FR-022**: `Esc` before the release MUST cancel the drag. The cancel MUST restore the exact geometry and the project change status from before the drag.
- **FR-023**: A change of the active layer, the page, the project or the tool MUST cancel the drag, as in FR-022.

#### Non-editable geometry

- **FR-024**: These elements are non-editable:
  - an element with the locked state,
  - an element on a locked layer,
  - an element in a locked layer group,
  - projected geometry.
- **FR-025**: A press or a drag on a control point of a non-editable element MUST NOT change the project. The project change status MUST stay the same.

#### Scope limits

- **FR-026**: This feature MUST NOT join, merge, or snap a control point to a different element or a different control point. A drop of a control point on another control point MUST only move the grabbed control point.
- **FR-027**: A drag MUST NOT add, remove or replace sketch points, elements or constraints. It MUST change only positions and values of the grabbed element and of the elements that share the moved sketch point.

### Key Entities *(include if feature involves data)*

- **Control point**: A position of a selected element that the canvas shows as a dot and that the user can grab. It is a sketch point (point, line vertex, arc vertex, midpoint) or a position that the element values define (circle circumference point, polygon corner vertex).
- **Control point set**: The fixed list of control points of one element type (FR-002).
- **Hover state**: The look of a control point while the pointer is within the picking tolerance.
- **Non-editable look**: The look of a control point of a non-editable element.
- **Drag**: The time from the press on a control point, past the drag threshold, to the release or the cancel. A drag gives at most one project change.
- **Drag position**: The position that the drag uses on each frame: the nearest grid intersection with Snap grid on, or the free pointer position.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For each of the 5 element types, the canvas shows the number of control points in FR-002. These numbers are 1, 2, 2, 3 and `n + 1`.
- **SC-002**: At the lowest and the highest zoom level, the screen size of a control point differs by no more than 1 screen point.
- **SC-003**: In 100% of the cursor tests, the canvas shows the cursor of FR-012 to FR-014. The tests include the open-hand cursor, the closed-hand cursor, and the standard pointer with the lock symbol for each of the 4 non-editable cases.
- **SC-004**: The test sketch has 1 000 elements. During a drag, the grabbed element, its shared elements and its projections update in the frame of the pointer movement.
- **SC-005**: For all acceptance scenarios of story 3, the final positions and values agree with the specified values to 0.001 mm.
- **SC-006**: The cancel tests are `Esc`, a layer change, a page change, a project change and a tool start. In 100% of them, the geometry and the project change status equal their state before the drag.
- **SC-007**: In 100% of the tests on non-editable geometry, the number of changed points, elements and project changes is zero.
- **SC-008**: A user can move the end vertex of a selected line to a new grid position with 1 press, 1 movement and 1 release.

## Assumptions

- **Circle control points (user review)**: A circle has 2 control points: the midpoint and one circumference point at 0 degrees. The circumference point gives a direct change of the radius. The user can choose "midpoint only" at the specification approval. Then the circle has 1 control point, and a radius change needs the properties panel.
- The circumference point of a circle and the corner vertices of a polygon are not sketch points. Other elements cannot share them. These positions are sketch points: the midpoint of a circle, an arc or a polygon, and the vertices of a line or an arc (specification 004, FR-007).
- A move of a shared sketch point moves all elements that refer to it (specification 004, FR-007). A drag of the arc midpoint also moves the start vertex and the end vertex of the arc. Elements that share these vertices follow them.
- The constraint solver does not exist yet. A drag does not solve constraints. Constraints keep their references and values. A later specification adds the solver behaviour during a drag.
- An undo and redo function does not exist yet. A commit marks the project as changed, as each other edit does. A later specification adds the drag to the undo history.
- The selection rules of specification 004, FR-064 and FR-065, stay the same. A click selects only geometry of the active sketch. Shift adds or removes an element.
- The picking tolerance for a control point is 6 screen points from its centre. The control point dot has a diameter of 8 screen points and a hover diameter of 10 screen points. The drag threshold is 3 screen points. The plan can adjust these values to the current picking rules of the canvas.
- The control point colours come from the theme. The editable look is a light fill with a dark outline. The non-editable look is a hollow dot in a dimmed colour.
- The open-hand cursor and the closed-hand cursor are the standard system cursors for grab actions. The lock symbol is the same lock glyph that the layers panel uses. The feature adds no new icon files.
- Construction geometry has the same control points and the same drag as other geometry. Only the lock state controls editability. For example, the `Construction` layer of the `Mounting plate` sample is locked, so its control points show the lock symbol.
- Elements of the selection can come from one sketch only (specification 004, FR-064). A drag moves only one control point at a time. A drag of all selected elements together is out of scope.
- These actions are out of scope for this specification. A future specification can add them:
  - the join of a control point to a control point of a different element (a drop on a vertex),
  - snap to geometry and merge of points,
  - the addition or removal of vertices,
  - a change of the number of polygon sides,
  - numeric entry during a drag,
  - a drag of the element body.
- This feature adds no ribbon command. The catalogue and specification 002 stay unchanged.
