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

## Review of the first correction

The tests in `tests/polygon/second_review/third/lengths.rs` reproduce the nine findings.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| System menu commands disappeared. | A change of focus replaced the menu item ids. | Keep the commands in sequence before the menu changes. | `system_commands_survive_a_new_menu`, `each_system_item_keeps_its_action` |
| Window close and Settings could wait forever. | Each pointer or wheel event prevented an empty frame. | Give the edit its own frame in the input queue. | `motion_does_not_block_close`, `motion_does_not_block_settings` |
| A refusal disappeared too early or stayed after a later edit. | A command removed the warning. Only a project change reset the notice mark. | Keep the reason until the end of one action. If the page changes, show the reason without the constraint marks. | `the_triangle_refusal_survives_one_action`, `a_canvas_click_uses_up_the_notice_mark` |
| Escape cancelled a later change of Sides or closed Export. | Sides checked the key state. The tool also received Escape. | Check the key press. Give the open edit the first Escape. | `held_escape_permits_eight_sides`, `escape_in_margin_keeps_export` |
| A hidden field could take a press. | The test included the hidden part of the field. | Test only the visible area. | `a_hidden_field_does_not_own_the_press` |
| A locked circle accepted a new stroke width. | The disabled field supplied a value after loss of focus. | Check access when the field applies its value. | `a_lock_protects_the_stroke_and_lengths`, `the_projected_circle_keeps_its_lengths_and_stroke` |
| A click could miss the diameter lock. | The field hid its unit during the edit. The lock moved when the unit appeared again. | Keep the space for the unit. | `the_lock_command_follows_the_diameter_step` |

## Second review

The regression tests are in `tests/polygon/second_review/third/lengths/sequence.rs`.

| Finding | Observed behaviour | Correction | Regression test |
|---|---|---|---|
| 10 and 11 | A system command or close request could precede the last digit, Paste or Escape in the same frame. | Put window events first in the common queue. End the edit only when the next action requires it. | `the_last_event_precedes_close`, `the_last_event_precedes_the_system_save` |
| 12 | A press could discard Save or New. | Keep the menu command until the button release. A close request can proceed during a drag. | `add_page_precedes_the_menu_and_text_undo_stays_in_the_field`, `the_menu_waits_for_release_but_close_does_not` |
| 13 | A text Undo could undo a project step after a focus change. | Check the focus when the menu command arrives. | `add_page_precedes_the_menu_and_text_undo_stays_in_the_field` |
| 14 | An old Width refusal hid the reason for a disabled Line command. | Keep only a new refusal from the end of the edit. Show the lock reason on a press. | `an_unchanged_edit_does_not_restore_an_old_refusal` |

The test `five_hundred_frame_sequences_match_single_events` uses a fixed seed.
It compares the project, the saved file and each Undo step for different groups of the same events.
- Three reviews examined the correction and gave 16 findings. All are corrected. Only the coordinator examined the corrections of findings 15 and 16.
- Finding 15: a project without changes did not close while the pointer moved. See `a_clean_project_closes_while_the_pointer_moves`.
- Finding 16: a pointer movement before the clipboard reply changed the sequence of Paste and Undo. See `a_movement_before_the_clipboard_reply_keeps_paste_before_undo`.

The user approved the merge on 2027-01-01.
