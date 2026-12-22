# Data Model: Data model and file operations

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md) | **Decisions**: [research.md](research.md)

All lengths are f64 millimetres, y up. All angles are f64 degrees. Names in `code` are Rust names.

**Changed by [specification 019](../019-sketch-profiles/data-model.md)**: the shape `Profile` is new, and `Style.fill` does not exist any more. The file has format 2.

## Overview

```text
Project ─┬─ name, unit, next_id
         └─ pages: [Page] (1 or more)
              └─ layers: [LayerNode] (tree, drawing order, 1 or more layers)
                   ├─ Layer ── sketch: Sketch
                   └─ Group ── children: [LayerNode]

Sketch ─┬─ points:      [SketchPoint]   shared by elements and constraints
        ├─ elements:    [Element]       refer to points
        ├─ constraints: [Constraint]    refer to points and elements of this sketch
        └─ projections: [Projection]    own read-only points and elements of this sketch
```

The **layer graph** of the spec (FR-002) is `Page.layers` (the tree) plus the projection links between the sketches of the page.

## L1 `sketchcraft-sketch`

### `Id`
`Id(u64)`. Unique in one project. Serialized as a number.

### `Ids`
The id source. `next: u64`. `fresh() -> Id` returns `next` and adds 1. The project owns one `Ids`. Sketch operations get `&mut Ids`.

### `SketchPoint`
| Field | Type | Rule |
|---|---|---|
| `id` | `Id` | unique |
| `pos` | `geom::Point` | finite |
| `link` | `Option<Id>` | `Some(projection id)` = projected, read-only |

### `Element`
| Field | Type | Rule |
|---|---|---|
| `id` | `Id` | unique |
| `name` | `String` | |
| `shape` | `Shape` | references valid |
| `style` | `Style` | moved from `doc`; holds `construction` as today |
| `visible`, `locked` | `bool` | |
| `link` | `Option<Id>` | `Some(projection id)` = projected, read-only, not selectable |

### `Shape`
| Variant | Fields | Rule |
|---|---|---|
| `Point` | `p: Id` | |
| `Line` | `a: Id, b: Id` | `a` may equal `b` in position, not in id |
| `Circle` | `center: Id, radius: f64` | radius > 0, finite |
| `Arc` | `center: Id, start: Id, end: Id` | counter-clockwise (D4) |
| `Polygon` | `center: Id, radius: f64, sides: u32, rotation_deg: f64` | radius > 0, sides ≥ 3 |

`Shape::points() -> impl Iterator<Item = Id>` gives the referenced points.

### `Ref`
`Point(Id)` or `Element(Id)`.

### `ConstraintKind`
The current `Constraint` enum, renamed: `Fixed`, `Coincident`, `Horizontal`, `Vertical`, `Parallel`, `Perpendicular`, `Tangent`, `Equal`, `Symmetric`, `Distance(f64)`, `Radius(f64)`, `Angle(f64)`. `label()` stays.

### `Constraint`
| Field | Type | Rule |
|---|---|---|
| `id` | `Id` | unique |
| `kind` | `ConstraintKind` | value finite; Distance ≥ 0; Radius > 0 |
| `refs` | `Vec<Ref>` | agree with the table below; all in this sketch |

Reference table (spec FR-013). The sequence of `refs` is as written. "Curve" = line, circle or arc.

| Kind | Accepted `refs` |
|---|---|
| Fixed | `[Point]` or `[Element]` |
| Coincident | `[Point, Point]` or `[Point, Curve]` |
| Horizontal, Vertical | `[Line]` or `[Point, Point]` |
| Parallel, Perpendicular, Angle | `[Line, Line]` |
| Tangent | `[Line, Circle or Arc]` or `[Circle or Arc, Circle or Arc]` |
| Equal | `[Line, Line]` or `[Circle or Arc, Circle or Arc]` |
| Symmetric | `[Point, Point, Line]` |
| Distance | `[Point, Point]` or `[Point, Line]` |
| Radius | `[Circle or Arc]` |

### `Projection`
| Field | Type | Rule |
|---|---|---|
| `id` | `Id` | unique |
| `source_layer` | `Id` | a different layer of the same page |
| `source` | `Ref` | a point or an element of any shape (D16) |
| `lost` | `bool` | true when the source is gone |

A projection owns the points and the element in its sketch with `link == Some(id)`. A projection of a point owns 1 point. A projection of an element owns a copy of the element (same shape kind) and one point for each point of the shape, in `Shape::points()` order (D16).

### `Sketch`
Fields: `points`, `elements`, `constraints`, `projections` (all `Vec`, drawing order).

Operations. Each returns `Result<_, SketchError>`. Each checks all input first. If the check fails, nothing changes (FR-015).

| Operation | Effect |
|---|---|
| `add_point(ids, pos) -> Id` | Adds a free point (no element). |
| `add_element(ids, name, shape) -> Id` | Checks the references and values. |
| `add_constraint(ids, kind, refs) -> Id` | Checks the table and values. |
| `move_point(id, pos)` | Refuses projected points. Does not check constraints (solver later). |
| `set_shape(id, shape)` | Edits radius, sides or rotation, with the same checks. Refuses projected elements. |
| `delete_element(id)` | Removes the element, the constraints that refer to it, then the points that nothing uses (FR-009, FR-016). Refuses projected elements. |
| `delete_constraint(id)` | |
| `users(Ref) -> (Vec<Id>, Vec<Id>)` | Elements and constraints that refer to a point or an element (FR-017). |
| `resolve(&Element) -> Option<Entity>` | Resolved geometry (D3). |
| `extract(&[Id]) -> Sketch` | A copy of the elements, their points and the constraints that bind only copied parts. No projected parts (FR-028). |
| `insert(ids, &Sketch) -> Vec<Id>` | Adds a copy with fresh ids. Returns the new element ids (FR-030). |

"Points that nothing uses": a point with no element, no constraint and no projection that refers to it, and no `Point` element. A free point added with `add_point` stays until the caller removes it. `// shortcut: free points without an element are only for tests and the solver later.`

### `SketchError`
`UnknownRef(Ref)`, `WrongRefs { kind, refs }`, `BadValue(&'static str)`, `ReadOnly(Id)`, `LockedLayer`, `Cycle`, `SameSketch`, `NotFound(Id)`. `Display` gives an ASD-STE100 sentence for the UI.

## L2 `sketchcraft-doc`

### `Project`
| Field | Type | Rule |
|---|---|---|
| `name` | `String` | |
| `unit` | `geom::Unit` | display unit |
| `ids` | `Ids` | `next` larger than all ids |
| `pages` | `Vec<Page>` | 1 or more |

Operations: `new`, `sample`, `add_page`, `delete_page(index) -> Result` (refuses the last page, FR-041), `validate() -> Result<(), String>` (D11), `page_by_id`, `layer(page, layer id)`.

### `Page`
| Field | Type | Rule |
|---|---|---|
| `id` | `Id` | |
| `name` | `String` | |
| `width_mm`, `height_mm` | `f64` | > 0 |
| `layers` | `Vec<LayerNode>` | 1 or more `Layer` in the tree |

Operations:
- `layers() -> impl Iterator<Item = LayerView>`: depth-first, drawing order, with the effective visible and locked state (a hidden or locked group hides or locks its children).
- `layer_mut(id)`, `add_layer`, `delete_layer(id)`: delete marks projections from it as lost (spec edge case).
- `pick(p, tol, active: Id) -> Option<ElementRef>`: only elements of the active layer, projected elements included (FR-064, FR-067).
- `hit(p, tol, active: Id) -> Option<(Id, String)>`: the layer id and name of the top visible element of a different layer (FR-065).
- `can_project_from(target, source) -> Result<(), SketchError>`: the checks of `project` without a change (FR-062).
- `extent() -> Rect`: as today.
- `project(ids, target_layer, source_layer, source: Ref) -> Result<Id>`: refuses the same layer (FR-025), a target that is locked, a cycle (FR-024), a source that does not exist.
- `remove_projection(target_layer, id)`: removes the projection, its points and element, and the constraints that bind them (US3 scenario 7).
- `refresh_projections()`: copies source positions, sets `lost` (FR-022, FR-023).

### `ElementRef`
`{ layer: Id, element: Id }`. Replaces `ItemRef = (usize, usize)`.

### `LayerNode`
`Layer(Layer)` or `Group(Group)`.

### `Layer`
`id`, `name`, `visible`, `locked`, `sketch: Sketch`. Exactly one sketch (FR-004).

### `Group`
`id`, `name`, `visible`, `locked`, `children: Vec<LayerNode>`. No command makes a group in this feature (plan, Complexity Tracking).

## L3 `sketchcraft-io`

| Item | Description |
|---|---|
| `FORMAT_VERSION: u32` | `MIGRATIONS.len() + 1`; 1 in this feature |
| `MIGRATIONS: &[Step]` | empty in this feature (D9) |
| `to_json(&Project) -> String` | pretty JSON, format `FORMAT_VERSION` |
| `from_json(&str) -> Result<Opened, FileError>` | version check, migration, typed reading, `validate` |
| `Opened` | `{ project: Project, upgraded_from: Option<u32> }` |
| `open(&Path) -> Result<Opened, FileError>` | size limit, then `from_json` |
| `save(&Path, &Project) -> Result<(), FileError>` | atomic (D10) |
| `geometry_to_text(&Sketch) -> String` | clipboard text (D13) |
| `geometry_from_text(&str) -> Option<Result<Sketch, FileError>>` | `None` = not SketchCraft text |
| `FileError` | `Io(String)`, `TooLarge`, `NotSketchCraft`, `Damaged(String)`, `Newer { file: u32, supported: u32 }`, `Migration { from: u32, reason: String }`, `Invalid(String)`. `Display` in ASD-STE100. |

## L5 `sketchcraft-ui-egui` (state only)

### `Tab` (changed)
| Field | Type | Note |
|---|---|---|
| `project` | `Project` | |
| `saved` | `Project` | copy at the last save or open (D7) |
| `path` | `Option<PathBuf>` | `None` = never saved |
| `upgraded_from` | `Option<u32>` | set by open of an older format; cleared by save |
| `page` | `usize` | current page |
| `active_layers` | `BTreeMap<Id, Id>` | page id → layer id (D14) |
| `selection` | `Vec<ElementRef>` | multi-selection |
| `view` | `View` | no change |

`changed() -> bool = project != saved`. The project tab shows "●" after the name when it is true.

### `SketchApp` (new fields)
| Field | Type | Note |
|---|---|---|
| `modal` | `Option<Modal>` | one modal window at a time |
| `layer_tool` | `Option<LayerTool>` | `Insert(InsertTool)` or `Project(ProjectTool)` (D18) |

`Modal`: `ConfirmRemoveProjection { tab, page, layer, projection, name }`, `ConfirmClose { tab }`, `ConfirmQuit`, `ConfirmDeletePage(tab, page)`, `ConfirmUpgrade { tab }` (only Save asks; Save As writes a new file), `Info(String)`, `Error(String)`.

`InsertTool`: `{ tab, target_page: Id, target_layer: Id, chosen: Option<(Id, Id)> }` (page id, layer id). Esc or Take This Sketch returns to `target_page` and `target_layer`.

`ProjectTool`: `{ target_page: Id, target_layer: Id, source: Option<Id>, picked: Vec<Ref> }` (D19). `Candidate`: `{ source: Ref, state: Free | Picked | Done }`.

`Tab.hover_layer: Option<Id>`: the layer under the pointer on the canvas, for the underline in the layers panel (D17). UI state, not in the file.

## Sample content (FR-057)

Mounting plate page, layer "Outline" (one sketch, closed outline with shared corners):

| Constraint | refs |
|---|---|
| Horizontal | Bottom edge |
| Distance 200 | Bottom edge start, Bottom edge end |
| Vertical | Right edge |
| Perpendicular | Right edge, Bottom edge |
| Tangent | Right edge, Corner fillet |
| Tangent | Top edge, Corner fillet |
| Radius 20 | Corner fillet |
| Horizontal | Top edge |
| Parallel | Top edge, Bottom edge |
| Vertical | Left edge |
| Fixed | Left edge |

Layer "Holes": Radius 4 (Hole A), Equal (Hole A, Hole B), Equal (Hole A, Hole C), Radius 22 (Center bore). Projection of the Left edge from "Outline". Distance 15 (Hole A centre, projected left edge).

Layer "Construction" (locked): the two centre lines, no constraints.

Logo page, layer "Mark": Equal (Petal 1, Petal k) for k = 2 to 6, Radius 80 (Ring). The hexagon has no constraint.

### Structure sample (`Project::showcase`, `crates/doc/src/showcase.rs`)

A third start tab, "Structure sample", for manual checks of the UI. It holds each part of the model:
- Page "Bracket": layer Base (closed outline with a tangent lug arc); group Features with layer Holes and the nested group Details with layer Slots; group Reference (hidden and locked) with layer Centre lines (construction lines, point elements, Symmetric); locked layer Engraving (filled polygon, Angle, a hidden and a locked element).
- Projections: Holes ← Base bottom line; Slots ← Holes circle (a chain); Engraving ← a deleted Base line (lost).
- Page "Pattern": six tangent petals in a ring; layer Accents with a point projection of the ring centre.
- Page "Empty": one empty layer.
- All 5 shape kinds and all 12 constraint kinds. A test checks this list.
