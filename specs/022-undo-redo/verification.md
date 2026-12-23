# Verification: Undo and redo · 2026-12-23

I used macOS on Apple silicon at 2×.
A temporary test program outside the repository opened the application with Flange 01. It sent the input only to its own window and made the screenshots.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 451 tests pass, 287 of them in `sketchanova-ui-egui` |
| Format, Clippy with warnings as errors, licence check | Pass |
| SC-001, 1 000 random changes with Undo and Redo | Pass: test `random_changes_undo_and_redo_give_the_recorded_states` |
| SC-002, one Undo for each action | Pass for the tested actions: delete, rename, page size, page, unit, line with profile, profile commands, control point drag, number drag, move in the tree, projection |
| SC-003, less than 0.2 s with 10 000 elements | Pass: the longest of 100 frames takes 1.8 ms for Redo and 1.4 ms for Undo (release build, without the time of the graphics card) |
| SC-004, less than 500 MB for 100 steps | Pass: 181 MB with 10 000 elements |
| SC-005, deletion without a question | Pass: screenshots 1 and 2, tests for layers, elements, pages and projections |
| FR-012, shortcuts | Pass on macOS. Ctrl+Y has only a simulated test. |
| FR-020, notice for lost projections | Pass: test `a_deletion_reports_lost_projections_and_undo_restores_them` |
| All project files in `assets/samples` | They open with the stricter file check |

## Independent review

An Orca worker with the model GPT 6.3 Astra reviewed commit `4ae6262` and found 14 problems. It examined the corrections in commit `87ec178` and found 8 more problems (A to H).
Each finding has a correction and a test in `crates/ui-egui/src/lib.rs` or `input.rs`. The research document, R3, R6, R8 and R9, contains the reasons.

| Most important finding | Correction |
|---|---|
| An old projection in a file blocked Undo of an earlier deletion. | The application updates all projections before the first copy. |
| The own Undo of a text field put a value into a different project. | The edit ends with a change of the project or the page. |
| Text, keys and clicks in one frame lost their sequence. | A queue gives each action its own frame. |
| Delete, Paste or Undo became a part of a drag. | Commands wait for the end of the drag. |
| An invalid value became a step. | Each step passes the rules of the project file first. |
| Geometry could use a point of a projection in a constructed file. | The file check refuses it. |

## Screenshots

1. [Undo Delete in the Edit menu](evidence/1-undo-delete.webp)
2. [The restored and selected layer, Redo Delete](evidence/2-restored-and-selected.webp)
3. [A refused value with its notice](evidence/3-refused-value.webp)

## Known limits

- With 10 000 selected elements, one frame takes approximately 2.7 s. Undo can restore such a selection. This limit is older than this feature (specification 021).
- With 100 000 elements, 100 steps need approximately 1.8 GB by calculation.

## Open checks

- A physical trackpad, a screen reader, a display at 1×, Windows and Linux.
