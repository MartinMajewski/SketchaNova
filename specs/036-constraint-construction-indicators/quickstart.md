# Validation guide for specification 036

Use this guide after implementation. Use Rust stable and a desktop session.
Run the commands from the repository root.

## Automated checks

```sh
cargo fmt --all
cargo test -p sketchanova-sketch
cargo test -p sketchanova-ui-egui
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p sketchanova
```

If Cargo.lock changes, run `scripts/third-party-licenses.sh --check`.

## Layer tree

1. Open a temporary copy of [Flange 01](../../assets/samples/README.md). Use the Plate page at 1280 × 800 points.
2. Compare Outer edge with Pitch circle under Reference → Guide. Only Pitch circle has a dashed icon. Both bars are absent.
3. Add a sketch with four separate lines. Set two lines to Construction in Properties.
4. Apply Horizontal to one line of each type. Compare the four rows with [Story 1](spec.md).
5. Rename a line. Reduce the panel width. Check the icon, bar, name and controls at 80% and 100%.
   For 200%, use a viewport of at least 1920 × 1200 points or an equivalent offscreen test.
   Check the effective size. A 1280 × 800 window limits the interface to 130%.
6. Hide a constrained line. Its bar remains in the tree. Restore visibility.
7. Delete its constraint in Properties. Check the bar after deletion, Undo and Redo.
8. Check the warning colour and mixed state counts with test geometry for unsatisfied and unsupported constraints.

## Canvas

1. Add two sketches in a separate group. Draw one rectangle in each sketch. Keep the rectangles apart and fit the page.
2. Finish the tool. Export the page as SVG. Save the temporary project.
3. Activate the first sketch. Clear the selection. Command-click the second sketch on macOS. On other platforms, use Ctrl-click.
   Expect four symbols on the inactive sketch. Select the group. Expect eight symbols.
4. Select a composed profile, then one side. Expect four symbols, then one. Move the pointer across the other rectangle.
5. Clear the selection. Expect zero symbols even under the pointer. Select both sketches. Expect eight symbols.
6. Hide one sketch. Expect four symbols. Restore it and lock it. Expect eight symbols with both sketches selected.
7. Select two separate lines with one shared Perpendicular constraint in a test sketch. Expect two bars and one symbol.
8. In a separate sketch, draw two independent horizontal lines. Apply Horizontal / Vertical to each line.
   Clear the selection. Start Perpendicular and pick both lines. Check that the two Horizontal symbols flash for 1.5 seconds.
   Both symbols must remain visible until dismissal. Dismiss the warning.
9. Check that the ordinary symbols follow the current selection again.

## Regression evidence

- Compare SVG exports before and after selection changes alone. Restore any edited geometry and visibility before comparison.
- Confirm that selection changes alone leave the saved project clean.
- Test a closed parent with a selected child in a UI fixture. A click that selects the parent would change the test.
- Test a successful constraint command after a node selection. Check the element selection immediately and after Undo and Redo.
- Test the refusal with no selection and with an unrelated selected sketch. Only the target causes must flash.
- Test the tooltip during Project and Rename. Check bar contrast against its surround on selected, hidden and locked rows.
- Test premultiplied masks at 14, 18, 29, 36 and 72 pixels. Include construction profiles.
- Check every construction shape at 1× and 2× density. Inspect the smallest Point and the ends of Line and Arc.
- Compare a large sketch before and after the change. Use [the large selection case](../../docs/defects/large-selection.md) and a copy with constraints.
- Count reference-name searches with no pointer over a symbol. Expect zero. Check that placement stops on a full grid.
- Record test results, interface sizes and screenshots of the four rows and both rectangles. Check [the interface contract](contracts/interface.md).
