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
