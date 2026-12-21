# Research: Brand theme and Layers panel box refinements

**Feature**: `013-brand-theme-layer-boxes` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

Each decision gives the decision, the rationale and the alternatives.

## Decision 1: Phosphor icons as SVG files through the spec 008 texture path

**Decision**: Vendor the Phosphor icons as SVG files from `@phosphor-icons/core` version `2.1.1` (MIT) into `assets/icons/phosphor/`. Render them with the current `resvg` texture path of `crates/ui-egui/src/scene_tree_icons.rs`. Do not embed `Phosphor.ttf`.

**Rationale**:
- The texture path already exists. It rasterizes an SVG at the display density, caches the texture and tints it with the row colour (spec 008 FR-004). The ribbon (spec 009) and the tool cursor badges use the same path.
- The redrawn Arc icon (FR-027) is an SVG. One path for all icons gives one size, one tint rule and one test helper.
- The hand cursor needs two layers in two colours (Decision 4). Two SVG textures do this. A font glyph can do it too, but the fill weight needs a second font file.
- `resvg` is already a dependency. `Cargo.lock` does not change.
- 20 files of 0.3 to 1 kB each are smaller than the 150 kB font.

**Vendoring rule**: Phosphor SVGs use `fill="currentColor"`. `usvg` resolves `currentColor` to black, and the tint multiplies the texture colour. Black times any tint stays black. The vendored copies therefore use `fill="#fff"`, as the current SketchCraft SVGs do (`stroke="#fff"`). Each file gets the comment `<!-- Phosphor Icons 2.1.1, MIT, fill changed to #fff -->`. A copy of the Phosphor MIT licence goes into `assets/icons/phosphor/LICENSE`.

**Files** (weight `regular` unless named): `eye`, `eye-slash`, `lock`, `lock-open`, `plus`, `x`, `dots-six-vertical`, `folder`, `file`, `shapes`, `dot-outline`, `line-segment`, `circle`, `hexagon`, `hand`, `hand-grabbing`, `hand-pointing`, and the `fill` weight `hand-fill`, `hand-grabbing-fill`, `hand-pointing-fill`.

**Alternatives considered**:
- `Phosphor.ttf` as a fallback font, as Vitrine does. Rejected: the glyphs are text, so the tests that find controls by text keep a code point, not a role. The tint and the size follow the text style, not the 16-point icon box of spec 008. The cursor fill needs a second font.
- Download at build time. Rejected: the build must work offline. The assets are pinned files in the repository.

## Decision 2: Hand cursor weights

**Decision**: Paint each hand in two layers. The `fill` weight silhouette takes the pointer fill colour. The `regular` weight outline goes on top and takes the pointer outline colour.

**Rationale**: The `fill` weight shape lies inside the outer edge of the `regular` weight shape (checked on `hand-pointing`: the fill finger spans x `96` to `128`, the regular finger spans x `88` to `144`). The regular outline covers the fill edge, so no colour gap shows. With the default colours, the hand is black with a white outline, as the macOS system hand is. With the user's setting (fill green `0, 0.977, 0`, outline black), the hand is green with a black outline (FR-030, SC-009).

**Alternatives considered**: The `bold` weight for the outline. Rejected: it is a third set of files and the user compared the `regular` weight. The `regular` weight only, with the fill colour. Rejected: the inside of the hand is then transparent and the canvas shows through.

## Decision 3: Read the macOS pointer colours with the `defaults` tool

**Decision**: On macOS, at app start, run `defaults read com.apple.universalaccess cursorFill` and `defaults read com.apple.universalaccess cursorOutline` with `std::process::Command`. Parse the printed dictionary with a small parser in L5. On other platforms, and on each error, use black fill and white outline.

**Rationale**:
- `defaults` reads through the preferences daemon, so it gives the current value even when the plist file on disk is not yet written. A direct read of `~/Library/Preferences/com.apple.universalaccess.plist` can give an old value.
- No `unsafe` code, no new crate. `Cargo.lock` does not change. The CoreFoundation API needs `unsafe` or a new binding crate.
- The output on this machine (2026-12-17) is:

  ```text
  {
      alpha = 1;
      blue = 0;
      green = "0.9768045545";
      red = 0;
  }
  ```

  The parser reads the lines `key = value;`, removes the quotes, parses `f32` values from `0` to `1` and needs all four keys. Else it returns `None`. A unit test covers this output, a value without quotes, a missing key, a value out of range and empty output. The parser compiles and is tested on every platform. Only the `Command` call is behind `#[cfg(target_os = "macos")]`.
- The call takes about 10 to 40 ms one time at start (FR-031). A change of the setting while the app runs shows after a restart.
- A sandboxed build cannot read the other domain. Then the read fails and the fallback applies. SketchCraft is not sandboxed today.

**Place**: a new L5 module `crates/ui-egui/src/hand_cursor.rs`. `SketchApp::new` stores the result as `PointerColours`. No crate below L5 changes.

**Alternatives considered**:
- The `plist` crate (MIT) for the file. Rejected: a new dependency, and the file can be stale.
- `plutil -extract cursorFill json -o - <file>`. Rejected: it reads the file, not the daemon, with the same stale-file risk.
- `objc2` / `core-foundation` crates. Rejected: new crates and `unsafe` calls behind their API surface for one value.

## Decision 4: One interception point for the hand cursors, and hot spots

**Decision**: At the end of `SketchApp::ui`, after all panels and after the tool cursor paint, read the cursor icon of the frame output. If it is `Grab`, `Grabbing` or `PointingHand` and the pointer is in the window, set `CursorIcon::None` and paint the hand at the pointer on a top layer (`egui::Order::Debug`, one fixed `LayerId`). The call sites that set the cursor today stay as they are.

**Rationale**: Today six call sites outside tests set these icons (`layers.rs`: the grab area with `Grab` and `Grabbing`, the collapsed bottom border and the disclosure pill with `PointingHand`; `canvas.rs`: the control point hover with `Grab` and the drag with `Grabbing`). One interception point covers them and each future call site (FR-029). The canvas tests that check `Grab` and `Grabbing` in the frame output stay valid, because they do not run `SketchApp::ui`. The spec 006 tool cursor already hides the system cursor with `CursorIcon::None` the same way.

**Size**: The hand box is `20 × 20` points (`HAND_SIZE`). A 256-unit icon maps with the factor `20 / 256`. A `// shortcut:` comment records that the Accessibility pointer size is not used (spec Assumptions).

**Hot spots** (in the 256-unit grid, then times `20 / 256`):

| Cursor | Icon | Hot spot | Reason |
|---|---|---|---|
| `PointingHand` | `hand-pointing` | `(116, 16)` | The tip of the index finger: the finger spans x `88` to `144`, the outer top is at y `16`. |
| `Grab` | `hand` | `(128, 128)` | The centre of the box, as the system open hand. |
| `Grabbing` | `hand-grabbing` | `(128, 128)` | The centre of the box, as the system closed hand. |

The paint puts the hot spot on the pointer position: `top_left = pointer − hot_spot × 20 / 256`. A test checks the painted rectangle for each cursor.

**Known limit**: A painted cursor moves with the frame, so it can be one frame behind the system pointer. The spec 006 tool cursors have the same limit. A `// shortcut:` comment records it.

**Alternatives considered**: A custom system cursor image through `winit`. Rejected: `eframe` 0.37 does not expose custom cursor images, and a change of the platform layer is not necessary.

## Decision 5: Theme token changes and their tests

**Decision**: All colour changes live in `crates/ui-egui/src/theme.rs`. The `Tokens` struct gets these new fields: `danger`, `reference_fill`, `reference_edge`, `row_hover_fill`, `row_hover_edge` and `widget_radius`. `DARK` takes the values of [contracts/theme-tokens.md](contracts/theme-tokens.md). `apply` uses `t.widget_radius` in place of the literal `5`. The depth border keeps the `text_dim` token (now `#b8c0c4`).

**Reference fill value**: The spec gives `semantic.hover` (`#c7eeff` at alpha `0x14`) "or stronger if the contrast check fails". Over the panel `#0f1114`, alpha `0x14` gives about `#1d2226`. This is nearly the egui widget hover fill `panel_raised` `#1d2126` (distance 1). The check fails, so the plan uses the stronger brand ramp value `ramp.ice.900` `#0b3346`, opaque. The spec token table was updated to match (spec rule: fix the spec first).

**Tests** (in `theme.rs`, `#[cfg(test)] mod tests`):
- `canvas_geometry_looks_differ` (FR-017, SC-005): every pair of selection, constraint, projected, lost, candidate and construction has a Manhattan RGB distance above `90`. This replaces the one-colour test `candidate_differs_from_the_other_geometry_colours` with a pairwise test. The smallest pair with the new values is construction / constraint at `110`.
- `layer_highlights_differ` (FR-010, FR-021, SC-007): every pair of panel, `panel_raised`, `row_hover_fill`, `reference_fill` and `accent_soft` (the selection fill) has a distance above `40`. Smallest pair: `row_hover_fill` / `panel_raised` at `45`. The edges `reference_edge`, `row_hover_edge` and the preview bar colour `accent` are also pairwise above `90`.
- `text_contrast` (SC-006): `text` and `text_dim` on `panel` and on `card` have a WCAG contrast ratio of at least `4.5`. A small luminance helper lives in the test module.
- `brand_values` (SC-004): each token of the contract table has its value.

The Layers panel tests in `layers.rs` check that the highlighted box uses `reference_fill` or `row_hover_fill` (FR-006 to FR-011, FR-020 to FR-022).

## Decision 6: Brand font

**Decision**: A new function `theme::fonts()` loads Arial from the first readable system path (`/System/Library/Fonts/Supplemental/Arial.ttf`, `/Library/Fonts/Arial.ttf`, `C:\Windows\Fonts\arial.ttf`). It puts Arial first in the proportional family. `SketchApp::with_system` (the program start, not `new`) calls `ctx.set_fonts` one time. If no path is readable, egui keeps its default fonts (FR-016). Vitrine does the same.

**Rationale**: The font stays on the system. SketchCraft does not ship it, so no licence file changes for the font.

## Decision 7: Depth border and preview bar

**Decision**: In `layers.rs`, `left_border_width(depth)` returns `(depth + 1) * DEPTH_STEP` and `row_box` uses `T.text_dim` for the left border at every depth (FR-001, FR-002). `paint_preview_bar` uses `panel_left + (depth + 1) * DEPTH_STEP` (FR-004). `DEPTH_X_STEP` for the drop target choice stays `24`. The tests `box_containers_span_full_width_with_depth_borders_and_zero_chevrons` and `counts_follow_sketch_edits_and_a_new_layer_starts_closed` get the new widths. Spec 011 gets a note under FR-004 (FR-005).

## Decision 8: Highlights in the Layers panel

**Decision**: `Rows.underline` becomes `Rows.reference: Option<Id>`. `row_box` gets a `Highlight` value (`None` or `Reference`). Before the row content, `row_box` reserves a shape slot with `painter.add(Shape::Noop)`. After the layout, it knows the box rectangle. If the pointer is in the rectangle and no `layer_drag` is active, the box is `RowHover` (FR-020, FR-022). `RowHover` wins over `Reference` (FR-021). Then `row_box` sets the slot to the fill of the highlight and paints the thin edges in the edge colour. The depth border and the collapsed bottom border keep their widths and colours (FR-009).

**Rationale**: egui paints in call order. The fill must be under the row content. The shape slot is the standard egui pattern for this and needs no state from the previous frame.

**Alternatives considered**: A box rectangle from the previous frame in egui temp memory. Rejected: more state, and the highlight is one frame late after a scroll.

## Decision 9: Licence files

**Decision**:
- `ATTRIBUTION.md`: a row "Phosphor Icons 2.1.1, MIT, Copyright (c) 2023 Phosphor Icons (the LICENSE of the pinned package; Vitrine names 2020-2021 for its older font copy)" for `assets/icons/phosphor/*.svg`. A row "MartinMajewski.net design tokens v1.2.0 (Vitrine `assets/design-tokens.json`, www.martinmajewski.net/styles.css)" for `theme.rs`. The SolidCraft row that names the accent `(50,139,211)` changes: SketchCraft keeps only the constraint colour `(193,99,88)` from SolidCraft. The scene tree artwork row lists only `arc.svg`.
- `NOTICE`: one line for Phosphor Icons (MIT), one line for the brand colours of MartinMajewski.net. The scene tree artwork text names only `arc.svg`.
- `LICENSE-BRAND`: the covered files become `assets/icons/scene-tree/arc.svg`. The holder text stays. The coordinator asks the user before an agent adds a logo or a brand icon.
- `THIRD-PARTY-LICENSES.txt`: no change, because `Cargo.lock` does not change.
- All 20 file names exist in `@phosphor-icons/core` 2.1.1 (checked on 2026-12-17).

## Decision 10: Old SVGs

**Decision**: Delete `group.svg`, `layer.svg`, `geometry.svg`, `point.svg`, `line.svg`, `circle.svg` and `polygon.svg` from `assets/icons/scene-tree/`. Redraw `arc.svg` in a `256 × 256` view box with `stroke-width="16"`, round caps and round joins, `stroke="#fff"`. Its arc spans the same optical box as the Phosphor `circle` (radius `96` around `(128, 128)`).
