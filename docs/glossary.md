# Glossary

This file gives the meaning of the project terms. Use these terms in the user interface, the documents, the specifications and the answers.
The user approved these terms on 2026-12-23. Page tab, view bar, Scroll back, Scroll forward, Line series, Natural profile, Composed profile and Open element are from 2026-12-27. Build number, Constraint, Coincident, Perpendicular, Constraint list, Constraint symbol, Dimension and Automatic label are from 2026-12-28. Tool mode and Mode menu are from 2026-12-29. Pin, Derived dimension, Acting dimension and Information area are from 2026-12-30. Equal and Tangent are from 2026-12-31.

If a term changes or is new, change this file first. The Help menu of the application shows the tables in "Terms". Thus change `crates/ui-egui/src/glossary.rs` in the same commit. A test compares the two files.

## Terms

### The drawing

| Term | Meaning | Note |
|---|---|---|
| **Project** | All pages of one drawing. A project is one file. | — |
| **Page** | A sheet with its own size and its own layer tree. | — |
| **Page tab** | The tab of a page on the top edge of the layer tree. A click shows the page. | — |
| **Scroll back** | The button that shows the hidden page tabs on the left. | — |
| **Scroll forward** | The button that shows the hidden page tabs on the right. | — |
| **View bar** | The card at the bottom with the zoom, the grid, the snap settings and the coordinates. | Earlier name: page strip. |

### Constraints

| Term | Meaning | Note |
|---|---|---|
| **Constraint** | A rule that the geometry must obey, for example Horizontal. | — |
| **Coincident** | The constraint that keeps a point on a different point, a line, a circle or an arc. | — |
| **Perpendicular** | The constraint that keeps two lines at an angle of 90 degrees. | — |
| **Equal** | The constraint that keeps the lengths of two lines equal, or the radii of two circles or arcs. | — |
| **Tangent** | The constraint that keeps a line and a curve, or two curves, in contact at one point with the same direction. | — |
| **Constraint list** | The list in the properties panel that shows the constraints of the selected element. | — |
| **Constraint symbol** | The small symbol on the canvas that shows a constraint. | — |
| **Dimension** | A constraint with a value: Distance, Radius / Diameter or Angle. | — |
| **Pin** | The constraint that keeps a point at its position on the canvas. | Earlier name: Fix. |
| **Derived dimension** | A dimension that only shows a size, because other constraints already fix it. Its value is in parentheses. | Earlier name in the ribbon: Reference Dimension. |
| **Acting dimension** | A dimension that controls the geometry. | — |
| **Information area** | The place below the title in the properties panel that explains the state of the selected item. | — |
| **Automatic label** | The label with the size of the one selected element. It does not control the geometry. | — |

### The layer tree

| Term | Meaning | Note |
|---|---|---|
| **Layer tree** | The panel at the left side. It shows the groups, sketches and sketch elements of the page. | Other names: layers panel, sketch layers, layers. |
| **Group** | A folder for sketches and other groups. | — |
| **Sketch** | A set of sketch elements that you can show, hide and lock together. | Earlier name: layer. |
| **Active sketch** | The sketch that gets new sketch elements. The layer tree shows its name in blue. | — |
| **Sketch element** | One part of a sketch, for example a line, a circle or an arc. | Other name: element. |

### Geometry

| Term | Meaning | Note |
|---|---|---|
| **Profile** | The common name for a natural profile and a composed profile. | — |
| **Natural profile** | A sketch element that is closed by its shape, for example a circle or a polygon. It can have a fill. | — |
| **Composed profile** | A sketch element that connects two or more other elements to one area. If it is closed, it can have a fill. | — |
| **Open element** | A sketch element that has no area of its own, for example a line, an arc or a point. | — |
| **Line series** | Connected lines that the Line tool draws one after the other. Each line starts at the end of the line before it. | — |
| **Construction geometry** | Elements that help you to draw. The canvas shows them with dashed lines. | — |
| **Projection** | A linked copy of geometry from a different sketch of the same page. It follows its source. | — |
| **Target** | The sketch that gets the projections while the Project tool is active. | — |
| **Control point** | A point of a selected element that you can drag. | — |

### Changes

| Term | Meaning | Note |
|---|---|---|
| **Step** | One change of the project that Undo can remove. | — |

### The application

| Term | Meaning | Note |
|---|---|---|
| **Build number** | The start time of the build in UTC: year, month, day, hour, minute and second. It follows the version. | — |
| **Tool mode** | One of the ways in which a tool draws its element. | — |
| **Mode menu** | The menu of a ribbon button that shows the tool modes of this tool. | — |

## Example

```text
Layer tree
└─ Flange             group
   ├─ Profile         sketch
   └─ Holes           sketch
      ├─ Hole 1      sketch element
      └─ Hole 2      sketch element
```

In the tree, a group has a folder symbol. A sketch has the symbol of a sheet of paper. A sketch element has the symbol of its shape. The symbol of a natural profile and of a composed profile has the profile colour.

## Rules

- "Layers" is the name of the full panel. Do not use "layer" for one sketch. A test refuses such texts in the application.
- A composed profile is the only sketch element with rows below it.
- In the ribbon, a set of commands is a **category**, not a group.
- In an exported SVG file, a sketch is a layer of Inkscape. This is the word of that application.

## Names in the code

| Name | Meaning |
|---|---|
| `Sketch` | A sketch: its name, its states and its `Geometry` |
| `Geometry` | The points, elements, constraints and projections of one sketch |
| `TreeNode` | A group or a sketch |
| `Page.layers` | The layer tree of a page |

### Polygons

| Term | Meaning | Note |
|---|---|---|
| **Polygon constraint** | The constraint that keeps connected lines a regular polygon around a circle or in a circle. Only the Polygon tool creates it. | — |
| **Outer circle** | The circle through all corners of a regular polygon. | — |
| **Inner circle** | The circle that touches the middle of each side of a regular polygon. | — |
| **Polygon dimension** | The dimension on the canvas that shows the diameter of a polygon circle. It belongs to the polygon constraint. | — |
| **Value lock** | The button beside a value in the properties panel. It holds the value, so that no other change can change it. | — |

## Old names

The specifications 001 to 022 and the project files of the versions 1 and 2 use old names.

| Old name | Term |
|---|---|
| Layer | Sketch |
| Tree group (specification 002) | Group |
| Sketch item (specification 021), geometry element, geometry item | Sketch element |
| Tree node (specification 021) | Group or sketch |
| Scene tree | Layer tree |
