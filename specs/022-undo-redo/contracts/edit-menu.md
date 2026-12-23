# Contract: Edit menu and names of steps

## Edit menu

The menu is between Project and View.

| Entry | Text with a step | Shortcut |
|---|---|---|
| Undo | Undo <name> | `Cmd/Ctrl+Z` |
| Redo | Redo <name> | `Cmd/Ctrl+Shift+Z` (also `Ctrl+Y` on Windows and Linux) |

| Condition | State | Tooltip |
|---|---|---|
| No step to undo | Disabled, only the word | There is no step to undo. |
| No step to redo | Disabled, only the word | There is no step to redo. |
| Line tool with a first point | "Undo Point" removes only the point. Redo also removes the point and then applies its step. | — |
| Project or Insert from Sketch tool active | Disabled | Stop the active tool first. |

## Names from commands

| Action | Name |
|---|---|
| Line tool | Line |
| Ribbon commands | The text of the command: Join, Separate, Create Profile, Add to Profile, Remove from Profile, Dissolve Profile |
| Project tool, Insert tool | Project, Insert from Sketch |
| Paste | Paste |
| Delete in the tree, on the canvas or with a key | Delete |
| Remove Projection | Remove Projection |
| Group Layers | Group Layers |
| Drag of a control point | Move Point |

## Names from the difference

The first rule that applies gives the name.

| Difference | Name |
|---|---|
| A page more or less | Add Page, Delete Page |
| The unit | Change Unit |
| The page size | Change Page Size |
| A layer or group more or less | Add Layer, Delete |
| An item more or less | Add, Delete |
| Only the sequence or the parent of rows | Move |
| Only names | Rename |
| Only visibility | Show, Hide |
| Only locks | Lock, Unlock |
| Only line style or fill, also if a fill makes or removes a profile | Change Style |
| All other differences, thus positions and sizes | Change Geometry |

## Notice after a deletion

The notice also shows if Redo applies the deletion again.

If projections become lost, the notice is "1 projection lost its source." or "N projections lost their source."

## Line tool after Undo or Redo

If the page or the active layer changes, the Line tool stays active and continues on the layer that shows now. If this layer is hidden or locked, the tool stops, as before.
