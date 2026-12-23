# Data model: Edit items in the layer tree

The project file does not change. All new values are UI state.

## Tab

| Field | Type | Meaning |
|---|---|---|
| `selection` | list of element references | Sketch items of one layer (no change) |
| `selected_nodes` | set of ids | Groups and layers. Replaces `selected_layers` and `selected_group` |
| `anchor` | optional | The start row of a Shift range, the selection without this range, and if the start row is a gap |
| `name_edit` | optional | The item, its old name, and if the field is in the tree |

Rules:
1. If `selection` has an item, `selected_nodes` is empty, and the reverse.
2. A page change, a tab change of the project content or a deletion clears `anchor` and finishes `name_edit`.
3. An id that does not exist on the page goes out of `selected_nodes`.

## Application preferences

| Key | Type | Standard | Limits |
|---|---|---|---|
| `layers_width` | number | 272 | 240 to 560. A missing, invalid or non-finite value gives the standard |

## Deletion

| Input | Result |
|---|---|
| Ids of groups and layers, ids of elements with their layer | A new page, or the reason for the refusal |

| Refusal | Text |
|---|---|
| Last layer | "A page must have one or more layers." |
| Locked item, parent or content | "\"<name>\" is locked. Unlock it first." |
| Projected element | "Use Remove Projection for projected geometry." Remove Projection obeys the locks of its layer and its groups |
