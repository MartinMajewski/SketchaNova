# Verification: Brand Theme and Layer Boxes

Date: 2026-12-17. Branch: `013-brand-theme-layer-boxes`. Commit: `521d9a1`.

## Gates (T028)

| Command | Result |
|---|---|
| `cargo fmt --all --check` | Pass, no change |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass, no warnings |
| `cargo test --workspace` | Pass, 240 tests, 0 failed |

| Crate | Tests |
|---|---|
| `sketchcraft-geom` | 3 |
| `sketchcraft-sketch` | 24 |
| `sketchcraft-doc` | 41 |
| `sketchcraft-io` | 15 |
| `sketchcraft-ui-egui` | 157 |
| `sketchcraft` | 0 |
| Total | 240 |

## Licence files (T029)

- `git diff main -- Cargo.lock` is empty. `Cargo.lock` did not change.
- `scripts/third-party-licenses.sh --check` gives `third-party licences OK`.

## Desktop checks (T030)

Build: `cargo build -p sketchcraft`, debug profile, macOS. The macOS pointer fill of this computer is green with a black outline.

Method: `orca computer` made the window captures and sent the panel clicks. A small pointer driver moved the system pointer. `screencapture -C` made the captures that show the pointer. A script read the pixel values and the border widths from the captures. The display profile changes dark colour values by a maximum of 3 steps for each channel.

| Check | Result | Observation |
|---|---|---|
| 1. Depth borders | Pass | On `Structure sample`, the left border was 8, 16 and 24 capture pixels at depth 0, 1 and 2. This is 4, 8 and 12 points. The border colour was `#b8c0c4`. On `Mounting plate`, the 3 root rows had 4 points and the geometry rows of `Outline` had 8 points. |
| 2. Canvas hover | Pass | With `Holes` active and the pointer on the right edge of `Outline` on the canvas, the `Outline` box had the fill `#0c3346` (token `#0b3346`) and the edge `#c7eeff`. No name had an underline. A label `Outline` showed beside the pointer. |
| 3. Row hover | Pass | With the pointer on the `Top edge` row, the box had the fill `#293037` (token `#2a3037`) and the edge `#5a646e`. The `Holes` row kept its selection look: fill `#0f506d` (token `#11506d`) and text `#3cb3e6` (token `#3db3e6`). The two highlights are clearly different. |
| 4. Row drag | Pass | During the drag of `Top edge` by its grab area, the hand was a closed hand with a green fill and a black outline. The system cursor was hidden. No row showed the row-hover highlight. The blue preview bar showed the target. `Esc` cancelled the drag: the order and the project tab did not change. See observation 1. |
| 5. Painted hands | Pass | The open hand (on a control point and on a grab area), the closed hand (during a control point drag) and the pointing hand (on a collapsed bottom border) had the green fill and the black outline. The system cursor was hidden below each hand. On empty canvas and on rows, the pointer was the system arrow. See observation 2. |
| 6. Brand theme | Pass for the token values. Not verified for the comparison with a Vitrine window. | Measured: menu bar and tab bar `#08090a` (token `#05070a`), cards `#0f1114`, canvas `#16181c` (token `#15181c`), sheet `#fafbfc` (light). The cards and the controls have round corners. Vitrine did not run for a comparison of the two windows. |
| 7. Icons | Pass | Show, hide, lock, unlock, add, close, card grip, row grip, group, layer, line row and arc row showed Phosphor line icons. No emoji and no missing-glyph box showed in the Layers panel or the tab bar. The Arc icon had the same line weight as the Circle icon in the ribbon and in the Layers panel. Circle rows and polygon rows were not looked at in the Layers panel. See observation 3. |

Screenshots:

- Check 1: [depth borders on `Structure sample`](evidence/check-1-depth-borders.png).
- Check 2: [ice blue `Outline` box with the pointer on the canvas](evidence/check-2-canvas-hover-reference.png).
- Check 3: [grey row-hover box and the `Holes` selection look](evidence/check-3-row-hover.png).
- Check 4: [closed hand and preview bar during a row drag](evidence/check-4-row-drag-closed-hand.png).
- Check 5: [open hand](evidence/check-5-hand-open.png), [closed hand](evidence/check-5-hand-closed.png) and [pointing hand](evidence/check-5-hand-pointing.png).
- Checks 6 and 7: [`Mounting plate` window with the theme and the icons](evidence/check-6-7-theme-and-icons.png).

Observations, not failures of a check:

1. The start of a row drag removes the selection fill of the `Holes` row. The name stays blue. Specification 011 clears the layer selection at a drag start.
2. The app paints the hands only when its window is the front window. With a different app in front, the system arrow showed on the same controls.
3. The ribbon command `Insert from Sketch` shows the colour emoji `📥`. Other ribbon commands (Trim, Extend, Offset, Fillet, Dimension, the constraints, Mirror, the patterns, Align, Project) show text symbols. These glyphs are not in the iconography scope table of the specification. But FR-025 and SC-008 tell that the cards show no emoji glyph, and the ribbon is a card. The user must decide if this is in scope.
4. The first build of this run was stale: `cargo test` and `cargo clippy` do not build `target/debug/sketchcraft`. The checks above used a new `cargo build -p sketchcraft`.

The sample files were not saved.

## Not done yet

- T031: the status of `spec.md` and the merge into `main`, after the user accepts the desktop evidence.

## Review findings

Fixed in the commit that follows `521d9a1`: M1 (licence lines), M2 (system reads moved to `SketchApp::with_system`), the absolute path of `defaults`, `CursorIcon::None` only with a hand texture, the misplaced doc comment and the stale `allow(dead_code)` attributes.

Known limits (not fixed):

- No timeout on the `defaults` call. If `cfprefsd` hangs, the start waits.
- Hand cursor tests cover only the open hand of the Layers grip. `PointingHand`, `Grabbing` and the tool cursor have no integration test.
- The lock badge test does not check the lock icon image.
- No test for: a readable font going first, `apply` setting the widget radius, the arc SVG rules, the border on each card colour.
- The row hover highlight is off in the gap between two boxes.
- The fallback pointer colours are `Color32` literals in `hand_cursor.rs`. FR-030 defines them.
