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
