# Flange 01

SketchaNova contains this sample and opens it at the start, in the first tab.
The file is [Flange 01.sketchanova](Flange%2001.sketchanova).
Use this editable project for SketchaNova plans, previews, reviews and tests.
The geometry follows the Corporate Design 01.4 tree study in the Second Brain.
The sample illustrates the interface. It has no production tolerances or material specification.

## Reference view

1. Set the window content to 1280 × 800 points at 1×. Use the same logical size at 2×.
2. Open **Plate** and fit the page. Keep the 5 mm grid visible.
3. Expand **Flange** and **Profile**. Close **Holes** and **Reference**.
4. Activate **Profile**. Select **Outer edge**.
5. Compare the tree, sheet, selection, diameter and Properties with the baseline.

![SketchaNova 018 with the selected outer edge](flange-01-baseline.png)

The baseline uses the interface from specification 018. A temporary capture tool set the view.
The [baseline of specification 014](../../specs/014-element-class-colours/flange-01-baseline.png) shows the earlier interface.
The project file stores the geometry and the states of the sketches. The application controls selection and expansion.

## Expected results

- The Plate sheet measures 180 × 140 mm. Its centre is (90, 70) mm.
- Profile contains three circles with one shared centre. Outer edge, Bore and Shaft have diameters of 108, 54 and 38 mm.
- Holes contains six circles of diameter 9 mm. Hole 01 starts on the positive X axis. Each subsequent centre advances 60° counterclockwise on the 82 mm pitch circle.
- The locked Reference group contains Guide. Its pitch circle and two axes are construction geometry.
- Check selection on the sheet and in the tree. Check visibility, lock, disclosure, drag and keyboard actions separately.
- For file tests, save a temporary copy and reopen it. Compare the project data, including the shared centre and construction flags.
- Use additional samples for other shapes, projections, deeper groups and multiple pages. Keep the reference file unchanged during tests.

# Application mark

The file [Application mark.sketchanova](Application%20mark.sketchanova) contains the application mark as an editable drawing.
SketchaNova opens it at the start, in the second tab.
[LICENSE-BRAND](../../LICENSE-BRAND) gives the terms for this sample.

- The Mark page measures 96 × 96 mm. One unit of the drawing is 1 mm.
- The group Mark contains the closed contours of the star, the upper hook and the lower hook.
- The locked sketch Centre lines contains construction geometry.
- The [contract of the mark](../../specs/018-sketchanova-name-and-mark/contracts/mark.md) gives the geometry.
