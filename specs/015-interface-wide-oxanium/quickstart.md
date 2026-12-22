# Validation guide for specification 015

Run these checks after implementation. This guide describes expected results.

## Setup

Use the workspace Rust toolchain and a desktop display. Test at 1× and 2× with 960 × 600 and 1440 × 900 logical points.
Keep personal fonts unchanged. Use a test context without system fonts and an offline desktop session where available.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p sketchcraft-ui-egui
cargo test --workspace
cargo run -p sketchcraft
```

If Cargo.lock changes, run `scripts/third-party-licenses.sh --check`.
Verify the Regular checksum against [research](research.md) and both licence credits in the distribution.

## Baseline

Open [Flange 01](../../crates/io/tests/fixtures/Flange%2001.sketchcraft) with Project → Open.
Follow the [reference view](../../assets/samples/README.md) at 1280 × 800 before the size matrix.
Compare the same view with the [014 capture](../014-element-class-colours/flange-01-baseline.png) and the approved 01.4 study.
Use a temporary copy for document changes.

## Checks

1. **Type and layout · SC-001, SC-002, SC-005** — Inspect the full [surface list](spec.md#functional-requirements).
   Compare 111.00 with 888.00 at fixed precision. Check Ø, ä, ±, °, −, ●, ⌘ and ⇧.
   Use a long project name and make a change. Check the close button, indicator, search, numeric editors and ribbon width changes.
2. **State and focus · SC-003, SC-004** — Activate Line, hover, move away and cancel. Toggle Grid and Snap independently.
   Switch workspace, ribbon tab, project and page. Use a second sample for pages.
   Tab through search, menus and properties. Check focus in monochrome and on a selected control.
   Verify one bounded glow per eligible control. Check text contrast at 4.5:1 on normal surfaces.
3. **Row selection · SC-006, SC-007** — Select Outer edge through its icon, text, padding and space beside the grip.
   Repeat for Profile and Flange. Only the group can be selected after the Flange click. The active sketch stays unchanged.
   Confirm that Group Layers cannot use a group. Test layer modifiers, geometry modifiers, context menus and projection refusal.
4. **Control isolation · SC-007** — Click the eye, lock, open button, a disabled control and a stationary grip.
   Check for zero extra row actions. Press on a control and release on a row. Repeat in reverse.
   Select two layers and drag one grip. Only that item moves. Test cancellation, invalid destinations and horizontal drift.
   Collapse and reopen a selected child's parent with the open button. Confirm that the selection returns.
5. **Depth and highlights · SC-006, SC-007** — Use Structure sample or a nested test fixture for depth 3.
   Measure 4, 8, 12 and 16 points. Check right edges, indentation misses, narrow rows, reference hover and drop marks.
6. **Data · SC-005** — Compare the sample before and after UI-only actions. Save and reopen a copy.
   Check the shared centre, six holes, guide flags and stored styles. If export is available, compare output before and after.
   If export is unavailable, record that limit.

Record the platform, density, logical size, test counts and gaps in verification.md.
Capture the reference view, a selected group, focused input and drag target at both densities.
Keep the 014 screenshot intact.
