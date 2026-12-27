# Feature Specification: Move elements into a different sketch

**Feature Branch**: `032-move-between-sketches`

**Created**: 2026-12-28

**Status**: Draft. It waits for the approval of the user.

**Input**: User description (2026-12-28):

> Moving an element into another sketch is not possible anymore

## Clarifications

### Session 2026-12-28

- The function did not exist before. Specification 011, FR-013 forbids it. The user wants it as a new feature.
- Q: What happens to a line that shares its end points with elements that stay? → A: Only the dragged elements move. They get their own end points at the same position. Connections and constraints to the elements that stay go away, and a notice tells the user.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds no term.

## Present state

The user can drag an element row up and down in its own sketch. A drag to a different sketch shows no target. Copy, Paste and Delete together have a similar effect, but they lose the projections of the element.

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

### Edge Cases

- **Locked element, locked source sketch or locked target sketch**: The app refuses the move. A locked target shows no highlight.
- **Hidden target sketch**: The move is possible. The element is then not visible, as the other elements of this sketch.
- **Projected element**: It cannot move, because it follows its source.
- **Element in a composed profile that does not move**: Its grip stays disabled. The user must first use Remove from Profile.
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
- **FR-010**: The drag in the same sketch MUST operate as before. For a selection of two or more elements, it MUST move all of them.

### Changes to earlier specifications

- Specification 011, FR-013 and story 4, scenario 3: an element can now move into a different sketch. The group and the page root stay forbidden.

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
