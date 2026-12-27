# Data Model and State Transitions: Geometry Control Points

The feature adds no saved data. It adds one L1 key type, two L1 methods, two L2 methods and one L5 session state. The project file stays at format version 1 ([research.md](research.md), Decision 6).

## 1. Control point types (`L1: crates/sketch/src/control.rs`)

```rust
/// The identity of a control point inside one element.
pub enum ControlKey {
    Point(Id),      // a sketch point: a vertex or a midpoint
    Circumference,  // the circle radius point at 0 degrees
    Corner(u32),    // a polygon corner, 0..sides
}

/// A control point of one element, at its model position in mm.
pub struct ControlPoint {
    pub key: ControlKey,
    pub pos: Point,
}
```

Both types derive `Clone`, `Copy`, `Debug` and `PartialEq`. `ControlKey` also derives `Eq`. They have no `serde` derives, because the file does not hold them.

### Control point sets (FR-002)

| Shape | Keys in order | Count |
|---|---|---|
| `Point { p }` | `Point(p)` | 1 |
| `Line { a, b }` | `Point(a)`, `Point(b)` | 2 |
| `Circle { center, radius }` | `Point(center)`, `Circumference` | 2 |
| `Arc { center, start, end }` | `Point(center)`, `Point(start)`, `Point(end)` | 3 |
| `Polygon { center, sides, .. }` | `Point(center)`, `Corner(0)` … `Corner(sides - 1)` | `sides + 1` |

## 2. Sketch methods (`L1: crates/sketch/src/control.rs`, `impl Sketch`)

- `Sketch::control_points(&self, element: Id) -> Vec<ControlPoint>`: the set of the table above. It returns an empty list if the element or one of its points is not in the sketch.
- `Sketch::can_drag(&self, element: Id, key: ControlKey) -> bool`: true if `drag_control` passes all refusals before calculation (research Decision 3).
- `Sketch::drag_control(&mut self, element: Id, key: ControlKey, to: Point) -> Result<(), SketchError>`.

### `drag_control` steps

1. Refuse a non-finite `to` with `SketchError::BadValue("A position must be a number.")`.
2. Find the element. If it is not in the sketch, return `SketchError::NotFound(element)`.
3. If the element has `link.is_some()`, return `SketchError::ReadOnly(element)`.
4. If the key is not in the control point set of the element, return `SketchError::BadValue("The control point is not part of this element.")`.
5. Calculate `moves: Vec<(Id, Point)>` and `shape: Option<Shape>` with the rules of research Decision 4. Apply the arc rules for each arc that uses the grabbed point, not only for the grabbed element. This includes the arc whose end is the grabbed point, if the grabbed element is not that arc.
6. Collect the affected elements: the grabbed element and each element whose `Shape::points` contains a moved id.
7. If an affected element is locked, return `SketchError::BadValue("A locked element uses this point.")`.
8. Resolve each affected element with the new positions and the new shape. Check the rules of research Decision 3.
9. If a check fails, return its `SketchError::BadValue`. The sketch stays unchanged.
10. Write each `moves` position into `points`. Write `shape` into the grabbed element. Return `Ok(())`.

### Validation messages (ASD-STE100)

| Rule | Message |
|---|---|
| Line length | "A line must have two different end points." |
| Radius | "A radius must be a number of more than 0 mm." (current text of `Shape::check_values`) |
| Arc point at the centre | "An arc point cannot be at the arc centre." |
| Equal arc angles | "An arc must have different start and end angles." |
| Locked user of a point | "A locked element uses this point." |

## 3. Page methods (`L2: crates/doc/src/lib.rs`, `impl Page`)

- `Page::control_editable(&self, r: ElementRef, key: ControlKey) -> bool`: false if the layer is not on the page, is hidden or effectively locked (`LayerView.locked`). Otherwise it returns `layer.sketch.can_drag(r.element, key)`. Since 2026-12-23, this method is `SketchView::control_editable` and uses `Index::can_drag` (`docs/defects/large-selection.md`).
- `Page::drag_control(&mut self, r: ElementRef, key: ControlKey, to: Point) -> Result<(), SketchError>`:
  1. If the layer is not on the page, return `SketchError::NotFound(r.layer)`.
  2. If the layer is effectively locked, return `SketchError::LockedLayer`.
  3. Call `Sketch::drag_control` on the layer sketch. On an error, return it. The page stays unchanged.
  4. Call `Page::refresh_projections` (FR-017).

## 4. Drag session state (`L5: crates/ui-egui/src/lib.rs` and `crates/ui-egui/src/control.rs`)

```rust
pub(crate) struct ControlDrag {
    pub page: usize,          // index of the page in tab.project.pages
    pub layer: Id,            // the active layer at the press
    pub target: ElementRef,   // the element that owns the key
    pub key: ControlKey,
    pub press: Pos2,          // screen position of the press
    pub started: bool,        // true after 3 screen points of movement
    pub before: Page,         // exact copy of the page at the press
}
```

`Tab` gets `pub(crate) control_drag: Option<ControlDrag>` and `Tab::cancel_control_drag(&mut self)`.

### State transitions

| From | Event | To | Effect |
|---|---|---|---|
| Idle | Primary press on an editable control point | Pressed (`started = false`) | Copy the page into `before`. Show `Grabbing`. No selection change. |
| Idle | Primary press on a non-editable control point | Idle | The usual click rules apply. |
| Pressed | Movement of 3 screen points or less | Pressed | No change. |
| Pressed | Movement of more than 3 screen points | Active (`started = true`) | Apply the drag position. |
| Active | Pointer movement | Active | Clone `before`, apply `Page::drag_control`. On `Ok`, replace the page. On `Err`, keep the current page. |
| Pressed | Release | Idle | No change. |
| Active | Release | Idle | If the page equals `before`, write `before` back. Else keep the page (one project change). |
| Pressed or Active | `Esc`, page change, tab change, tool start, active layer change, blocked canvas | Idle | `cancel_control_drag` writes `before` back. |

### Collected control points for the canvas

`control::collect(page, selection, active) -> Vec<Shown>` with `Shown { target: ElementRef, cp: ControlPoint, editable: bool }`:

1. Keep only selection entries on the active layer, with a visible layer and a visible element.
2. Sort them in drawing order (the element index in `Sketch.elements`).
3. Add the control points of each element. For a `ControlKey::Point(id)` that is already present, replace the earlier entry (FR-008, the top element wins).
4. Set `editable` from `Page::control_editable`.

## 5. Relations

- A `ControlKey::Point(id)` refers to a `SketchPoint` of the same sketch. A drag of it moves every element that refers to `id` (spec 004, FR-007).
- `ControlKey::Circumference` and `ControlKey::Corner(k)` change only the values of one element.
- Projected elements (`Element.link.is_some()`) and their points (`SketchPoint.link.is_some()`) never change through a drag. `Page::refresh_projections` updates them from their source.
