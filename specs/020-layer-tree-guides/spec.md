# Feature Specification: Layer tree guide lines and row actions

**Feature Branch**: `020-layer-tree-guides`

**Created**: 2026-12-23

**Status**: Implemented. The user approved this specification on 2026-12-23, tested the stories and approved the merge on 2026-12-23.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-004: a click on an element clears the selection of its layer. The open and close rules stay the same.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed by [specification 028](../028-selected-row-highlight/spec.md)**, FR-006: a click on a closed row that contains a selected item only opens the row. The selection stays.

**Input**: User description (2026-12-23):

> 1. Make layer tree indents clearer by introducing a glowing vertical line left to the children outgoing from their parent. lines can run in parallel if needed.
> 2. Move the eye symbol to a trailing position. Replace it with the grab field.
> 3. Make the parent expand on selection. Leave the children count indicator but remove the button style and behavior. Reason: selecting a layer/parent is an active intent to work on it or its children. Collapse the group on a second click.

## Clarifications

### Session 2026-12-23

- Q: Which colour must the guide lines have? → A: The class colour of the parent. The user compared it with ice blue in a preview.

## Terms

- A **parent** is a row that can contain other rows: a group, a layer or a profile.
- A **guide line** is the vertical line that connects an open parent with its children.
- The **row body** is the part of a row that is not a control. The controls are the grip, the lock and the eye.

## User Scenarios & Testing

### User Story 1 - See which rows belong to a parent (Priority: P1)

The user wants to see the children of each parent without a comparison of small indents.

**Why this priority**: The indent of 4 points is difficult to see. This is the primary problem in the request.

**Independent Test**: Open the Flange 01 sample. Open Flange and Profile. Follow each guide line from its parent to its last child.

**Acceptance Scenarios**:

1. **Given** an open parent with children, **When** the panel shows it, **Then** a glowing guide line starts at the lower edge of the parent row. The line is to the left of the children and ends at the lower edge of the last visible descendant.
2. **Given** an open layer in an open group, **When** the panel shows the geometry rows, **Then** the guide lines of the group and the layer are parallel. The lines do not touch.
3. **Given** a closed or empty parent, **When** the panel shows it, **Then** it has no guide line.
4. **Given** a selected, hovered or referenced row, **When** the panel shows it, **Then** the row box does not cover a guide line.

### User Story 2 - Open and close a parent with its row (Priority: P1)

The user selects a parent to work on it or on its children. The same click must show the children.

**Why this priority**: This removes a separate action from the most frequent task in the panel.

**Independent Test**: Open the Flange 01 sample. Click Holes two times. Then click Profile, Holes and Profile again.

**Acceptance Scenarios**:

1. **Given** a closed parent that is not selected, **When** the user clicks its row body, **Then** the parent is selected and opens.
2. **Given** an open parent that is selected, **When** the user clicks its row body again, **Then** the parent closes and stays selected.
3. **Given** a closed parent that is selected, **When** the user clicks its row body, **Then** the parent opens and stays selected.
4. **Given** an open parent that is not selected, **When** the user clicks its row body, **Then** the parent is selected and stays open.
5. **Given** a parent with children, **When** the user clicks the count, **Then** the result is the same as a click on the row body.
6. **Given** two layers, **When** the user selects one with the modifier for multiple selection, **Then** no parent opens or closes.

### User Story 3 - Use the grip and the eye in their new positions (Priority: P2)

The user wants the grip at the start of the row and the eye at the end.

**Why this priority**: The change improves the row layout. The tree operates without it.

**Independent Test**: Open the Flange 01 sample. Hide Holes with the eye. Move Holes out of Flange with the grip.

**Acceptance Scenarios**:

1. **Given** a group, layer or profile row, **When** the panel shows it, **Then** the sequence is: grip, lock, type icon, name, count, eye.
2. **Given** a geometry row, **When** the panel shows it, **Then** the sequence is: grip, type icon, name, eye.
3. **Given** rows at different depths, **When** the panel shows them, **Then** all eyes are in one vertical column at the right.
4. **Given** a row in a group, **When** the user drags the grip straight down to the end of the group, **Then** the row stays at its depth. If the user moves the pointer to the left, the row goes to an outer level.

### Edge Cases

- **Double-click**: it has no special function. The two clicks have the result of two single clicks.
- **Tool that waits for a source layer**: a click on a layer selects the source and does not open or close the layer. A click on a group opens or closes it, but does not select it.
- **Tool that blocks the selection without a source choice**: a click on a parent only opens or closes it.
- **Multiple selected layers**: a click without the modifier selects only the clicked layer. If the layer was closed, it opens. It does not close.
- **Selection on the canvas**: it does not open or close a parent.
- **Selected child in a closed parent**: the selection stays. The closed parent gets the selection look, but it is not selected ([specification 028](../028-selected-row-highlight/spec.md), FR-001).
- **Long name or deep tree**: the name becomes shorter. The grip, lock, count and eye stay visible.
- **Drag**: a press on the grip does not select, open or close a row. A closed parent stays closed during a drag.
- **Hidden parent**: its guide line stays visible, because it shows structure and not visibility.

## Requirements

### Functional Requirements

**Guide lines**

- **FR-001**: Each open parent with a minimum of one child MUST have one guide line. A closed or empty parent MUST NOT have a guide line.
- **FR-002**: The line MUST start at the lower edge of the parent row and end at the lower edge of its last visible descendant. It MUST be in the indent to the left of the children.
- **FR-003**: Guide lines of different levels MUST be parallel, with one line for each open ancestor. They MUST NOT touch each other or a row box.
- **FR-004**: The line MUST have a steady soft glow without motion. Its colour MUST be the class colour of its parent: violet for a group, orange for a layer and lime for a profile.
- **FR-005**: The indent of each level MUST increase from 4 to 12 points. The root rows MUST keep their inset of 4 points.
- **FR-006**: A guide line MUST NOT react to the pointer.

**Row layout**

- **FR-007**: The grip MUST be the first control of each row. The eye MUST be the last control of each row, at the right edge.
- **FR-008**: The lock, the type icon, the name and the "Open" label of a profile MUST keep their sequence. The count MUST be directly before the eye.
- **FR-009**: The grip and the eye MUST keep their functions, tooltips, disabled states and minimum sizes.
- **FR-010**: The drop depth MUST agree with the visible indent. A vertical drag of the grip MUST keep the depth of the row, if that depth is valid at the target.

**Count**

- **FR-011**: The count MUST be plain dim text without a border, a fill, a hover effect or a separate action. It MUST be part of the row body.
- **FR-012**: The count MUST show the number of direct children without a "+" or "−" sign. It MUST show in the open and the closed state. An empty group or layer MUST show 0.

**Open and close**

- **FR-013**: A click on the row body of a parent MUST obey this table:

| Selected before the click | State before the click | Result |
|---|---|---|
| No | Closed | Selected and open |
| No | Open | Selected, stays open |
| Yes | Closed | Stays selected, opens |
| Yes | Open | Stays selected, closes |

- **FR-014**: FR-013 MUST apply to groups, layers and profiles. An empty parent MUST only become selected.
- **FR-015**: A click with a selection modifier MUST change only the selection.
- **FR-016**: The keyboard action on a focused row MUST have the same result as a click.
- **FR-017**: While a tool is active, the panel MUST obey the two tool rules in Edge Cases. The user MUST be able to reach each layer in a closed group.
- **FR-018**: The tooltip and the accessible information of a parent MUST tell if it is open or closed.
- **FR-019**: The open or closed state MUST NOT change the project file or the unsaved mark. The initial states MUST stay: groups are open, layers and profiles are closed.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 007 | FR-004, separate disclosure control | FR-013 replaces it |
| 011 | FR-002, no tree lines | FR-001 permits guide lines. Chevrons stay excluded |
| 011 | FR-007 and FR-008, pill and grip at the right | FR-007, FR-011 and FR-013 replace them |
| 015 | FR-007, glow only for active controls | FR-004 adds the guide lines |
| 015 | FR-012 and FR-013, disclosure button, double-click, 4-point indent | FR-005 and FR-013 replace them |
| 017 | FR-012, 4-point indent and pill beside the grip | FR-005 and FR-008 replace them |
| 019 | FR-030, disclosure pill of a profile | FR-011 and FR-013 replace it |

## Success Criteria

- **SC-001**: In a tree with four levels, each child row has one guide line for each of its ancestors, and no line touches a row box.
- **SC-002**: One click on a closed parent makes it selected and shows its children. Before this feature, two separate actions were necessary.
- **SC-003**: All four cases of FR-013 give the correct result for a group, a layer and a profile.
- **SC-004**: At the minimum window size and four levels, each grip, lock, count and eye is fully visible.
- **SC-005**: All drag tests of specifications 011 and 019 pass with the grip in its new position.
- **SC-006**: Each guide line has a contrast of 3:1 or more against the card.

## Assumptions

- The indent of 12 points gives sufficient space for a line and its glow.
- "Parent" includes profiles, because a profile has children in the tree.
- The user must select the open parent before a click closes it. This agrees with "Collapse the group on a second click".
- Flange 01 is the reference sample. The Mounting plate sample supplies profiles for the fourth level.
- These items are out of scope: animation, "open all" and "close all" commands, and saved open states.
