# Research: Data model and file operations (prior art)

**Feature**: [spec.md](spec.md) | **Date**: 2026-12-13

This file records how other applications keep sketches, constraints, reference geometry and file versions. It is a concept study. It does not copy code, text or file-format internals (constitution, principle VI). For FreeCAD (LGPL), only the public user documentation was read, not the source code. SolidCraft is MIT OR Apache-2.0. If code from SolidCraft is used later, `ATTRIBUTION.md` gets a row.

The plan phase adds its technical decisions below the prior art.

## 1. Sketch structure

| Application | Container of a sketch | Geometry | Identity |
|---|---|---|---|
| SolidCraft | One sketch is one feature in the design timeline. | Points, curves and constraints are three separate lists. A curve refers to its points by id. Point 0 is always the fixed sketch origin. | Each point, curve, constraint and link has a string id. |
| Fusion | A sketch belongs to a component and lies on a plane or a face. | Sketch points, sketch curves, constraints and dimensions. Curves share sketch points. | Internal ids. The user sees names only for sketches. |
| FreeCAD | A sketch is a document object on a plane. | One list of geometry, one list of constraints, one list of external geometry. | A constraint refers to geometry by its index and to a vertex by a position code (start, end, centre). The two axes and the external geometry have negative indices. |
| AutoCAD | No sketch object. Constraints attach directly to drawing objects in model space. | Lines, arcs, circles and polylines on layers. | Object handles. |

**Result for SketchCraft:**
- Shared points with stable ids are the common pattern (SolidCraft, Fusion). Index-based references (FreeCAD) break when an element is deleted, and the application must renumber all constraints.
- SketchCraft is the only one of the four that maps sketches to layers. AutoCAD has layers but no sketch. The user's model (one sketch for each layer) joins the two ideas.

## 2. Constraints

- All four applications use two families: geometric constraints (coincident, parallel, tangent, …) and dimensional constraints (distance, radius, angle).
- SolidCraft, Fusion and FreeCAD keep constraints inside one sketch. A constraint never binds two sketches directly. A sketch gets geometry from outside only as reference geometry (section 3).
- AutoCAD lets a constraint bind the insertion point of an external reference (xref), but not the objects inside the xref.
- SolidCraft and FreeCAD know "driven" (reference) dimensions. A driven dimension measures and does not constrain. Not in scope for SketchCraft version 1.

**Result for SketchCraft:** a constraint binds only points and elements of its own sketch, plus projected geometry in this sketch. This agrees with the user's decision.

## 3. Projected (reference) geometry

| Application | Name | Behaviour |
|---|---|---|
| SolidCraft | Link (`project`, `include`, `intersect`) | The sketch keeps the link (what it refers to) and the last geometry that the link gave. When the model changes, the document resolves the link again and replaces the geometry. Linked points are fixed for the solver. Linked circles keep their radius. Linked geometry can take constraints and dimensions like other curves. |
| Fusion | Project | Projected geometry shows in a special colour, cannot be edited, and follows the source. The user can "break the link". The geometry then becomes normal, editable sketch geometry. If the source goes away, the projection is lost and shows as an error. |
| FreeCAD | External geometry | Projected edges and vertices from outside the sketch show in a special colour. They stay linked to the source. They only help to constrain the sketch and are hidden outside the sketch. |
| AutoCAD | Xref | A full drawing as a read-only reference. It updates when the source file changes. |

**Result for SketchCraft:**
- Store the projection as a link (source sketch, source element) plus a copy of the last geometry. A file can then always be drawn, also if the source is not available.
- The solver treats projected geometry as fixed.
- Projected geometry has its own colour (a new `theme.rs` token when a spec adds the display).
- A projection cycle (layer A projects from B and B projects from A) must be refused. Otherwise an update never ends.
- If the source element is deleted, keep the last geometry and mark the projection as lost (Fusion and SolidCraft both keep the geometry visible).
- "Break link" is a useful later command. It is not in version 1.

## 4. File format versions and migration

| Application | Version tag | Older files | Newer files |
|---|---|---|---|
| SolidCraft | `"format": "<prefix>N"` at the top of a JSON file. | Opened. A chain of steps (N → N+1 → … → current) rewrites the JSON before typed reading. Each step is a small function on the JSON value. | Opened with a warning. Unknown parts are kept and written back on save. |
| AutoCAD | A DWG version code at the start of the file. | Opened. | Not opened. The user must save to an older format, and new data is lost. |
| FreeCAD | A program version in the document file. | Opened. | Often opened, with no guarantee. |

**Result for SketchCraft:**
- An integer format version at the top of the file, separate from the application version.
- A chain of migration steps, one for each version change. Each step changes the raw file data before typed reading, as in SolidCraft. Then the typed model only knows the current version.
- A file with a newer version is refused with a clear message (user decision). This is the AutoCAD rule. SketchCraft does not take the SolidCraft "newer file" tolerance.
- Each migration step gets a test with a sample file of the old version.

## Sources

- [Fusion: break link and association to projected geometry](https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/GUID-AFD7EB76-7F33-4215-909D-E7418EB36E82.htm)
- [Inventor: break links from referenced sketches](https://help.autodesk.com/cloudhelp/2019/ENU/Inventor-Help/files/GUID-2CC87B13-2ED1-4052-AC8A-9B719907AA5B.htm)
- [FreeCAD wiki: Sketcher External](https://wiki.freecad.org/Sketcher_External)
- [FreeCAD wiki: Sketcher scripting](https://wiki.freecad.org/Sketcher_scripting)
- [FreeCAD wiki: Sketcher reference](https://wiki.freecad.org/Sketcher_reference)
- [AutoCAD LT: limited parametric drawing functionality](https://help.autodesk.com/cloudhelp/2015/ENU/AutoCAD-LT/files/GUID-A950070D-4AEB-4F0E-B1D9-0AD53E10048C.htm)
- [AutoCAD LT: working with drawings in earlier versions](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-LT/files/GUID-EF31EA35-11FA-45C0-9A10-0549E1B11135.htm)
- [AutoCAD version history](https://www.wikipedia.org/wiki/AutoCAD_version_history)
- SolidCraft source (MIT OR Apache-2.0): `crates/sketch/src/model.rs`, `crates/sketch/src/link.rs`, `crates/format/src/lib.rs`.

## Decisions (plan phase)

### D1. Identity: one `Id(u64)` for the full project
- **Decision**: All pages, layers, groups, points, elements, constraints and projections use one `Id(u64)` type. The project holds the next free id (`next_id`). Ids never repeat in one project.
- **Rationale**: References across sketches (projection sources) and across pages (the Insert tool) need ids that are unique in the project. One type keeps the reference type small (`Ref::Point(Id)`, `Ref::Element(Id)`).
- **Alternatives**: Ids for each sketch (refused: a projection then needs two ids for one reference). String ids as in SolidCraft (refused: no need for readable ids, more memory). Index references as in FreeCAD (refused: delete renumbers, FR-004).

### D2. Storage: lists in drawing order
- **Decision**: `Vec<SketchPoint>`, `Vec<Element>`, `Vec<Constraint>`, `Vec<Projection>`. A search by id is linear.
- **Rationale**: The element order is the drawing order and the layers panel order. 10 000 elements take less than 1 ms to search. `// shortcut: linear search by id, add an id index when a page holds more than 100 000 elements.`
- **Alternatives**: `BTreeMap` by id (refused: loses the drawing order, needs a second order list).

### D3. Resolved geometry
- **Decision**: The current `Entity` enum stays as resolved geometry with positions. `Sketch::resolve(&Element) -> Option<Entity>`.
- **Rationale**: Canvas, picking, bounds and extent keep their tested code.

### D4. Arc by centre, start and end
- **Decision**: An arc refers to three points: centre, start, end. Counter-clockwise. Radius = |start − centre|. The end point gives only the end angle. A sweep of 0 becomes 360°.
- **Rationale**: Fillets share their end points with lines (US1). SolidCraft does the same. The solver (later) adds the rule |end − centre| = radius.
- **Alternatives**: Centre, radius and two angles (refused: end points cannot be shared).

### D5. Polygon
- **Decision**: One element with a centre point, radius, sides and rotation (spec FR-006). Its corners are not shared points.

### D6. Projection
- **Decision**: A projection is stored in the target sketch with its source layer id, source reference and a `lost` flag. It owns read-only points (and for a line, one line element) in the target sketch. These have `link: Some(projection id)`. `Page::refresh_projections` copies the source positions, or sets `lost`.
- **Rationale**: Constraints bind projected geometry like other geometry (FR-021). The file holds the last geometry, so a lost source still shows (FR-023).
- **Cycle check**: Before a new projection, a depth-first search over "layer A projects from layer B" links of the page. If the source can reach the target, the projection is refused.

### D7. Changes that are not saved
- **Decision**: Each tab keeps a copy of the project at the last save or open. "Changed" = `project != saved`.
- **Rationale**: The panels edit the model directly. A change flag would need a call in each panel. The compare of 10 000 elements takes less than 1 ms.
- **Alternatives**: A flag set by the command engine (L4 does not exist yet).

### D8. File format: JSON
- **Decision**: One JSON file, extension `.sketchcraft`, `serde_json`. Top-level object: `format`, `app`, `project`.
- **Rationale**: Readable, simple to compare in git, and the migration steps can change the raw JSON value before typed reading (as SolidCraft does). f64 values keep full precision.
- **Alternatives**: A binary format (refused: no need for size; hard to migrate). RON or TOML (refused: deep trees are hard to read in TOML; RON has fewer tools).

### D9. Migration chain
- **Decision**: `type Step = fn(&mut serde_json::Value) -> Result<(), String>`. `const MIGRATIONS: &[Step]`; entry `i` changes format `i + 1` to `i + 2`. `FORMAT_VERSION = MIGRATIONS.len() + 1`. Open: read `format`; if it is higher than `FORMAT_VERSION`, refuse; else apply the steps from `format - 1`; then typed reading; then `Project::validate`.
- **Rationale**: The current version follows from the step list, so the two cannot disagree. A new format change is one new step and one new fixture file.
- **Test of the mechanism now**: Format 1 has no step. A unit test runs `migrate` with test steps (format 1 → 2 → 3) on a test value. The fixture `format-1-sample.json` stays in the repository. Each later format version must open it (FR-055).

### D10. Atomic save
- **Decision**: Write `<name>.sketchcraft.tmp` in the same folder, flush, then `std::fs::rename` over the target. If a step fails, remove the temporary file and return the error.
- **Rationale**: The old file stays complete if the save fails (FR-046).

### D11. Hostile files
- **Decision**: Refuse files larger than 256 MiB before reading. `serde_json` has a recursion limit of 128. After reading, `Project::validate` checks: unique ids, `next_id` larger than all ids, all references valid, all references agree with the constraint table, all numbers finite, radius > 0, sides ≥ 3, each page has one or more layers, the project has one or more pages, no projection cycle.
- **Rationale**: Principle IV. A damaged file gives an error and no change to open projects.

### D12. Native file windows: `rfd`
- **Decision**: `rfd::FileDialog` (synchronous) for Open, Save and Save As, with the filter `SketchCraft project (*.sketchcraft)`.
- **Rationale**: Native look on macOS, Windows and Linux. MIT licence. The frame waits while the window is open. This is normal for a modal file window.
- **Alternatives**: `egui-file-dialog` (refused: not native). A path field (refused: not usable).

### D13. Copy and paste through the system clipboard
- **Decision**: Copy writes `{"sketchcraft_geometry": <format>, "sketch": {...}}` with `Context::copy_text`. `Cmd/Ctrl+V` gives `egui::Event::Paste(text)`. The context menu sends `ViewportCommand::RequestPaste`, which gives the same event in the next frame. Paste ignores text that does not parse as SketchCraft geometry, and refuses geometry of a different format version.
- **Rationale**: egui-winit 0.37 turns `Cmd/Ctrl+V` into a `Paste` event only when the system clipboard holds text. No key event comes through. An internal clipboard thus cannot get the shortcut.
- **Rule**: While a text field has the keyboard focus, the text field gets the paste, not the sketch.
- `// shortcut: clipboard geometry must have the same format version, migrate it when a format 2 exists.`

### D14. Active sketch
- **Decision**: The tab keeps the active layer id for each page id (`BTreeMap<Id, Id>`). The default is the first layer of the page. It is UI state and not in the file.
- **Rationale**: A change of the active layer is not a change of the project (no "not saved" mark).

### D15. Close and quit with changes
- **Decision**: Close Project: one modal window with Save, Discard and Cancel. Quit and the window close button: eframe sends `close_requested`. If a tab has changes, send `ViewportCommand::CancelClose` and show one modal window that lists the changed projects, with Save All, Discard All and Cancel. Save All saves each project. A cancelled save window stops the quit.
- **macOS system menu**: The default system menu of winit has Quit with `Cmd+Q`. It ends the application with no close request, so changes are lost with no question (found in the US6 manual check). The application turns this menu off (`EventLoopBuilderExtMacOS::with_default_menu(false)`). `Cmd+Q` then reaches the in-window shortcut, which asks first. Cost: no system application menu (Hide, Services). This replaces the note of spec 003, research R2.
- **Later (specification 038)**: The default menu stays off. The application installs its own menu, and its Quit sends the close request. See the [menu contract](../038-macos-menu/contracts/menu.md). The application menu is available again.

### D16. Projection of all shapes (spec revision 5)
- **Decision**: A projection of an element owns a copy of the source element with the same `Shape` kind, and its own copies of the points of the shape. `Sketch::add_projection(ids, source_layer, source, at: &[Point], shape: Option<&Shape>)` maps the source points in `Shape::points()` order to the new owned points. `update_projection(id, Some((positions, shape)))` copies the positions in the same order and the values (radius, sides, rotation) of the source shape. A projection of a point (`Ref::Point`) owns one point and no element. A projection of a `Shape::Point` element owns one point and one point element.
- **Rationale**: One rule for all shapes. The order of `Shape::points()` is fixed for each shape, so no map is stored. Constraints bind projected circles and arcs like other ones (FR-021).
- **File**: Format 1 has not gone to users yet, so the file format does not change its version. `Projection` keeps its fields. The source can now be any element.

### D17. Reference-only layers (FR-064 to FR-066)
- **Decision**: `Page::pick(p, tol, active)` picks only in the active layer, projected elements included. `Page::hit(p, tol, active) -> Option<(Id, String)>` gives the top visible element of a different layer, for the hover tooltip and the underline in the layers panel. The canvas draws layers that are not active with 50 % opacity (`gamma_multiply(0.5)` at the draw call, no new token). A click on an element in the layers panel makes its layer active.
- **Rationale**: The rule "visual reference only" lives in one function. Snapping and constraint tools (later) use the same function, so FR-066 holds for them.
- **Underline**: `layers.rs` gets the layer id to underline from `Tab.hover_layer`. If a collapsed group holds the layer, the group name gets the underline (`CollapsingState::is_open`).

### D18. Tool state and tool lock (FR-069 to FR-071)
- **Decision**: `RibbonState.tool` stays the single active tool (spec 002). A click on a different tool replaces it, so FR-071 holds with no new code. The state of a layer tool is `SketchApp.layer_tool: Option<LayerTool>` with `LayerTool::Insert(InsertTool)` or `LayerTool::Project(ProjectTool)`. At the start of each frame, `sync_layer_tool` stops the state when `ribbon.tool` is no longer its command (no change to the project).
- **Lock rule**: `SketchApp::blocked() -> Option<&'static str>` gives "Stop the active tool first." while a layer tool is active. The layers panel, the page strip and the menu bar disable the commands of FR-070 with this tooltip. With the Project tool, the page strip also disables the other page tabs.
- **Locked active layer**: `RibbonState.sketch_locked: bool`, set each frame from the effective locked state of the active layer. While it is true, all commands of the Sketch tab are disabled with the tooltip "The active layer is locked." (FR-069). The paste context entry uses the same state. `// shortcut: the rule is by tab (Sketch); change to a per-command flag when a Sketch tab command does not change the sketch.`

### D19. Project tool state
- **Decision**: `ProjectTool { target_page: Id, target_layer: Id, source: Option<Id>, picked: Vec<Ref> }`. Its methods do not use egui: `start` (refuses a locked target), `choose(page, layer)` (refuses the target and a cycle with `Page::can_project_from`), `toggle(Ref)`, `select_all(page)`, `clear`, `candidates(page) -> Vec<Candidate>` (each source point and element, with the state free, picked or done) and `finish(page, ids) -> Result<Vec<Id>, SketchError>`.
- **Finish**: One clone of the page is the undo point. All projections go into the clone. If one fails, the page does not change (FR-015). A picked point that belongs to a picked element is skipped (spec edge case).
- **Done**: A candidate is done when the target already has a projection with the same `source_layer` and `source`.
- **Pick in the tool**: `candidate_at(page, p, tol) -> Option<Ref>`. A point within the tolerance wins over a curve, so a click near a circle centre picks the centre (FR-064).

### D20. Candidate colour
- **Decision**: One new token `candidate` (teal, `rgb(38, 166, 154)`). Unselected: the token at 60 % opacity, width 1 px. Selected: full opacity, width + 1.5 px, and a glow (a second stroke, width + 6 px, 25 % opacity). Done: the `projected` token.
- **Check**: A unit test in `theme.rs` makes sure that `candidate` differs from `accent`, `selection`, `constraint`, `projected`, `lost` and the construction colour.
