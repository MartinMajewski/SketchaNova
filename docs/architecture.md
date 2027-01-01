# Architecture

Layered Cargo workspace, modelled on SolidCraft's layout (`crates/*` by layer, `apps/*` as thin binaries) at a fraction of its size. Layers are added when a spec needs them.

| Layer | Crate | Role |
|---|---|---|
| L0 | `crates/geom` (`sketchanova-geom`) | `Point`, `Rect`, display `Unit`s; distances. No deps. |
| L1 | `crates/sketch` (`sketchanova-sketch`) | `Geometry`, the content of one sketch: shared points with ids, elements, constraints and projections; `Entity` for picking and bounds; `extract` and `insert` for copies. `connect.rs`: common end points without a constraint (`join`, `separate`) and `move_points`, the one function that moves points, keeps arcs on their ends and moves coincident points together (spec 030). Both use one table of the elements at each point. `profile.rs`: a circle or a polygon is a natural profile, and a composed profile is an element that refers to other elements. Each of them owns its fill (`Element::fill`, spec 031), and `Geometry::area` gives its closed loops; the loops are calculated, and `Geometry::drawing` gives the one drawing sequence for the canvas, the picking and the export (spec 019). `index.rs`: `Geometry::index` gives a temporary index for checks of many elements. The solver in `solver.rs` applies constraints to the connected part of a sketch. It uses `linalg.rs` for the numerical solution (spec 033). |
| L2 | `crates/doc` (`sketchanova-doc`) | `Project` → `Page` → layer tree (`TreeNode`: a `Sketch` or a `Group`). A `Sketch` has a name, its states and its `Geometry` (spec 023); projections between the sketches of a page; `Project::validate`; sample content. `delete.rs`: `Page::without` deletes groups, sketches and elements on a copy of the page, or gives the reason for the refusal (spec 021). |
| L3 | `crates/io` (`sketchanova-io`) | The project file (JSON, format version, migration steps, atomic save; format 7 since spec 044, clipboard version 6) and the clipboard text. `svg.rs` exports one page as an SVG file (spec 016). Later: DXF / DWG / PDF export and import. |
| L4 | `crates/engine` (`sketchanova-engine`) | `History`: the steps for Undo and Redo of one open project (spec 022). Each step keeps a full copy of the project, so an action needs no undo code. `name.rs` finds the name of a step from the difference between two copies. |
| L5 | `crates/ui-egui` (`sketchanova-ui-egui`) | The egui front end. |
| app | `apps/sketchanova` | `main.rs`: window + `SketchApp`. On macOS, `build.rs` links `Info.plist` into the executable. It gives the application name to the menu bar (spec 038). |

## Data model (spec 004)

```text
Project ─┬─ name, unit, next_id
         └─ pages: [Page] (1 or more)
              └─ layers: [TreeNode] (tree, drawing order, 1 or more sketches)
                   ├─ Sketch ── geometry: Geometry
                   └─ Group ── children: [TreeNode]

Geometry ─┬─ points:      [SketchPoint]   shared by elements and constraints
          ├─ elements:    [Element]       refer to points
          ├─ constraints: [Constraint]    refer to points and elements of this sketch
          └─ projections: [Projection]    own read-only points and elements of this sketch
```

### Polygon (specification 044)

The Polygon tool makes a composed profile of lines with common end points. It also makes a construction circle.
The older polygon element stays a natural profile.
The polygon constraint refers to the circle first and then to the sides in sequence.
The solver keeps the turn direction and the relation between the corners and the circle.
The outer circle goes through the corners. The inner circle touches the middle of each side.

If the user deletes the polygon constraint, the sketch replaces it with Equal and Coincident or Tangent constraints.
For an even number of sides and an inner circle, Angle replaces one Equal constraint.
If the diameter has a lock, a Radius dimension keeps the size of the circle.
If the user deletes a part, only the parts that stay can get these constraints.
A change to the profile alone keeps the polygon constraint.

The common value row in `controls.rs` can show a value lock.
The polygon dimension and the properties panel use the same diameter and lock state.
The lock holds the radius during an indirect change. A direct input can change the diameter and keep the lock.
Format 7 stores the circle type, the references, the lock state and the position of the dimension.

### Equal and Tangent (specification 045)

- Equal uses one radius variable for a group of equal circles. A drag, an exact value or a Radius dimension applies to the group.
- Equal compares line lengths or the distances from arc centres to start points. For a circle and an arc, it compares the circle radius with the arc radius.
- Tangent uses the infinite line and the full circle of an arc. The solver gets the side or contact type from the geometry before each solution.
- A common end can be one point or two points that active Coincident constraints connect. At this end, the solver uses an angle equation.
- The solver checks the distance and the contact type after each solution. A common end also requires the correct angle.
- The file format stays the same. When a project opens, only satisfied Equal and Tangent constraints control the geometry.

### Pins and dimensions (specification 042)

- A pin holds a point at its present position. The solver checks pins first when geometry follows a change.
  The file keeps the name `Fixed`. A `Fixed` constraint on an element has no effect.
- Format 6 adds `Constraint::derived`. Its default is false for earlier files.
  A derived dimension measures the geometry. The solver and the constraint counts ignore it.
  Clipboard version 5 keeps this state. Paste omits pins. A transfer between sketches keeps them.
- When `Tab::record` records a step, `Project::sort_dimensions` checks the dimensions in order.
  The check ignores locks and respects projections. It changes no geometry.
  If a check fails, the dimension keeps its state. The check continues with the next dimension.
  The app does not run this check when it opens a file.
- `Tab` keeps one selected dimension and the IDs of the dimensions visible at the click.
  The properties panel and the constraint list use the same controls.
  For a derived dimension, the panel keeps the result of `Geometry::fixing` until the geometry changes.
- In `properties.rs`, `information` puts explanations below the title and above the controls.
  The information area stays readable when the controls are disabled.

The project file is `{format, app, project}`. A file of an older format goes through the migration steps of `crates/io/src/migrate.rs`. Then `Project::validate` checks it. Format 5 adds the optional position of a dimension, and its step changes no data (`specs/039-dimension-constraints/data-model.md`). See `specs/031-profile-kinds/plan.md` ("File conversion") for format 4 and `specs/023-sketch-terms/contracts/project-file.md` for format 3 and its links to the older formats.

## Move elements between sketches and profiles (spec 032)

- In `sketch`, `Geometry::transfer` separates common points and copies shared elements. Each sketch keeps the constraints that refer only to its parts.
- `Geometry::take_from_profiles` applies the last shape rule of specification 031. It releases the elements of an open profile at its position.
- In `doc`, `Page::move_request` resolves the parent profile of each selected row. `Page::moved` calculates the new page, ids, selection and effects on a copy.
- The target gap uses the drawing order before the move. The page updates the sources of projections and checks for loops.
- In `ui-egui`, `layers.rs` uses the drawing order for the rows in a profile. Its child rows share one drop area for a group or sketch.
- `change_rows` applies a drag or Remove from Profile. If profiles must dissolve, one question lists their names.
  After confirmation, the app checks the tab, page and project. Then it calculates the change again.
  The history records one step.

## Constraint and construction indicators (specification 036)

- In `sketch`, `Index::constraint_counts` counts a constraint once per element, also for references to shared points.
  The solver and the index use the same satisfaction checks.
- In `ui-egui`, `layers.rs` reads the counts once per open sketch. The bar uses the canvas constraint or warning colour.
  The construction flag selects a dashed mask in `scene_tree_icons.rs`. All rows of a shared member use the same indicators.
- `canvas.rs` expands selected groups into sketches and selected composed profiles into members. A parent highlight does not expand the selection.
  `constraint_marks.rs` places one symbol per eligible constraint, subject to the available space.
  The pointer can show a tooltip for a visible symbol. A refusal can show causes outside the selection in the target sketch.

## Constraint highlight (specification 043)

Each tab keeps the constraint id and the pointer location in `constraint_glow`.
The canvas tests only visible symbols and dimension texts. The properties panel tests the complete row.
Both use `theme::glow`. The state colour stays above the blue glow.
The panel reveals a hidden row once for each new canvas value.
The canvas reads the list value in the next frame. A change requests one more frame.
The canvas and the layer tree use `constraint_hover` for the related elements.
Neither value enters the project or the Undo history.

## UI layout (`crates/ui-egui/src`)

Row 1 is the menu bar. Row 2 is the project tab bar. The canvas fills the window below the project tab bar. All other parts are floating cards on the canvas (spec 002, FR-019 to FR-025).

```
┌──────────────────────────────────────────────────────────────────┐
│ SketchaNova  Project  Edit  View  Window  Help    menu_bar.rs   │ menu bar (spec 003)
├──────────────────────────────────────────────────────────────────┤
│ [Project A ×] [Project B ×] [+]                         lib.rs   │ project tab bar
├──────────────────────────────────────────────────────────────────┤
│ ╭──────────╮ ╭─────────────────────────────────────────────────╮ │
│ │ Sketching│ │ Sketch  Analyse  [Text]            [Search ⌘ K] │ │ workspace card + ribbon card
│ │    ▾     │ │ [Line][Rect][Circle][Arc] │ [Trim]… │ …         │ │ ribbon.rs, search.rs
│ ╰──────────╯ │   Draw ▾      Modify ▾     Constrain ▾  Arrange ▾│ │
│              ╰─────────────────────────────────────────────────╯ │
│ ╭ P1 v╮P2 v +                                ╭ Properties   ╮   │ page tabs, page_tabs.rs
│ │ Layers +G+S│                                │              │   │ side cards
│ │ layers.rs │    sheet + grid + entities      │ properties.rs│   │
│ ╰───────────╯         canvas.rs               ╰──────────────╯   │
│ ╭──────────────────────────────────────────────────────────────╮ │
│ │ − 76% + Fit │ Grid 5 mm Snap │ X Y                            │ │ view bar card, view_bar.rs
│ ╰──────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────┘
```

- `menu_bar.rs`: the main menu bar as constant data (`MENUS`), the menu shortcuts and the About window. Application and project commands go here. Sketch and export commands go into the ribbon. Unit tests check the content against `specs/003-main-menu/contracts/menu-bar.md`.
- `macos_menu.rs` (macOS only, spec 038): the menu in the macOS menu bar. It makes the menu data from `MENUS`, and `muda` shows it.
  The application menu is always there. With the setting "Main menu: System", all menus are there and the window bar shows only the mark, the name and the build label.
  A selected item goes into a queue. The app reads one item in each frame and checks it against the current state.
  All Quit commands use the close request of the window, so that the question about changes comes first.
- `catalogue.rs`: the command catalogue as constant data. A workspace has tabs, a tab has categories, and a category has commands. Unit tests check the content rules (spec 002, FR-026 to FR-035).
- `ribbon.rs`: `RibbonState` (workspace, last tab of each workspace, contextual tab, active tool, pins) and the ribbon UI. `RibbonPrefs` is saved with eframe persistence. A category is a set of ribbon commands. "Group" is only a tree group in the layers panel.
- `search.rs`: the command search with its rank (`Cmd/Ctrl+K` or `S`).
- `settings.rs`: the settings of the application and their window (spec 019). The app storage keeps them, not the project file.
- `glossary.rs`: the glossary window of the Help menu (spec 023). Its terms are the same as in `docs/glossary.md`, and a test compares them.
- `fill.rs`: the triangles for the fill of a profile, with `lyon_tessellation` (spec 019). egui fills only convex shapes.
- `cards.rs`: `card_layout` gives the card rectangles with one gap. `layers_edge` sets the width of the Layers card, which is an application preference (spec 021). `card_frame` gives the card look. Menus and popups get the same look from `theme.rs`.
- `theme.rs`: The dark theme uses corporate tokens v1.4.0. State tints have priority over class colours. The [015 interface contract](../specs/015-interface-wide-oxanium/contracts/interface.md) defines the inner glow for selection and focus.
- The embedded Oxanium Regular face supplies UI text and numeric values. Oxanium SemiBold supplies titles and emphasis. Local Arial and bundled fonts supply missing glyphs.
- `ribbon.rs` includes each class mark in the category button width. See the [interface contract](../specs/014-element-class-colours/contracts/interface.md).
- `layers.rs`: the layer tree. A click on a parent row selects and opens the parent, and a second click closes it. Each open group, sketch and profile has a guide line in its class colour. A row outside the visible area does not draw its contents, but it keeps its height (spec 024). The drop depth follows the horizontal movement of the drag (spec 020). `pick` applies a click with its modifier to the selection, and the context menu has Rename, Group Sketches and Delete (spec 021).
- `controls.rs`: `name_field` is the one text field for the name of an item, in the tree and in the properties panel (spec 021). The file also has the controls that the egui style cannot draw: checkbox, main button, danger button, value group, number field, text field and colour (spec 017).
- `input.rs` gives each action its own frame (specification 022, research R9).
  The input hook puts window events, resolved macOS menu commands and the close request in one queue, in that order.
  Text commands stay with the field that had focus when they arrived. A clipboard reply completes the Paste command.
  Before an outside press, project command or close request, the queue gives the number field a frame without events.
  The field loses focus and applies the text. Enter and Tab use the focus rules of egui. Escape discards the text.
  During a drag, the first menu command waits for release. Pointer events can complete the drag. A close request can proceed.
  The queue requests another frame only if it can process an item.
  Only a refusal from the end of the edit stays visible through the next action. See [length-field-input](defects/length-field-input.md).
- `interface_size.rs`: the size of the full interface, 80 % to 200 %. A small window limits the used size. The selected size is an application preference (spec 017).
- `scene_tree_icons.rs`: SVG icons rasterized to textures, one for each size and density. The sources are the Phosphor files in `assets/icons/phosphor/`, the own drawings in `assets/icons/commands/` and `assets/icons/scene-tree/arc.svg`. The macro `icon!` in `catalogue.rs` puts the SVG of each command into the catalogue. `ribbon.rs` gives the icons their class colour.
- `export.rs`: the SVG export panel, its options and the worker thread that writes the file (spec 016). `SketchApp.export` holds its state. The panel shows while SVG is the active ribbon tool.
- `hand_cursor.rs`: the hand cursors (`Grab`, `Grabbing`, `PointingHand`) are painted from Phosphor icons in the pointer colours of the system. On macOS, the pointer colours come from the `defaults` tool.
- State: `SketchApp { tabs: Vec<Tab>, active, ribbon, ribbon_height, about_open, modal, quit_confirmed, tree_tool }`.
- Each `Tab` has its `Project`, the `saved` copy (a different project shows "●"), the file `path`, `upgraded_from`, the current page, the selected elements (`selection`) or the selected groups and sketches (`selected_nodes`), the active sketch of each page and the `View` (camera, grid and snap settings).
- `tree_tool` is the active tool that depends on the layer tree: Project (`project_tool.rs`) or Insert from Sketch (`insert_tool.rs`). While it is active, the lock rules of `lock_reason` disable the changes of the layer tree and the pages.
- `ProjectTool` keeps the geometry that the user selected for the projection. It is separate from the normal selection, which stays as it is. The layer tree, the canvas and the properties panel all read it. `reveal` and `in_tree` hold the item under the pointer, so that the tree and the canvas highlight the same geometry. The tree opens to `reveal` only for one frame at a time (spec 024).
- `history` in each `Tab` keeps the steps for Undo and Redo. One place at the end of `SketchApp::ui` makes them: it compares the project with the last copy after all panels. It waits while a pointer button is down or a text field has the focus. It checks the project with `Project::validate` first and refuses an invalid change. New code that changes the project thus needs no call. A command can set `step_name` to give its own name to the step (spec 022).
- `modal` is the one open modal window: show a hidden sketch, close or quit with changes, save over an older format, delete a page, confirm the release of profile elements, or a message. Esc does the same as Cancel. All other deletions open no window, because Undo exists.
- The properties panel calls `constraint_list.rs` for one element or a composed profile (spec 037).
  The list and the canvas use the symbols and tooltips in `constraint_marks.rs`.
  The list sets `Tab.constraint_hover` for the canvas and the layer tree.
  The app opens the warning at the pointer before it deletes a constraint.
  The sketch gives new elements numbered names. Paste puts the copies above the front selected element or its parent profile (spec 041).
  With a selected sketch, Paste puts the copies first in that sketch. With no selection, Paste uses the active sketch.
  Paste refuses a group, multiple containers or a locked target.
  Paste removes one final `-copyN` suffix from each source name. It adds `-copyN` with the lowest number from 1 that is free on the page.
- Canvas camera: model mm, y up. `zoom` = screen points per mm. Scroll pans. Pinch or Cmd+scroll zooms around the cursor. Middle or right drag pans. With no active tool, a click selects and a right-click opens the context menu. If a menu or the About window was open at the frame start, the click only closes it. The canvas gets the pointer input in the gaps between the cards. With no tool that accepts canvas input, the canvas shows the control points of the selected elements of the active sketch (spec 012, `crates/ui-egui/src/control.rs`). A drag of a control point moves or changes the element. The constraint commands use the selection or start a tool in `constrain_tool.rs`. The dimension commands and the value field are in `dimension_tool.rs`, and `dimension_marks.rs` draws each dimension in place of its symbol (spec 039). A click on the text selects the dimension. A drag of the text uses the same drag as a control point. The canvas draws the symbols in `constraint_marks.rs` (spec 033). The draw tools Line, Rectangle, Circle and Arc are one `DrawTool` with a kind (`draw_tool.rs`, spec 030). The setting "Connect to existing points" shows in the properties panel while a draw tool is active. The Line tool uses an end point again if the click is within 6 screen points and Snap points is on (spec 019, `Page::snap_end`). It starts each line at the end of the line before it, until Escape, a right-click or a closed outline ends the line series (spec 029). A circle centre gets a Coincident constraint. Rectangle uses two opposite corners. `Geometry::add_rectangle` adds four connected lines, four axis constraints and one composed profile in one step (spec 035). `Esc` cancels the drag. Over a control point that cannot change, the pointer stays the standard pointer and a lock badge shows beside it.

## Arc tool and tool modes (specification 040)

- The L1 function `arc_through` calculates the centre and the direction from three points. `Geometry::add_arc` stores a counter-clockwise arc in one step.
- At L5, `DrawTool` keeps two positions. From Centre adds the signed pointer turns. The preview and the click use the same calculation.
- A projected end gives only its position. With connections on, an arc centre on a projected point gets a Coincident constraint.
- The [command catalogue](../specs/002-ribbon-structure/contracts/command-catalogue.md) gives the tool modes. `RibbonPrefs` keeps their names outside the project.
- A chevron or a long click opens the mode menu. In the Draw menu, the mode buttons appear below the Arc row.
- The ribbon, search, tool badge and properties panel use the current mode. The layer tree keeps its arc icon.

See the [Arc tool specification](../specs/040-arc-tool/spec.md).
