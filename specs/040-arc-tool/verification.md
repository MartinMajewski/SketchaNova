# Verification of the Arc tool

## Phase 1 — 2026-12-29

### Checks

I ran `cargo test --workspace --locked` on an archive of commit `135b61f` and on the two states after the handover.

| State | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Before T001 | 754 | 0 | 13 |
| After T004 | 763 | 0 | 14 |
| After T005 | 771 | 0 | 14 |

The sketch crate has 161 passes and 10 ignored tests after T005.
The UI crate has 463 passes and 4 ignored tests.
The other crates have 147 passes.
These checks also passed before the T004 and T005 commits.

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`

The first T004 build found a move of a mutable reference in the canvas test.
The test now borrows the tool for each frame.
A test of a projected centre now uses a projected circle.
After the baseline test, a doc test used a cached copy of the old sketch crate.
I cleared the build products of the workspace crates and repeated the checks.

### Random arcs (SC-002)

The normal test `random_arcs_in_both_modes_hit_their_points` passed with 250 accepted arcs per mode.
I also ran this command.

```sh
cargo test --release --locked -p sketchanova-sketch ten_thousand_random_arcs -- --ignored --nocapture
```

The test `ten_thousand_random_arcs_in_each_mode` passed.

| Mode | Accepted | Refused |
|---|---:|---:|
| Three Points | 10,000 | 693 |
| From Centre | 10,000 | 420 |

Both ends were on each arc within 0.001 mm.
In Three Points, the third point was also on the arc.
The refusals kept the geometry and the IDs.

### Requirements and tests

| Requirement | Test |
|---|---|
| FR-001 | `three_clicks_keep_both_ends_and_one_undo_removes_one_arc`, `pointer_turns_control_the_sweep_and_the_click_uses_the_preview` |
| FR-002 | `three_clicks_keep_both_ends_and_one_undo_removes_one_arc` |
| FR-003 | `pointer_turns_control_the_sweep_and_the_click_uses_the_preview` |
| FR-004 | `from_centre_arc_tracks_turn_direction_full_turn_and_circle_tolerance`, `pointer_turns_control_the_sweep_and_the_click_uses_the_preview` |
| FR-005 | `arc_preview_shows_radius_and_angle_and_clears_the_pointer_zone`, `pointer_turns_control_the_sweep_and_the_click_uses_the_preview` |
| FR-006 | `arc_through_finds_both_sides_and_refuses_points_on_the_line` |
| FR-007 | `a_mode_change_drops_both_points_and_a_refusal_keeps_the_ids`, `three_clicks_keep_both_ends_and_one_undo_removes_one_arc` |
| FR-008 | `three_clicks_keep_both_ends_and_one_undo_removes_one_arc` |
| FR-009 | `cancel_removes_all_kept_points_before_the_tool_stops`, `draw_tool_drops_stale_points_and_preserves_a_replacement_tool`, `refresh_updates_and_validates_both_kept_points_of_an_arc` |
| FR-010 | `three_points_arc_prompts_preview_refusals_and_shared_end_swap`, `from_centre_arc_tracks_turn_direction_full_turn_and_circle_tolerance` |
| FR-011 | `arc_snaps_to_centres_only_for_its_centre_and_hides_off_circle_end_marks`, `a_line_and_an_arc_can_close_a_profile_on_the_grid` |
| FR-012 | `snap_points_override_the_grid_and_only_permitted_connections_survive_save`, `only_the_centre_gets_a_constraint_on_projected_geometry` |
| FR-013 | `from_centre_arc_tracks_turn_direction_full_turn_and_circle_tolerance`, `arc_snaps_to_centres_only_for_its_centre_and_hides_off_circle_end_marks` |
| FR-014 | `two_arcs_close_a_slot_that_can_have_a_fill`, `a_line_and_an_arc_can_close_a_profile_on_the_grid`, `arc_placement_records_one_step_makes_automatic_profiles_and_asks_for_open_profiles` |
| FR-015 | `snap_points_override_the_grid_and_only_permitted_connections_survive_save`, `add_arc_connects_ends_binds_centre_and_refusals_keep_the_sketch` |

### Changes to existing tests

- `placeholder_starts_and_escape_stops` expects Polygon because Arc is now an implemented command.
- `cursor_follows_tool_changes_without_pointer_motion` expects the Arc cursor. Polygon has no tool cursor.
- `draw_tool_drops_stale_points_and_preserves_a_replacement_tool` also tests Arc. Polygon replaces Arc as the replacement tool.
- `the_canvas_previews_the_circle_and_the_panel_has_the_setting` also expects the connection setting for Arc.
- `line_and_rectangle_are_implemented_promoted_sketch_commands` also checks the implemented status of Circle and Arc.

### Plan and limits

Gemini completed T001 to T003 and wrote most of T004. Codex completed T004 and T005 after the handover.
The review found no necessary change to decisions 1 to 11.
The ribbon starts Three Points. The tests set From Centre directly until phase 2.
The app tests use egui input events. The file test writes and reads the project as JSON in memory.
I did not open the app in a window or take screenshots.
The visual checks and the ribbon mode controls remain for later phases.

## Phase 2 — 2026-12-29

### Correction before T006

Commit `f091231` applies the corrected rule in [specification 040](spec.md).
A centre on a projected point gets a Coincident constraint if connections are on.
The start and the end use only the positions.
The canvas test `arc_snaps_to_centres_only_for_its_centre_and_hides_off_circle_end_marks` now expects the projected point ID for the centre.
The app test `only_the_centre_gets_a_constraint_on_projected_geometry` replaces `projected_ends_give_only_their_positions_in_both_modes`.
It expects one constraint in From Centre and none in Three Points.

### Checks

I ran these checks before each commit. All three passed.

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`

| State | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Before the correction | 771 | 0 | 14 |
| Correction, T006 and T007 | 771 | 0 | 14 |
| T008 | 772 | 0 | 14 |
| T009 | 777 | 0 | 14 |
| T010 | 780 | 0 | 14 |
| T011 and T012 | 781 | 0 | 14 |
| T013 | 783 | 0 | 14 |

### Requirements and tests

| Requirement | Test |
|---|---|
| FR-016 | `the_keyboard_reaches_the_chevron_and_the_current_mode`, `hit_areas_are_large_and_separate` |
| FR-017 | `short_and_long_presses_and_a_departure_use_the_input_queue`, `a_locked_sketch_disables_both_parts_of_arc` |
| FR-018 | `arc_images_use_the_draw_colour_and_the_active_and_disabled_colours`, `arc_mode_survives_a_restart_and_defaults_to_three_points` |
| FR-019 | `the_current_mode_starts_a_new_arc_even_if_it_is_active`, `tab_and_enter_select_from_centre`, `the_mode_menu_owns_escape_and_the_outside_click` |
| FR-020 | `arc_mode_survives_a_restart_and_defaults_to_three_points` |
| FR-021 | `the_collapsed_draw_category_keeps_the_mode_menu`, `the_draw_row_selects_a_mode_and_search_and_the_badge_use_it`, `arc_images_use_the_draw_colour_and_the_active_and_disabled_colours` |
| FR-022 | `the_keyboard_reaches_the_chevron_and_the_current_mode`, `the_mode_menu_owns_escape_and_the_outside_click` |
| FR-023 | `the_properties_show_only_the_active_mode` |
| FR-024 | `line_and_rectangle_are_implemented_promoted_sketch_commands` |

The input queue tests use presses of 0.3, 0.6 and 1.1 seconds.
The colour test reads the painted mesh colours on the button, in the mode menu, in Draw and in search.
The settings test restores `RibbonPrefs` in a new ribbon state. It checks a missing name and an unknown name.

### Changes to existing tests

- `the_window_and_the_file_have_the_same_terms` expects 31 terms instead of 29 for Tool mode and Mode menu.
- `icon_files_rasterize_white` expects 49 command files instead of 47 for the two new icons.
- `hit_areas_are_large_and_separate` accepts a 24 × 60 control only if it contains the centred chevron. Decision 13 specifies this size.
- `draw_menu_and_search_use_the_mode_and_four_tree_textures` replaces `draw_menu_and_search_use_all_five_tree_textures`. Arc now uses the mode icon. The layer tree keeps its icon.

### Pictures

A temporary CPU rasterizer drew the egui meshes and textures offscreen at one pixel per point.
I inspected all twelve pictures. The first four pairs use Flange 01 with Profile active. The previews use an empty project.
The first preview checks showed that the label could cover the curve or the prompt.
The canvas now tests other positions and reserves space for the prompt.
The test `the_arc_label_clears_the_curve_and_the_badge` checks this correction.

| View | 1440 × 900 | 960 × 600 |
|---|---|---|
| Ribbon and chevron | [Wide](evidence/ribbon-1440x900.png) | [Small](evidence/ribbon-960x600.png) |
| Mode menu | [Wide](evidence/modes-1440x900.png) | [Small](evidence/modes-960x600.png) |
| From Centre button | [Wide](evidence/from-centre-1440x900.png) | [Small](evidence/from-centre-960x600.png) |
| Arc row and modes in Draw | [Wide](evidence/category-1440x900.png) | [Small](evidence/category-960x600.png) |
| Three Points preview | [Wide](evidence/three-points-preview-1440x900.png) | [Small](evidence/three-points-preview-960x600.png) |
| From Centre preview | [Wide](evidence/from-centre-preview-1440x900.png) | [Small](evidence/from-centre-preview-960x600.png) |

### Plan and limits

I used the alternative in the plan for decision 16. The modes appear below the Arc row in Draw.
The two controls share one popup because a second egui memory popup closes the first one.
The normal 960 × 600 layout shows the Draw icons. The collapsed category test limits the ribbon to 500 points in that viewport.
The pictures show no native window or GPU output. The temporary rasterizer is outside the tracked files.
I did not run the release build or the manual restart and window checks of phase 3.
