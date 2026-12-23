# Contract: Layers panel

The [contract of specification 021](../../021-layer-tree-editing/contracts/layer-tree.md) replaces the conflicting rows for the selection and the context menu.

This contract replaces the conflicting rows in the layers panel contracts of specifications 007, 011, 015, 017 and 019.

## Row sequence

| Row | Sequence from the left |
|---|---|
| Group, layer | grip, lock, type icon, name, count, eye |
| Profile | grip, lock, type icon, name, "Open" (if the outline is open), count, eye |
| Geometry | grip, type icon, name, eye |

## Dimensions

| Item | Value |
|---|---|
| Inset of a root row | 4 points |
| Indent of each level | 12 points |
| Guide line | 2 points wide, 5 points to the right of the left edge of the parent box |
| Glow | 4 points on each side, steady |
| Grip | 22 points wide, row high (no change) |
| Lock and eye | 28 × 28 points (no change) |

## Guide line colour

| Parent | Token |
|---|---|
| Group | `group_icon` |
| Layer | `layer_icon` |
| Profile | `modify_icon` |

## Click on the row body

| Condition | Group | Layer | Profile |
|---|---|---|---|
| No tool, no modifier | Rule of FR-013 | Rule of FR-013 | Rule of FR-013 |
| No tool, selection modifier | Command: select the group only | Command: change the selection only | Shift: change the selection only |
| Tool waits for a source | Open or close | Select the source, if permitted | Open or close |
| Other active tool | Open or close | Open or close | Open or close |

Enter or Space on a focused row has the same result as a click.

## Tooltips

| Row | Closed | Open |
|---|---|---|
| Group | "Click to show the contents." | "Click the selected group to hide the contents." |
| Layer | "Make this the active sketch and show the contents." | "Make this the active sketch. Click it again to hide the contents." |
| Profile | "Profile. Click to show the elements." | "Profile. Click it again to hide the elements." |

The tooltips for a source choice, a refused layer and an active tool do not change.
