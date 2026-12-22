# Quickstart: validate the modern interface

## Preparation

1. Build the application from the commit before this feature. Export Flange 01 as SVG. Keep the file.
2. Copy `assets/samples/Flange 01.sketchcraft` to a temporary directory. Use the copy.
3. Run the checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p sketchcraft
```

## Checks

| Story | Step | Expected result |
|---|---|---|
| 1 | Open the SVG export. | Each checkbox, field and button has an edge. Only Export has the main look. |
| 1 | Set the screen to monochrome. | You can identify each selected option. |
| 1 | Compare the letters in buttons, tabs and fields. | The letters are in the vertical centre. |
| 2 | Click the label of a checkbox. | The option changes. |
| 2 | Set the window to 960 × 600. | No control overlaps. Each command is available. |
| 2 | Drag a layer, a group and an element. | The rules of specification 015 apply. |
| 3 | Open each category menu and the search. | Each command has a drawn icon in its class colour. |
| 3 | Start with saved pins for Move and Align. | The two pins are in Arrange. |
| 3 | Search for Move and Reference Image. | The results show Arrange and Insert. |
| 4 | Set 150 %, close and open the application. | The size is 150 %. |
| 4 | Make the window small, then large. | The size decreases, then returns to 150 %. |
| All | Export Flange 01 again and compare the files. | The files are identical (SC-005). |

## Screenshots for the user (SC-006)

Make six Flange 01 screenshots at 1440 × 900 and 2×, unless the table gives a different size.

1. Sketch tab with a selected element
2. Arrange menu
3. SVG export
4. Search results
5. Analyse tab with a layer group
6. Sketch tab at 960 × 600

Record the results in `verification.md`.
