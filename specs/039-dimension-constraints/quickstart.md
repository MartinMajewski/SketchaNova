# Quickstart: Dimension constraints

## Automatic checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p sketchanova
```

## Checks in the app

Use a temporary copy of [Flange 01](../../assets/samples/README.md).

1. Start Radius / Diameter. Click Hole 1, click beside it, type `10` and press Enter. The hole has the diameter 10 mm, and its centre stays.
2. Start Distance. Click Hole 1, Hole 2 and an empty position. Press Enter. Nothing moves, and the dimension shows the present distance.
3. Double-click this dimension, type a value that is 5 mm larger and press Enter. Hole 2 moves.
4. Drag the dimension text. Only the dimension moves. Use Undo two times.
5. Save, close and open the project. The values and the positions are equal.
6. Draw a rectangle. Set the length of its lower side to `80`. The shape stays a rectangle.
7. Add a length to the upper side. The app refuses it, because it adds no new rule.
8. Draw two lines with a common end. Start Angle and click both lines. Move the pointer around the common end. The preview changes between the angle and its supplement.
9. Type `30,5`. The angle is 30.5 degrees.
10. Use only Dimension for steps 1, 2, 6 and 8.
11. Press Escape in the field, during the placement and with no choice. Each time, the tool goes back one level.
12. Remove the selection. No dimension is visible.
13. Export the page as SVG. The file contains no dimensions.
14. Open the sample Mounting plate from the menu. Its geometry is equal to the version before this feature.

Take screenshots at 1440 × 900 and 960 × 600 points for steps 1, 3, 7 and 8.
