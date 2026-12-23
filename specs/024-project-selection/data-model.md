# Data Model: Select geometry for a projection

The project file and the types in `doc` do not change.

## ProjectTool

| Value | Content |
|---|---|
| `target_page`, `target_sketch` | The target, set at the start |
| `picked` | The choice: a set of (sketch id, point or element) |
| `anchor` | The start of a Shift range, with the choice without the range |
| `kept` | A click selected `reveal`, so the tree stays open and does not scroll back |
| `in_tree` | The row under the pointer in the tree. The canvas highlights its candidates. |
| `reveal` | The candidate under the pointer on the canvas. The tree opens to it. |

`source` and `choosing` go away.

## Row state

| State | Meaning | Look |
|---|---|---|
| Refused | No part of the row can be projected. It has a reason. | Dimmed, tooltip with the reason |
| None | No candidate of the row is in the choice | Normal |
| Some | A number of its candidates is in the choice | Edge in the candidate colour, "2 of 3" |
| All | All its candidates are in the choice | Check mark, fill and edge in the candidate colour |

## Click rules

| Click | Tree | Canvas |
|---|---|---|
| Normal | Replaces the choice with the candidates of the row | Adds or removes the curve or the point |
| Command key | If all candidates of the row are in the choice, removes them. If not, adds all. | As normal |
| Shift | Replaces the last range from the anchor. All other parts stay. | As normal |

## Rules

- The choice contains only parts that exist and that the target can project from.
- A finished projection is one step for Undo. The tool then stops.
