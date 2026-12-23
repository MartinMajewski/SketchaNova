# Data Model: One name for a sketch

```text
Project ── pages: [Page]
Page ── layers: [TreeNode]            the layer tree
TreeNode ─┬─ Group  ── id, name, visible, locked, children: [TreeNode]
          └─ Sketch ── id, name, visible, locked, geometry: Geometry
Geometry ── points, elements, constraints, projections
Projection ── id, source_sketch, source, lost
```

| Old name | New name |
|---|---|
| `Layer` | `Sketch` |
| `Sketch` | `Geometry` |
| `Layer.sketch` | `Sketch.geometry` |
| `LayerNode`, `LayerView` | `TreeNode`, `SketchView` |
| `ElementRef.layer` | `ElementRef.sketch` |
| `Projection.source_layer` | `Projection.source_sketch` |
| `Page::layer`, `layer_mut`, `layers()` | `Page::sketch`, `sketch_mut`, `sketches()` |
| `SketchError::LockedLayer` | `SketchError::LockedSketch` |
| `LayerTool`, `LayerMenu`, `LayerDrag`, `LayerChange` (they apply to the full tree) | `TreeTool`, `TreeMenu`, `TreeDrag`, `TreeChange` |

The rules of the model do not change. The preferences keep the key `layers_width`.
