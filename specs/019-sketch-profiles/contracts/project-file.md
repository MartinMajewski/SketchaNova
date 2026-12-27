# Contract: project file format 2

**Changed by [specification 031](../../031-profile-kinds/plan.md)**: in format 4, `fill` is a part of the element and not of the profile shape. No profile has one circle or one polygon as its only element.

**Changed by [specification 023](../../023-sketch-terms/contracts/project-file.md)**: format 3 changes three names.

This contract adds to the [project file contract](../../004-datamodel-and-file-operations/contracts/project-file.md) of specification 004.

## The profile in the file

```json
{
  "id": 41,
  "name": "Plate",
  "shape": { "Profile": { "elements": [12, 15, 18, 21, 24], "fill": [50, 139, 211, 64] } },
  "style": { "stroke_mm": 0.35, "stroke": [30, 34, 40, 255], "construction": false },
  "visible": true,
  "locked": false
}
```

`fill` is `null` for a profile without a fill. No element has `style.fill`.

## Migration step 1 → 2

Before the changes, the step checks that all ids are less than `ids.next`. All additions of ids are checked for an overflow. The step then does these actions for each sketch of each page:

1. For a circle or a polygon with a fill and without a link, add a profile directly after the element in the list.
   - The profile gets a new id, the fill, and the name, `visible` and `locked` of the element.
   - The element gets `visible: true` and `locked: false`.
2. Remove `style.fill` from all elements.
3. If the end of an arc is not at the distance of its radius (tolerance 0.001 mm), move the end to the circle on the same ray.
   - If a different element, a constraint or a projection of the page uses this point, give the arc a new point and keep the old one.
   - If the end is at the centre, the ray has no direction. The step refuses the file.
   - An arc with a full turn stays a full turn.
4. Set `ids.next` above all new ids.

If a value has the wrong type, the step gives an error. The app then refuses the file.

**Exception to the same look**: A fill of projected geometry goes away (FR-035). Only a file from a different program or a manual change can contain one.

## Rule 7 after reading

"Rule 7: layer "…": the profile "…" …" in these cases:

- it has no element, or one element two times
- an element is missing, is a point or a profile, or is projected
- more than two of its elements meet at one end point
- the profile has a projection link
- a projection or a constraint refers to a profile

Rule 8: the end of an arc is more than 0.001 mm away from its circle.

An open profile is permitted.

## Clipboard text

The version is 2. The app accepts version 1 and applies the same step to its sketch. It refuses a newer version and a text with two version keys, as before.

Before a paste changes the project, the app checks the copied sketch: no id two times, all references exist, no projected part, and rules 7 and 8. `insert` works on a copy of the target. If it fails, nothing changes.

## Fixtures

- `format-1-sample.json` stays. A new test compares the drawing sequence before and after the step.
- `format-1-fills.json` (new) contains:
  - a filled circle between two lines, and a hidden filled polygon
  - a fill on a line, and a projected circle with a fill
  - two arcs with a wrong end. A point projection in a different layer uses one of these ends.
- Tests with values in the code: `ids.next` at the largest number, an id two times in the clipboard, and a projection of a profile.
- `format-2-sample.json` (new): one closed profile with a hole, one open profile and one shared element.
