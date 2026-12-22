# Data model: SketchaNova name and mark

## Project file

| Field | Before | After |
|---|---|---|
| `format` | `1` | `1` |
| `app` | `SketchCraft` | Write `SketchaNova`. Accept `SketchaNova` and `SketchCraft`. |
| `project` | No change | No change |

If `app` is missing or has a different value, the result is `FileError::NotSketchaNova`. The check does not use the file extension.

## Clipboard

| Key | Write | Accept |
|---|---|---|
| `sketchanova_geometry` | Yes | Yes |
| `sketchcraft_geometry` | No | Yes |

The version rules are the same for the two keys. If the text has the two keys, it is damaged.

## Preferences

These are the usual folders. `eframe::storage_dir` gives the correct one, for example with `XDG_DATA_HOME` on Linux.

| Platform | Old file | New file |
|---|---|---|
| macOS | `~/Library/Application Support/SketchCraft/app.ron` | `~/Library/Application Support/SketchaNova/app.ron` |
| Windows | `%APPDATA%\SketchCraft\data\app.ron` | `%APPDATA%\SketchaNova\data\app.ron` |
| Linux | `~/.local/share/sketchcraft/app.ron` | `~/.local/share/sketchanova/app.ron` |

| New file | Old file | Result |
|---|---|---|
| Exists | Any | No action |
| Missing | Exists | Copy the old file. The old file stays. |
| Missing | Missing | Standard settings |
| Missing | Exists, but the copy fails | A message and standard settings for this run. The new file stays missing. |

If the copy fails, remove the temporary file.

## File names

| Project | Save | Save As proposes |
|---|---|---|
| No file | Asks for a location | `<project name>.sketchanova` |
| `Part.sketchcraft` | Writes `Part.sketchcraft` | `Part.sketchanova` |
| `Part.sketchanova` | Writes `Part.sketchanova` | `Part.sketchanova` |

| Name that the user types | Result |
|---|---|
| `Part` | `Part.sketchanova` |
| `Part.sketchcraft` | `Part.sketchcraft` |
| `Part.v2` | `Part.v2.sketchanova` |
| `Part.SketchaNova` | No change |

If the application adds the extension and the file exists, the dialog opens again and the system asks.

## Start projects

| Tab | Project | Source |
|---|---|---|
| 1, active | Flange 01 | `assets/samples/Flange 01.sketchanova` |
| 2 | Application mark | `assets/samples/Application mark.sketchanova` |
| 3 | Mounting plate | `Project::sample` |
| 4 | Structure sample | `Project::showcase` |

No start project has a path or an unsaved change.

## Sample Application mark

One page "Mark" of 96 × 96 mm. One unit of the drawing is 1 mm. The Y axis of the project goes up, thus `y = 96 − y of the drawing`.

| Tree | Content | Stroke |
|---|---|---|
| Group Mark, layer Star | 4 arcs | `#E50000` |
| Group Mark, layer Upper hook | 2 lines, 4 arcs | `#11506D` |
| Group Mark, layer Lower hook | 2 lines, 4 arcs | `#11506D` |
| Layer Centre lines, locked | 4 lines, 2 arcs, 1 centre point, construction geometry | Standard construction stroke |

The elements of a contour share their end points. The numbers are in [contracts/mark.md](contracts/mark.md).
