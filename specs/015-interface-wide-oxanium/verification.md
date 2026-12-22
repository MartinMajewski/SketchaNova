# Revision 01.4 verification

## Results

All 261 workspace tests passed on macOS, including 178 UI tests. The format and Clippy checks passed.
The native sample survived a save and reopen with equal project data.
The font test used embedded faces with no system font path. It checked the required symbols and measured equal widths for 111.00 and 888.00.
The interaction tests cover selection, focus, locks, disclosure, grip presses and drags. They also cover collapse, modifiers and projection states.
The row test checks the leftmost margin, including one point outside a root box.

## Flange 01

A local capture tool opened the [native project](../../crates/io/tests/fixtures/Flange%2001.sketchcraft) with the application code.
It set the view and selection, focused search, and supplied pointer events for the drag.
The reference view uses 1280 × 800 logical points. Compare with the [014 baseline](../014-element-class-colours/flange-01-baseline.png).

| View | 1× | 2× |
| --- | --- | --- |
| Selected outer edge | [View](evidence/geometry-1x.png) | [View](evidence/geometry-2x.png) |
| Selected Flange group | [View](evidence/group-1x.png) | [View](evidence/group-2x.png) |
| Search focus and selection | [View](evidence/focus-1x.png) | [View](evidence/focus-2x.png) |
| Grip drag and drop position | [View](evidence/drag-1x.png) | [View](evidence/drag-2x.png) |
| 960 × 600 logical points | [View](evidence/flange-960-1x.png) | [View](evidence/flange-960-2x.png) |
| 1440 × 900 logical points | [View](evidence/flange-1440-1x.png) | [View](evidence/flange-1440-2x.png) |

## Limits

The runtime checks used macOS. Windows, Linux and assistive technology still need separate checks.
The export commands are placeholders. The file comparison covers native SketchCraft data.
The screenshot harness set the initial UI state. Automated input tests cover the interaction sequences.
