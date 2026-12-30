# Feature Specification: Common highlight of a constraint in the list and on the canvas

**Feature Branch**: `043-constraint-hover`

**Created**: 2026-12-30

**Status**: Implemented. The user approved this specification, the accent blue and the merge on 2026-12-30.

**Input**: User description (2026-12-30):

> Highlight the constraints on canvas when hovering over a constraint in the properties panel's constraint list and vice versa.
>
> DoD:
> - Hovering above a constraint in a selected element's constraint list (properties panel) lets the hovered-on constraint glow in the list and on canvas.
> - Hovering above a constraint of a selected element on canvas, lets the on-canvas and the list element glow.
> - Both also applies to elements that are locked in the layer tree as soon as those locked elements are selected via the layer tree.

## Present state

The pointer over a row of the constraint list highlights the related elements on the canvas and in the layer tree. The constraint symbol or the dimension on the canvas does not change. The pointer over a constraint symbol on the canvas shows only a tooltip. The user cannot see which symbol belongs to which row.

In the list, a green or a red glow around the symbol shows the state of the constraint (specification 037, FR-005).

## User Scenarios & Testing

### User Story 1 - From the list to the canvas (Priority: P1)

The user moves the pointer over a row of the constraint list. This row and the same constraint on the canvas glow.

**Why this priority**: An element can have many equal symbols. The user must find the correct one before a change or a deletion.

**Independent Test**: Select a line with two constraints. Move the pointer over the first row. The row and one symbol on the canvas glow. Move to the second row: the glow changes to the other symbol.

**Acceptance Scenarios**:

1. **Given** a selected element with constraints, **When** the pointer is over a row, **Then** the row and the symbol of this constraint on the canvas glow.
2. **Given** a row of a dimension, **When** the pointer is over it, **Then** the text of this dimension on the canvas glows. This also applies to a derived dimension.
3. **Given** the pointer over the value field, a button of a related element or the X of a row, **Then** the glow of this constraint stays.
4. **Given** a glow, **When** the pointer leaves the row, **Then** both glows go away.

### User Story 2 - From the canvas to the list (Priority: P1)

The user moves the pointer over a constraint on the canvas. This constraint and its row in the list glow.

**Why this priority**: The user requested both directions. The user can then change or delete the correct row.

**Independent Test**: Select a line with two constraints. Move the pointer over one symbol on the canvas. The symbol and its row glow, and the other row does not.

**Acceptance Scenarios**:

1. **Given** a selected element with constraints, **When** the pointer is over a constraint symbol, **Then** the symbol and its row glow. The present tooltip shows.
2. **Given** a dimension of the selected element, **When** the pointer is over its text, **Then** the text and its row glow.
3. **Given** a list that is longer than the panel, **When** the row of the constraint is not visible, **Then** the list scrolls until the row is visible.

### User Story 3 - Locked elements (Priority: P1)

The user selects a locked element in the layer tree. The highlight operates in both directions.

**Why this priority**: The user requested it. A locked element cannot change, but the user must be able to examine it.

**Independent Test**: Lock a line with two constraints and select it in the layer tree. Do the tests of stories 1 and 2. The results are the same.

**Acceptance Scenarios**:

1. **Given** a locked element that is selected in the layer tree, **When** the pointer is over a row or over a symbol, **Then** both glow as for an unlocked element.
2. **Given** an element in a locked sketch or a locked group, **Then** the same applies.
3. **Given** a locked element, **When** the user sees the glow, **Then** its value field and its X stay disabled with the present reason.

### Edge Cases

- **The symbol is not on the canvas**, because the element is outside the visible area or the space is full: Only the row glows. The view does not move.
- **Two or more elements, a sketch or a group are selected**: The panel shows no list. The constraint under the pointer glows only on the canvas.
- **A composed profile is selected**: The list shows the constraints of its elements, and the highlight operates in both directions.
- **A dimension is selected**: Its one row in the properties panel and its text on the canvas glow together.
- **A constraint is not satisfied**: The symbol keeps its warning colour, and the glow is around it.
- **The symbol of a refusal cause blinks**: The blink stays. In its dark phase, no glow shows.
- **A control point is above a symbol**: The control point has priority, as now. The constraint does not glow.
- **The pointer drags something, or a menu or a window is open**: No constraint glows.
- **A tool is active** (added after the review): The pointer on the canvas starts no glow, because it selects geometry for the tool. The pointer over a row still makes both glow, if the panel shows the list.
- **A symbol and the text of a dimension are at the same position** (added after the review): The dimension glows, because it also gets the click.
- **The constraint disappears while it glows**, for example with Undo: The glow goes away.
- **The user moves through the list with the keyboard**: The row with the focus does not glow. The present focus outline shows.

## Requirements

### Functional Requirements

- **FR-001**: The pointer over a row of the constraint list MUST make this row and the same constraint on the canvas glow. The complete row MUST react, with all its controls.
- **FR-002**: The pointer over a constraint symbol or the text of a dimension on the canvas MUST make it and its row in the list glow.
- **FR-003**: Only one constraint MUST glow at a time. The glow MUST start and end together with the pointer in both places.
- **FR-004**: The glow MUST be the accent blue of the selection. It MUST be different from the green and the red glow of the state. The state glow and the colour of the symbol MUST stay visible.
- **FR-005**: In the list, the glow MUST be around the complete row. On the canvas, it MUST be around the symbol, or around the text of the dimension. The glow MUST NOT change the size or the position of a row, a symbol or a text.
- **FR-006**: FR-001 and FR-002 MUST also apply to locked and projected elements, and to elements in locked or inactive sketches, if they are selected and the canvas shows their constraints.
- **FR-007**: If the row is not visible when the canvas starts the glow, the list MUST scroll until the row is visible. The pointer over the list MUST NOT scroll it.
- **FR-008**: The present behavior MUST stay: the highlight of the related elements, the tooltips, the rules that decide which symbols show, and the selection of a dimension with a click.
- **FR-009**: The pointer over the canvas MUST also highlight the related elements, as the pointer over the row does.
- **FR-010**: The glow MUST NOT change the project, make a step or appear in the SVG export.

### Changes to earlier specifications

- Specification 037: the row of the constraint under the pointer has a glow around it. The meaning of the state glow does not change.
- Specification 036, FR-008: the pointer still adds no symbols. It only highlights a visible one.
- Design catalogue: the rule "Keep icons and the sheet free of glow" gets an exception for the constraint under the pointer, because the user requested this glow.

## Success Criteria

- **SC-001**: In a selected element with 10 constraints, the user finds the symbol of each row, and the row of each visible symbol, without a click.
- **SC-002**: The two glows start in the same picture, or in the next one at the latest.
- **SC-003**: Stories 1 and 2 give equal results for an unlocked and a locked element.
- **SC-004**: With 100 constraints in the list, the pointer movement keeps 60 pictures each second on the reference Mac.

## Assumptions

- The glow has no animation.
- The layer tree does not get a new glow. It continues to highlight the related elements.
- The project file format does not change, and no new term is necessary.
