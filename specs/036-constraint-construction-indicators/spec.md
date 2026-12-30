# Feature Specification — Constraint and construction indicators

**Feature Branch** `036-constraint-construction-indicators`

**Created** 2026-12-28

**Status** Implemented on the feature branch. The user approved the specification on 2026-12-28.

**Changed by [specification 039](../039-dimension-constraints/spec.md)**. A dimension replaces the symbol of its constraint (FR-007 to FR-009).

**Input** Show constraint attachment and construction geometry in the layer tree. Use the selection to control the constraint symbols on the canvas.

## User Scenarios & Testing

### User Story 1 - Read the layer tree (Priority P1)

I want to identify construction geometry and constraints before I select an element.

**Independent test** Use a temporary copy of [Flange 01](../../assets/samples/README.md). Compare Outer edge with Pitch circle. Add a sketch with four lines. Set two lines to construction geometry. Add a Horizontal constraint to one line of each type.

**Acceptance scenarios**

1. With no selection, Outer edge has a solid icon. Pitch circle has a dashed icon. Neither row has a bar.
2. In the new sketch, the four rows match this table.

| Element | Icon | Bar between the icon and the name |
|---|---|---|
| Ordinary line | Solid | None |
| Line with a constraint | Solid | Solid vertical bar |
| Construction line | Dashed | None |
| Construction line with a constraint | Dashed | Solid vertical bar |

3. Select each row. The two indicators stay legible. Remove the last constraint. Only the bar disappears. Undo restores the bar.

### User Story 2 - Inspect constraints on the canvas (Priority P1)

I want to see all constraints of selected sketches. Then I want to examine one element without other symbols.

**Independent test** Add a rectangle to each of two visible sketches in one group. Each rectangle has four axis constraints. Keep the first sketch active.

**Acceptance scenarios**

1. Select the second sketch in the layer tree. Its four symbols appear. Select both sketches or their group. Eight symbols appear.
2. Select one composed profile. Only its four symbols appear. Select one side. Only its axis symbol appears.
3. Close the parent row without a change to the element selection. The canvas still shows one symbol.
4. Move the pointer over the other rectangle. No extra symbol appears. Clear the selection. All ordinary symbols disappear, also under the pointer.

### Edge Cases

- Select a group and one of its sketches together. Each constraint appears once.
- Hide one sketch. Its symbols disappear. Lock a visible sketch. Its symbols remain available for inspection.
- Select both lines of one Perpendicular constraint. Both rows have a bar. The canvas shows one symbol.
- A common end point alone adds no bar. If a constraint refers to that point, each element that uses it has a bar.
- If a command fails, the temporary warning can show symbols outside the selection. After dismissal, the selection rule applies again.

## Requirements

### Functional Requirements

- **FR-001** Each visible element row must show a dashed shape icon for construction geometry. Other elements must keep their solid shape icons. Preserve the shape and class colour rules. The user chose option A in the [design study](preview.html).
- **FR-002** Show one solid vertical bar between the icon and the name if the element has one or more constraints. Otherwise leave the same space empty. Align names at the same depth.
- **FR-003** Use the canvas constraint colour for the bar. If any attached constraint has the state “Not satisfied”, use the canvas warning colour. Include constraints with the state “No effect yet”. Give the state and count in the row tooltip.
- **FR-004** Count each constraint once per element if it refers to the element or one of its points. Apply the same rule to each occurrence of the element. Do not copy a member bar to a parent row.
- **FR-005** Keep the indicators visible on selected, locked and inactive rows and on rows for hidden geometry. Preserve the row controls and the tree guides. Update both indicators after each change, Undo and Redo.
- **FR-006** For selected sketches, show all constraints of their visible elements. Include every visible sketch below each selected group. Tree expansion and sketch activation must have no effect on this scope.
- **FR-007** For selected elements, show only their attached constraints. Include the members of each selected composed profile. A parent highlight alone must never extend the selection.
- **FR-008** With no selection, show no ordinary constraint symbols. Pointer movement alone must never add symbols. Keep the tooltips of visible symbols. See [specification 043](../043-constraint-hover/spec.md) for the glow of a visible constraint.
- **FR-009** Show each constraint once if at least one visible participant is in scope. Preserve the symbol size, separation, colours and refusal warnings from [specification 033](../033-constraint-solver/spec.md).
- **FR-010** The indicators must leave geometry, edit permissions, project files and export output unchanged.

### Key Entities

- A sketch element has a construction state. Its constraints can refer to the element or its points.
- The selection determines which elements supply constraint symbols. The active sketch determines where the user can edit geometry.

## Success Criteria

### Measurable Outcomes

- **SC-001** A reviewer can identify all four combinations in Story 1 without a click or a tooltip at 80%, 100% and 200% interface size.
- **SC-002** The two rectangles give 4, 8, 4, 1 and 0 symbols in the sequence in Story 2. No pointer movement adds a symbol.
- **SC-003** In the shared constraint test, the reviewer counts two bars and one symbol. After deletion and Undo, both counts return to their initial values.
- **SC-004** A comparison of the same page before and after the selection sequence shows no change to the project or its SVG export.

## Assumptions

- This proposal replaces the pointer rule in specification 033, Story 4 and FR-020. FR-025 still applies to refused commands.
- A composed profile limits the canvas view to its members and its own constraints. A sketch or group gives the wider view.
- The bar answers whether the element has a constraint. It does not indicate that the element has no freedom of movement.
