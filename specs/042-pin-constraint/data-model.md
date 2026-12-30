# Data model: Pin constraint and derived dimensions

## Constraint

| Field | Change |
|---|---|
| `kind` | No change. `Fixed` with one point is a pin. `Fixed` with an element has no effect, as before. |
| `refs` | No change. |
| `place` | No change. |
| `derived` | New, true or false. The file contains it only if it is true. |

### Rules

- `derived` is permitted only for Distance, Radius and Angle. `Project::validate` refuses it for other types.
- A pin has no stored position. Its position is the position of its point.
- For a derived dimension, the stored value is only a copy of the last measured value. The app always shows the measured value.

### States of a dimension

```text
new dimension ── size is free ──────→ acting
              └─ size is fixed ─────→ derived

acting  ── a new constraint fixes the size ──→ derived
derived ── a change makes the size free ─────→ acting (with the present value)
```

A dimension that is "Not satisfied" keeps its state.

## Project file

Format 6 adds `derived`. The step from format 5 changes no data. The clipboard text gets version 5 for the same reason.

## State of the interface (not saved)

| Name | Content |
|---|---|
| Selected dimension | The sketch, the id of the constraint and the elements whose dimensions stay visible |
| Fixing constraints | The result of `fixing` for the selected dimension. The app calculates it again only after a change of the sketch |
