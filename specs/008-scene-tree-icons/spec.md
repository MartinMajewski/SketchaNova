# Feature Specification: Scene tree icons

**Feature Branch**: `008-scene-tree-icons`

**Created**: 2026-12-14

**Status**: Implemented

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: Add icons that distinguish groups, layers and geometry components in the scene tree.

## User Scenarios & Testing

### User Story 1 - Identify each type of row (Priority: P1)

The user wants to see which rows are groups, layers and geometry without reading every name.

**Why this priority** — A geometry row can have a name similar to a layer or a group.

**Independent Test** — Open a page that has a group, a layer in that group and geometry in the layer. Expand the group and the layer. Compare the three row icons.

**Acceptance Scenarios**

1. The group row, layer row and geometry row show different icon shapes. Each shape identifies its row type without colour.
2. Each icon appears beside its row name. Existing indentation continues to show which layer owns the geometry.
3. When the user collapses the layer, its icon stays visible and the geometry rows disappear.
4. A nested group uses the group icon. An empty layer uses the layer icon.

### User Story 2 - Recognize geometry and use existing controls (Priority: P2)

The user wants to recognize the geometry in an expanded layer and continue to use the scene tree controls.

**Why this priority** — A type icon should help the user find an item without interfering with controls or labels.

**Independent Test** — Expand a layer with a line and a circle. Select a geometry row. Use the layer disclosure, visibility and lock controls.

**Acceptance Scenarios**

1. The Line and Circle rows show their geometry icons. The Line image shows a segment with two endpoints. The Circle image shows a closed curve.
2. If a geometry type has no dedicated image, its row shows the generic geometry icon and keeps its type label.
3. The type icon and name form one row label. A click on either part has the same result under the existing rules.
4. The disclosure, visibility and lock controls stay separate from the icon and name. Each control still does its current action.
5. The type icon remains identifiable on selected, hidden, locked and inactive rows.

### Edge Cases

- A collapsed group or layer keeps the same type icon.
- An icon stays with the row when its name changes.
- A newly drawn line uses the Line icon when the user expands its layer. Line placement leaves the layer expansion state unchanged.

## Requirements

### Functional Requirements

- **FR-001** — Each group, layer and listed geometry row must show a type icon beside its name.
- **FR-002** — Group, layer and geometry icons must be distinguishable by shape alone. Indentation and text labels must still show the row type and its parent.
- **FR-003** — Use original scalable images for Point, Line, Circle, Arc and Polygon. Retain the geometry type label. Use a generic geometry image for an unknown type.
- **FR-004** — Each icon must remain legible in the row states that the scene tree already shows. The icon must stay visible when the corresponding row is collapsed.
- **FR-005** — An icon must act as part of the row label. Existing controls must retain separate actions for disclosure, visibility and lock.
- **FR-006** — The scene tree must keep its existing row order, default expansion, item counts and selection rules.

## Success Criteria

### Measurable Outcomes

- **SC-001** — In a tree with all three row types, the group, layer and geometry icons have three distinguishable shapes without colour.
- **SC-002** — An expanded layer with a line and a circle shows the correct icon on both geometry rows and keeps both type labels.
- **SC-003** — A collapse and expand cycle preserves the group and layer icons. The geometry icons appear again with their rows.
- **SC-004** — In the same tree, row selection, disclosure, visibility and lock each produce their existing result.

## Assumptions

- The scene tree is the existing Layers panel.
- Use original SketchCraft SVG assets. The group image depicts a folder. The layer image depicts a sheet. Each image must remain recognizable at normal and double display density.
- The icons apply to rows in the current tree. [Spec 007](../007-layer-tree-contents/spec.md) defines row membership and expansion.
