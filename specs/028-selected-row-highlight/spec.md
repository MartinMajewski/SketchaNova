# Feature Specification: Highlight the full row of a selection in the layer tree

**Feature Branch**: `028-selected-row-highlight`

**Created**: 2026-12-27

**Status**: Approved. The user approved this specification on 2026-12-27: fill the closed row.

**Input**: User description (2026-12-27), with two screenshots:

> When selecting a sketch element in the drawing area only the title is highlighted in the layer view. On mouse hover the entire tree item is highlighted. A selected object should be highlighted in full in the layer tree to keep the visual clues consistent. Only the color should differ to indicated the difference between pure hovering and active selection

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds no term. In this specification:

- The **selection look** is the fill and the glow that a selected row already has.
- The **hover look** is the fill and the edge of a sketch row while the pointer is on its geometry on the canvas (specification 013, reference highlight).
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

### Edge Cases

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
- **FR-005**: The tree MUST NOT open or scroll because of a selection.

### Changes to earlier specifications

- Specification 013: a closed row can have the selection look because of its contents.
- Specification 015 (data model) and specification 020 (edge case "Selected child in a closed parent"): a closed parent had no selection look from a child. FR-001 replaces this rule.

## Success Criteria

- **SC-001**: After each selection on the canvas, at least one visible or scrollable row of the layer tree has the selection look on its full box.
- **SC-002**: A tree with 10 000 rows keeps its present speed (specification 024, SC-005).

## Assumptions

- The two present colours stay: `accent_soft` with a glow for the selection, and `reference_fill` for the hover.
