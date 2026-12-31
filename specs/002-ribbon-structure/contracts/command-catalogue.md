# Contract: Command catalogue (Sketching and Exporting workspaces)

**Source of truth**: `crates/ui-egui/src/catalogue.rs` (research R-2). This table copies it. A change to one MUST change the other in the same commit (FR-033).

**Status values**: `I` = Implemented (the command works). The context menu shows an implemented action as the command table of specification 019 gives it. If the selection does not permit the action, it is disabled with the reason. `P` = Placeholder (the click-dummy command; a click makes it the active tool). `L` = "Coming later". **Bold** = promoted at the start.

**Tool modes** (specification 040). Arc has two modes in this sequence. Three Points uses the start, the end and a point on the arc. From Centre uses the centre, the start and the direction of the end. The ribbon saves the mode name for each command. A missing or unknown name selects the first mode. Polygon has two modes (specification 044). To Corner uses the centre and a corner. To Side uses the centre and the middle of a side. All other commands have no modes.

## Sketching › Sketch

| Category | Heading | Command | Kind | Status | Synonyms | Context menu input |
|---|---|---|---|---|---|---|
| Draw | — | **Line** | Tool | I | segment | — |
| Draw | — | **Rectangle** | Tool | I | box, square | — |
| Draw | — | **Circle** | Tool | I | round | — |
| Draw | — | **Arc** | Tool | I | curve | — |
| Draw | — | Polyline | Tool | L | path | — |
| Draw | — | **Polygon** | Tool | I | hexagon | — |
| Draw | — | Ellipse | Tool | L | oval | — |
| Draw | — | Slot | Tool | L | — | — |
| Draw | — | Spline | Tool | P | bezier, curve | — |
| Draw | — | Point | Tool | P | — | — |
| Draw | — | Text | Tool | P | label, font | — |
| Draw | — | Helper Geometry | Tool | P | construction, guide | — |
| Draw | — | Centre Line | Tool | L | axis | — |
| Draw | Generators | Voronoi | Tool | P | cells | — |
| Draw | Generators | Gear | Tool | P | cog | — |
| Draw | Generators | Spiral | Tool | P | — | — |
| Draw | Generators | Lattice | Tool | P | grid, mesh | — |
| Draw | Generators | Function Curve | Tool | L | equation, plot | — |
| Modify | — | **Trim** | Tool | P | cut | line, arc, circle |
| Modify | — | **Extend** | Tool | P | lengthen | line, arc |
| Modify | — | **Offset** | Tool | P | parallel copy | line, arc, circle, polygon |
| Modify | — | **Fillet** | Tool | P | round | — |
| Modify | — | Chamfer | Tool | P | bevel | — |
| Modify | — | Split | Tool | L | break | line, arc, circle |
| Modify | Profile | Create Profile | Action | I | outline, region, area, closed path | line, arc, circle, polygon |
| Modify | Profile | Add to Profile | Action | I | append | — |
| Modify | Profile | Remove from Profile | Action | I | detach | — |
| Modify | Profile | Dissolve Profile | Action | I | ungroup, explode | profile |
| Modify | Profile | Join | Action | I | merge, weld, connect | line, arc |
| Modify | Profile | Separate | Action | I | disconnect, unweld | line, arc |
| Modify | Boolean | Union | Action | P | add, combine | polygon, circle |
| Modify | Boolean | Subtract | Action | P | difference, minus | polygon, circle |
| Modify | Boolean | Intersect | Action | P | common | polygon, circle |
| Modify | Boolean | Exclude | Action | L | xor | polygon, circle |
| Constrain | — | **Dimension** | Tool | I | measure | — |
| Constrain | — | **Horizontal / Vertical** | Tool | I | level, plumb | line |
| Constrain | — | **Coincident** | Tool | I | connect | — |
| Constrain | — | **Perpendicular** | Tool | I | square, normal | line |
| Constrain | — | Parallel | Tool | P | — | line |
| Constrain | — | Tangent | Tool | I | touch | line, arc, circle |
| Constrain | — | Equal | Tool | I | same | line, arc, circle |
| Constrain | — | Symmetric | Tool | P | — | — |
| Constrain | — | Concentric | Tool | L | — | arc, circle |
| Constrain | — | Midpoint | Tool | L | centre | — |
| Constrain | — | Pin | Tool | I | fix, lock, anchor | — |
| Constrain | Dimensions | Distance | Tool | I | length | — |
| Constrain | Dimensions | Radius / Diameter | Tool | I | — | arc, circle |
| Constrain | Dimensions | Angle | Tool | I | — | — |
| Constrain | Dimensions | Derived Dimension | Tool | L | driven | — |
| Constrain | Automatic | Auto Constrain | Action | L | infer | — |
| Constrain | Automatic | Remove Constraints | Action | L | clear | all |
| Arrange | — | **Move** | Tool | P | translate | all |
| Arrange | — | Rotate | Tool | P | turn | all |
| Arrange | — | Scale | Tool | P | resize | all |
| Arrange | — | Copy | Tool | L | duplicate | all |
| Arrange | — | **Mirror** | Tool | P | flip, reflect | all |
| Arrange | Patterns | **Linear Pattern** | Tool | P | array, repeat | all |
| Arrange | Patterns | **Circular Pattern** | Tool | P | polar array | all |
| Arrange | Patterns | Grid Pattern | Tool | L | rectangular array | all |
| Arrange | Patterns | Pattern Along Path | Tool | P | path array | all |
| Arrange | Patterns | Spiral Pattern | Tool | L | — | all |
| Arrange | Position | Align | Tool | P | left, right, centre | all |
| Arrange | Position | Distribute | Tool | P | spacing | all |
| Arrange | Position | Place Next To | Tool | L | neighbour, snap to | all |
| Insert | — | **Insert from Sketch** | Tool | I | copy, import, other page | — |
| Insert | — | **Project** | Tool | I | projection, reference, link, include | — |
| Insert | — | Reference Image | Tool | L | picture, trace | — |
| Insert | — | Import Drawing | Action | L | svg, dxf | — |

## Sketching › Analyse

| Category | Command | Kind | Status | Synonyms |
|---|---|---|---|---|
| Measure | **Measure** | Tool | L | distance, ruler |
| Measure | **Measure Angle** | Tool | L | — |
| Measure | **Area** | Tool | L | surface |
| Measure | Perimeter | Tool | L | length |
| Measure | Ruler | Tool | L | — |
| Check | **Constraint Status** | Tool | L | dof, solved |
| Check | **Open Paths** | Tool | L | gap, closed |
| Check | **Duplicates** | Tool | L | double lines |
| Check | Overlaps | Tool | L | — |
| Check | Self-Intersections | Tool | L | crossing |
| Check | Minimum Feature Size | Tool | L | small, kerf |

## Sketching › Text (contextual, context `TextEdit`)

| Category | Command | Kind | Status |
|---|---|---|---|
| Text | **Convert to Paths** | Action | L |
| Text | **Text on Path** | Tool | L |
| Text | **Finish Text** | Action | L |

## Exporting › Export

| Category | Command | Kind | Status |
|---|---|---|---|
| Format | **SVG** (spec 016) | Tool | I |
| Format | **DXF**, **DWG**, **PDF** | Action | L |
| Laser | **Kerf Compensation**, **Cut Sequence** | Tool | L |

Note: This tab has one fixed tab with two categories and six commands. It obeys FR-032. The spec of each other command replaces its row.

## Shortcuts

No command has a shortcut in this feature. The spec of each command gives its shortcut (FR-007). The ribbon reserves `S`, `Cmd/Ctrl+K` (search) and `Escape` (stop the tool).

## Changes from spec.md

- Spec 017 (FR-024, FR-025) gives Align the name Arrange. Move, Rotate, Scale and Copy go from Modify to Arrange. Reference Image and Import Drawing go from Draw to Insert.
- Spec 004 (FR-032, FR-033, FR-060) adds the category Insert to the Sketch tab, with Insert from Sketch and Project.
- "Circle" uses the synonym "round", and "Fillet" also uses it. The search rank puts a label match before a synonym match. Thus "round" finds Fillet and Circle.
- The spec catalogue counts Measure and Check commands without kinds. This table gives all of them the kind `Tool`, because each one shows content in the properties panel (FR-016).
