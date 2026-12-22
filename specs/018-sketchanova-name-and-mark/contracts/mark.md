# Contract: the mark

The files in [`../mark/`](../mark/) are the reference. The grid has 96 × 96 units, and Y goes down.

## Geometry of the standard drawing

The lower hook is the upper hook, turned by 180° around (48, 48).

| Upper hook, clockwise | From | To | Centre | Radius |
|---|---|---|---|---|
| Line | (46, 15.75) | (69, 15.75) | | |
| Arc, round end | (69, 15.75) | (69, 24.25) | (69, 20) | 4.25 |
| Line | (69, 24.25) | (46, 24.25) | | |
| Arc, inner edge | (46, 24.25) | (37.9321, 39.4747) | (46, 34) | 9.75 |
| Arc, parallel to the star | (37.9321, 39.4747) | (30.2741, 43.2607) | (27, 27) | 16.587 |
| Arc, outer edge | (30.2741, 43.2607) | (46, 15.75) | (46, 34) | 18.25 |

| Star | From | To | Centre | Radius |
|---|---|---|---|---|
| Arc | (48, 32) | (64, 48) | (69, 27) | 21.587 |
| Arc | (64, 48) | (48, 64) | (69, 69) | 21.587 |
| Arc | (48, 64) | (32, 48) | (27, 69) | 21.587 |
| Arc | (32, 48) | (48, 32) | (27, 27) | 21.587 |

The gap between the star and a hook is 5 units. The centre line of a hook has a width of 8.5 units:
(69, 20) to (46, 20), then an arc around (46, 34) with radius 14 to (46, 48), then a line to (48, 48).

## Rules for the sample

The project has Y up and draws each arc counter-clockwise from start to end.

| Arc | Start and end in the project |
|---|---|
| Round end, parallel to the star, outer edge (each hook) | Opposite to the table |
| Inner edge (each hook), star, centre lines | As in the table |

The table shows rounded values. The sample uses the radius `sqrt(466) − 5` and these points for the upper hook:
(37.932145300154, 39.474689081781) and (30.274149806910, 43.260676849156). Turn them by 180° for the lower hook.

## Files and use

| File | Look | Use |
|---|---|---|
| `app-icon.svg` | Dark tile, glow, star `#FF2A2A` | Application icon |
| `app-icon-small.svg` | Dark tile, thicker line, no glow | 24 pixels or smaller, for documents and a later installer |
| `app-icon-light.svg` | Light tile, line `#11506D` | Light documents |
| `mark.svg` | Line `#9FE0FF`, star `#E50000`, no tile | About, 56 points |
| `mark-small.svg` | The same, thicker line | Menu bar, 18 points, also at 2× |
| `glyph.svg`, `glyph-small.svg` | One colour | Monochrome use |

The program uses `app-icon.svg`, `mark.svg` and `mark-small.svg`. Only these three go to `assets/brand/`.

## Accessible name

The mark is decoration beside the text SketchaNova. The accessible name of the menu is `SketchaNova`. The character `◆` goes away.

## Checks

- Each end point and each radius of the sample Application mark agrees with the tables above, with a tolerance of 0.0001 mm.
- Each arc has the correct sweep and middle point. The parallel arc has 29.85°, not 330.15°.
- The end of each element and the start of the next one are the same point. The distance of the calculated ends is less than 0.000001 mm.
- Each end point of the tables is in the path data of `mark.svg`.
- `app_icon()` gives a square image. Its centre pixel is red, and its corner is transparent.
- The line of `mark.svg` has the ice blue of the theme, and the star has the corporate red `#E50000`.
- The menu shows the accessible name `SketchaNova` and the focus.
- The user accepts the mark at 16, 24, 32 and 48 pixels.
