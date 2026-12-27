# Contract: Project file, format version 1

**Changed by [specification 031](../../031-profile-kinds/plan.md)**: in format 4, `fill` is a part of the element and not of the profile shape. No profile has one circle or one polygon as its only element.

**Changed by [specification 023](../../023-sketch-terms/contracts/project-file.md)**: format 3 changes three names.

**Changed by specification 019**: the [contract for format 2](../../019-sketch-profiles/contracts/project-file.md) adds the profile, the migration step 1 → 2 and the rules 7 and 8. The example below is format 1.

**Source of truth**: `crates/io/src/lib.rs` and the serde derives in `sketch` and `doc`. If this file and the code disagree, fix this file first (constitution, principle II). The fixture `crates/io/tests/fixtures/format-1-sample.json` is an example of this format.

## File

- Extension: `.sketchcraft`. Encoding: UTF-8 JSON. Maximum size: 256 MiB.
- Numbers: lengths in millimetres, angles in degrees, f64 with full precision.

## Top level

```json
{
  "format": 1,
  "app": "SketchCraft",
  "project": { }
}
```

| Key | Rule |
|---|---|
| `format` | Integer ≥ 1. Read after `app` and before `project`. |
| `app` | Must be `"SketchCraft"`. Else: "This file is not a SketchCraft project." |
| `project` | The project. Its shape depends on `format`. |

## `project` (format 1)

```json
{
  "name": "Mounting plate",
  "unit": "Mm",
  "ids": { "next": 57 },
  "pages": [
    {
      "id": 1, "name": "Mounting plate", "width_mm": 297.0, "height_mm": 210.0,
      "layers": [
        { "Layer": { "id": 2, "name": "Outline", "visible": true, "locked": false,
          "sketch": {
            "points": [ { "id": 3, "pos": { "x": 48.5, "y": 45.0 } } ],
            "elements": [ { "id": 7, "name": "Bottom edge", "shape": { "Line": { "a": 3, "b": 4 } },
                            "style": { "stroke_mm": 0.35, "stroke": [30, 34, 40, 255], "fill": null, "construction": false },
                            "visible": true, "locked": false } ],
            "constraints": [ { "id": 20, "kind": { "Distance": 200.0 }, "refs": [ { "Point": 3 }, { "Point": 4 } ] },
                             { "id": 21, "kind": "Horizontal", "refs": [ { "Element": 7 } ] } ],
            "projections": []
          } } },
        { "Group": { "id": 30, "name": "Details", "visible": true, "locked": false, "children": [] } }
      ]
    }
  ]
}
```

- Enums use the serde default (external tag): a unit variant is a string (`"Horizontal"`), a variant with data is an object with one key (`{ "Distance": 200.0 }`).
- `link` on points and elements, and `fill` on styles, are left out or `null` when they have no value.
- A projection:

```json
{ "id": 40, "source_layer": 2, "source": { "Element": 9 }, "lost": false }
```

Its points and its line element are in the same sketch with `"link": 40`.

## Rules checked after reading (`Project::validate`)

1. One or more pages. Each page has one or more layers in its tree.
2. All ids are unique in the project. `ids.next` is larger than each id.
3. Each reference (shape points, constraint refs, projection source and owned parts) points to a part that exists, in the correct sketch. Only the elements of a projection use its points (added by [specification 022](../../022-undo-redo/spec.md)).
4. Each constraint agrees with the reference table in [data-model.md](../data-model.md).
5. All numbers are finite. Radius > 0. Sides ≥ 3. Distance ≥ 0. Page width and height > 0.
6. No projection cycle. No projection from its own layer.

If a rule fails, the file does not open. The message gives the first failed rule.

## Format version and migration

| Case | Result |
|---|---|
| `format` = 1 (current) | Read. No migration. |
| `format` < current | Apply each migration step in sequence, then read. Tell the user: "This file has format version N. SketchCraft changed it to version M. When you save, older SketchCraft versions cannot open the file." |
| `format` > current | Refuse: "This file has format version N. This SketchCraft opens files up to version M. Update SketchCraft to open this file." |
| `format` missing or not an integer | Refuse as damaged. |

Rules for a later format change:
1. Add one step to `MIGRATIONS` in `crates/io/src/migrate.rs`. `FORMAT_VERSION` increases by itself.
2. Add the fixture `format-<new>-sample.json`. Keep all older fixtures.
3. Add a test that opens each older fixture and checks the migrated result.
4. Update this contract with the new format.
5. Never change or remove an old step.

## Save

- Always writes `FORMAT_VERSION`.
- Atomic: a temporary file in the same folder, then a rename. If the save fails, the old file stays as it was.
- If the project came from an older format (`upgraded_from`), the first save asks first (spec FR-054).

## Clipboard text (copy and paste)

```json
{ "sketchcraft_geometry": 1, "sketch": { "points": [], "elements": [], "constraints": [], "projections": [] } }
```

- `sketchcraft_geometry` is the format version. Paste accepts only the current version.
- `projections` is always empty. Projected parts are never copied.
- Paste gives fresh ids. Text without the key `sketchcraft_geometry` is not SketchCraft text and does nothing.
