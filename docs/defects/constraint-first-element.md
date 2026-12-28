# Defect record: constraint-first-element · 2026-12-28

The user found this defect. The code is from specification 033, FR-013.

> Having an element selected and activating a constraint tool, should take the selected element directly as the first constraint element. Currently, the user needs to reselect the selected element for it to become the first element of the constraining process.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| A constraint tool ignores one selected element. The user must click it again. | The command used the selection only if it was complete, for example two lines for Perpendicular. If not, the tool started without a choice. | If the command accepts the one selected element as a part, it is the first choice of the tool. The prompt asks for the second part. | `one_selected_element_is_the_first_choice_of_a_constraint_tool` |

## Details

- **Perpendicular**: the selected line stays, and the next line turns.
- **Coincident**: a selected Point element is the point that moves. If a line, a circle or an arc is selected, the next click gives the point that moves onto it.
- **Horizontal / Vertical**: a selected line gets the constraint immediately, as before. A selected Point element is the first point. Two selected Point elements get the constraint immediately.
- A hidden element, an element that the command does not accept, and an incomplete selection of more than one element give no first choice.
- The first Escape removes the choice, and the second Escape stops the tool. After a completed constraint, the tool starts again without a choice.

The user tested the correction and approved the merge on 2026-12-28.
