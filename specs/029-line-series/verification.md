# Verification: Draw connected lines in a series

**Date**: 2026-12-27

| Check | Result |
|---|---|
| `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| Tests of `ui-egui` | 335 passed, 4 ignored (time measurements) |
| Tests of the other crates | Passed. Their code did not change |
| Scripted input in the application, 4 clicks | 3 lines, and the preview starts at the last end point |
| Scripted right-click in the series | The series ends, the lines stay, and Line stays active |
| Scripted right-click without a point | Line stops |

A temporary input script gave the clicks. It is not a part of the commit.
The unit tests check Undo, the closed outline, Snap points off and Escape.

![Line series](evidence/1-line-series.webp)

## Open

- The user test
- An independent review. The change is small and has no effect on the project file.
