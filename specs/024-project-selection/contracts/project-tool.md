# Contract: Project tool

This contract replaces the section "Project tool" of [specification 004](../../004-datamodel-and-file-operations/contracts/ui-changes.md).

## Properties panel

```text
PROJECT
Click geometry in the layer tree or on the canvas.
Into                         Holes
──────────────────────────────────
Profile                          1
Guide                            2
Total                            3
[Clear]  [Project]  [Cancel]
```

| Button | State | Function |
|---|---|---|
| Clear | Disabled if the choice is empty | Removes all parts from the choice |
| Project | Disabled if the choice is empty. Tooltip: "Select geometry first" | Makes the projections (also Enter) |
| Cancel | Always enabled | Stops the tool (also Esc) |

## Hint on the canvas

"Project: click geometry in the layer tree or on the canvas, then press Enter. Esc cancels."

## Tooltips of the rows

| Row | Tooltip |
|---|---|
| Permitted element | Project this element |
| Check mark of a row in the choice | Remove from the selection |
| Permitted profile | Project all elements of this profile |
| Permitted sketch or group | Project all geometry of this sketch / of this group |
| Target | This is the target of the projection. |
| Sketch that would make a loop | This sketch projects from the target. |
| Element that is projected already | Already projected into this sketch. |
| No candidate | No geometry to project. |

## Tooltip on the canvas

| Candidate | Tooltip |
|---|---|
| Element | "Profile: Outer edge" (sketch, element) |
| Point | "Profile: point of Outer edge" |

## Notice at the start

If the page has only one sketch: "The page has no other sketch to project from."
