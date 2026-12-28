# Interface contract for specification 036

## Layer tree · FR-001 to FR-005

Keep the grip, lock, icon, name and controls in their current order.
Reserve the same space between the icon and the name in each element row, also during Rename.
Centre a solid bar of 3 × 14 interface points in that space. For a nonzero count, centre the bar on a 5 × 16 point rectangle in `T.panel`.
Leave the same gap empty for zero constraints. Never apply the hidden or disabled tint to the bar or its background.
Use the existing colour tokens. Keep the bar separate from the guide line at the left of the row.

| Attached constraints | Bar | Addition to the row tooltip |
|---|---|---|
| None | Empty | No constraints |
| All satisfied | `T.constraint` | Total and Satisfied count |
| At least one with no effect and no violation | `T.constraint` | Total and counts by state |
| At least one not satisfied | `T.danger` | Total and counts by state, with Not satisfied first |

For example, show “Constraints 3 · Not satisfied 1 · Satisfied 1 · No effect yet 1”.
Omit zero counts. For a composed profile with no direct constraints, omit “No constraints” because members can have constraints.
Keep tool instructions and refusal reasons on the first line. Put any counts on a separate line.
A dashed icon indicates construction geometry in every row state. Keep the bar solid.
Neither indicator accepts a click. Keep the full row as the selection target.

## Canvas · FR-006 to FR-010

| Selection | Eligible visible elements |
|---|---|
| Empty | None |
| Elements | The selected elements and the members of selected composed profiles |
| Sketches or groups | All elements of the selected sketches and descendant sketches |

Use the union for multiple selections of the same kind. If both kinds occur during a transition, the element selection takes priority.
An empty ordinary scope still permits refusal causes for the warning target sketch.
Only an explicit parent selection expands the scope. A visible locked or inactive sketch qualifies.
Use the first eligible reference in constraint order as the anchor. Keep the current zoom, clipping and collision rules.
Pointer movement can show a tooltip or highlight geometry. It cannot change the scope.
Preserve the warning duration, flash and dismissal rules of [033, FR-025](../../033-constraint-solver/spec.md).
The selection rule replaces the pointer clause of 033, FR-020 and its Story 4 hover scenario.
The indicators preserve the document, export, solver results, permissions and selection commands.
