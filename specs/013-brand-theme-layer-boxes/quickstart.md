# Quickstart: Validate feature 013

## Automatic checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The tests that must pass:

- `theme.rs`: `canvas_geometry_looks_differ`, `layer_highlights_differ`, `text_contrast`, `brand_values` ([contracts/theme-tokens.md](contracts/theme-tokens.md)).
- `hand_cursor.rs`: the pointer colour parser cases, `Hand::from_cursor` and the painted rectangle with the hot spot for each hand ([contracts/icons-and-cursors.md](contracts/icons-and-cursors.md)).
- `layers.rs`: depth borders `(d + 1) * 4`, the preview bar left edge, the reference highlight (layer, collapsed group, projection source), the row-hover highlight on group, layer and geometry rows, no row-hover during a drag, `RowHover` over `Reference`, zero underlines, zero emoji glyphs.
- `lib.rs`: a frame with `Grab`, `Grabbing` or `PointingHand` gives `CursorIcon::None` and one hand image; a frame with `Default` keeps `Default`.
- `Cargo.lock` does not change, so `scripts/third-party-licenses.sh --check` is not necessary. Run it if `Cargo.lock` changes.

## Desktop checks

Run `cargo run -p sketchcraft`. Take a screenshot of each step for `evidence/`.

1. Layers panel: the root rows "Construction", "Holes" and "Outline" have a `4`-point left border. A nested row has `8` points.
2. Make "Holes" active. Put the pointer on geometry of "Outline" on the canvas. The "Outline" box has the ice blue fill and the light ice edge. No name has an underline.
3. Put the pointer on a row in the Layers panel. The box has the grey fill and edge. The selected row "Holes" still shows its selection look.
4. Drag a row by its grab area. The hand is a closed hand in the pointer colours. No row-hover highlight shows during the drag.
5. With the macOS Accessibility pointer fill set to green (System Settings > Accessibility > Display > Pointer), start the app. The hands have a green fill and the outline colour of the setting. The arrow pointer stays the system arrow.
6. Compare the window with Vitrine: background, panels, cards, text, borders and radii look the same. The paper sheet stays light.
7. Check the icons: show, hide, lock, unlock, add, close, grip, group, layer and geometry rows use Phosphor. The Arc icon has the same line weight as the Circle icon.
