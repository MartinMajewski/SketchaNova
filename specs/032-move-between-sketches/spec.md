# Feature Specification: Move elements between sketches and profiles

**Feature Branch**: `032-move-between-sketches`

**Created**: 2026-12-28

**Status**: Approved. The user approved this specification on 2026-12-28.

**Input**: User description (2026-12-28):

> Moving an element into another sketch is not possible anymore

## Clarifications

### Session 2026-12-28

- The function did not exist before. Specification 011, FR-013 forbids it. The user wants it as a new feature.
- Q: What happens to a line that shares its end points with elements that stay? → A: Only the dragged elements move. They get their own end points at the same position. Connections and constraints to the elements that stay go away, and a notice tells the user.

- User (answer to the first draft): "Moving inside a composed profile should also be possible. Moving an element out of the composed profile removes the composed profile and flattens the layer hierarchy with its former members. A message warns the user before the dissolve action and undo makes everything undone."
- Q: Does "inside" mean a drag into a profile or a drag of its rows? → A: Both.
- Q: Does the profile also dissolve if it is still closed, for example after a bore goes out of a plate? → A: No. It dissolves only if it is not closed after the drag.
- Q: Does the command Remove from Profile have the same rule? → A: Yes.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds no term.

## Present state

The user can drag an element row up and down in its own sketch. A drag to a different sketch shows no target. Copy, Paste and Delete together have a similar effect, but they lose the projections of the element.

The rows in a composed profile have the sequence of the outline, and their grips are disabled. If the user removes an edge with Remove from Profile, the profile stays and shows "Open".

## User Scenarios & Testing

### User Story 1 - Drag an element into a different sketch (Priority: P1)

The user drags the grip of an element row to a different sketch of the page and releases it.

**Independent Test**: Make two sketches with one line each. Drag the first line into the second sketch. The second sketch has two lines, and both lines have the same position on the canvas as before.

**Acceptance Scenarios**:

1. **Given** an open target sketch, **When** the user drags an element between two of its rows, **Then** a bar shows the position, and the element gets this position in the drawing order.
2. **Given** a closed or an empty target sketch, **When** the user drags an element onto its row, **Then** the row has a highlight, and the element becomes the front element of this sketch.
3. **Given** a move, **When** it is complete, **Then** the element has the same position, name, style, fill and states. It is the selection, and the target sketch is the active sketch.
4. **Given** a move, **When** the user starts Undo one time, **Then** all parts are as before.
5. **Given** a drag, **When** the user presses Escape or releases outside a target, **Then** nothing changes.

### User Story 2 - Move more than one element (Priority: P1)

**Independent Test**: Select three lines. Drag the grip of one of them into a different sketch. All three move.

**Acceptance Scenarios**:

1. **Given** a selection of elements, **When** the user drags one of them, **Then** all selected elements move and keep their sequence.
2. **Given** a selection, **When** the user drags an element that is not selected, **Then** only this element moves.
3. **Given** a composed profile, **When** the user drags its row, **Then** the profile moves with all its elements and its fill.

### User Story 3 - Keep or release connections (Priority: P1)

**Independent Test**: Move one edge of a connected rectangle. The edge has its own end points in the new sketch, and the other three edges stay connected.

**Acceptance Scenarios**:

1. **Given** two connected lines, **When** the user moves both, **Then** they stay connected, and the constraints between them stay.
2. **Given** two connected lines, **When** the user moves one, **Then** each line has its own end point at the same position.
3. **Given** a constraint between a moved element and an element that stays, **When** the move is complete, **Then** the constraint goes away, and a notice gives the number of removed constraints.
4. **Given** a projection of the element in a third sketch, **When** the element moves, **Then** the projection stays and follows the element in its new sketch.

### User Story 4 - Move elements in a composed profile (Priority: P1)

**Independent Test**: Make a composed profile from a rectangle. Drag its lowest row to the top. The profile has the same elements and the same fill, and this line now draws in front of the other three.

**Acceptance Scenarios**:

1. **Given** an open row of a composed profile, **When** the user drags one of its elements up or down in it, **Then** the drawing order of the elements changes. The area and the fill do not change.
2. **Given** an element that is not in the profile, **When** the user drags it between the rows of the profile or onto its closed row, **Then** the element becomes a part of the profile, as with Add to Profile.
3. **Given** an element of a different sketch, **When** the user drags it into the profile, **Then** it moves into this sketch and into the profile in one step.

### User Story 5 - Take an element out of a composed profile (Priority: P1)

**Independent Test**: Drag one edge out of a filled rectangle. A message warns that the profile dissolves. After the confirmation, the sketch has four lines and no profile. One Undo brings the filled rectangle back.

**Acceptance Scenarios**:

1. **Given** a composed profile that is not closed without the dragged element, **When** the user releases this element outside the profile, **Then** a message names the profile and tells that the profile and its fill go away.
2. **Given** this message, **When** the user confirms it, **Then** the element moves and the profile goes away. All its other elements become rows of the sketch at the position of the profile.
3. **Given** this message, **When** the user cancels it, **Then** nothing changes.
4. **Given** a plate with a bore, **When** the user drags the bore out, **Then** the plate stays a composed profile with its name and fill. No message shows.
5. **Given** a ring from two circles, **When** the user drags one circle out, **Then** the other circle replaces the profile and gets its fill (specification 031, FR-010). No message shows.
6. **Given** a selected edge of a composed profile, **When** the user starts Remove from Profile, **Then** the same rules and the same message apply.
7. **Given** a completed move or command, **When** the user starts Undo one time, **Then** the profile, its fill, its elements and all positions are as before.

### Edge Cases

- **Locked element, locked source sketch or locked target sketch**: The app refuses the move. A locked target shows no highlight.
- **Hidden target sketch**: The move is possible. The element is then not visible, as the other elements of this sketch.
- **Projected element**: It cannot move, because it follows its source.
- **Profile that is open before the drag**: If it is still open without the element, it dissolves after the message.
- **Drag into a profile that does not permit the element**, for example a third edge at one end point, a point, a composed profile or a locked profile: The app refuses the move and gives the reason.
- **Added element that does not close an outline**: The profile shows "Open" until the outline is closed, as with Add to Profile. No message shows.
- **Element that two profiles use**: A drag out of one profile has no effect on the other one. If the element moves into a different sketch, the other profile keeps it, and the moved element is a copy.
- **Selection with elements of two or more profiles**: One message names all profiles that dissolve.
- **Delete of an edge**: No change. The profile stays and shows "Open", so that the user can close the outline again.
- **Two composed profiles with a common edge, and only one of them moves**: The moved profile gets a copy of the edge, so both profiles stay closed.
- **Target sketch that has a projection of the moved element**: This projection loses its source, because a sketch cannot project from itself. The same applies if the move would make a loop of projections. The present notice tells the user.
- **Element that a tool uses at this moment**: A drag is not possible while a tool is active, as before.

## Requirements

### Functional Requirements

- **FR-001**: The user MUST be able to drag an element row into each unlocked sketch of the same page, also into a sketch in a group.
- **FR-002**: The panel MUST show the target during the drag: a bar between rows, or a highlight on the row of a closed or empty sketch.
- **FR-003**: If the dragged element is a part of the selection, all selected elements MUST move together in their present sequence. If one of them cannot move, the app MUST refuse the move and give the reason.
- **FR-004**: A moved element MUST keep its geometry, name, style, fill, visible state and lock state.
- **FR-005**: Connections and constraints between the moved elements MUST stay. A common end point with an element that stays MUST become two points at the same position.
- **FR-006**: Constraints between a moved element and a part that stays MUST go away. A notice MUST give their number.
- **FR-007**: A projection of a moved element or of one of its points MUST continue to follow it, if the rules for projections permit it. Otherwise it MUST show as lost.
- **FR-008**: The complete move MUST be one step with the name "Move". On an error, the project MUST NOT change.
- **FR-009**: After the move, the moved elements MUST be the selection, and the target sketch MUST be the active sketch and be open in the tree.
- **FR-011**: The user MUST be able to drag the elements of a composed profile up and down in it. Its rows MUST show the drawing order, with the front element at the top. The area, the holes and the fill MUST NOT depend on this order.
- **FR-012**: A drag into a composed profile MUST add the element with the rules of Add to Profile. The bar or the highlight MUST show if the target is in the profile or beside it.
- **FR-013**: The user MUST be able to drag an element out of a composed profile, to a position in the same sketch or in a different sketch.
- **FR-014**: If a composed profile is not closed after a drag or after Remove from Profile takes elements out, it MUST go away. Its elements MUST become rows of the sketch at the position of the profile, in the same sequence. If the profile is still closed, it MUST stay.
- **FR-015**: Before a profile goes away because of FR-014, the app MUST show a message with the name of the profile and the effect. It MUST offer the confirmation and Cancel. Escape MUST cancel. Before the confirmation, the project MUST NOT change.
- **FR-010**: The drag in the same sketch MUST operate as before. For a selection of two or more elements, it MUST move all of them.

### Changes to earlier specifications

- Specification 011, FR-013 and story 4, scenario 3: an element can now move into a different sketch. The group and the page root stay forbidden.
- Specification 019, FR-022 and story 3, scenario 1: Remove from Profile dissolves a profile that is not closed any more, after a message.
- Specification 019, FR-030 and FR-032, and story 4, scenario 2: the rows in a profile show the drawing order, and their grips operate.
- Specification 022: a deletion still needs no question. The new message applies only to FR-014.

## Success Criteria

- **SC-001**: The move of one element needs one drag.
- **SC-002**: The canvas and the SVG export have the same shapes before and after a move. Only the drawing order can change.
- **SC-003**: After Undo, the project is equal to the project before the move.

## Out of scope

- A move to a different page or project. Copy and Paste does this.
- A menu command "Move to Sketch".
- The automatic opening of a closed sketch during a drag.

## Assumptions

- The project file does not change its format.
- The message has no option to hide it in the future.
