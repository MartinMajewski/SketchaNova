# Verification of specification 036

The user approved the revised plan at `ccb31cd` on 2026-12-28.

## Automated checks

| Command | Result |
|---|---|
| `cargo fmt --all` | Complete |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 661 passed, 0 failed, 11 ignored |
| `git diff --check` | Passed |

Cargo.lock did not change. The project format, sample files and source icons did not change.

- The index tests compare all stored constraint kinds with the state query for Properties. Shared points and multiple references count once per element.
- The layer tests check the four combinations, state counts, the warning colour and a hidden locked row. They check deletion, Undo and Redo.
- The icon tests check the gap masks, premultiplied colours and texture identity.
- The rectangle test counts 4, 8, 4, 1 and 0 symbols. It also checks overlapping selections, hidden geometry, locks and pointer movement.
- The command tests check the node selection after success, Undo and Redo. A refusal with no selection still shows and flashes its causes.
- The SVG comparison and the unchanged project check pass.

## Visual checks

I ran `cargo run -p sketchanova` with temporary setup and screenshot code. I removed that code after the checks.
The app used copies of [Flange 01](../../assets/samples/README.md) in memory and separate temporary preferences.

- [The Detail sketch](layer-tree.png) has four lines. Both upper lines have a Horizontal constraint. The guide icons have gaps.
- [The selected group](selected-group.png) has two rectangles. Each has four axis symbols. The inactive sketch also shows its symbols.
- I inspected the interface at 80%, 100% and 200% on a 2× display. The selected guide kept its bar and dashed icon.
  At 200%, the 1920 × 1200 window required a scroll to see the last row. All four rows fit at 2048 × 1440.
- The mask tests cover 1× pixel sizes. I did not use a physical 1× display.

## Dense views

The test with 10,000 horizontal lines counted 10,000 attachments. One local debug frame took 136 ms.
The 1280 × 800 viewport had 1,824 available symbol positions. The search stops when the grid is full.
Each frame recalculates the placement. Zoom in or select fewer elements to inspect a dense area.
The test for a crowded grid with a central control point placed eight symbols in the eight free cells.

## Independent implementation review

The routine review of `b8374c3` found no functional regression against FR-001 through FR-010.
The reviewer inspected the code and both screenshots. The coordinator ran the workspace checks again.

- The canvas reserves space only for displayed control points, as specified in [the plan](plan.md).
- The tree checks the geometry directly through the index. The canvas can reuse the active set.
  The index test now compares the counts before and after the active set exists.
- The coordinator corrected three test expressions and moved the large selection comment back to its test.
  The review required no change to application behavior.
