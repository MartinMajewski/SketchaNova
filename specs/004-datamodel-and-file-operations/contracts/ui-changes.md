# Contract: User interface changes

This feature changes the contracts of spec 002 and spec 003. Update these files in the same commit as the code:
- `specs/003-main-menu/contracts/menu-bar.md` and `crates/ui-egui/src/menu_bar.rs`
- `specs/002-ribbon-structure/contracts/command-catalogue.md` and `crates/ui-egui/src/catalogue.rs`

## Project menu (spec 003, FR-004 and FR-007 change)

| Entry | Shortcut | State |
|---|---|---|
| New | `Cmd/Ctrl+N` | enabled |
| Open… | `Cmd/Ctrl+O` | enabled (was "Coming later") |
| Open Recent ▸ | | "No recent projects" (no change) |
| — separator — | | |
| Save | `Cmd/Ctrl+S` | enabled |
| Save As… | `Cmd/Ctrl+Shift+S` | enabled |
| — separator — | | |
| Project Settings | | "Coming later" (no change) |
| — separator — | | |
| Delete Current Page | | enabled when the project has 2 or more pages |
| — separator — | | |
| Close Project | `Cmd/Ctrl+W` | enabled |

`Cmd/Ctrl+S` does not conflict with the search key `S` (spec 002), because the search key has no modifier.

## Ribbon (spec 002, FR-029 changes)

- New category rule in FR-029: *Insert*: brings geometry from a different sketch into the active sketch, as a copy or as a linked projection.
- Sketching workspace, Sketch tab, categories: Draw, Modify, Constrain, Align, **Insert** (5, the maximum of FR-032).

| Command | Icon | Kind | Status | Description (tooltip) | Synonyms |
|---|---|---|---|---|---|
| Insert from Sketch | `📥` | Tool | I | Insert from Other Page and Sketch | copy, import, other page |
| Project | `⤓` | Tool | I | Project Geometry from Other Sketch | projection, reference, link, include |

Both commands are promoted (show as buttons in the category), in this sequence.

**Locked active layer (FR-069)**: While the active layer is locked (or a locked group holds it), all commands of the Sketch tab show disabled with the tooltip "The active layer is locked."

**Tool change (FR-071)**: A click on a different tool stops the active tool with no change and starts the new tool.

## Context menus

> Changed by specification 041.

| Where | Condition | Entries |
|---|---|---|
| Canvas, on selected geometry | selection not empty | current entries, then a separator, then **Copy Sketch Geometry** (`Cmd/Ctrl+C`) |
| Canvas, on the page with no element under the pointer | always | **Paste Sketch Geometry Here** (`Cmd/Ctrl+V`). The paste goes into the active sketch. |
| Page strip, on a page tab | always | **Delete This Page**. Disabled when the project has 1 page. |

## Selection and reference layers (FR-064 to FR-067)

- A click on the canvas selects one element of the active sketch, projected elements included. `Shift`+click adds or removes one element.
- Geometry of other layers does not react to a click. It shows at 50 % opacity.
- When the pointer is on geometry of a different layer, a tooltip gives the layer name, and the layers panel underlines that layer. If a collapsed group holds the layer, the group name gets the underline.
- When a projected element is selected, the layers panel underlines its source layer (or its collapsed group).
- `Delete` on a selected projected element opens the window "Remove projection" (see Modal windows).
- A click on a layer name in the layers panel makes its sketch the active sketch. A click on an element in the layers panel makes its layer active and selects the element. The active layer shows with the accent colour.

## Project tool (FR-060 to FR-063, FR-068)

**Replaced** by the [contract of specification 024](../../024-project-selection/contracts/project-tool.md).

| Step | Properties panel | Canvas | Layers panel |
|---|---|---|---|
| Start | heading "Project", the tooltip text, button **Choose Sketch**, **Cancel** | as before | as before |
| Choose | "Click a layer in the layers panel." | as before | the target and layers that would make a cycle show dimmed, with the tooltip "This is the active sketch." or "This sketch projects from the active sketch." |
| Source chosen | source name, "N selected", **Select All**, **Clear**, **Project** (disabled at 0), **Cancel**, **Choose Sketch** (changes the source) | target as before; source preview in place of its normal drawing: free candidates `candidate` at 60 %, picked candidates full with a glow, done candidates in `projected` | the source layer shows with the `candidate` colour |
| Finish | `Enter` or **Project**: projections made, tool stops | preview goes away | as before |
| Cancel | `Esc` or **Cancel**: tool stops, no change | preview goes away | as before |

- A click near a point picks only the point. A click on a curve picks the element with its points. A second click clears it. No modifier key.

## Tool lock (FR-070)

While Insert from Sketch or Project is active:
- Disabled, with the tooltip "Stop the active tool first.": layer add, delete, lock and unlock, rename and move; page add; Delete This Page; Delete Current Page.
- Visibility toggles stay enabled.
- With Project only: the page tabs of other pages are disabled with the same tooltip.

## Properties panel

- One element selected: as today. Point fields edit the shared point. A projected element shows its fields as read-only, and its state: "Projected from <layer>" or "Lost: the source is deleted", and the button **Remove Projection**.
- Constraints: each line names the other bound parts, for example "● Perpendicular — Bottom edge".
- Two or more elements selected: "N elements selected". No fields.
- Insert from Sketch tool active: the tool heading, the tooltip text, the button (Choose Page and Sketch, then Take This Sketch) and the chosen name as "<page> / <layer>". A refused choice shows: "Choose a different sketch."

## Modal windows

All modal windows use the card look of spec 002 (FR-025). Esc does the same as Cancel.

| Window | Text | Buttons |
|---|---|---|
| Delete page (removed by specification 022) | "Delete the page "<name>"? The page, all its layers and all its sketches go away. You cannot undo this." | Cancel, Delete |
| Close project with changes | "Save the changes to "<name>"?" | Save, Discard, Cancel |
| Quit with changes | "These projects have changes that are not saved:" + list | Save All, Discard All, Cancel |
| Save over an older format | "This file has format version N. The save changes it to version M. Older SketchaNova versions cannot open it after that." (text of specification 023) | Cancel, Save |
| Remove projection | "Remove the projection of "<name>"? Its constraints in this sketch go away too." | Cancel, Remove |
| Error | The `FileError` or `SketchError` text | OK |

## Project tab bar

A project with changes shows "●" after its name. The tooltip of a saved project gives the file path.

## Theme tokens (`theme.rs`)

| Token | Use |
|---|---|
| `projected` | Projected geometry on the canvas (a violet, different from accent and constraint colours) |
| `lost` | Lost projected geometry (dim red, dashed) |
| `candidate` | Project tool candidates (teal). Free: 60 % opacity. Picked: full, with a glow (research D20) |
