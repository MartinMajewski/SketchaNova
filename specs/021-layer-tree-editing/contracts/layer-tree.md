# Contract: Layer tree selection, menu and names

## Clicks

| Click | Selection | Anchor | Open or close | Active layer |
|---|---|---|---|---|
| Plain, on a group | Only the group | The group | Spec 020, FR-013 | No change |
| Plain, on a layer | Only the layer | The layer | Spec 020, FR-013 | The layer |
| Plain, on a sketch item | Only the item | The item | Spec 020, FR-013 | Its layer |
| Command key | Add or remove. A different kind or layer starts a new selection | The item | No change | Its layer for a sketch item. Else no change |
| Shift | Range from the anchor. The items outside the last range stay, and gaps stay | No change | No change | As for the command key |
| Right-click on a selected item | No change | No change | No change | No change |
| Right-click on a different item | Only the item | The item | No change | Its layer for a sketch item. Else no change |

If Shift and the command key are both down, Shift applies.

## Context menu

| Entry | Shows | Disabled when |
|---|---|---|
| Rename | always | two or more items, a locked item or parent, an active layer tool |
| Group Layers | two or more selected layers | a different parent, an active layer tool |
| Delete, or "Delete N Items" | always | the reasons in [data-model.md](../data-model.md), an active layer tool |

The canvas context menu gets Delete after Copy Sketch Geometry. The menu shows the Delete key as the shortcut.

## Warning window

| Case | Text |
|---|---|
| One group or layer | Delete "<name>"? Its N elements go away. |
| One profile | Delete the profile "<name>" with its N elements? |
| One profile, other profiles use all its elements | Delete the profile "<name>"? Its elements stay in other profiles. |
| Two or more items | Delete N items? M elements go away. An item in a selected group counts with its group. |
| Lost projections | + "K projections in other layers lose their source." |
| Always the last sentence | You cannot undo this. |

**Changed by [specification 022](../../022-undo-redo/spec.md)**: This warning does not exist any more.

The buttons are Cancel and Delete. Esc does the same as Cancel.

## Name field

| Action | Result |
|---|---|
| Rename | The field has the focus, and the full name is selected |
| A key | The tree and the properties panel show the text at once |
| Enter, Tab or a loss of focus | Accept, without spaces at the start and the end. Empty: old name |
| Esc | Old name |

## Card edge

| State | Look |
|---|---|
| Normal | No mark |
| Hover or drag | Horizontal resize pointer, line of 2 points in `accent` |
