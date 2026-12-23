# Verification: One name for a sketch, and a glossary · 2026-12-23

I used macOS on Apple silicon at 2×.
A temporary test program outside the repository opened the application with Flange 01. It sent the input only to its own window and made the screenshots.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 466 tests pass, 299 of them in `sketchanova-ui-egui` |
| Format, Clippy with warnings as errors | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001, no text uses "layer" for a sketch | Pass: test `no_text_uses_the_old_name_of_a_sketch`, screenshots 1 and 2 |
| SC-002, old files keep all contents | Pass: 9 projects have the same values as in the earlier version. Test `the_step_to_format_3_changes_only_three_names`. |
| SC-003, two clicks to the glossary | Pass: Help, Glossary. Test `the_glossary_opens_from_the_help_menu_and_changes_nothing` |
| SC-004, the present tests pass | Pass with changed names and texts |
| SVG export | 24 of 26 files are identical to the earlier version. The other two contain the new standard name "Sketch 1". |
| FR-007, no change of an old file before a save | Pass: test `an_old_file_changes_only_after_the_question` |
| FR-012, the same terms in the file and the window | Pass: test `the_window_and_the_file_have_the_same_terms`, screenshot 3 |

## Independent review

An Orca worker with the configured model Gemini 4 Neon reviewed commit `d759631`. Orca did not report the model that ran.
It wrote old files with the earlier version and compared all values. It found no loss of data in the conversion, in the clipboard between the versions, or in the SVG export. It found these problems:

| Finding | Severity | Correction |
|---|---|---|
| A file of format 3 with an old name beside the new name opened. The next save removed the old part. | Major | The application refuses such a file. |
| The glossary stopped a debug build in a window without a size. | Major | The width has a lower limit. |
| The text test did not find all wrong texts. | Minor | It now reads all crates, raw texts and comments correctly. |
| The question before the save named only one of the old versions. | Minor | The new text gives the old and the new format version. |
| A text field behind the question still accepted text (also in earlier versions). | Major | Each window ends the text edit. |

## Screenshots

1. [Add a sketch, Undo Add Sketch](evidence/1-add-sketch.webp)
2. [Project tool](evidence/2-project-tool.webp)
3. [Glossary](evidence/3-glossary.webp)

## Problems of earlier versions that are not a part of this feature

The defect record [project-file-reader](../../docs/defects/project-file-reader.md) corrects these problems.

- A project with 40 or more groups inside each other can be saved, but it does not open again.
- The application ignores unknown parts of a file, for example the old fill of format 1 in a file of format 2. The next save removes them.
- A copied text without the normal selection step can contain constraints without their geometry. The present commands do not make such a text.
- A very large format number gives an incorrect message.

## Open checks

- A screen reader, a display at 1×, Windows and Linux.
- No independent worker examined the corrections of the review.
