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

## Files and use

| File | Look | Use |
|---|---|---|
| `app-icon.svg` | Dark tile, glow, star `#FF2A2A` | Application icon |
| `app-icon-small.svg` | Dark tile, thicker line, no glow | 24 pixels or smaller, for documents and a later installer |
| `app-icon-light.svg` | Light tile, line `#11506D` | Light documents |
| `mark.svg` | Line `#9FE0FF`, star `#E50000`, no tile | About, 56 points |
| `mark-small.svg` | The same, thicker line | Menu bar, 18 points |
| `glyph.svg`, `glyph-small.svg` | One colour | Monochrome use |

The program uses `app-icon.svg`, `mark.svg` and `mark-small.svg`. Only these three go to `assets/brand/`.

## Accessible name

The mark is decoration beside the text SketchaNova. The accessible name of the menu is `SketchaNova`. The character `◆` goes away.

## Checks

- Each end point and each radius of the sample Application mark agrees with the tables above, with a tolerance of 0.0001 mm.
- Each end point of the tables is in the path data of `mark.svg`.
- `app_icon()` gives a square image. Its centre pixel is red, and its corner is transparent.
