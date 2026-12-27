# Feature Specification: Highlight the full row of a selection in the layer tree

**Feature Branch**: `028-selected-row-highlight`

**Created**: 2026-12-27

**Status**: Implemented. The user approved the merge on 2026-12-27. The user approved this specification on 2026-12-27: fill the closed row. The user requested User Stories 2 to 4 after the first user test. The user approved them on 2026-12-27, with one change: a blocked click does not open or close the tree.

**Input**: User description (2026-12-27), with two screenshots:

> When selecting a sketch element in the drawing area only the title is highlighted in the layer view. On mouse hover the entire tree item is highlighted. A selected object should be highlighted in full in the layer tree to keep the visual clues consistent. Only the color should differ to indicated the difference between pure hovering and active selection

**Change request** (2026-12-27, first user test):

> 1. activating a sketch element in the drawing area should open the layer tree down to that element and highlight that element. Currently, only the collapsed sketch node is highlighted and after expanding the sketch node manually, the selected child will not be highlighted postmortem in the layer tree.
> 2. an active element cannot be deactivated by a plain click on another sketch element in an inactive sketch. Hovering over such an element just highlights the inactive sketch but leaves the aktive sketch and element untouched.
> 3. Command Click on a locked sketch or locked element should make the lock flash in the layer view. A closed lock should be colored in red for better visibility.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds no term. In this specification:

- The **selection look** is the fill and the glow that a selected row already has.
- The **hover look** is the fill and the edge of a row while the pointer is on its geometry on the canvas (specification 013, reference highlight).
- A **closed** row is a group, sketch or profile row that hides its contents.

## Present state

- If the row of a selected element is visible, its full box has the selection look.
- If the sketch of the element is closed, the element has no visible row. No box shows the selection. Only the name of the sketch is blue, because the sketch is active. This is the state in the screenshots.
- In the same tree, the hover look fills the full box of a closed sketch. A selection is thus less visible than a hover.

## User Scenarios & Testing

### User Story 1 - See the selection in the closed tree (Priority: P1)

The user selects an element on the canvas. The layer tree shows with a full box where this element is, also if its row is not visible.

**Why this priority**: This is the request of the user.

**Independent Test**: Open Flange 01. Close the sketch "Holes". Click a hole on the canvas and look at the row "Holes".

**Acceptance Scenarios**:

1. **Given** a closed sketch, **When** the user selects one of its elements on the canvas, **Then** the full box of the sketch row has the selection look.
2. **Given** a closed group that contains this sketch, **When** the user selects the element, **Then** the box of the outermost closed group has the selection look.
3. **Given** an open sketch and a closed profile, **When** the user selects an element of the profile, **Then** the box of the profile row has the selection look.
4. **Given** a visible row of the selected element, **When** the user looks at the tree, **Then** only the row of the element has the selection look, as before.
5. **Given** a selected element in one closed sketch, **When** the pointer is on geometry of a different sketch, **Then** both boxes are full. The colours show which box is the selection and which box is the hover.
6. **Given** a box with the selection look, **When** the user clears the selection, **Then** the selection look goes away. The active sketch keeps its blue name.

### User Story 2 - Open the tree to the selected element (Priority: P1)

The user selects an element on the canvas. The layer tree opens down to its row, scrolls to it and highlights it.

**Independent Test**: Open Flange 01 with a closed "Holes". Click a hole. "Holes" opens, and only the row of this hole has the selection look.

**Acceptance Scenarios**:

1. **Given** closed parents, **When** the user selects an element with a click or a right-click on the canvas, **Then** its groups, its sketch and its profiles open, and its row has the selection look.
2. **Given** a long tree, **When** the row of the element is outside the visible part, **Then** the tree scrolls until the row is visible.
3. **Given** a closed row that contains the selected element, **When** the user clicks this row to open it, **Then** it opens and the element stays selected. The next click on the row selects the row, as before.

### User Story 3 - Keep the selection on a click beside it (Priority: P1)

The user clicks an element of an inactive sketch without the command key. Nothing changes.

**Independent Test**: Select a hole. Click the outer circle of the inactive sketch "Profile". The hole stays selected, and "Holes" stays active.

**Acceptance Scenarios**:

1. **Given** a selected element, **When** the user clicks the line of an element of an inactive sketch, **Then** the selection and the active sketch do not change. This applies also to a locked element and to selected groups and sketches.
2. **Given** a selected element, **When** the pointer is on such an element, **Then** only the hover look shows (FR-012).
3. **Given** a selected element, **When** the user clicks an empty position, **Then** the selection is empty, as before.

### User Story 4 - See why a click does not select (Priority: P1)

The user clicks a locked element with the command key. The lock that prevents the selection flashes in the layer tree.

**Independent Test**: Lock "Profile". Click its outer circle with the command key. The lock of "Profile" flashes three times.

**Acceptance Scenarios**:

1. **Given** an element in a locked sketch, **When** the user clicks it with the command key, **Then** the lock of the sketch flashes. Nothing is selected.
2. **Given** a locked group or a locked profile, **When** the user does the same click, **Then** its lock flashes. If more than one lock applies, all of them flash.
3. **Given** a lock in a closed group or sketch, **When** the user does the same click, **Then** the lock position of the closed row that you can see flashes. The tree does not open or close.
4. **Given** a closed lock on a group, a sketch or a profile, **When** the user looks at the tree, **Then** the lock is red. An open lock stays gray.

### Edge Cases

- **Locked element of the active sketch**: the click with the command key also makes its lock flash. A plain click clears the selection, as before.
- **Line of an inactive sketch on a fill of the active sketch**: a plain click selects the profile with the fill (specification 026, FR-005).
- **Right-click on an element of an inactive sketch**: it clears the selection, as before. The context menu must not apply to an element that is not below the pointer.
- **Locked line on a fill of the active sketch**: with the command key, the line has priority. Its lock flashes, and the fill is not selected.
- **Locked element that is not a profile**: only a file can contain it. Its row shows the red lock, and the user can unlock it there.
- **Second click during a flash**: the flash starts again.
- **Selection by a command, Undo or Redo**: the tree does not open. The closed row has the selection look (FR-001).

- **Selected elements in more than one closed sketch**: each of these rows has the selection look.
- **Pointer on a row with the selection look**: the fill of the selection stays, and the edge shows the hover (specification 013, FR-010).
- **Selected group or sketch in a closed group**: the closed group has the selection look.
- **Element in more than one profile**: each closed profile that contains it has the selection look.
- **Active Project tool**: the tree shows only the choice of the tool (specification 024, FR-015).

## Requirements

### Functional Requirements

- **FR-001**: If a selected element, sketch or group has no visible row because a parent is closed, the outermost closed parent MUST have the selection look on its full box.
- **FR-002**: The selection look and the hover look MUST have different colours from the theme.
- **FR-003**: The look MUST NOT change the selection. Delete, Group and the properties panel MUST continue to apply to the selected element, not to the marked parent.
- **FR-004**: Assistive technology MUST NOT report the marked parent as selected.
- **FR-005**: A selection with a click or a right-click on the canvas MUST open all closed parents of the element and scroll its row into view. The parents MUST stay open. Other selections MUST NOT open the tree.
- **FR-006**: A plain click on a closed row that contains a selected item MUST open the row and keep the selection.
- **FR-007**: A click without the command key on the line of an element of an inactive sketch MUST NOT change the selection or the active sketch.
- **FR-008**: If a lock prevents the selection with the command key, each lock that applies to the element MUST flash three times in the layer tree. There MUST NOT be more than three flashes in one second.
- **FR-009**: The blocked click MUST NOT open or close a row of the tree. If a closed parent hides a lock, the outermost closed parent MUST flash in its place. The tree MUST scroll to the flash that is nearest to the element.
- **FR-010**: A closed lock in the layer tree MUST be red. Its contrast MUST be 3:1 or more on each fill of a row. The shape of the icon MUST continue to show the state without the colour.
- **FR-011**: The flash MUST NOT change the project, the selection or the undo steps.
- **FR-012**: If the pointer is on an element on the canvas, the row of this element MUST have the hover look. If a closed parent hides this row, the closed parent MUST have it. This applies to the active sketch, to inactive sketches and to locked elements. It MUST NOT open or scroll the tree. (Request of the user on 2026-12-27, after the merge. Before, only the row of an inactive sketch had the hover look.)

### Changes to earlier specifications

- Specification 013: a closed row can have the selection look because of its contents.
- Specification 015 (data model) and specification 020 (edge case "Selected child in a closed parent"): a closed parent had no selection look from a child. FR-001 replaces this rule.
- Specification 007 (User Story 1, "The layer stays collapsed while the user draws, selects or clears a selection"): FR-005 replaces this rule for a selection.
- Specification 013 (scope decision of User Story 2, "Geometry rows do not get this highlight"): FR-012 replaces this rule.
- Specification 013, FR-023: red also shows a closed lock.
- Specification 020, FR-013: FR-006 adds the exception for a row that contains a selected item.
- Specification 026, FR-003 and FR-004: FR-007 and FR-008 add what the click does.

## Success Criteria

- **SC-001**: After each selection on the canvas, at least one visible or scrollable row of the layer tree has the selection look on its full box.
- **SC-002**: A tree with 10 000 rows keeps its present speed (specification 024, SC-005).

## Assumptions

- The command key is Command on macOS and Control on Windows and Linux.
- The two present colours stay: `accent_soft` with a glow for the selection, and `reference_fill` for the hover.
