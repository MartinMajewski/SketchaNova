# Quickstart: validation of sketch profiles

## Automatic checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
cargo test --release -p sketchanova-ui-egui profile_drag_time -- --ignored --nocapture
```

Expected: no failure. The last command shows 16 ms or less for each step (SC-007).

## Stage 1: connections

1. Start `cargo run -p sketchanova` and make a new project. Set the grid to 5 mm.
2. Draw a square with four lines. Click on the existing ends. A ring shows each end before the click.
3. Select one line and drag a corner. Two lines follow. The properties panel shows no constraint.
4. Select one line and start Separate. Drag its end. The other lines stay.
5. Select all lines and start Join after you move the end back. The square is connected again.
6. Open the Mounting plate sample. Drag the end of the corner arc. The other end stays.

## Stage 2: profiles

1. In the Mounting plate, select the bottom edge and start Create Profile. Set a fill. The round corner has the exact fill.
2. Open the layer. It shows one profile row with five elements.
3. Copy a circle from the layer Holes and paste it into the layer Outline. Select the profile and the circle, and start Add to Profile. The circle is a hole.
4. Select the arc. Its centre, radius and control points are available. Drag one. The fill follows.
5. Start Remove from Profile for one edge. The row shows "Open", the fill goes away, and rings show the open ends. Add the edge again.
6. Export to SVG. In Inkscape, the plate is one object with one hole. Then make two profiles with a common edge and export. The edge is there one time.
7. Lock and hide the profile. The fields are disabled. Unlock it and start Dissolve Profile. All elements are visible and editable.
8. Open `crates/io/tests/fixtures/format-1-fills.json` as a project. The look agrees with the version before this feature.

Use a copy of the sample project. Do the general visual check with Flange 01.

## Stage 3: settings

1. Open Settings with `Cmd+,`. The setting is off. Draw a triangle. No profile appears.
2. Switch the setting on. Draw a second triangle. A profile without a fill appears. The first triangle does not change.
3. Start the app again. The setting is on.
