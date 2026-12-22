# Validation guide — Specification 014

Use this guide after implementation. See the [verification record](verification.md) for the results.

## Setup

1. Use the Rust toolchain from the workspace and a desktop display.
2. Keep the [approved specification](spec.md) and [interface contract](contracts/interface.md) available.
3. For visual comparison, open Corporate Design 01.2 in the Second Brain. Select Oxanium and Soft glow.
4. Use a clean test account without Oxanium for the font check. Keep personal fonts unchanged.
5. Start from the repository root.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p sketchcraft-ui-egui
cargo test --workspace
cargo run -p sketchcraft
```

If Cargo.lock changes, run `scripts/third-party-licenses.sh --check`.
Verify the embedded font checksum against [research](research.md#font).
Verify the font licence in the distribution and the brand credits in the repository.

## Acceptance checks

Repeat the visual checks at normal and double display density.

1. **Tree — SC-001 to SC-004.** Expand a nested group and two layers. Compare the three icon types in colour and monochrome.
   Hide geometry, lock a layer and change the active layer. Start a projection. Compare a source and a refused layer.
   Cancel the tool. Verify that the class colours return.
2. **Selection — SC-004 and SC-007.** Select two visible elements. Move the pointer across the tree and the sheet.
   Verify the separate hover edge and inner glow. Drag a row. Check the drop mark and depth borders.
   Clear the selection. Verify that the glow disappears.
3. **Projects — SC-007 and SC-008.** Open two projects. Use a long name with umlauts. Change one project.
   Switch tabs and close one. Check the lower line, change indicator, name, close button and keyboard focus.
   Confirm that the active tab alone has the line.
4. **Ribbon — SC-001 to SC-003.** Open Sketch and Analyse. Decrease and increase the width through both mode changes.
   Check all four category marks, names and arrows. Open each menu. Verify that disabled commands remain unavailable.
5. **Appearance — SC-005 and SC-006.** Compare cards, menus, both headings and a Properties section.
   Hover over Line, activate it, move away and cancel. Check all three tool states.
   Compare a saved project before and after the visual checks. Verify that the sheet and stored colours stay unchanged.
6. **Offline font — SC-008.** Start the application without a network connection or a system copy of Oxanium.
   Verify the two headings and project names. Check the unsaved indicator (●) through the existing fallback font.

## Evidence

Use same-crate tests for colour values, contrast, state priority, font registration, clipping and width boundaries.
Check the actual paint output and click targets. Include the two texture and text command paths.
Check the class marks at 3:1 and new text at 4.5:1 or higher on applicable backgrounds.
Compare screenshots at both densities with the preview. Examine short labels for a second fill or text overlap.
Record platform, scale, test results and any differences. Attach screenshots to the implementation commit or pull request.
