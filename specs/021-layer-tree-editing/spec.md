# Feature Specification: Edit items in the layer tree

**Feature Branch**: `021-layer-tree-editing`

**Created**: 2026-12-23

**Status**: Implemented. The user approved this specification on 2026-12-23 and approved the merge on 2026-12-23.

**Changed by [specification 022](../022-undo-redo/spec.md)**, FR-019 and FR-020: a deletion opens no question. This replaces FR-015. A notice gives the number of lost projections.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: User description (2026-12-23):

> 1. Make the Layers tree view resizable in width.
> 2. Make components deletable via a context menu
> 3. remove the grab icon from the layers title row as it is of no use.
> 4. Use CMD/Ctrl for selecting multiple elements unordered and Shift-Click to select all elements between the first selection and the last selection.
> 5. Make renaming an layer list item possible by a) context menu "rename" which enables an inline edit b) by the properties panel when selected in the "name" field. Make sure the displayed name and the name property stay in sync.

## Clarifications

### Session 2026-12-23

- Q: Undo does not exist. When must a warning appear before a deletion? → A: For groups and layers with contents, for profiles, and for two or more items.
- Q: What must Delete do with a profile? → A: It also deletes the elements of the profile. Elements that a different profile uses stay.
- Q: Must the grip mark of the Properties card go away too? → A: Yes. Both cards have the same title row.
- After the first user test: a Shift-click must keep the gaps in the selection, as in macOS. This changes FR-002 and FR-003.

## Terms

- An **item** is a row of the layer tree: a group, a layer, a profile or a geometry element.
- A **tree node** is a group or a layer. A **sketch item** is a profile or a geometry element.
- The **anchor** is the item from which Shift selects a range.
- The **command key** is Command on macOS and Ctrl on Windows and Linux.

## User Scenarios & Testing

### User Story 1 - Select many items (Priority: P1)

The user wants to select single items in any sequence, or all items between two rows.

**Why this priority**: Delete uses this selection. The current selection rules are different for layers, groups and geometry.

**Independent Test**: Open Flange 01 and open Holes. Click Hole 01, then Shift-click Hole 04. Then Command-click Hole 02.

**Acceptance Scenarios**:

1. **Given** a selected item, **When** the user clicks a second item with the command key, **Then** both items are selected. A second such click removes the item from the selection.
2. **Given** a selected element, **When** the user Shift-clicks another element of the same layer, **Then** all visible sketch items between the two rows are selected, with both ends.
3. **Given** a range, **When** the user Shift-clicks a different row, **Then** the new range starts at the same anchor and replaces the old range. All items outside the old range stay selected.
4. **Given** a selected layer, **When** the user Shift-clicks a group or a different layer, **Then** all visible groups and layers between the two rows are selected. Geometry rows between them are not selected.
5. **Given** a selected element, **When** the user clicks a layer or a group, **Then** the element is not selected.
6. **Given** the selected rows 1 to 4, **When** the user removes row 2 with the command key and then Shift-clicks row 6, **Then** the rows 1, 3, 4, 5 and 6 are selected.
7. **Given** the selected row 1, **When** the user adds row 3 with the command key and then Shift-clicks row 5, **Then** the rows 1, 3, 4 and 5 are selected.

### User Story 2 - Delete items (Priority: P1)

The user wants to remove wrong or old parts of the drawing.

**Why this priority**: Today, the user cannot delete an element, a layer or a group.

**Independent Test**: Open a copy of Flange 01. Delete Hole 01. Select Hole 02 to Hole 04 and delete them. Delete the layer Holes.

**Acceptance Scenarios**:

1. **Given** an item that is not selected, **When** the user right-clicks its row, **Then** only this item is selected and the context menu opens. The menu contains Rename and Delete.
2. **Given** three selected items, **When** the user right-clicks one of them, **Then** the selection stays and the menu shows "Delete 3 Items".
3. **Given** a layer with geometry, **When** the user selects Delete, **Then** a warning gives the name and the number of elements that go away. It tells the user that undo is not possible.
4. **Given** the warning, **When** the user selects Cancel or presses Esc, **Then** the project does not change.
5. **Given** a page with one layer, **When** the user opens the menu of this layer, **Then** Delete is disabled and its tooltip gives the reason.
6. **Given** selected geometry on the canvas, **When** the user right-clicks it, **Then** the canvas context menu also contains Delete with the same result.

### User Story 3 - Rename an item (Priority: P1)

The user wants names that describe the drawing.

**Why this priority**: Today, the user cannot change the name of a layer or a group.

**Independent Test**: Rename Holes in the tree. Read the name in the properties panel. Change it there and read it in the tree.

**Acceptance Scenarios**:

1. **Given** the context menu of one item, **When** the user selects Rename, **Then** the row shows a text field with the full name selected.
2. **Given** the text field, **When** the user presses Enter or clicks a different place, **Then** the item keeps the new name.
3. **Given** the text field, **When** the user presses Esc, **Then** the item has its old name again.
4. **Given** one selected layer or group, **When** the user looks at the properties panel, **Then** the panel shows its type and its name in an editable field.
5. **Given** a name edit in one of the two places, **When** the user types, **Then** the other place shows the same text at once.

### User Story 4 - Set the width of the Layers card (Priority: P2)

The user wants to read long names in a deep tree.

**Why this priority**: The larger indent of specification 020 leaves less space for the names.

**Independent Test**: Drag the right edge of the Layers card. Start the application again. Make the window small.

**Acceptance Scenarios**:

1. **Given** the Layers card, **When** the pointer is on its right edge, **Then** the pointer shows a horizontal resize symbol and the edge is highlighted.
2. **Given** this edge, **When** the user drags it, **Then** the card width follows the pointer between the minimum and the maximum.
3. **Given** a changed width, **When** the user starts the application again, **Then** the card has the same width.

### User Story 5 - See only marks that have a function (Priority: P3)

The user does not want a grip that does nothing.

**Independent Test**: Look at the title row of each side card.

**Acceptance Scenarios**:

1. **Given** the Layers card and the Properties card, **When** the application shows them, **Then** their title rows have no grip mark. The Add layer button is at the right end of the Layers title row.

### Edge Cases

- **Shift-click without an anchor**: it selects only the clicked row. The same applies if the anchor does not exist, is not visible, or is of the other kind (tree node or sketch item).
- **Element of a different layer**: a selection contains sketch items of one layer only. A click with the command key or Shift on an element of a different layer starts a new selection there.
- **Element in two profiles**: the selection contains it one time. All its rows look selected.
- **A selected group with a selected child**: Delete removes the child one time. The warning counts it one time.
- **All layers of the page selected**: Delete is disabled, because a page must have one or more layers.
- **Locked items**: Rename and Delete are disabled if an item or one of its parents is locked. Delete of a parent is also disabled if it contains a locked item.
- **Active layer deleted**: a different layer of the page becomes the active layer.
- **Projections**: if a source goes away, its projections in other layers show as lost. The warning tells the user this.
- **Line tool with a first point**: if its layer goes away, the Line tool drops the first point.
- **Active Project or Insert from Sketch tool**: Rename and Delete are disabled with "Stop the active tool first."
- **Empty name**: if the text is empty or has only spaces at the end of the edit, the item gets its old name again.
- **Equal names**: two items can have the same name, as today.
- **Row that goes away during a rename**: the rename stops.
- **Small window**: the card becomes narrower to keep space for the canvas. The saved width does not change.

## Requirements

### Functional Requirements

**Selection**

- **FR-001**: A click without a modifier MUST select only the clicked item and set the anchor. The open and close rules of specification 020, FR-013, stay the same.
- **FR-002**: A click with the command key MUST add the item to the selection or remove it. It MUST set the anchor.
- **FR-003**: A Shift-click MUST select all visible items of the same kind from the anchor to the clicked item, with both ends. It MUST replace only the range of the last Shift-click from this anchor. All other selected items and all gaps between them MUST stay. If the command key removed the anchor item, the range MUST start at the selected item between the gap and the click that is nearest to the click. If there is none, it MUST start at the row beside the gap. All gaps thus stay.
- **FR-004**: A selection MUST contain only tree nodes or only sketch items of one layer. Selection of one kind MUST clear the other kind.
- **FR-005**: The user MUST be able to select more than one group, also together with layers.
- **FR-006**: A click on a sketch item MUST make its layer active. A selected layer that is not alone in the selection MUST NOT change the active layer.
- **FR-007**: On the canvas, the command key and Shift MUST each add or remove an element. The canvas has no sequence for a range. A click on an empty place MUST clear the full selection, also tree nodes.
- **FR-008**: Group Layers MUST keep its rules. It is available only if all selected items are layers with the same parent.

**Context menu**

- **FR-009**: A right-click on an item MUST open its context menu. If the item is not selected, it MUST become the only selected item. The right-click MUST NOT open or close a parent.
- **FR-010**: The menu MUST contain Rename, Group Layers (if two or more layers are selected) and Delete, in this sequence. With two or more items, Rename MUST be disabled, and Delete MUST show the number of items.
- **FR-011**: A disabled command MUST give its reason in a tooltip.

**Delete**

- **FR-012**: Delete MUST remove all selected items as one project change. If one item cannot be deleted, the project MUST stay the same.
- **FR-013**: Delete of a group or a layer MUST remove all its contents. Delete of an element MUST follow specification 004, FR-016, and specification 019, FR-024.
- **FR-014**: Delete of a profile MUST also delete its elements. An element that a different, not deleted profile uses MUST stay. Dissolve Profile stays the command that keeps the elements.
- **FR-015**: Before the deletion of a group, a layer, a profile, or two or more items, a warning MUST show the name or the number of items, the number of elements that go away, lost projections, and "You cannot undo this." Its buttons are Cancel and Delete. One geometry element or one empty layer or group MUST go away without a warning.
- **FR-016**: The Delete key and the Backspace key MUST do the same as Delete, if no text field has the focus. The canvas context menu MUST contain the same command. Remove Projection keeps its behaviour for projected geometry.
- **FR-017**: After a deletion, the selection MUST be empty.

**Rename**

- **FR-018**: Rename MUST replace the name in the row with a text field that has the focus and the full text selected. Enter or a loss of focus MUST accept the name. Esc MUST restore the old name.
- **FR-019**: With one selected tree node, the properties panel MUST show its type, its name in an editable field and its number of children.
- **FR-020**: The tree, the text field and the properties panel MUST always show the same name, also while the user types.
- **FR-021**: The application MUST remove spaces at the start and the end of the name. An empty name MUST restore the old name, in both places.

**Card width**

- **FR-022**: The user MUST be able to drag the right edge of the Layers card. The minimum width is 240 points. The maximum is 560 points or the width that leaves 240 points for the canvas, whichever is smaller.
- **FR-023**: The width MUST be an application preference and not a part of the project. An invalid saved value MUST give the standard width of 272 points.
- **FR-024**: A drag of the edge MUST NOT select, move or draw on the canvas. The hit area of the edge MUST have a width of 12 points, because the gap has no space for more. This is an exception to specification 017, FR-009.

**Title row**

- **FR-025**: The title rows of the Layers card and the Properties card MUST NOT have a grip mark.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 002 | FR-023, grip mark in each side card | FR-025 removes it |
| 004 | FR-064, Shift in the layers panel | FR-002 and FR-003 replace it |
| 010 | Command-click keeps the geometry selection | FR-004 clears it |
| 012 | Shift on the canvas | FR-007 adds the command key |
| 015 | FR-014, a group selection excludes layers | FR-005 permits both |
| 017 | FR-009, hit areas of 28 points | FR-024 adds an exception for the card edge |

## Success Criteria

- **SC-001**: The user selects ten adjacent elements with two clicks.
- **SC-002**: The user deletes an element with two clicks, and a layer with its contents with three clicks.
- **SC-003**: After 1 000 random deletions, each project passes the validation of the file format, and it opens again after a save.
- **SC-004**: During a rename, the tree and the properties panel show the same text in 100% of the frames.
- **SC-005**: At the minimum window size, the card width leaves 240 points or more for the canvas.
- **SC-006**: A cancelled or refused deletion or rename leaves the project unchanged.

## Assumptions

- "Components" means all items of the tree: groups, layers, profiles and geometry elements.
- "First selection" means the anchor: the last item that the user clicked without Shift. If the canvas selected one element, this element is the anchor.
- The Delete key and the canvas menu are included, because they use the same function and the user expects the same result.
- Undo does not exist. A later specification for layer L4 adds it. The warning can then become unnecessary.
- These items are out of scope: undo, rename with a double-click or a key, selection across layers, constraints in the tree, and a resizable Properties card.
