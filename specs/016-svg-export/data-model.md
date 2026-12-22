# Data model: SVG export

No value of this feature is in the project file.

## SvgOptions (`crates/io/src/svg.rs`)

| Field | Type | Default | Rule |
|---|---|---|---|
| `construction` | bool | false | |
| `hidden` | bool | false | |
| `projected` | bool | false | |
| `fills` | bool | true | |
| `area` | `Area`: `Page` or `Drawing` | `Page` | |
| `margin_mm` | f64 | 0.0 | finite, 0 or more; used only for `Drawing` |
| `hairline` | bool | false | |

## Which elements are in the file

An element is in the file if all these conditions apply.

- It is not a Point.
- It is not construction geometry, or `construction` is on.
- It has no projection link, or `projected` is on.
- The element, its layer and all its groups are visible, or `hidden` is on.

A layer or a group that is hidden is in the file only if `hidden` is on. A visible layer without exported elements stays in the file as an empty layer.

`has_geometry(page, options)` uses the same conditions and gives the state of the Export button (FR-021).

## Export state (`crates/ui-egui/src/export.rs`)

| Field | Content |
|---|---|
| `options` | The `SvgOptions` of the session (FR-020) |
| `job` | The export in progress, if there is one: start time, completed part, channel for the result, file name |
| `done` | The name of the last written file, for the panel |

```text
Idle ── Export, file selected ──▶ Running ── success ──▶ Idle, `done` = file name
 ▲                                   └────── failure ──▶ Idle, error window
 └── save window cancelled: no change
```

- The panel can close while the job runs. The job continues, and an error still opens the error window.
- A new export clears `done`. The panel also clears it when the SVG command stops.
- The bar shows if a job runs for more than 0.5 seconds.
