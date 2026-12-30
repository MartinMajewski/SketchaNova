# Verification: Common highlight of a constraint

**Date**: 2026-12-30 | **Revision**: `10a0521` | **Build**: `0.1.0-20261230213145` | **Spec**: [spec.md](spec.md)

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 878 passed, 0 failed |
| Long tests, release build | 17 passed, 0 failed |
| `Cargo.lock` | No change |

The coordinator repeated all checks after the worker.

## Definition of Done of the user

| Item | Evidence |
|---|---|
| A row makes the row and the constraint on the canvas glow | `the_complete_row_reacts_without_a_layout_change`, [row.png](evidence/row.png) |
| A constraint on the canvas makes itself and its row glow | `the_symbol_and_row_glow_in_both_directions`, `the_text_of_an_acting_or_derived_dimension_highlights_its_row`, [symbol.png](evidence/symbol.png), [dimension.png](evidence/dimension.png) |
| Both directions operate for locked elements | `locked_controls_explain_the_lock` and the tests of T004, [locked.png](evidence/locked.png) |

The pictures are from the revision before the review. The corrections did not change the look of the glow.

## Speed (SC-004)

With 100 constraints, one picture takes 0.6 ms (median) and 0.8 ms at most. This time does not include the work of the graphics card. The limit is 16.7 ms.

## Independent review

Codex Astra wrote the code. Gemini `gemini-4-neon` examined `ea64307..aabfe64` and gave four medium and three low findings. Commit `10a0521` corrects all of them.

| # | Severity | Finding | Test |
|---|---|---|---|
| 1 | Medium | The layer tree highlighted related elements only for one selected element | `related_tree_rows_keep_their_sketch` |
| 2 | Medium | Constraints on the canvas glowed while a tool was active | `active_tools_ignore_canvas_constraints` |
| 3 | Medium | A dimension glowed through the warning card | `the_warning_covers_the_dimension` |
| 4 | Medium | An old glow stayed after a change of the tab or the page | `navigation_clears_the_glow` |
| 5 | Low | The symbol glowed, but the dimension got the click | `dimension_wins_at_a_shared_position` |
| 6 | Low | The glow ended one picture too late | `pointer_exit_and_search_clear_the_first_picture` |
| 7 | Low | Missing tests | Six more tests in `constraint_hover.rs` |

The coordinator examined the corrections. No second independent review examined them.

## Known problem from before this feature

A press on the warning card closes it and can also start a drag of a dimension text below it. This feature does not change this behavior.

## Limits

- Nobody tested Windows and Linux builds.
- The tests use simulated pointer movements. The app was not tested with a real trackpad by an agent.
