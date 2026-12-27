# Contract: icons

This contract is the source for the icon names in `catalogue.rs`. It has 88 commands: 42 use Phosphor Regular 2.1.1, 45 use a new drawing, and Arc keeps its drawing.

## Rules for a drawing

1. The grid is 256 × 256 units. The line is 16 units wide, with round ends and joins.
2. Keep a margin of 24 units. Use white lines and no text element.
3. The shape is clear at 18 points and 1×.
4. The user examines one contact sheet of all icons at 18, 24 and 32 points before the ribbon uses them.

## Commands

| Category | Command | Icon |
|---|---|---|
| Draw | Line | Phosphor `line-segment` |
| Draw | Rectangle | Phosphor `rectangle` |
| Draw | Circle | Phosphor `circle` |
| Draw | Arc | Current `arc.svg` |
| Draw | Polyline | Phosphor `line-segments` |
| Draw | Polygon | Phosphor `hexagon` |
| Draw | Ellipse | Drawing: a flat ellipse |
| Draw | Slot | Drawing: a flat outline with two round ends |
| Draw | Spline | Phosphor `bezier-curve` |
| Draw | Point | Phosphor `dot-outline` |
| Draw | Text | Phosphor `text-t` |
| Draw | Helper Geometry | Drawing: a diagonal dashed line |
| Draw | Centre Line | Drawing: two crossed centre lines |
| Draw | Voronoi | Drawing: a square with cells |
| Draw | Gear | Phosphor `gear` |
| Draw | Spiral | Phosphor `spiral` |
| Draw | Lattice | Phosphor `grid-nine` |
| Draw | Function Curve | Phosphor `function` |
| Modify | Trim | Phosphor `scissors` |
| Modify | Extend | Phosphor `arrow-line-right` |
| Modify | Offset | Drawing: two parallel round corners |
| Modify | Fillet | Drawing: a round corner with a dotted corner |
| Modify | Chamfer | Drawing: a cut corner with a dotted corner |
| Modify | Split | Drawing: a line with a gap and a cross line |
| Modify | Create Profile | Drawing: a plate with a round corner and a hole (specification 019) |
| Modify | Add to Profile | Drawing: a plate and a plus (specification 019) |
| Modify | Remove from Profile | Drawing: a plate and a minus (specification 019) |
| Modify | Dissolve Profile | Drawing: the separate edges of a plate (specification 019) |
| Modify | Join | Drawing: two lines that meet in a point |
| Modify | Separate | Phosphor `link-simple-horizontal-break` (specification 019) |
| Modify | Union | Drawing: the common outline of two circles |
| Modify | Subtract | Phosphor `subtract` |
| Modify | Intersect | Phosphor `intersect` |
| Modify | Exclude | Phosphor `exclude` |
| Constrain | Dimension | Drawing: a dimension line with two arrows |
| Constrain | Horizontal / Vertical | Drawing: a vertical and a horizontal line |
| Constrain | Coincident | Drawing: two lines that end in one ring |
| Constrain | Perpendicular | Drawing: a right angle with its mark |
| Constrain | Parallel | Drawing: two parallel diagonal lines |
| Constrain | Tangent | Drawing: a circle below a line |
| Constrain | Equal | Phosphor `equals` |
| Constrain | Symmetric | Drawing: two arrows at an axis |
| Constrain | Concentric | Drawing: two circles with one centre |
| Constrain | Midpoint | Drawing: a line with a triangle at its middle |
| Constrain | Fix | Phosphor `anchor` |
| Constrain | Distance | Drawing: two points above an arrow |
| Constrain | Radius / Diameter | Drawing: a circle with a radius arrow |
| Constrain | Angle | Phosphor `angle` |
| Constrain | Reference Dimension | Drawing: a dimension line in brackets |
| Constrain | Auto Constrain | Phosphor `magic-wand` |
| Constrain | Remove Constraints | Phosphor `link-break` |
| Arrange | Move | Phosphor `arrows-out-cardinal` |
| Arrange | Rotate | Phosphor `arrow-clockwise` |
| Arrange | Scale | Phosphor `resize` |
| Arrange | Copy | Phosphor `copy` |
| Arrange | Mirror | Phosphor `flip-horizontal` |
| Arrange | Linear Pattern | Drawing: three squares in a row |
| Arrange | Circular Pattern | Drawing: six circles around a point |
| Arrange | Grid Pattern | Phosphor `grid-four` |
| Arrange | Pattern Along Path | Drawing: three filled squares on a curve |
| Arrange | Spiral Pattern | Drawing: points on a spiral |
| Arrange | Align | Phosphor `align-left` |
| Arrange | Distribute | Drawing: three bars with equal space |
| Arrange | Place Next To | Drawing: two squares that touch at a line |
| Insert | Insert from Sketch | Phosphor `download-simple` |
| Insert | Project | Drawing: an arrow to a dashed line |
| Insert | Reference Image | Phosphor `image` |
| Insert | Import Drawing | Phosphor `file-arrow-down` |
| Measure | Measure | Phosphor `ruler` |
| Measure | Measure Angle | Drawing: an angle with a scale arc |
| Measure | Area | Phosphor `selection` |
| Measure | Perimeter | Drawing: a pentagon with a start point |
| Measure | Ruler | Phosphor `pencil-ruler` |
| Check | Constraint Status | Phosphor `check-circle` |
| Check | Open Paths | Drawing: a circle with a gap and two end points |
| Check | Duplicates | Phosphor `copy-simple` |
| Check | Overlaps | Drawing: two squares with a filled common area |
| Check | Self-Intersections | Drawing: a loop that crosses itself |
| Check | Minimum Feature Size | Drawing: two arrows at a small gap |
| Text (contextual) | Convert to Paths | Drawing: a letter A with path points |
| Text (contextual) | Text on Path | Drawing: a letter T above a curve |
| Text (contextual) | Finish Text | Phosphor `check` |
| Exporting workspace | SVG | Phosphor `file-svg` |
| Exporting workspace | DXF | Drawing: a file with the letters DXF |
| Exporting workspace | DWG | Drawing: a file with the letters DWG |
| Exporting workspace | PDF | Phosphor `file-pdf` |
| Exporting workspace | Kerf Compensation | Drawing: a cut line between two edges |
| Exporting workspace | Cut Sequence | Phosphor `path` |

## Interface

| Location | Icon |
|---|---|
| Workspace Sketching | Phosphor `compass-tool` |
| Workspace Exporting | Phosphor `export` (current) |
| Menus and lists | Phosphor `caret-down` |
| Pin | Phosphor `push-pin-fill` in ice blue for a pinned command, Phosphor `push-pin` in dim text for other commands. The tooltip names the action. |
| Command search | Phosphor `magnifying-glass` |
| Zoom out, Zoom in, Fit | Phosphor `minus`, Phosphor `plus`, Phosphor `frame-corners` |
| Grid, Snap to grid, Snap to points | Phosphor `grid-four`, `commands/snap-grid.svg`, `commands/snap-points.svg` (specification 025) |
| Current entry in a list | Phosphor `check` |

The view bar shows the snap icons without a label. A magnet above a grid or above a point shows the difference (specification 025).
