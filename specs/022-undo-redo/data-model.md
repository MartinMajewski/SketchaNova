# Data Model: Undo and redo

The project file and the types in `doc` do not change.

## History (`crates/engine`)

| Value | Content |
|---|---|
| `now` | A full copy of the project after the last step, Undo or Redo |
| `undo` | The steps that Undo can remove, 100 or less. The last one is the newest. |
| `redo` | The steps that Redo can apply. The last one is the next. |

`History` has one type parameter for the view data. L4 thus does not know the types of the interface.

## Step

| Value | Content |
|---|---|
| `project` | The copy from the other side of the step: before it in `undo`, after it in `redo` |
| `name` | The name of the step |
| `before` | The view data from before the step |
| `after` | The view data from after the step |

## View data (`crates/ui-egui`)

The page id, the selected elements, and the selected groups and layers.

## Functions

| Function | Effect |
|---|---|
| `record(project, name, before, after)` | If the content is different, it adds a step to `undo` and clears `redo`. More than 100 steps: the oldest goes away. |
| `undo()` | Exchanges `now` with the project of the last step and moves the step to `redo`. Gives `now` and `before`. |
| `redo()` | The same in the other direction. Gives `now` and `after`. |
| `undo_name()`, `redo_name()` | The name for the menu, or no name |

## Rules

- The next free id never becomes smaller.
- If only the next free id is different, `record` updates the copy and makes no step.
- A save does not change the history.
