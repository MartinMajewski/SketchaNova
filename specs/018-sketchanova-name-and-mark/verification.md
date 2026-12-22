# Verification: SketchaNova name and mark

**Date**: 2026-12-22, macOS, debug build

## Automatic checks

- `cargo fmt`, `cargo clippy` with `-D warnings` and `scripts/third-party-licenses.sh --check` pass.
- All 316 workspace tests pass. Before this feature, there were 294.
- `Cargo.lock` has the same external packages and versions. Only the names of the six own packages changed.
- The SVG export of Flange 01 is identical at `8b7a573` and after this feature: 1376 bytes, SHA-256 `fac6addf…f7ca` (SC-001).
- The name check of the quickstart has no result (SC-003).

## Starts of the program with a temporary home directory

| Check | Result |
|---|---|
| First start with the old preferences, from an empty directory | The program runs. The four entries are identical in the new file. The old file is identical (SC-002). |
| First start with a read-only new folder | A message shows. No new preferences file. The next start copies the old preferences. |

The real preferences did not change during these checks.

## Independent test and review

`gpt-6.3-astra` (Codex) examined `37db776..f4e0716` with its own tests and five code changes that a test must find. The verdict was "accept with corrections".

| No. | Severity | Finding | Correction |
|---|---|---|---|
| 1 | Major | If the new preferences file is a link to the old file, the program writes the old file. If it is not readable, the program replaces it. | The program refuses the two cases and uses a temporary file for this run. Test added. |
| 2 | Major | The temporary preferences could come from an earlier run. No test found the loss of the retry. | A new folder for each run, removed at the end. Test added. |
| 3 | Major | Save As replaced a link to a missing file with no question. | The link counts as an existing file. Test added. |
| 4 | Minor | Two links in specification 015 pointed to the old Flange 01 location. | Corrected |
| 5 | Minor | Two steps of the quickstart could not give the expected result. | Corrected |
| 6 | Minor | The status in the README was out of date. | Corrected |

**Limit**: The program does not identify a hard link between the two preferences files. A person must make such a link on purpose.

The reviewer did not see the corrections. The new tests examine them.

## Captures

[Start with Flange 01](evidence/start-flange-01.webp), [Application mark](evidence/tab-application-mark.webp), [About](evidence/about.webp)

## Open checks

- The user requested the merge after the delivery for the test. The user gave no separate comment about the mark (SC-004).
- The file dialogs of macOS: Open, Save and Save As.
- Windows and Linux.
- None for the GitHub repository. On 2026-12-22, the old address redirected with status 301, and `git ls-remote` gave identical lists for the two addresses (SC-006).
- The trademark search before the first public release (FR-018).
