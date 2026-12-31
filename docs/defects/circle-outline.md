# Defect record: circle-outline · 2026-12-31

The user found this defect in the test of specification 045. The code is from specification 001.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| A line that is tangent to a circle seems to cross the circle in two points. | The graphics library draws the outline of a circle outside its radius. The canvas draws lines and arcs with their middle on the exact position. A circle was thus half a line width too large on the canvas. | The canvas draws a circle as a closed line with its middle on the radius. | `the_middle_of_a_circle_outline_is_on_the_radius` |

## Details

- **Measurement in the picture of the user**: radius 845.6 pixels, distance from the centre to the line 842.6 pixels. The difference is half of the line width.
- The calculation was correct. The error of the contact in the project is less than 0.000001 mm.
- The defect was only on the canvas. The SVG export and the project file did not have it.
- The number of segments of a circle and an arc now follows the zoom. The deviation from the exact curve is not more than 0.05 screen points up to 4096 segments. Before, large circles and arcs showed corners.

The user tested the correction and confirmed it on 2026-12-31 (test build `0.1.0-20261231140601`).

The user approved the merge on 2026-12-31.
