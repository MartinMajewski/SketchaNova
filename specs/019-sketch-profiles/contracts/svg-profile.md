# Contract: a profile in the SVG file

This contract changes the [SVG file contract](../../016-svg-export/contracts/svg-file.md) of specification 016.

## Selection of the form

| Condition | Form |
|---|---|
| The profile is closed, all its elements go into the file, they have one line style and the same visibility as the profile, and no other profile has one of them | **One shape** |
| The profile is closed, and one of these conditions is false | **Fill and elements** |
| The profile is open | **Elements** only |

"One line style" means the same colour, width and construction state after the option Lines.

## One shape

```svg
<path d="M … L … A r r 0 0 0 x y Z M … Z" fill-rule="evenodd" fill="#328bd3" fill-opacity="0.251" stroke="#1e2228" stroke-width="0.35"/>
```

- Each closed loop is one part of the path and ends with `Z`.
- An arc is an `A` command with its exact radius. A sweep of more than 180° has two `A` commands. A full circle in a path has two halves.
- A reversed arc changes only its sweep flag.
- A profile with one circle or one polygon stays `<circle>` or `<polygon>`.
- If Fills is off or no fill is set, the attribute is `fill="none"`.

## Fill and elements

- The fill is the path above with `stroke="none"`. It is not in the file if Fills is off, if no fill is set, or if FR-034 excludes it.
- A hidden element of a visible profile has `display="none"`. The other shapes stay visible.
- Then the elements follow as single shapes, in the sequence of `Sketch::drawing`.

## Hidden profiles

If Hidden layers is on, the shapes of a hidden profile have `display="none"`. If it is off, they are not in the file. An element that only hidden profiles share is in the file one time.

## Area, progress and empty export

The drawing area, the progress and the check for an empty page use the shapes that go into the file. A profile alone does not enable the export if none of its shapes goes into the file.

## Tests

- Mounting plate with a profile: one path, one arc with the radius 20, area within 0.01% (SC-006).
- Two squares with a common edge: two fills without a line, seven lines.
- A square with one hidden edge and Hidden layers on: one visible fill, three visible lines and one hidden line.
- The start samples and the format 1 fixtures: the same geometry, fills, visibility and sequence before and after the feature (SC-004).
