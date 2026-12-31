# Defect record: length-field-input · 2026-12-31

The review of specification 044 found these defects in the number fields.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| A refused first digit could replace the text with the old value. | The field applied each digit. After a refusal, the model value differed from the value in the egui edit state. | Apply a typed length on Enter or loss of focus. Keep a drag live. | `length_digits_wait_for_the_end_of_the_edit`, `a_look_at_a_wide_line_changes_nothing_and_a_typed_value_reaches_all` |
| A command could use the old value or remove the field before it applied the text. | The command ran before the properties panel read the text. | End the edit in the original project before the command. Give each change its own Undo step. | `the_number_precedes_the_next_action`, `a_text_edit_stays_in_its_project`, `an_edit_and_a_fast_click_keep_their_sequence` |
| An Escape key that was still down could cancel a later edit. | The field checked the key state. | Check the press in the frame that ends the edit. | `an_edit_and_a_fast_click_keep_their_sequence`, `finding_1_cancel` |

## Details

- On 2026-12-31, the user selected the behaviour of Diameter for all typed lengths.
- A click inside the field and the text commands stay in the field. See `text_commands_stay_in_the_number_field`.
- Escape discards the text. After a refusal, the app shows the reason and continues the command. Save writes the previous value.
- The tests use Radius, Diameter and a dimension value. They include both menus, a project tab, a page, a tool and window close.
- The page name still changes with each character. Width now waits for the end of the edit. See `esc_restores_the_page_name_and_the_width`.
