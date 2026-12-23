# Defect record: project-file-reader · 2026-12-23

The independent review of specification 023 found these four defects. They are older than that specification.
The intended behaviour comes from specification 004 (a saved file opens again, file input is hostile) and from specification 023, research R3 (no part of a file gets lost).

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| The application saved a project with 40 or more groups inside each other. The file did not open again. | The file reader stops at 128 levels of JSON. The rules of the project had no limit. | Rule 1 permits 38 groups inside each other. The application refuses a deeper group with a notice and saves no such file. | `a_project_with_too_many_nested_groups_is_refused` |
| A file with an unknown part opened. The next save removed this part. A file of format 1 could contain a profile. | The reader ignored unknown names. | The reader refuses unknown parts and gives their name. | `unknown_parts_of_a_file_are_refused` |
| A copied text could contain a constraint without its geometry. A paste of this text failed. The commands of the application did not make such a text. | `geometry_to_text` removed the projected geometry but not its constraints. | It also removes these constraints. | `constraints_without_their_geometry_do_not_come_along` |
| A format number of 4 294 967 296 or more gave the message "The format version is missing." | The number did not fit into the internal type. | The message is the same as for each newer version. | `unknown_parts_of_a_file_are_refused` |

## Remaining risks

- A file with 39 groups inside each other and little content could open before. Now the application refuses it.
- A different program that adds own parts to a project file makes a file that does not open. The message gives the name of the part.
