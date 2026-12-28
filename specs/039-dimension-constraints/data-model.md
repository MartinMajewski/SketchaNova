# Data Model: Dimension constraints

## Constraint

| Field | Type | Change |
|---|---|---|
| `id` | id | — |
| `kind` | type, with the value in millimetres or degrees | — |
| `refs` | points and elements | Distance also accepts a line and then a point |
| `place` | optional pair of numbers in millimetres | New. Only a dimension can have it. |

A file without `place` is correct. The app then uses the fixed distance of the edge case in the specification.

## Value

| Kind | Stored value | Shown value |
|---|---|---|
| Distance | Distance, more than 0 | The same, in the display unit |
| Radius | Radius, more than 0 | Circle: diameter. Arc: radius. |
| Angle | Angle between the two line directions, more than 0 and less than 180 | The stored value, or 180 minus this value for the supplement |

An earlier file can contain a value outside these limits. The app keeps it, and it has no effect.

## Meaning of `place`

| Kind | First number | Second number |
|---|---|---|
| Distance | Along the measured direction, from the middle | At a right angle to it |
| Radius | X distance from the centre | Y distance from the centre |
| Angle | Along the first line, from the intersection | Along the second line, from the intersection |

For Angle, two equal signs select the angle, and two different signs select its supplement. A drag stops at the line, so that it cannot change the signs.

## Rules

1. Both numbers of `place` are finite.
2. `place` on a constraint that is not a dimension makes the project invalid.
3. A copy, a move to a different sketch and Undo keep `place`.

## Versions

| Text | Now | New | Conversion |
|---|---|---|---|
| Project file | 4 | 5 | None. The new field is optional. |
| Clipboard | 3 | 4 | None. |
