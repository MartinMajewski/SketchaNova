# Verification of specification 037

Date 2026-12-28. The last code commit was `a2cf09b`.

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `CARGO_TARGET_DIR=target/lint cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 664 passed, 11 ignored, 0 failed |
| `CARGO_TARGET_DIR=target/rel cargo build --release -p sketchanova` | Pass. The executable is `target/rel/release/sketchanova`. |

The checks used separate target directories. Cargo.lock did not change.

## Release times

I ran the two ignored tests with this command.

```sh
CARGO_TARGET_DIR=target/rel cargo test --release -p sketchanova-sketch -p sketchanova-ui-egui -- --ignored --nocapture --test-threads=1 join_many_lines large_selection_time
```

| Test | Time | Limit |
|---|---:|---:|
| Join with 5,000 active constraints | 39.0 ms | 3,000 ms |
| 10,000 selected lines, closed sketch | 7.7 ms | 200 ms |
| 10,000 selected lines, open sketch | 21.0 ms | 200 ms |
| One selected profile with 10,000 edges | 18.4 ms | 200 ms |
| Join with automatic profiles for 2,500 squares | 111.7 ms | 5,000 ms |

The [large selection record](../../docs/defects/large-selection.md) gives the 200 ms target.
The times exclude the graphics card.
The release tests `a_join_of_many_elements_does_not_stop_the_window` and `a_large_selection_does_not_stop_the_window` also passed.

## Functional checks

- The sketch tests cover the tool names, manual and automatic profiles, shared points and repeated references.
- The paste test uses one circle and then two circles. It checks unique names after each of 1,000 random draw, delete, Undo and paste commands.
- The list tests check the sketch order, the state in the tooltip, the value, long names and ten buttons.
- The app tests check the canvas highlight and selection of visible, hidden, locked and projected elements. The layer test checks the row highlight.
- The dialog tests check all four corners, Delete, Cancel, Escape, a click outside and the loss of the constraint after Undo.
- The Undo test calls the app function directly. The normal modal window blocks the Undo shortcut.
- Shift+Tab reached the related element from the end of the window. Tab reached the X and both dialog buttons.
  In a separate check, forward Tab from the start of the window cycled in the layer tree.

## T010 after the user feedback

The list uses a 28-point box and a 20-point symbol.
Horizontal and Vertical use 20 × 10 and 10 × 20 points.
The glow stays inside the box. It leaves an 8-point gap to the first button.
The green and red glows show clearly at 100%. Equal has a grey icon without a glow.
The tooltip keeps the state and the reason. The list has no state text below the row.

The new test checks the colours, the symbol sizes, the row height and the X position.
The canvas keeps its original icon sizes and colours. T010 changed no previous test expectation.

## Changes to existing tests

Two tests had an expected tool name that needed a number.

| Test | Change |
|---|---|
| `add_line_publishes_all_three_records_or_none` | The first line has the name Line 1. |
| `rectangles_start_along_x_in_each_direction` | The first rectangle has the name Rectangle 1. |

The old Flange 01 test checks the six original names before it changes the expected names in memory.
It still compares the complete projects and the original SVG output.
The constraint row test now checks the name button and confirmation before deletion.
The glossary test expects 27 terms. The glossary has one point less space after each entry to keep the last term visible.

## Pictures

A temporary CPU rasterizer drew the egui meshes and textures offscreen at 1440 × 1000 pixels.
I examined all five pictures and checked each list at 100%. The controls stay inside their cards. The dialog stays inside the window.

- [Line with three constraints and the pointer on Line 2](evidence/list-line.png)
- [Selected rectangle with four constraints](evidence/list-rectangle.png)
- [Warning near the right edge](evidence/dialog.png)
- [Long name and ten buttons](evidence/long-names.png)
- [Horizontal, Coincident and Equal with all three states](evidence/states.png)

The pictures use small test sketches for the required cases. They do not check native GPU output or the release build label.

## Implementation details

- Only positive decimal suffixes in the range of `u64` set the maximum. The next name skips an occupied number beyond that limit.
- Paste reserves the original names of all copies. A duplicate cannot take a name that another copy can keep.
- If the keyboard opens the warning without a pointer position, the X button gives the position.
- A composed profile uses sets of member IDs and point IDs. One pass over the constraints gives the union in sketch order.

## Combination with 036

On 2026-12-28, the branch took `main` at `ca4d028`, which contains specification 036.
The only conflict was the paint code in `constraint_marks.rs`. The structure of 036 stays, and it uses the common functions for the symbol and the tooltip.
The combined state passed the workspace checks: 672 passed, 0 failed, 11 ignored. The pictures show the state before the combination.

## Acceptance

The user tested the combined version and approved the merge on 2026-12-28.
No separate independent review took place, as the approved plan specifies.
