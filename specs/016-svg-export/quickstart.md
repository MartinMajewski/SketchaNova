# Validation guide: SVG export

This guide gives the checks after the implementation. It does not record results.

## Automatic checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
```

The tests must include these cases:

| Test | Requirement |
|---|---|
| The sample projects and Flange 01 parse with `usvg`; the size and the bounds agree to 0.001 mm | SC-002, SC-003 |
| Arcs with sweeps of 90°, 180°, 270° and 360° have the correct bounds | FR-013 |
| Each option adds or removes only its elements | FR-019, SC-004 |
| Names with `<`, `&`, quotes, control characters and emoji; equal names | FR-016 |
| A failed export keeps the old file | FR-017 |
| The project is equal before and after an export | FR-009 |
| `Sketch::point` finds each point in a list that is not in sequence | R5 |
| `Esc`, Cancel and a workspace change close the panel | FR-006 |

## Manual checks

Run `cargo run -p sketchcraft` and open `assets/samples/Flange 01.sketchcraft`.

1. **Icons**: Compare the Exporting workspace button, the workspace list and the SVG command with the other icons at 1× and 2×.
2. **Export**: Exporting → SVG → Export…. Check the proposed name. Save the file.
3. **Inkscape**: Open the file. Compare the layer names, the nesting, the order and one hole diameter with the drawing.
4. **Chrome**: Open the file. Compare the look with the canvas.
5. **Options**: Change each option one time, export, and compare. Read each tooltip.
6. **Existing file**: Export to the same name. The system must ask for the confirmation.
7. **Failure**: Export into a read-only folder. The cause must show.
8. **Speed**: Export a generated page of 100 000 lines in a release build. Record the export time and the longest frame, with and without an export.
9. **Laser software (optional, by the user)**: Import a file with "Hairline". Check that the software sees cut lines.
