# Verification: Pin constraint and derived dimensions

**Date**: 2026-12-30 | **Revision**: `2abe4c2` | **Build**: `0.1.0-20261230184328` | **Spec**: [spec.md](spec.md)

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 856 passed, 0 failed |
| Long tests, release build | 16 passed, 0 failed |
| `Cargo.lock` | No change, so the licence list is current |

The coordinator repeated all checks after the worker.

## Success criteria

| Criterion | Evidence |
|---|---|
| SC-001 | 10,000 random sketches with 30,000 drags. 22,085 drags changed the geometry. All pins and all satisfied constraints stayed correct. |
| SC-002 | `pin_uses_point_elements_in_one_step_or_waits_for_a_point`, `each_constraint_tool_adds_one_step_and_stays_active` |
| SC-003 | Tests in `crates/sketch/src/solver/tests.rs` for each combination of pinned ends |
| SC-004, SC-005 | Fixtures of formats 1 to 6 and clipboard versions 1 to 5 |
| SC-006 | [derived.png](evidence/derived.png): two pinned holes of a copy of Flange 01 with "(41.00 mm)" |
| SC-007 | Position tests in `properties.rs`, [projected.png](evidence/projected.png), [open.png](evidence/open.png) |
| SC-008 | 100 lines, 100 constraints, 10 pins and 10 derived dimensions: a drag takes 0.8 to 1.0 ms on average. The highest value in all runs was 9.6 ms. The check of the dimensions takes 7 to 16 ms for each step. |

More pictures: [acting.png](evidence/acting.png) and [context-menu.png](evidence/context-menu.png).

## Independent review

Codex Astra wrote the code. Gemini `gemini-4-neon` examined `ad531f1..5137caa` and reproduced nine defects. It also had two suspicions. The coordinator accepted all of them, and each one has a regression test.

| # | Severity | Defect | Correction |
|---|---|---|---|
| 1 | High | Only Pin had priority over dimensions | `1730df8` |
| 2 | High | A line without length gave an invalid value in the project | `d87535e` |
| 3 | High | Delete acted on a dimension while a tool was active or its sketch was hidden | `2b982a7` |
| 4 | Medium | A drag of the text calculated the causes in each picture | `af7459e` |
| 5 | Medium | Pin on a locked element did not name or flash the lock | `1730df8` |
| 6 | Medium | A temporary lock of a coincident point prevented a pin | `1730df8` |
| 7 | Medium | A move that changed the active constraints did not start the check of the dimensions | `5075973` |
| 8 | Medium | Join kept two pins on one point | `b71fabd` |
| 9 | Low | A lost projection was not named as a cause | `af7459e` |
| — | Suspicion | The canvas examined sketches without visible marks | `2b982a7` |
| — | Suspicion | Join could leave a distance between a line and its own end | `b71fabd` |

The coordinator found one more defect in phase 1: a failed check of the dimensions discarded the change of the user. Commit `08fb525` corrects it.

### Second review

Gemini examined the corrections (`5137caa..af7459e`). It found no new defect in the solver, the constraint rules or the project file, and reproduced three small defects. Commit `2abe4c2` corrects them, and each one has a regression test.

| Severity | Defect |
|---|---|
| Medium | After a click on a dimension from a group selection, the dimensions of the other sketches disappeared |
| Low | A dimension stayed selected after its elements became hidden |
| Low | Changes of a name or a style also started the comparison of the active constraints |

The coordinator examined these last corrections. No third review examined them.

## Limits

- Join is refused if it would move a pinned point.
- If the search for the causes reaches the work limit, the information area names no constraints.
- One connected part can have 400 unknowns at most, as before.
- Earlier app versions cannot open format 6.
- Nobody tested Windows and Linux builds.
