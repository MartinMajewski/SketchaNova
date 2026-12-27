# Verification: Circle tool and connection to existing points

**Date**: 2026-12-27. The branch contains `main` at `9c12417` and the branch 029.

| Check | Result |
|---|---|
| `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 524 passed, 5 ignored (time measurements) |
| Scripted clicks on a hole centre and beside it | The centre snaps, the preview shows the diameter, and one circle is added |
| Scripted right-click, two times | The tool stops. The circle stays |

![Preview of a circle with the setting](evidence/1-circle-preview.webp)

## Limits

- A follower keeps its first position in one move. If an arc then needs a different position for it, the app refuses the move.
- Only Coincident between two points has an effect. The other constraints wait for the solver.

## Independent review

Codex `gpt-6.3-astra` examined the commit `10c2f4a` on 2026-12-27 and reproduced ten findings.

| No. | Severity | Finding | Result |
|---|---|---|---|
| 1 | High | A refresh of projections gave a connected line an incorrect length | Corrected, with a test |
| 2 | High | A refresh moved points of a locked sketch | Corrected, with a test |
| 3 | High | Join and Create Profile could separate coincident points | Corrected, with a test |
| 4 | Medium | A point at the new position stopped a chain | Corrected, with a test |
| 5 | Medium | A locked circle on an arc centre refused an edit that keeps the centre | Corrected, with a test |
| 6 | Medium | A move of a chain of 5,000 points took 1.4 s | Corrected: 3.7 ms. The lock check takes 0.24 ms |
| 7 | Medium | With the setting off, a series did not close at an older point | Corrected, with a test |
| 8 | Medium | Two clicks on the visible end of an arc made a very small circle | Corrected, with a test |
| 9 | Low | Undo of a new page keeps the tool active on the page that shows | No change of the code: Line has the same rule. The specification now says it |
| 10 | Low | At the limit of the ID range, a refused circle also loses its centre | Not corrected. It needs a project with almost 2^64 used IDs. The project stays correct |

The reviewer's tests for findings 1 to 4 also ran on the corrected code, with correct results.

## Open

- The user test
