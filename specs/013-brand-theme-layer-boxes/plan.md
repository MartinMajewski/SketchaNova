# Implementation Plan: Brand theme and Layers panel box refinements

**Branch**: `013-brand-theme-layer-boxes` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md) (approved 2026-12-17) | **Plan Approval**: The user approved this plan on 2026-12-17.

**Input**: Feature specification from `specs/013-brand-theme-layer-boxes/spec.md`

## Summary

Give every Layers panel row a depth border of `(d + 1) * 4` points. Replace the name underline with a full-box reference highlight, and add a different row-hover highlight. Take the theme token values from the MartinMajewski.net design tokens v1.2.0: ice blue accent and selection, light paper sheet kept, brand radii and Arial. Replace the emoji and text glyphs and the SketchCraft SVGs that have an equivalent with Phosphor regular SVGs. Redraw the Arc SVG in the Phosphor style. Paint the hand cursors from Phosphor in the macOS pointer colours. All changes are in L5 (`sketchcraft-ui-egui`), in `assets/` and in the licence files. No new crate.

## Technical Context

**Language/Version**: Rust stable, edition 2024

**Primary Dependencies**: `egui` `0.37`, `eframe` `0.37`, `resvg` `0.50` (already in L5). Zero new crates. `Cargo.lock` does not change.

**Storage**: No change. The project file stays at format version 1.

**Testing**: `cargo test --workspace`. Unit tests in `theme.rs` and `hand_cursor.rs`. Headless frame tests in `layers.rs`, `canvas.rs` and `lib.rs` with the current fixtures.

**Target Platform**: Desktop (macOS, Windows, Linux). The pointer colour read is macOS only. Other platforms use the fallback.

**Project Type**: Layered Rust workspace, desktop 2D vector CAD application

**Performance Goals**: The pointer colour read runs one time at start (about 10 to 40 ms). Icon textures stay cached by display density (spec 008). The hand cursor adds two textured rectangles per frame.

**Constraints**: Zero `unwrap`, `expect`, `panic!` or `unsafe` outside tests. Colours only from `theme.rs` tokens. Nothing below L5 uses egui. All text in ASD-STE100.

**Scale/Scope**: L5 modules `theme.rs`, `layers.rs`, `scene_tree_icons.rs`, `canvas.rs`, `cards.rs`, `lib.rs` and a new `hand_cursor.rs`. 20 new Phosphor SVG files, 7 deleted SketchCraft SVG files, 1 redrawn SVG. Licence files `ATTRIBUTION.md`, `NOTICE`, `LICENSE-BRAND`. Spec 011 gets a note.

## Constitution Check

*GATE: Checked before Phase 0 research and checked again after Phase 1 design. Both checks pass.*

| Principle | Before research | After design |
|---|---|---|
| I. Precision Is the Product | **Pass**. No model value changes. | **Pass**. The feature changes only the look. Model values stay `f64` mm. |
| II. Spec Before Code | **Pass**. The user approved the spec on 2026-12-17 (`f73ec20`). | **Pass**. This plan waits for user approval. One spec table cell was updated before the plan (reference fill `#0b3346`, research Decision 5), as the spec permits ("or stronger"). |
| III. Layered Workspace | **Pass**. The work fits L5. | **Pass**. L0 to L3 and `apps/sketchcraft` do not change. The `defaults` call and the font read are in L5 with `std` only. |
| IV. Never Crash | **Pass**. | **Pass**. Each failure (no `defaults`, bad output, no Arial, bad SVG) has a fallback: default colours, default font, generic icon. No `unwrap`, `expect` or `unsafe`. |
| V. Tested Logic, Lean Code | **Pass**. | **Pass**. One new module (`hand_cursor.rs`). The parser, the hot spots and all token rules have unit tests. One interception point for the cursors in place of six call site changes. Two `// shortcut:` comments: the cursor size does not follow the Accessibility size; the painted cursor can be one frame behind. |
| VI. Clean-Room | **Pass**. Phosphor is MIT. The brand tokens are the user's own material. | **Pass**. Phosphor SVGs (MIT) get `ATTRIBUTION.md` and `NOTICE` entries and a `LICENSE` file beside them. The Arc SVG stays original under `LICENSE-BRAND`. No GPL code. No commercial CAD material. Arial is not shipped. `LICENSE-BRAND` lists only `arc.svg`. No logo or brand icon is added, so the user does not need to fill in new brand terms. |

**Baseline Verification (`f73ec20`)**:
- `cargo fmt --all --check`: Passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed.
- `cargo test --workspace`: Passed all **213** baseline tests (`3` in `sketchcraft-geom`, `24` in `sketchcraft-sketch`, `41` in `sketchcraft-doc`, `15` in `sketchcraft-io`, `130` in `sketchcraft-ui-egui`, `0` in `sketchcraft`).

## Project Structure

### Documentation (this feature)

```text
specs/013-brand-theme-layer-boxes/
├── spec.md                       # Approved specification
├── plan.md                       # This implementation plan
├── research.md                   # Phase 0 decisions (Decision 1 to Decision 10)
├── data-model.md                 # Phase 1 L5 view state (no project data change)
├── quickstart.md                 # Phase 1 test and desktop validation guide
├── checklists/
│   └── requirements.md           # Spec quality checklist (16 of 16 pass)
└── contracts/
    ├── theme-tokens.md           # Token values, brand sources and the tests that check them
    └── icons-and-cursors.md      # Icon file mapping, hand cursors, hot spots, pointer colours
```

### Source Code (repository root)

```text
assets/icons/
├── phosphor/                # new: 20 Phosphor 2.1.1 SVGs (fill #fff) and LICENSE (MIT)
└── scene-tree/
    └── arc.svg              # redrawn in the Phosphor style; the other 7 SVGs are deleted

crates/ui-egui/src/
├── theme.rs                 # new tokens, DARK values, widget_radius, fonts(), tests
├── hand_cursor.rs           # new: PointerColours, parser, macOS defaults read, Hand, paint, tests
├── scene_tree_icons.rs      # Phosphor sources for the roles, new control roles
├── layers.rs                # depth border, preview bar, Highlight, icon toggles, tests
├── canvas.rs                # lock badge with the Phosphor lock icon
├── cards.rs                 # card drag handle icon
└── lib.rs                   # fonts at start, PointerColours, cursor interception, tab bar icons

ATTRIBUTION.md, NOTICE, LICENSE-BRAND   # licence updates (research Decision 9)
specs/011-reorder-layer-tree/spec.md   # note under FR-004 (FR-005)
```

**Structure Decision**: Keep the current workspace layout and add no crates. The hand cursor code goes into a new L5 module, because it has its own parser, platform call and paint step. All other changes extend the current modules. See [research.md](research.md), [data-model.md](data-model.md), [contracts/theme-tokens.md](contracts/theme-tokens.md), [contracts/icons-and-cursors.md](contracts/icons-and-cursors.md) and [quickstart.md](quickstart.md).

## Requirement Coverage

| Requirement | Design element |
|---|---|
| FR-001 to FR-005 | `left_border_width`, left border colour, `paint_preview_bar`, spec 011 note (Decision 7) |
| FR-006 to FR-012, FR-020 to FR-022 | `Rows.reference`, `Highlight`, shape slot in `row_box`, new tokens (Decisions 5, 8) |
| FR-013 to FR-015, FR-023, FR-024 | `Tokens`, `DARK`, `widget_radius` ([contracts/theme-tokens.md](contracts/theme-tokens.md), Decision 5) |
| FR-016 | `theme::fonts()` (Decision 6) |
| FR-017 | `canvas_geometry_looks_differ` (Decision 5) |
| FR-018, FR-025 to FR-028 | Phosphor SVGs through `scene_tree_icons.rs`, redrawn Arc (Decisions 1, 10) |
| FR-029 to FR-032 | `hand_cursor.rs`, interception at the end of `SketchApp::ui` (Decisions 2, 3, 4) |
| FR-019 | `ATTRIBUTION.md`, `NOTICE`, `LICENSE-BRAND`, `assets/icons/phosphor/LICENSE` (Decision 9) |

## Delivery Sequence

1. **US1, depth border**: `left_border_width`, left border colour, preview bar edge. Update the border tests. Add the note to spec 011.
2. **US2, highlights**: new highlight tokens with the current palette values first, `Highlight` in `row_box`, `Rows.reference`, row hover, drag rule. Headless tests for each acceptance scenario.
3. **US3a, tokens and font**: `DARK` brand values, `widget_radius`, `fonts()`. Theme tests (`canvas_geometry_looks_differ`, `layer_highlights_differ`, `text_contrast`, `brand_values`).
4. **US3b, icons**: vendor the Phosphor SVGs, redraw `arc.svg`, delete the 7 old SVGs, switch the roles and the control glyphs. Update the tests that find controls by glyph. Update `ATTRIBUTION.md`, `NOTICE` and `LICENSE-BRAND`.
5. **US3c, hand cursors**: `hand_cursor.rs` with the parser and the paint step, the read in `SketchApp::new`, the interception in `SketchApp::ui`. Tests for the parser, the hot spots and the frame output.
6. **Verification**: workspace gates and the desktop walkthrough in [quickstart.md](quickstart.md), with screenshots in `evidence/`.

## Complexity Tracking

No constitution violations. The table is empty.
