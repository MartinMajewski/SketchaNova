# Verification of specification 033

## Phase 1 — 2026-12-28

The test machine has an Apple M4 Max processor and macOS 27.3.1 (26C91).
The compiler was rustc 1.99.1 (58cf8f9c3).

### Time for one drag picture (T006)

```sh
cargo test --release -p sketchanova-sketch drag_picture -- --ignored --nocapture
```

The test uses a closed path of 100 lines.
It has 49 steps of 10 mm in each direction and two lines back to the start.
Each pair of adjacent lines has a Perpendicular constraint.
The target moves one corner from (250, 250) to (251, 250.5) mm.

The test uses one initial picture and then measures 100 pictures from the same initial geometry.
The time includes the search for active constraints, the drag and the checks in the solver.
It excludes the initial copy, the test assertions and the user interface.
After each picture, the test checks the target error and all 100 constraints.

| Dense solver | Mean (ms) | Median (ms) | 95th percentile (ms) | Maximum (ms) |
|---|---:|---:|---:|---:|
| Initial run | 15.662 | 15.732 | 16.170 | 22.066 |
| Final run | 3.336 | 3.137 | 4.543 | 6.863 |

The first run failed the 8 ms limit.
The solver now limits the gain to one if the tangent step can reach the target.
The step limit permits movement of the other points in the same step.
All 100 pictures in the final run took less than 8 ms.
The test checks the mean to reduce the effect of other processes on the machine.

### Implementation and limits

- The solver projects the cursor axes onto the null space with an orthogonal basis of the Jacobian rows.
  This avoids a full basis of the null space.
- The dense method met the limit after the change. The solver does not use `sparse.rs`.
- The limit is 400 free unknowns for one solve. The drag uses at most 96 steps.
  The local iteration cannot guarantee a global minimum for all sketches.
- The solver holds the curve when the user drags a point on it.
  For a circle or an arc, the radial direction gives the target on the full circle.
- The conflict check removes one constraint at a time.
  If coordinate classes force a line to zero length, the check tests the classes directly.
  A trial with one rule can otherwise give zero length at the initial position.
- Phase 2 must remove the temporary `allow(dead_code)` on the solver module.

### Source and tests

[Attribution](../../ATTRIBUTION.md) gives the source revision and the licence for each file.
The count uses physical Rust lines after `cargo fmt`, with comments, tests and blank lines.
The adapted matrix file has 250 lines. The adapted function `normal_equations` has 22 lines.
The other 1,310 lines include the new implementation of the SolidCraft methods, the tests and the module declarations.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed with no warnings |
| `cargo test --workspace` | 592 passed, 0 failed, 6 ignored |
| Release test for the drag picture | 1 passed |

## Phase 2 — 2026-12-28

The machine and compiler were the same as in phase 1.
The comparison starts at `bb53faf`. Phase 2 took no more code from SolidCraft.
The Rust diff has 1,272 added lines and 258 removed lines, with tests and comments.

### Review corrections

- The final line length must be positive. The drag can reverse the direction of a line.
  The axis-parallel rectangle reached (8, 12) mm from (0, 0) mm.
  The tilted rectangle reached (2, 12) mm from (0, 0) mm within 0.000001 mm.
  Its opposite corner started at (1, 7) mm.
- A coordinate class accepts constants within 0.000001 mm.
  The solver preserves the positions of locked and projected points. It checks exact inputs separately.
- A coincident point can slide on the curve of its partner.
  If a temporary hold prevents all movement, the solver tries again without that hold.
- A full turn connects both coordinates of the two ends.
- Conflict names include the names of the parts from `ref_name`.
  The refusal test uses the same 100 lines and 100 Perpendicular constraints as T006.
  Three exact point positions force a nonperpendicular pair.
  The time includes the refusal and the search for the names by removal of one rule at a time.

### Release measurements

The times are in milliseconds. Each Join test measures one command.
The line test has 5,000 Horizontal constraints and gaps of 0.0004 mm along the lines.
Join checks the rules at each affected point. A move along a line can keep its direction without an iteration.
The chain test includes the first calculation of the coordinate classes in the control check.

| Test | Before phase 2 | After phase 2 | Limit |
|---|---:|---:|---:|
| Join of 5,000 arcs with small gaps | 17.356 | 13.541 | 3,000 |
| Join of 5,000 lines with active constraints | 12.804 | 39.543 | 3,000 |
| Join of 10,000 lines with 2,500 automatic profiles | 112.1 | 119.8 | 5,000 |
| Chain of 5,000 free points, check / move | 0.001 / 3.199 | 4.587 / 25.375 | — |
| Chain with a locked point, check / move | 0.201 / 2.357 | 4.101 / 6.979 | — |
| Open sketch with 10,000 selected elements, one picture | 21.6 | 27.8 | — |
| Refusal and conflict names | — | 261.312 | 1,000 |
| Drag picture, mean | 3.336 | 3.551 | 8 |

The final drag run had a median of 3.544 ms, a 95th percentile of 3.843 ms and a maximum of 4.108 ms.
An earlier run had a mean of 4.983 ms and a maximum of 18.835 ms.
The 8 ms check applies to the mean. Individual pictures can take more time.

```sh
cargo test --release -p sketchanova-sketch -- --ignored --nocapture --test-threads=1
cargo test --release -p sketchanova-sketch a_join_of_many -- --nocapture
cargo test --release -p sketchanova-ui-egui a_join_of_many -- --nocapture
cargo test --release -p sketchanova-ui-egui large_selection_time -- --ignored --nocapture
```

### Random tests and compatibility

- Seed 33 gave 10,000 rectangle drags. Each target was exact. Each opposite corner stayed in place.
- The same sequence then gave 10,000 sketches with new commands.
  The test includes locks, projected points, arcs, circles and coincident chains.
  All 9,166 accepted changes obeyed the rules. All 834 refusals preserved the geometry and the next ID.
- Before integration, the move and control code matched `a92a220`.
  The same 1,000 random unconstrained moves gave the same bit checksum before and after integration (16294126260827858407).
  The permanent test compares each coordinate bit with the operations from that revision on the same platform.
- A mixed selection uses the previous arc rules in a part without active constraints.
  Each constrained part has its own limit of 400 free unknowns.
- The page records satisfied rules before it updates the projections.
  A failed solution retries all supported rules of the affected part in order of priority.

### Changes to test expectations

- `a_point_at_the_new_position_does_not_stop_a_chain` became `inactive_links_do_not_move_or_lock_a_chain`.
  The two Coincident constraints start outside the tolerance. They cannot move or lock the other points.
- `a_circle_follows_each_step_of_a_join` now accepts a locked circle when a change to the arc permits the connection.
  The circle stays in place.
- `a_locked_circle_on_the_centre_permits_an_arc_edit_with_a_fixed_centre` now permits the edit after the circle moves away.
  The unsatisfied Coincident constraint has no effect.
- `the_conflict_names_only_the_two_rules_that_collapse_a_line` now checks the element name in place of each numeric constraint ID.
- No test in the user interface or the file format changed.

### Workspace checks

`cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed.
Clippy used `target/lint` while `cargo test --workspace` used the default directory.
The workspace had 609 passed tests, no failures and eight ignored tests.
All four ignored sketch measurements passed separately in the release build.

## Phase 3 and tasks T017 and T018 — 2026-12-28

### Changes and checks

| Commit | Change |
|---|---|
| `f213e82` | Hold the point that Join keeps. Release the preferred hold before a change of radius. |
| `1539a62` | Reuse the draw tool for constraint picks, prompts and cancellation. |
| `aa296d8` | Apply each command to the selection. Update both catalogues. |
| `464e6b0` | Draw the symbols. Reuse the control point index for the constraint states. |
| `e72f610` | Show the state, highlight the other parts and delete a constraint. |
| `de32334` | Update the glossary, architecture, README and four earlier specifications. |
| `4b6f9a3` | Test each tool with pointer input. Move the symbols away from the length label. |
| `47105a4` | Check the command icon for each stored constraint kind. |

The Rust changes from `6bf49af` add 1,056 lines and remove 46 lines, including tests and comments.
This phase uses zero additional lines from SolidCraft. The licences, dependencies and attribution did not change.
Only `the_window_and_the_file_have_the_same_terms` changed its expected result.
The four new terms increase the count from 21 to 25. The test still compares each complete table.

The first Clippy check found a function after a test module. The function now comes before the tests.
An intermediate Join test reported an arc error when the kept point could not stay.
Join now gives the previous refusal in this case. It keeps the separate error for more than 400 unknowns.

| Final check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `CARGO_TARGET_DIR=target/lint cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 619 passed, 0 failed, 8 ignored |
| `CARGO_TARGET_DIR=target/rel cargo build --release -p sketchanova` | Passed |

The executable is `target/rel/release/sketchanova` in this worktree.
The build, Clippy and the workspace tests ran in parallel with separate target directories.

### Release measurements

The machine and the drag test are the same as in phase 1.
The four ignored sketch tests passed with `cargo test --release -p sketchanova-sketch -- --ignored --nocapture --test-threads=1`.
The first run overlapped the builds. The mean drag time was 4.751 ms and the maximum was 16.700 ms.
The next run started after the builds and tests stopped.

| Test | Time in ms |
|---|---:|
| Drag of 100 lines, mean | 3.611 |
| Median | 3.640 |
| 95th percentile | 3.827 |
| Maximum | 3.925 |
| Refusal with 100 lines | 266.985 |
| Join with 5,000 active constraints | 41.081 |
| Move of a chain of 5,000 points without a lock | 26.157 |
| Move of the same chain with a lock | 10.220 |

The release test `large_selection_time` also passed.
One picture with 10,000 selected lines took 7.4 ms with the sketch closed and 20.3 ms with the sketch open in the layer tree.
A selected profile with 10,000 edges took 17.1 ms.

### Screenshots and decisions

The temporary test used application frames and synthetic input as in specification 032.
To keep the window in the background, the test used an offscreen frame and a CPU rasterizer for the egui meshes.
No native window opened. No mouse input went to the desktop.
The PNG files show the application content at 1440 × 900 pixels. The native GPU can give different edge smoothing.
The temporary capture code is outside the commits.

I inspected these four pictures.

- [Rectangle](evidence/rectangle.png) shows Line 1 selected and the pointer over Line 2. The two directions have different symbols.
- [Perpendicular](evidence/perpendicular.png) shows the first line and the prompt for the second line.
- [Refusal](evidence/refusal.png) names both Horizontal constraints and the requested Perpendicular constraint.
- [Unsatisfied constraint](evidence/unsatisfied.png) shows the warning colour and the state in Properties.

The symbols use 20-point boxes on a 22-point grid. A full row uses the next free row.
If the visible area has no free position, the canvas omits the excess symbols.
The first picture showed the length label close to the horizontal symbol. The horizontal symbol now goes below the line.
The vertical symbol goes to the right. Each direction uses its part of the existing icon.
The pointer can move from an element to its symbol to read the tooltip. The symbol takes no clicks.
The delete step has the name "Delete Constraint". The row shows "Satisfied" for an active rule.
The independent review in T019 remains open.

## Correction after review of 8affd99 — 2026-12-28

Commit `4a683c8` adds the regression tests. Before the corrections, nine sketch tests and five UI tests failed.
The additional release test failed after 7.006 seconds for 150 lines. It also named unrelated constraints.

| Finding | Commit | Test | Result |
|---|---|---|---|
| H1 | `ed3951f` | `review_own_points_and_collapsed_curves_are_refused`, `review_pick_skips_the_first_choice` | Passed. The command refuses the change and keeps the geometry. |
| H2 | `a4baacd` | `review_local_classes` | Passed for both point orders, a near-tolerance chain and an old full-turn arc with a gap. |
| H3 | `d67c49d`, `9e8c91a` | `review_long_sweep`, `review_release_arc_hold`, `ten_thousand_arc_targets` | Passed. The end reaches 290 degrees. Both holds can release. |
| H4 | `02c261c`, `a0877d2` | `review_limit_has_no_names`, `review_refusal_near_limit`, `refusal_time` | Passed. The size limit has no names. Both long chains give only the three necessary rules. |
| H5 | `ed3951f`, `a0877d2` | `review_radius_keeps_center`, `review_typed_radius_shows_the_refusal` | Passed. A refusal keeps the 5 mm radius and shows the reason. |
| M1 | `ed3951f` | `review_pick_skips_the_first_choice` | Passed for two points at one position and a point on a line. |
| M2 | `557ace7`, `a0877d2` | `review_tangent_adds_a_rule`, `refuse_the_fourth_perpendicular_command` | Passed. The tangent adds a rule. The fourth right angle adds none. |
| M3 | `557ace7` | `review_rank_accepts_free_radii` | Passed for 195 lines and ten circles. |
| M5 | `d67c49d` | `review_release_both_curves` | Passed. The point reaches the previous centre of the circle. |
| L1 | `fe4fb19` | `review_hidden_line_has_no_symbol` | Passed. The hidden line has no symbol. |
| L2 | `fe4fb19` | `review_hidden_or_deleted_choice_stops_the_tool` | Passed. The notice identifies the first line. |
| First choice | `fe4fb19`, `5e2a389` | `each_constraint_tool_adds_one_step_and_stays_active` | Passed. The first point or line has the selection colour. |

The tests use the cases from the independent report. No previous test lost an assertion.
The changes from `8affd99` add 853 Rust lines and remove 86, including tests and comments.
The corrections use zero additional lines from SolidCraft. The licences, attribution and dependencies did not change.

### Decisions and limits

- A radius that the solver changes must exceed 0.000001 mm. An old, unchanged radius keeps its previous value.
- A coordinate class uses its minimum and maximum fixed values. If the complete index has a conflict, the control check uses only the connected part.
- An arc turn of 150 degrees or more uses intermediate targets at intervals of 75 degrees or less.
  The solver checks each accepted step against the previous position.
- A direction conflict uses the shortest path between the two directions.
  For other conflicts, the solver removes groups of rules and then checks each remaining rule separately.
  The second examination replaced the clock limits and the fixed step for the rank check. See the results below.
- M4 remains a known limit. At line lengths of 1e-8 mm or 1e160 mm, the solver can refuse a valid change.
  The geometry stays unchanged.
- The [new Perpendicular picture](evidence/perpendicular.png) uses the same offscreen method as the other pictures.
  A synthetic click chose the bottom line. The pointer then moved to the right line.
  I checked the first choice, the hover colour and the prompt in the PNG file.

### Final checks

The checks used the same machine and commands as phase 3.
Formatting, Clippy with warnings as errors and the release build passed.
The workspace had 633 passed tests, no failures and ten ignored tests.
The executable is `target/rel/release/sketchanova`. The workspace tests, Clippy and the release build used separate target directories.

The release test `ten_thousand_commands_and_drags` passed for 10,000 rectangle drags and 10,000 random sketches.
The six ignored sketch tests passed in the release build with one test thread.
They include 10,000 reachable arc targets with seed 337. Each alternate drag moves the start or the end.
The test compares the constrained end and its Coincident point with the target and the result without constraints.

| Release measurement in ms | Before the final rank time check | Final build | Repeat of final build |
|---|---:|---:|---:|
| Drag, mean | 3.268 | 4.648 | 4.590 |
| Drag, median | 3.235 | 3.795 | 3.763 |
| Drag, 95th percentile | 3.474 | 5.599 | 8.805 |
| Drag, maximum | 3.770 | 58.447 | 20.202 |
| Refusal, 100 lines | 14.018 | 19.711 | 22.850 |
| Refusal, 150 lines | 0.241 | 0.296 | 0.280 |
| Refusal, 199 lines | 0.289 | 0.356 | 0.358 |
| Join with 5,000 active constraints | 35.916 | 43.123 | 52.081 |
| Move of 5,000 points without a lock | 37.562 | 34.843 | 28.736 |
| Move of 5,000 points with a lock | 9.976 | 10.245 | 10.322 |

The mean drag time passed the 8 ms test in each run. Some individual pictures exceeded 8 ms.
The last two runs had higher times than the first run. The rank time check does not run during a drag.
The release test `large_selection_time` also passed. A picture with 10,000 selected lines took 7.1 ms with the sketch closed and 18.8 ms with it open.
The selected profile with 10,000 edges took 16.1 ms.

T019 stays open for acceptance of the corrections.

## Correction after the second examination — 2026-12-28

| Finding | Commit | Test | Result |
|---|---|---|---|
| Before correction | `7a79444` | `the_rank_check_does_not_depend_on_a_pause`, `tangency_and_redundancy_at_different_scales` | A simulated two-second pause caused a refusal. A radius of 50 mm caused a false redundancy. |
| Clock limits | `a390937` | `the_rank_check_does_not_depend_on_a_pause`, `repeated_commands_near_the_limit` | Passed. Identical inputs use equal work. A zero allowance gives a calculation limit. |
| Scale of the second check | `0567561` | `tangency_and_redundancy_at_different_scales` | Passed at 1, 50, 1,000 and 100,000 mm, at the origin and at (10,000, 10,000) mm. |

The chain has 199 lines, 400 point coordinates and 198 right angles.
A small rotation forces the new Horizontal constraint to move the geometry.
The test compares two runs of the accepted command and two runs of the refusal.
The geometry, IDs, results and refusal texts agree. The comparison includes the three conflict names.

The direction check precedes the numerical attempts for a new rule.
Each new rule has 10,000,000,000 work units for the trials, the second rank check and the conflict search.
For n unknowns and m equations, the normal equations cost m × n² units. Each elimination costs n³ units.
Each rank probe costs an additional n² units. Each conflict trial costs an additional 2,000,000 units plus 32 times the square of the reference count.
These are estimates of arithmetic work. The counter uses 64-bit integers on all targets.
If the search cannot confirm the conflict within the allowance, the refusal omits the names.

The second rank check uses the larger dimension of the bounding box of the connected part.
The step is the square root of 32 times the position tolerance times that dimension, with the tolerance as the minimum dimension.
This accounts for the square of the displacement in the tangent error.
At each test size, the solver accepts the new tangent rule and refuses the fourth right angle.

The command `rg -n 'Instant|Duration|SystemTime|std::time' crates/{sketch,doc}/src` found clocks only in tests.
The test modules in `connect.rs` and `solver.rs` both have `#[cfg(test)]`. The doc crate has no matches.
Neither core crate has an existing source scan test. No new source scan test was necessary.

The Rust changes from `2a81778` add 202 lines and remove 49, including tests and comments.
They use zero additional lines from SolidCraft. The dependencies, licences and attribution did not change.
No existing test changed its expected result.

### Workspace checks

`cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed.
`cargo test --workspace` gave 636 passed tests, no failures and 11 ignored tests.
`CARGO_TARGET_DIR=target/rel cargo build --release -p sketchanova` passed.
The executable is `target/rel/release/sketchanova`. Clippy used `target/lint` and workspace tests used the default directory.

### Release measurements after the second examination

The machine is the same as in phase 1. I waited for compilation to stop.
I ran the release test executables in sequence with one test thread and no other work from this task.
All seven ignored sketch tests and `large_selection_time` passed.
The random tests passed for 10,000 rectangle drags, 10,000 new constraints on random sketches and 10,000 reachable arc targets.

| Test | Time in ms |
|---|---:|
| Drag, mean | 3.452 |
| Drag, median | 3.462 |
| Drag, 95th percentile | 3.685 |
| Drag, maximum | 3.716 |
| Move of 5,000 points without a lock | 26.010 |
| Move of 5,000 points with a lock | 9.358 |
| Join with 5,000 active constraints | 38.484 |
| Refusal, 100 lines | 14.980 |
| Direction conflict, 150 lines | 0.250 |
| Direction conflict, 199 lines | 0.315 |
| Numerical refusal, 49 lines | 1.975 |
| Numerical refusal, 99 lines | 7.633 |
| Numerical refusal, 149 lines | 11.507 |
| Numerical refusal, 199 lines | 32.429 |
| 10,000 selected lines, sketch closed | 7.1 |
| 10,000 selected lines, sketch open | 20.5 |
| Selected profile with 10,000 edges | 18.1 |

The numerical refusal uses a locked point off a locked line in the chain.
The search for names used its allowance at 199 lines. The refusal gave the reason without unrelated names.
The measured refusals stayed below one second. A work allowance cannot guarantee a duration on all machines.
## Acceptance of the review — 2026-12-28

Gemini `gemini-4-neon` examined `8affd99` and reported 12 findings. The coordinator (Claude `claude-opus-5-6`) accepted 11 and declined M4.
The coordinator examined each correction and found two more defects, which are the clock limits and the fixed step.
No second independent review examined the corrections. The coordinator ran the workspace tests again on `b0e61ca`: 636 passed, 0 failed, 11 ignored.
The user tested the app two times. The first test gave the rules for a refused constraint (T020 to T022). After the second test, the user approved the merge on 2026-12-28.

## Corrections after the user test — 2026-12-28

The regression tests in `d0cbf25` reproduced the change of length and the incorrect refusal display.

| Task | Commit | Check | Result |
| --- | --- | --- | --- |
| T020 | `d2004ae` | `perpendicular_turns_about_the_nearest_common_end`, `perpendicular_releases_length_if_a_rule_requires_it` | Passed at 0, 5, 30, 80, 100 and 170 degrees. A constraint can force a different length. |
| T021 | `e40818e` | `refusal_separates_the_command_from_its_causes`, `refusal_names_only_necessary_locks_and_rules`, `refusal_with_only_locks_has_no_constraint_ids` | Passed for constraints, locks and projections. |
| T022 | `5593da2` | `a_constraint_refusal_uses_the_canvas`, `a_refusal_flashes_the_lock_and_escape_also_stops_the_tool` | Passed for the warning, symbols, lock, tool and Escape. |
| T021 | `fc92d99` | `numerical_refusal_near_the_limit` | The test first showed a blank name. It now shows the id of an unnamed part. |

If the nearer end position fails, the solver tries the other perpendicular position at the same length before it releases the hold.
The warning leaves space for the tool prompt. The symbols avoid the warning box.
I inspected [the two constraints](evidence/refusal.png) and [the constraint and lock](evidence/refusal-lock.png).
The pictures show the visible phase of the flash with an empty selection. A temporary test drew the egui meshes off screen.

The tests `a_contradiction_names_both_horizontal_lines`, `review_refusal_near_limit` and `repeated_commands_near_the_limit` now separate the command from its causes.
The tests `the_conflict_names_only_the_two_rules_that_collapse_a_line` and `refusal_time` use the ids from the conflict search.
No UI test lost an expectation.

The format check and Clippy with all workspace targets and warnings as errors passed.
The workspace tests gave 643 passes, 0 failures and 11 ignored tests.
The release build produced `target/rel/release/sketchanova`.
The changes from `b0e61ca` added 650 Rust lines with tests and removed 43. No additional lines came from SolidCraft.

### Release measurements on the Apple M4 Max

After all builds and workspace tests stopped, I ran the release tests in sequence with one test thread.
The random tests passed for 10,000 rectangle drags, 10,000 sketches and 10,000 arc targets.

| Test | Time in ms |
| --- | ---: |
| Drag, mean / median / p95 / maximum | 3.585 / 3.591 / 3.897 / 4.422 |
| Join, 5,000 active constraints | 39.172 |
| Chain of 5,000 points, check / move | 9.774 / 39.588 |
| Locked chain, check / move | 4.660 / 9.823 |
| Refusal, 100 lines | 15.019 |
| Direction conflict, 150 / 199 lines | 0.233 / 0.332 |
| Numerical refusal, 49 / 99 / 149 / 199 lines | 4.060 / 13.307 / 32.474 / 34.801 |
| 10,000 selected lines, sketch closed / open | 8.4 / 20.3 |
| Selected profile with 10,000 edges | 18.0 |

At 199 lines the numerical search reached its work limit. The warning identified the command and its parts only.

## Selection and projection messages

- T023. `each_constraint_tool_adds_one_step_and_stays_active` first failed with an empty selection. All three tools now keep the symbols visible after the pointer moves away. For a shared point, the tool selects the last visible owner in draw order. I checked the [off-screen picture](evidence/completed-selection.png) after Coincident.
- T024. `refusal_names_only_necessary_locks_and_rules` and `a_projected_line_explains_why_it_cannot_turn` first failed without the explanation. The tests cover a projected line at an angle, an aligned projection and a constraint with another line that can move.
- The format check, Clippy and the release build passed. The workspace tests gave 644 passes, 0 failures and 11 ignored tests.
