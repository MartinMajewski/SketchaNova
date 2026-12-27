# Verification: Circle tool and connection to existing points

**Date**: 2026-12-27. The branch contains `main` at `9c12417` and the branch 029.

| Check | Result |
|---|---|
| `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 519 passed, 4 ignored (time measurements) |
| Scripted clicks on a hole centre and beside it | The centre snaps, the preview shows the diameter, and one circle is added |
| Scripted right-click, two times | The tool stops. The circle stays |

![Preview of a circle with the setting](evidence/1-circle-preview.webp)

## Limits

- A follower keeps its first position in one move. If an arc then needs a different position for it, the app refuses the move.
- Only Coincident between two points has an effect. The other constraints wait for the solver.

## Open

- The user test
- An independent review. The change of `move_in` has an effect on each move of a point.
- A time measurement of a move with thousands of coincident points
