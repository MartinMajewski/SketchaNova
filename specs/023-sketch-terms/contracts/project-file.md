# Contract: Project file, format version 3

**Changed by [specification 031](../../031-profile-kinds/plan.md)**: in format 4, `fill` is a part of the element and not of the profile shape. No profile has one circle or one polygon as its only element.

Format 3 is the same as [format 2](../../019-sketch-profiles/contracts/project-file.md) with these new names. All values, units and rules stay.

| Place | Format 2 | Format 3 |
|---|---|---|
| A node in `layers` or `children` | `{ "Layer": { … } }` | `{ "Sketch": { … } }` |
| The geometry of this node | `"sketch": { … }` | `"geometry": { … }` |
| A projection | `"source_layer": 2` | `"source_sketch": 2` |

```json
{
  "format": 3,
  "app": "SketchaNova",
  "project": {
    "name": "Plate", "unit": "Mm", "ids": { "next": 9 },
    "pages": [
      { "id": 1, "name": "Page 1", "width_mm": 297.0, "height_mm": 210.0,
        "layers": [
          { "Sketch": { "id": 2, "name": "Outline", "visible": true, "locked": false,
              "geometry": { "points": [], "elements": [], "constraints": [], "projections": [] } } },
          { "Group": { "id": 3, "name": "Details", "visible": true, "locked": false, "children": [] } }
        ] }
    ]
  }
}
```

## Migration 2 → 3

1. Go through all pages and all nodes, also in groups.
2. Change the three names in the table.
3. If a node is not a `Layer` or a `Group`, refuse the file: "The layer tree has an unknown part."

A name of the user, for example "Layer 1", does not change.

## Strict reader

Added by the defect record [project-file-reader](../../../docs/defects/project-file-reader.md):

- A part with an unknown name makes the file invalid.
- A page can have a maximum of 38 groups inside each other (rule 1).

## Clipboard text

No change. Version 2 contains the geometry of a sketch under the key `sketch`.
