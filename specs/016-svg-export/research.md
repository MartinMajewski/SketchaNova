# Research: SVG export

The measurements are from 2026-12-22, on the Mac of the user, with a release build.

## R1: Layers in SVG

- **Decision**: Write `<g>` elements with `inkscape:groupmode="layer"` and `inkscape:label`. The `id` starts with the layer name and ends with the id number of the project.
- **Rationale**: SVG has no layers. Inkscape 1.4.2 opened a test file with this structure. The number makes each `id` unique, also for equal names. Programs that show the `id` still show a readable name.
- **Alternatives**: Only `id`: Inkscape then shows groups, not layers. One file for each layer: the user asked for one file.

## R2: Scale and orientation

- **Decision**: `width` and `height` in mm, and a `viewBox` in mm. One SVG unit is 1 mm. Write each y value as `top − y`.
- **Rationale**: The scale is then 1:1 without a resolution assumption. A mirror transform on a group would also mirror later edits, and some programs do not apply transforms.
- **Alternatives**: `transform="scale(1,-1)"`: fewer calculations, but less compatible.

## R3: Shapes

- **Decision**: `line`, `circle`, `polygon` and `path` with the `A` command. If an arc has a sweep of more than 180°, write it as two halves. Write an arc of 360° as a circle.
- **Rationale**: The shapes are exact (FR-013). SVG draws nothing if an arc starts and ends at the same point. Two halves also avoid a wrong direction close to 360°. A counter-clockwise arc has the sweep flag 0; Inkscape 1.4.2 confirmed the direction for a half circle.
- **Alternatives**: Polylines: not exact.

## R4: Area "Drawing"

- **Decision**: Join the bounds of the exported elements, each with half of its line width. Add the margin. Use round line joins.
- **Rationale**: With round joins, no corner is farther out than half of the line width. `Entity::bounds` uses 72 line segments for a full turn of an arc. The error is up to 0.1 mm at a radius of 100 mm, and SC-002 permits 0.001 mm. Thus, `Entity::bounds` must calculate the ends and the quadrant points of an arc. "Fit" on the canvas also uses this function and becomes exact.

## R5: Speed of the point lookup

`Sketch::point` searches the full point list for each element. The canvas does this for all elements in each frame.

| Elements (lines) | Resolve all, today | Look up all points, binary search | Copy the page |
|---|---|---|---|
| 1 000 | 0.7 ms | 0.04 ms | 0.04 ms |
| 10 000 | 73 to 118 ms | 0.3 ms | 0.2 ms |
| 100 000 | approximately 7.8 s (calculated from 500 samples) | 4 ms | 2 ms |

- **Decision**: Use a binary search by id in `Sketch::point`. If it finds nothing, use the linear search.
- **Rationale**: The application adds points with increasing ids, thus the list is in sequence. The fallback keeps the correct result for a file with a different sequence. One change makes the canvas and the export fast. Without it, the application stops for seconds at 100 000 elements, with or without an export.
- **Alternatives**: A map in the exporter: the canvas stays slow and SC-006 fails. An index in `Sketch`: a second structure that each change must update.

## R6: Worker thread and progress

- **Decision**: Copy the current page, then start one `std::thread`. The thread writes the completed part into an atomic number and sends the result through a channel. The user interface reads both in each frame.
- **Rationale**: The copy takes 2 ms at 100 000 elements and gives FR-025. No async runtime is necessary.
- **Alternatives**: Export in parts in each frame: more states and slower. No thread: the application stops during a slow write, for example on a network disk.

After the lookup correction, the calculation is fast. The progress bar will then appear almost only for a very large drawing or a slow disk.

## R7: Save window and the extension

- **Decision**: Use `rfd` as Save does. If the application must add `.svg` and that file exists, open the save window again with the full name. The system then asks for the confirmation.
- **Rationale**: FR-018 without a new window type.

## R8: SVG as a tool

- **Decision**: The SVG command becomes a Tool in the catalogue. The panel shows while SVG is the active tool.
- **Rationale**: `Esc`, a different tool and a change of the workspace already stop the active tool (FR-006). With an active tool, a click on the canvas does not change the selection.
- **Alternatives**: A separate "panel is open" flag: it needs its own rules for each of these cases.

## R9: Icons

- **Decision**: Phosphor Icons 2.1.1 (MIT), regular: `export` for the workspace and `file-svg` for the command. The files come from the npm package `@phosphor-icons/core@2.1.1`.
- **Rationale**: The application uses this family and version. The two files exist and have the same 256-unit grid.
- **Limit**: The Sketching workspace, DXF, DWG and PDF keep their text characters, as specified.
