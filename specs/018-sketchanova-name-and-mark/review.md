# Independent review of the specification and the plan

**Reviewer**: `gpt-6.3-astra` (Codex, high effort), 2026-12-22, commit `18d2b29`

**Verdict**: Approve with changes

The author examined the findings against the code. The severity is from the reviewer.

| No. | Severity | Finding | Check by the author | Correction |
|---|---|---|---|---|
| 1 | Blocker | Save As can replace an existing file with no question, if the application adds the extension (Linux). | Confirmed. The current version has the same error. The SVG export already has the correct loop. | FR-009, R8: the two dialogs use the same loop. |
| 2 | Major | If the copy of the preferences fails, `eframe` saves standard values, and no later start tries again. | Confirmed | FR-010, R3: a temporary path for this run and a message |
| 2 | Major | Two instances can replace the copy. | Correct, but the effect is very small. | Recorded as a limit in R3 |
| 3 | Major | Three arcs of each hook have the incorrect direction for the model. Rounded points leave small gaps. | Confirmed by calculation: 330.15° in place of 29.85° | R5 and the rules in contracts/mark.md |
| 4 | Major | The plan names `SketchApp::new`, but the program calls `with_system`. | Confirmed. The two functions use `with_fonts`. | R7 |
| 5 | Major | The packages use the same files, and package A does not compile without the Flange 01 files. | Confirmed | New package table, one after the other |
| 6 | Major | The branch of the feature does not exist. The tasks step is missing. Story 4 comes after the merge. | Confirmed. The constitution permits the merge of the completed stories. | Delivery sequence |
| 7 | Major | The licence text has no rule for unchanged copies, for the included sample and for copies of the mark. | Confirmed | New text in contracts/licence.md |
| 8 | Major | Linux with Wayland cannot show the icon of a program that is not installed. | Confirmed in `winit` 0.30.13 | Story 3 and R6 state the limit |
| 9 | Major | The quickstart can write the real preferences and compares changed files. | Confirmed | New preparation, new sequence |
| 10 | Major | Tests for the old clipboard key, the file names and the headers are not explicit. | Confirmed | R4, data-model.md. The tasks must name each test. |
| 11 | Minor | The file dialogs of the systems are different. | Confirmed in the `rfd` documentation | R8: examine the returned path |
| 12 | Minor | The baseline image shows the old name. | Confirmed | The image moves to specification 014. A new one replaces it. |
| 13 | Minor | Checks for the size, the colour and the accessible name are missing. | Confirmed | contracts/mark.md, quickstart.md |
| 14 | Minor | The push also publishes specification 017. The check of the redirect is not sufficient. | Confirmed: ten commits | R9, quickstart.md |
| 15 | Minor | The test count and the folder names are too general. | Confirmed | R7, data-model.md |

## Not verified by the reviewer

File dialogs of the systems, the preferences step in a real start, the look in the Dock and in the taskbar, the GitHub redirect and legal rights.
