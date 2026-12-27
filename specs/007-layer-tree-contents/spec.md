# Feature Specification: Layer tree contents

**Feature Branch**: `007-layer-tree-contents`

**Created**: 2026-12-14

**Status**: Implemented

**Changed by [specification 020](../020-layer-tree-guides/spec.md)**, FR-013 to FR-015: a click on the row of a layer selects and opens it. A second click closes it. There is no separate disclosure control. This changes FR-004.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Specification approval**: The user approved this specification on 2026-12-14.

**Input**: Make layers easy to distinguish from their geometry and other features. Collapse each layer's contents by default.

## User Scenarios & Testing

### User Story 1 - See the layers before their contents (Priority: P1)

The user wants to inspect the layer structure without a long list of individual sketch items.

**Why this priority** — A layer is a sketch canvas. Its row must be easy to find even when the sketch contains many items.

**Independent Test** — Open a page with two layers that contain geometry. Expand one layer. Collapse it again.

**Acceptance Scenarios**

1. When the page first appears, each layer shows its own row with its contents collapsed. This applies to the active layer and to layers in an expanded group.
2. When the user expands one layer, its geometry and other items that the tree lists appear directly beneath it. The items are indented and use a row style distinct from layer rows.
3. When the user collapses the layer, its items disappear from the tree. The sketch stays visible on the canvas according to its visibility settings.
4. A click on a layer name activates its sketch. Use the disclosure control to expand or collapse its contents. Each action can occur independently.
5. A click on an item in an expanded layer selects that item and activates its layer under the existing selection rules.

### User Story 2 - Draw without adding layer rows (Priority: P1)

The user wants to add geometry to the active sketch while the layer structure stays easy to scan.

**Why this priority** — Drawing several lines must leave the number of layer rows unchanged.

**Independent Test** — In a page with two layers, activate one layer and leave it collapsed. Draw three lines. Compare the layer tree before and after placement. Expand the active layer and select one new line.

**Acceptance Scenarios**

1. After three Line operations, the active sketch contains three additional lines. The layer count, order and active layer are the same.
2. The layer stays collapsed while the user draws or clears a selection on the canvas. A selection on the canvas opens it ([specification 028](../028-selected-row-highlight/spec.md), FR-005). Its item count increases to reflect the new lines.
3. When the active layer is open, a new line appears as an item under that layer. Other layers keep their current state.
4. When the user chooses Add layer, a new layer row appears with its contents collapsed. Opening or closing a layer does not add or delete a layer.

### Edge Cases

- A new empty layer shows its name and a count of zero. It has no item rows.
- A hidden or locked layer starts collapsed. Its layer controls and indicators stay available under the existing rules.
- A group uses its existing expansion rules. Each layer within that group uses its own expansion state.
- After the user expands a layer, ordinary canvas work keeps that choice for the open project. On a fresh open, the layer starts collapsed.

## Requirements

### Functional Requirements

- **FR-001** — The Layers panel must show a distinct row for each layer. The row must identify the layer and show the number of items that its tree can list.
- **FR-002** — The panel must collapse the contents of each layer by default. This applies on project open, on the first visit to a page and to a new layer.
- **FR-003** — When a layer is expanded, the panel must show each listed item as an indented child row. A visible difference in row style must distinguish items from layers without dependence on colour.
- **FR-004** — The layer disclosure control must change only the expansion state. Layer activation and item selection must follow the existing rules in Spec 004.
- **FR-005** — Drawing, selection and visibility changes must preserve the user's expansion choice for each layer of the open project.
- **FR-006** — Standard draw tools must add geometry to the active sketch. Only an explicit user command or a tool with a specified layer operation may add or delete a layer.
- **FR-007** — The panel must update the layer item count and show new items under their layer when the layer is open. An update must retain the layer's expansion state.
- **FR-008** — The change must preserve layer order, group behaviour, and canvas visibility and selection rules.

## Success Criteria

### Measurable Outcomes

- **SC-001** — A fresh project open with at least two populated layers shows one row per layer and zero child rows before user expansion.
- **SC-002** — With one populated layer expanded, all its listed items appear beneath it. Its layer row and item rows are distinguishable without colour.
- **SC-003** — Three Line operations add three items to the active sketch. The layer count, layer order and expansion state remain the same.
- **SC-004** — The user can activate a collapsed layer and select an item in an expanded layer. Collapse and expansion leave the canvas and project geometry unchanged.

## Assumptions

- A layer owns one sketch. Its contents include the geometry and features that belong to that sketch.
- This feature changes how the tree shows items that it already lists. [Spec 004](../004-datamodel-and-file-operations/contracts/ui-changes.md) defines access to projections and constraints.
- Expansion is a view choice for an open project. A fresh open uses the default collapsed state.
- [Spec 005](../005-line-tool/spec.md) defines the Line tool's active sketch behaviour.
