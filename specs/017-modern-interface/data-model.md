# Data model: Modern interface

## Theme tokens

The [specification](spec.md) contains the values in its tables. New fields of `Tokens`:

| Field | Role |
|---|---|
| `viewport` | The area around the sheet |
| `border_strong` | Separators |
| `border_control` | The edge of a control, and commands that come later |
| `modify_icon`, `arrange_icon`, `insert_icon` | The new class colours |

`card_gap` changes from 8 to 12.

## Command

| Field | Change |
|---|---|
| `icon` | The name of a drawing in the icon table, for example `line-segment` |

Rules, each with a test:

- Each name is in the icon table.
- A name occurs one time in a workspace.
- Each drawing gives a white mask with ink, and two drawings are not identical.

## Application preferences

| Value | Type | Rule |
|---|---|---|
| Interface size | number | 0.8 to 2.0. A missing, damaged or non-finite value gives 1.0. |
| Pins | current type | The key `Sketching/Sketch/Align` becomes `Sketching/Sketch/Arrange`. |

## Pin migration

| Saved pins | Result |
|---|---|
| Align: Mirror, Align | Arrange: Mirror, Align |
| Modify: Trim, Move, Offset | Modify: Trim, Offset. Arrange: its pins or defaults, with Move |
| Draw: Line, Reference Image | Draw: Line. Insert: its defaults, with Reference Image |
| A label that is not in the workspace | The application ignores it, as today |

A second run changes nothing.

## Class of a category

| Category | Class colour |
|---|---|
| Draw | Geometry |
| Modify | Modify |
| Constrain | Constraint |
| Arrange | Arrange |
| Insert | Insert |
| Measure, Check | Utility |
| All others | None: the standard icon colour |

Colour priority of an icon: disabled, comes later, active, class, standard.
