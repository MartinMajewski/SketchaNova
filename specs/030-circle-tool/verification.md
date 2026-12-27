# Verification: Circle tool and connection to existing points

**Date**: 2026-12-27. The branch contains `main` at `9c12417` and the branch 029.

| Check | Result |
|---|---|
| `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 527 passed, 5 ignored (time measurements) |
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

## Second review

The same model examined the corrections in commit `c864203`. The ten original cases had the expected results. It reproduced six more findings. All of them are corrected, with tests.

| No. | Severity | Finding |
|---|---|---|
| 1 | High | Join could separate coincident points if an arc also moved the point that stays. The app now refuses this Join |
| 2 | High | A line between a direct projection and a projection through a third sketch got an incorrect length |
| 3 | High | A shape that cannot follow a projection could stop or change a different shape |
| 4 | Medium | Line used the start of the series instead of a selected end point within 0.001 mm |
| 5 | Medium | The lock check permitted an arc drag that always failed |
| 6 | Low | The draw tools refused two positions within 0.001 mm |

The reviewer's model tests of both reviews ran again on the corrected code, with the expected results.
A temporary random test made 60,000 small sketches with common points, Coincident constraints, arcs and locks. It did approximately 240,000 moves, drags, Joins and profiles. After each one, coincident points had the same position, locked points did not move, and a refused operation changed nothing.

No third review examined the last corrections.

## User test

The user tested the Circle tool and approved the merge on 2026-12-27.
