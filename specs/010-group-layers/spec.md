# Feature Specification: Group layers from the Layers panel

**Feature Branch**: `010-group-layers`

**Created**: 2026-12-16

**Status**: Implemented. The user approved this specification on 2026-12-16. The user approved nonadjacent siblings and placement at the topmost selected row.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-004 and FR-010: a selection of layers clears the geometry selection. Group Layers stays visible for layers with different parents, and it is disabled with a reason.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: Select more than one layer at the same level. Use a right-click menu to group the selected layers under a new parent node.

## User Scenarios & Testing

### User Story 1 - Group sibling layers (Priority: P1)

The user wants to organize related sketches under one group. A sibling layer shares the same immediate parent. Layers at the root of one page are siblings.

**Independent test** — Start with three sibling layers. Select the first two. Right-click either selected layer and choose **Group Layers**.

1. Click a layer name or its icon to select that layer and activate its sketch.
2. On macOS, Command-click another layer to add it to the selection. On Windows or Linux, use Ctrl-click. Repeat the gesture to remove a layer.
3. Each selected layer has a visible selection mark. The user can still identify the active sketch. A modifier click changes only the layer selection.
4. A right-click on a selected layer keeps the full selection. The menu offers **Group Layers** when the selection contains at least two eligible sibling layers.
5. The command creates one expanded group at the position of the topmost selected layer in the displayed tree. The selected layers become its direct children in their original display order.
6. The third layer stays under its original parent. The active sketch stays active. The grouped layers keep their names, geometry and individual disclosure states.

### User Story 2 - Group within an existing group (Priority: P1)

The user can organize a branch of the tree without moving layers from another branch.

**Independent test** — Expand two groups on one page. Select a layer from each. Inspect the menu, then select two layers from the first group and run the command.

1. Two layers at the same depth in different groups do not qualify. The menu offers no executable group command.
2. Two layers inside the same group qualify. Their new parent appears inside that group.
3. If an active tool blocks changes to the layer tree, the user cannot run the command.
4. After a save and fresh open, the group, its children and their order match the saved tree. The existing group controls apply to all its children.

### Edge Cases

- A right-click on an unselected layer targets that layer alone. It cannot group a previous selection elsewhere.
- A single layer, a geometry selection or a group header cannot provide the required layer selection.
- For nonadjacent siblings, the selected layers move together at the topmost selected position. The other siblings keep their relative order.
- A page or project switch cannot include layers from the prior view in a group operation.
- Closing the menu without choosing the command leaves the project unchanged.

## Requirements

- **FR-001** — Support multiple selected layer rows in the Layers panel, independently of geometry selection and the one active sketch.
- **FR-002** — Offer **Group Layers** through the context menu of a selected layer. Require at least two sibling layers on one page and permission to change the tree.
- **FR-003** — Apply the command as one project change. If the selection becomes invalid, preserve the original tree.
- **FR-004** — Add a visible, unlocked parent under the common parent. Give it the first available sibling name in the sequence Group 1, Group 2 and so on.
- **FR-005** — Move the existing layers with their sketches and references. Preserve visibility, locks, projection links and the active layer.
- **FR-006** — Preserve the relative order of selected layers and of unselected siblings. Apply the topmost placement rule from story 1.
- **FR-007** — Show the new group expanded after the command. Clear the multi-selection after success. Keep the active sketch indication.
- **FR-008** — Save and reopen the resulting hierarchy using the existing project file behaviour.

## Success Criteria

- **SC-001** — Grouping two of three sibling layers increases the group count by one and preserves the layer count.
- **SC-002** — With rows A, B, C and D from top to bottom, grouping A and C produces Group 1, B and D. Group 1 contains A then C.
- **SC-003** — Selections across parents, selections with fewer than two layers and blocked tool states produce zero tree changes.
- **SC-004** — After save and reopen, the grouped layers retain their sketches, projection references and relative order.

## Assumptions

- The first version groups layer rows. Existing groups can serve as parents. Grouping group rows, ungrouping and manual reordering are separate operations.
- Nonadjacent layers can be grouped. This can change their drawing order relative to an intervening layer.
- [Spec 002](../002-ribbon-structure/spec.md) places tree commands in the Layers panel. [Spec 007](../007-layer-tree-contents/spec.md) defines layer disclosure and row actions.
