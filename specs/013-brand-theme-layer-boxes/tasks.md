# Tasks: Brand theme and Layers panel box refinements

**Input**: Design documents from `specs/013-brand-theme-layer-boxes/`

**Prerequisites**: [plan.md](plan.md) (approved 2026-12-17), [spec.md](spec.md) (approved 2026-12-17), [research.md](research.md), [data-model.md](data-model.md), [contracts/theme-tokens.md](contracts/theme-tokens.md), [contracts/icons-and-cursors.md](contracts/icons-and-cursors.md) and [quickstart.md](quickstart.md)

**Organization**: The tasks are in phases in the sequence of their dependencies. Each user story phase is testable alone. All file paths start at the repository root.

**Tests**: The constitution (principle V) requires a unit test for new logic. Each implementation task names the test that it adds or changes. Write the test first and make sure that it fails before the implementation.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: The task can run in parallel. It changes a different file and does not depend on an open task of its phase.
- **[Story]**: The user story tag (`[US1]` to `[US3]`). Only user story tasks have it.

---

## Phase 1: Setup

**Purpose**: Make sure that the branch and the baseline are correct. Add the Phosphor files.

- [x] T001 Confirm that the active branch is `013-brand-theme-layer-boxes`. Run `cargo test --workspace` and confirm the 213-test baseline of `specs/013-brand-theme-layer-boxes/plan.md`.
- [x] T002 Vendor the 20 Phosphor files of [contracts/icons-and-cursors.md](contracts/icons-and-cursors.md) from `@phosphor-icons/core` 2.1.1 into `assets/icons/phosphor/` (17 `regular`, 3 `fill`). In each file, change `fill="currentColor"` to `fill="#fff"` and add the comment `<!-- Phosphor Icons 2.1.1, MIT, fill changed to #fff -->`. Copy the package `LICENSE` to `assets/icons/phosphor/LICENSE` (research Decision 1). Test: none (assets); T017 checks the files.

---

## Phase 2: Foundational (new theme tokens)

**Purpose**: Add the token fields that US2 and US3 use. Existing token values do not change in this phase.

**CRITICAL**: Complete Phase 2 before a US2 or US3 task starts. US1 does not need it.

- [x] T003 Add the fields `danger`, `reference_fill`, `reference_edge`, `row_hover_fill`, `row_hover_edge` (`Color32`) and `widget_radius` (`u8`) to `Tokens` in `crates/ui-egui/src/theme.rs` per [data-model.md](data-model.md) `Tokens`. Give `DARK` the values of [contracts/theme-tokens.md](contracts/theme-tokens.md) for these six fields. Set `widget_radius` to `5` here; T012 changes it to `7`. Use `t.widget_radius` in `apply` in place of `CornerRadius::same(5)`. Test: `cargo test -p sketchcraft-ui-egui` passes unchanged (no look change).

---

## Phase 3: User Story 1 - See a depth border on root rows (Priority: P1)

**Goal**: Every row has a left border of `(d + 1) * 4` points in the depth colour (FR-001 to FR-005).

**Independent Test**: The spec US1 independent test. Root rows show `4` points, depth `1` shows `8` points.

- [x] T004 [US1] In `crates/ui-egui/src/layers.rs`, change `left_border_width` to `(depth + 1) as f32 * DEPTH_STEP` and use `T.text_dim` for the left border at every depth in `row_box` (research Decision 7). Change the expected widths in `box_containers_span_full_width_with_depth_borders_and_zero_chevrons` (depth `0` to `4` give `4` to `20`) and in `counts_follow_sketch_edits_and_a_new_layer_starts_closed`. Add the test `root_rows_have_a_depth_border`: a root layer and a root group have a `4`-point left border in `T.text_dim`. Add the test `deep_rows_keep_their_controls`: in a narrow panel, a row at depth `8` has a `36`-point border and its show, lock and grab controls stay in the box (spec edge case).
- [x] T005 [US1] In `paint_preview_bar` in `crates/ui-egui/src/layers.rs`, use `panel_left + (depth + 1) as f32 * DEPTH_STEP` (FR-004). Add the test `preview_bar_aligns_with_the_target_content_edge`: a drag to depth `0` and to depth `1` gives a bar left edge at `4` and `8` points from the panel edge. `group_drag_moves_subtrees_respects_depth_x_cycles_escape_and_guards` must still pass.
- [x] T006 [P] [US1] Add a note under FR-004, acceptance scenario 1.3 and SC-001 in `specs/011-reorder-layer-tree/spec.md`: "Amended by spec 013 FR-001: the root depth also has a depth border; the width is `(d + 1) * x`." (FR-005). Test: none (document).

**Checkpoint**: US1 is complete and testable alone.

---

## Phase 4: User Story 2 - Highlight the whole box of the row under the pointer (Priority: P1)

**Goal**: The reference highlight replaces every underline. The row-hover highlight shows on the row under the pointer (FR-006 to FR-012, FR-020 to FR-022).

**Independent Test**: The spec US2 independent test.

- [x] T007 [US2] Add the `Highlight` value (`None`, `Reference`) to `BoxSpec` in `crates/ui-egui/src/layers.rs` per [data-model.md](data-model.md) `Highlight`. In `row_box`, reserve a shape slot with `painter.add(Shape::Noop)` before the content, then set it to the fill and paint the thin top, right and bottom edges in the edge colour (research Decision 8, FR-009). Add the test `reference_highlight_fills_the_full_box`: the fill rectangle equals the box rectangle, and the left and bottom border widths do not change.
- [x] T008 [US2] Replace `Rows.underline` with `Rows.reference` in `crates/ui-egui/src/layers.rs`. Remove both `.underline()` calls. Give `Highlight::Reference` to the layer row, or to the outermost visible collapsed group that holds it (FR-006 to FR-008). Change `a_group_preserves_child_disclosure_and_inherited_controls` to check the highlight in place of the underline. Add these tests:
  - `canvas_hover_highlights_the_reference_layer_box`: `tab.hover_layer` set to a root layer gives `reference_fill` on its box and no underlined text in the frame.
  - `reference_highlight_moves_to_the_collapsed_group`: the same layer inside a collapsed group gives the highlight on the group box only.
  - `projection_source_gets_the_reference_highlight`: a selected projected element gives the highlight on its source layer.
  - `reference_highlight_is_on_one_box_only`: in each test above, exactly one box has `reference_fill` (FR-011). A hover layer that is hidden or on a different page gives no highlight (spec edge case).
- [x] T009 [US2] Add `Highlight::RowHover` in `crates/ui-egui/src/layers.rs`. In `row_box`, after the layout, the box gets `RowHover` if the pointer is in the box rectangle and `rows.dragging` is false. `RowHover` wins over `Reference` (FR-020 to FR-022). Add these tests:
  - `row_hover_highlights_group_layer_and_geometry_rows`: a hover on each row type gives `row_hover_fill` on that box only.
  - `row_hover_wins_over_reference`: a hover on the reference box gives `row_hover_fill`.
  - `no_row_hover_during_a_drag`: during a grab-area drag, no box has `row_hover_fill`.
- [x] T010 [US2] Add the test `selection_look_shows_inside_a_highlighted_box` in `crates/ui-egui/src/layers.rs`: the selected and active layer with each highlight still has the `accent_soft` label fill and the `accent` name tint (FR-010, scenario 5).

**Checkpoint**: US1 and US2 are complete and testable alone.

---

## Phase 5: User Story 3 - Use the MartinMajewski.net corporate design (Priority: P2)

**Goal**: Brand tokens, Arial, Phosphor icons and painted hand cursors (FR-013 to FR-019, FR-023 to FR-032).

**Independent Test**: The spec US3 independent test.

### Tokens and font

- [x] T012 [US3] Set all `DARK` values in `crates/ui-egui/src/theme.rs` per [contracts/theme-tokens.md](contracts/theme-tokens.md), with `widget_radius` `7`. Keep `sheet`, `sheet_shadow`, `grid_minor`, `grid_major` and `axis` (FR-024). Add the test `brand_values`: each row of the contract table has its value.
- [x] T011 [US2] Add the test `layer_highlights_differ` in `crates/ui-egui/src/theme.rs` with the fill and edge rules of [contracts/theme-tokens.md](contracts/theme-tokens.md) "Rules" (FR-010, FR-021, SC-007). The contract distances hold only with the brand values of T012, so this task comes after T012.
- [x] T013 [US3] Replace `candidate_differs_from_the_other_geometry_colours` with `canvas_geometry_looks_differ` in `crates/ui-egui/src/theme.rs`: each pair of selection, constraint, projected, lost, candidate and `sketchcraft_doc` construction colour has a distance above `90` (FR-017, SC-005). Add the test `text_contrast`: `text` and `text_dim` on `panel`, `card`, `panel_raised`, `accent_soft`, `reference_fill` and `row_hover_fill` have a WCAG ratio of at least `4.5` (SC-006).
- [x] T014 [US3] Add `theme::fonts(paths: &[&str]) -> FontDefinitions` in `crates/ui-egui/src/theme.rs` per research Decision 6. Call `ctx.set_fonts(theme::fonts(ARIAL_PATHS))` one time next to `theme::apply` in `crates/ui-egui/src/lib.rs`. Add the test `fonts_fall_back_without_arial`: a list of paths that do not exist gives the egui default proportional family (FR-016).

### Icons

- [x] T015 [P] [US3] Redraw `assets/icons/scene-tree/arc.svg` with view box `0 0 256 256`, `stroke="#fff"`, `stroke-width="16"`, round caps and joins, radius `96` around `(128, 128)` (FR-027, research Decision 10). Delete `group.svg`, `layer.svg`, `geometry.svg`, `point.svg`, `line.svg`, `circle.svg` and `polygon.svg` from `assets/icons/scene-tree/` in the same commit as T016.
- [x] T016 [US3] In `crates/ui-egui/src/scene_tree_icons.rs`, point each `Role` to its file of [contracts/icons-and-cursors.md](contracts/icons-and-cursors.md) and add the control roles `Show`, `Hide`, `Lock`, `Unlock`, `Add`, `Close` and `Grip` per [data-model.md](data-model.md) `Role` (FR-026, FR-028). Change `original_masks_have_ink_margins_and_distinct_shapes` and `only_draw_commands_use_their_exact_masters` to the new sources. `geometry_kinds_use_their_images_or_the_generic_image` and `textures_survive_tint_changes_and_follow_density` must still pass.
- [x] T017 [US3] Add the test `phosphor_files_rasterize_white` in `crates/ui-egui/src/scene_tree_icons.rs`: each of the 20 files in `assets/icons/phosphor/` and `arc.svg` rasterizes to a texture whose ink pixels are white, so the tint works (research Decision 1).
- [x] T018 [US3] In `crates/ui-egui/src/layers.rs`, change `toggle` to an icon button with the `Show`/`Hide` and `Lock`/`Unlock` roles. The tooltip is the accessible name. Paint the grab area with the `Grip` role in place of the dots. Use the `Add` role for the "Add layer" button. Change the test helper `control(row, glyph)` to find a control by its tooltip, and update all its callers. Add the test `layers_panel_shows_no_emoji_glyphs`: no text shape in the panel has `👁`, `🔒`, `–`, `·` or `⠿` (FR-025, SC-008).
- [x] T019 [P] [US3] In `crates/ui-egui/src/canvas.rs`, paint the lock badge of `CursorDisplay::paint_lock` with the `Lock` role texture in place of the `🔒` text (FR-032). Change `lock_symbol_shows_beside_the_pointer_over_non_editable_control_points` to find the lock image.
- [x] T020 [P] [US3] In `crates/ui-egui/src/cards.rs`, use the `Grip` role for the card drag handle in place of `⠿`. Add the test `card_handle_is_an_icon` in `crates/ui-egui/src/cards.rs`.
- [x] T021 [US3] In `crates/ui-egui/src/lib.rs`, use the `Add` and `Close` roles for the "New project" and close buttons of the project tab bar. Add the test `tab_bar_shows_icons_not_text_glyphs`: the tab bar has no `+` or `×` text shape and has two icon images.

### Hand cursors

- [x] T022 [US3] Create `crates/ui-egui/src/hand_cursor.rs` with `PointerColours` per [data-model.md](data-model.md) `PointerColours` and the parser `parse_defaults_colour(&str) -> Option<Color32>` per [contracts/icons-and-cursors.md](contracts/icons-and-cursors.md) "Pointer colours". Add `mod hand_cursor;` to `crates/ui-egui/src/lib.rs`. Add the test `parse_defaults_colour_cases`: the green output of research Decision 3, values without quotes, a missing key, a value out of range and empty output.
- [x] T023 [US3] Add `PointerColours::read()` in `crates/ui-egui/src/hand_cursor.rs`: on macOS, it runs `defaults read com.apple.universalaccess cursorFill` and `cursorOutline` through `std::process::Command`; else, and on each error, it uses the defaults (FR-030, FR-031). Put the program name in a parameter of an inner function `read_with(program)`. Add the test `pointer_colours_fall_back`: a program that does not exist gives black fill and white outline.
- [x] T024 [US3] Add `Hand` with `from_cursor`, the hot spots and `HAND_SIZE = 20.0` per [data-model.md](data-model.md) `Hand`, and `paint_hand(painter, pointer, hand, colours)` that paints the `fill` weight, then the `regular` weight (research Decisions 2 and 4), in `crates/ui-egui/src/hand_cursor.rs`. Add the `// shortcut:` comments for the Accessibility size and the one-frame lag. Add these tests:
  - `only_hand_cursors_are_painted`: `Grab`, `Grabbing` and `PointingHand` give a `Hand`; `Default`, `Text`, `None` and the resize cursors give `None` (FR-032).
  - `hand_hot_spots_put_the_tip_on_the_pointer`: for each hand, the painted rectangle minus the pointer equals the hot spot times `20 / 256`.
- [x] T025 [US3] In `crates/ui-egui/src/lib.rs`, store `PointerColours::read()` in `SketchApp` at start. At the end of `SketchApp::ui`, after the tool cursor paint, replace a `Grab`, `Grabbing` or `PointingHand` frame cursor with `CursorIcon::None` and call `paint_hand` on `LayerId::new(Order::Debug, "hand cursor")` if the pointer is in the window (FR-029). Add these tests:
  - `hand_cursor_replaces_the_system_hand`: a pointer on a layer grab area gives `CursorIcon::None` and two hand images in the frame output.
  - `default_cursor_stays_the_system_arrow`: a pointer on an empty part of the panel keeps `CursorIcon::Default`.
  - `hand_uses_the_pointer_colours`: with a green fill in `PointerColours`, the fill image tint is green.

### Licence files and documents

- [x] T026 [P] [US3] Update the licence files per research Decision 9 and FR-019:
  - `ATTRIBUTION.md`: a row for Phosphor Icons 2.1.1 (MIT) with `assets/icons/phosphor/`; a row for the MartinMajewski.net design tokens v1.2.0 with `crates/ui-egui/src/theme.rs`; the SolidCraft row keeps only the constraint colour; the scene tree artwork row lists only `arc.svg`.
  - `NOTICE`: a line for Phosphor Icons (MIT) and a line for the MartinMajewski.net brand colours; the artwork text names only `arc.svg`.
  - `LICENSE-BRAND`: the covered files are `assets/icons/scene-tree/arc.svg`.
  Test: none (documents). Do not add a logo or a brand icon. If one becomes necessary, stop and ask the coordinator.
- [x] T027 [P] [US3] Update `docs/architecture.md`: `theme.rs` (brand tokens, fonts), `hand_cursor.rs` (painted hand cursors in the system pointer colours), and the icon sources (Phosphor and `arc.svg`). Test: none (document).
- [x] T032 [US3] Replace the 6 colour emoji glyphs of the ribbon (Insert from Sketch, Measure, Ruler, Gear, Trim, Fix) with Phosphor `download-simple`, `ruler`, `pencil-ruler`, `gear`, `scissors`, `anchor` (user decision 2026-12-17). Vendor the 6 files as in T002. Add the roles in `scene_tree_icons.rs` and map them in `Role::for_command`. Add the test `ribbon_commands_have_no_colour_emoji`. No command changes its location, so `catalogue.rs` and the command catalogue contract stay as they are.

**Checkpoint**: All user stories are complete.

---

## Phase 6: Verification

**Purpose**: Gates, licence check, desktop evidence and merge.

- [x] T028 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. All must pass. Record the test count in `specs/013-brand-theme-layer-boxes/verification.md`.
- [x] T029 Confirm that `Cargo.lock` did not change (`git diff main -- Cargo.lock` is empty). If it changed, run `scripts/third-party-licenses.sh` and `scripts/third-party-licenses.sh --check`. Record the result in `specs/013-brand-theme-layer-boxes/verification.md`.
- [x] T030 Run `cargo run -p sketchcraft` and do the 7 desktop checks of [quickstart.md](quickstart.md). Save a screenshot of each check in `specs/013-brand-theme-layer-boxes/evidence/` and record the results in `specs/013-brand-theme-layer-boxes/verification.md`.
- [x] T031 After the user accepts the desktop evidence, set the **Status** of `specs/013-brand-theme-layer-boxes/spec.md` to "Implemented", commit, and merge `013-brand-theme-layer-boxes` into `main` with `git merge --no-ff`. Do not push unless the user asks.

---

## Dependencies & Execution Order

- Phase 1 → Phase 2 → Phase 4 and Phase 5. Phase 3 (US1) needs only Phase 1.
- US1 and US2 change `layers.rs`. Do them one after the other (T004 → T005 → T007 → T008 → T009 → T010).
- In US3: T012 → T013 → T014 (same file `theme.rs`, then `lib.rs`). T015 and T016 go in one commit. T016 → T017 → T018. T019, T020 can run in parallel after T016. T021 after T016. T022 → T023 → T024 → T025. T026 and T027 can run at any time in Phase 5.
- Phase 6 needs all earlier phases.

## Parallel Example

```text
After T016: T019 (canvas.rs), T020 (cards.rs), T026 (licence files) and T027 (architecture) in parallel.
```

## Implementation Strategy

1. Deliver US1 (Phase 3) and stop for a check: it is the smallest visible change.
2. Deliver US2 (Phase 4). The highlights use the new tokens from Phase 2 with the current palette.
3. Deliver US3 (Phase 5) in the three groups: tokens and font, icons, hand cursors.
4. Commit per task or per story with the subject `013-brand-theme-layer-boxes: …`.
