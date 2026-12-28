# Data model for specification 036

All additional data lasts for one frame. The project format stays unchanged.

| Value | Source and lifetime | Rule |
|---|---|---|
| Icon variant | Element style at row display | Use `style.construction`. Keep the current role, class and state tint. |
| Constraint counts | One map per expanded sketch, keyed by element ID | Store separate counts for Satisfied, NotSatisfied and NoEffect. An absent key means zero. |
| Selected sketches | Page tree and `Tab.selected_nodes` | Include each selected sketch and each descendant sketch of a selected group once. |
| Selected elements | `Tab.selection` and `with_members` | Restrict IDs to their own sketch. Include the selected profile itself. |
| Symbol identity | Sketch ID and constraint ID | Each constraint contributes at most one visible symbol. |

## Attachment

1. Skip the index if the sketch has no constraints.
2. For each constraint, collect distinct element IDs in a temporary set.
3. For an element reference, insert that element ID.
4. For a point reference, insert the IDs from `Index::users`.
5. Determine the state once per constraint. Increment its count once for each ID in the set.

A direct reference and a point reference to the same element contribute one count.
Two elements with a common point receive separate counts only if the constraint refers to that point or both elements.
A profile member can have several rows. Each row reads the same counts.

## Transitions

Rebuild the counts on the next display after any change. Never store counts in history.
If both selections contain entries, the element selection takes priority.
When a constraint tool sets a new element selection, clear the node selection in the same history step. A change of visibility filters the anchors.
A refusal adds the cause IDs for its target sketch even if both selections are empty.
Combine ordinary symbols and causes by sketch and constraint ID. During the flash, hide only the causes in the target sketch. Dismissal restores the current scope.
