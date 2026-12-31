# Defect record: escape-number-field · 2026-12-31

The third review of specification 044 found this defect in the constraint list of specification 039.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| Escape cancelled a typed dimension for one frame. The next frame applied the value and added an Undo step. | The egui number field kept the text after Escape and read it again on loss of focus. | Ignore the result on Escape and on the next frame for this field. | `finding_1_cancel` |

## Details

- The same control protects Sides, Diameter and the Radius of a polygon circle.
- The test changes the selection after Escape. It also checks a new edit and Undo.

The user approved the merge on 2026-12-31.
