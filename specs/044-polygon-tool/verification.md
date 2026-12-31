# Verification: Polygon tool and polygon constraint

**Revision**: `2afe902`, checked by the coordinator on 2026-12-31 on the Mac of the user. Test build `0.1.0-20261231190121`.

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 992 passed, 0 failed, 32 ignored |
| Long release tests of `crates/sketch` | 27 passed |
| Long release tests of `crates/ui-egui` | 5 passed |
| `Cargo.lock` | Not changed |

## Success criteria

| Criterion | Result |
|---|---|
| SC-001 | Pass. The tests draw each polygon with two clicks, and the tool stays active. |
| SC-002 | Pass. 10,000 random polygons with 3 to 64 sides. |
| SC-003 | Pass. 1,000 drags of corners and 1,000 drags of centres for each circle and lock state. |
| SC-004 | Pass. See the table below. |
| SC-005 | Pass. The locked radius keeps its exact number in all drags. |
| SC-006 | Pass. Each cancellation leaves the project unchanged. |
| SC-007 | Pass. Project format 7 and clipboard version 6 keep the geometry, the constraints and the lock. |
| SC-008 | Pass. Each number of sides from 3 to 64 with both circles. |

SC-004, solver time for each picture of a drag with 64 sides, 101 pictures, without the drawing time:

| Case | Median | Maximum |
|---|---|---|
| Polygon alone | 0.08 ms | 0.16 ms |
| Length dimension on one side | 0.3 ms | 0.4 ms |
| One horizontal side, normal drag | 0.8 ms | 1.2 ms |
| One horizontal side, far turn (measurement of the worker) | 1.7 ms | 9.1 ms |
| After the deletion of the polygon constraint (inner circle) | 8.0 ms | 10.0 ms |

## Random commands

The worker added a test with 30,000 commands on 5,000 polygons with 1 to 3 other constraints and connected lines. Each command obeys all earlier acting constraints or changes nothing.
Sketches without a polygon give the same results as `main` at `2d4e9cb`. The worker and the reviewer compared them separately.

## Independent reviews

Gemini `gemini-4-neon` examined the model at `f1f4556` and the full feature at `8ed3fa9`.

| Review | Findings | Result |
|---|---|---|
| 1 | 5 high, 4 medium, 4 low | Corrected in `03439a9` to `8ed3fa9`. One example of finding 1 was correct behaviour. |
| 2 | 4 high, 4 medium, 1 low | Corrected in `15f2af3` to `13d968c`. For finding 8, the specification changed (FR-021). |
| 3 | 1 high, 2 medium, 4 low | Corrected in `61c0297` to `d7d9a13`. |

Only the coordinator examined the corrections of the third review. They are in the interface and the clipboard.
One finding was also on `main`: [Escape in a number field](../../docs/defects/escape-number-field.md).

## Pictures

- [Preview To Corner](evidence/to-corner.png), [preview To Side](evidence/to-side.png), [mode menu](evidence/mode-menu.png)
- [Completed polygon](evidence/completed.png), [panel of the tool](evidence/panel.png)
- [Open lock](evidence/panel-open.png), [closed lock](evidence/panel-closed.png), [tooltip](evidence/lock-tooltip.png)
- [Row in the constraint list](evidence/constraint-row.png), [constraints after the deletion](evidence/replacement.png)

## Limits

- Nobody tested Windows and Linux builds.
- If two polygons share a side or a circle, the panel of the shared part shows the first polygon. The polygon row or the dimension selects the other one.
- After the deletion of one side of a polygon with an inner circle, one Angle stays. The remaining sides can thus change their angles.
- A refusal means that the solver found no solution from its start positions. In a rare case, a solution with a large turn can exist.
- Other number fields for lengths still apply each typed digit immediately. This is older than this feature.
- Earlier app versions cannot open format 7.
