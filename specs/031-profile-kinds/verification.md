# Verification: Natural and composed profiles

**Date**: 2026-12-28. The branch contains `main` at `02971e8`.

| Check | Result |
|---|---|
| `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 545 passed, 5 ignored (time measurements) |
| A file of format 3 with nine cases: SVG export of the earlier version and of this version | Equal pictures |
| 400 random projects from the earlier version, each exported with and without fills | All open. 377 projects have equal pictures |
| The converted file in the application | One row for each circle, the correct symbols and colours |

The other 23 random projects have the limit of the plan: a shape with its own fill is also in a visible composed profile, and a different shape is between them in the drawing order. The sequence then changes.

![The converted test file](evidence/1-converted-file.webp)

## Independent review

Gemini `gemini-4-neon` examined commit `89576c9` and reproduced ten findings. All of them are corrected, with tests where a test is possible.

| No. | Severity | Finding | Correction |
|---|---|---|---|
| 1 | High | The conversion hid a visible fill if the shape was also in a hidden profile | The fill gets a shape of its own |
| 2 | High | A paste accepted a line with a fill, and the project was then not valid | The app refuses the paste |
| 3 | Medium | One line alone could become a composed profile | The app refuses it with the reason |
| 4 | Medium | Delete was available, but failed for a ring with a locked circle | The check uses the same rule |
| 5 | Medium | The conversion lost a visible fill if a second profile of the shape was hidden or empty | A visible fill has priority |
| 6 | Medium | Two profiles that end in one step gave the back fill | The front visible one applies |
| 7 | Low | The conversion showed a hidden helper circle | It stays hidden |
| 8 | Low | A damaged file with a profile of a projected circle was accepted | The app refuses it |
| 9 | Low | A shape without a line and without a fill was in the export | The export omits it |
| 10 | Low | The sample file of format 4 was missing | Added |

No second review examined these corrections. The random comparison ran after them.

## Other correction

The colour button changed a transparent colour a little when the panel showed it. It now writes a value only after an edit.

## Open

- The user test
- The lock control of a natural profile in the layer tree
