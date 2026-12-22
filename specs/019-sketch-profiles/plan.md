# Implementation Plan: Sketch profiles

**Branch**: `019-sketch-profiles` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-22, with the correction of SC-003.

## Summary

A profile becomes the sixth element type. It holds a list of element ids and an optional fill. It uses the identity, the name, the visibility, the lock and the drawing position that each element has already ([research R1](research.md)). The app calculates the loops from the common end points. Thus the file cannot contain a wrong sequence or a wrong closed state.

The canvas, the picking, the page bounds and the SVG export get one common function for the drawing sequence. One new library, `lyon_tessellation`, makes the triangles for the fill. The arc rule is one calculation that keeps the shape of the arc ([research R3](research.md)).

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024, minimum 1.95 |
| Dependencies | `lyon_tessellation` 1.0 in `ui-egui` only (MIT OR Apache-2.0). It adds 4 crates to `Cargo.lock`. |
| Storage | Project file format 2 with the first migration step. Clipboard version 2. One new application setting. |
| Tests | Unit tests in `sketch`, `doc`, `io` and `ui-egui`. Manual checks in Inkscape. |
| Platforms | macOS, Windows and Linux |
| Performance | 16 ms or less for each drag step with 1 000 elements in 100 filled profiles (SC-007). Measured: 100 ring fills take 3 ms. |
| Constraints | No panic paths. Colours only from `theme.rs`. No egui below L5. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass | Pass. Elements stay exact. Triangles are only for the display. The export writes exact arcs. |
| II. Spec before code | Pass | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass | Pass. Connections and profiles are in L1, page rules in L2, files in L3, fill and panels in L5. No layer is new. |
| IV. Never crash | Pass | Pass. A profile from a file is hostile input ([contract](contracts/project-file.md)). The fill library gives an error for a value that is not a number. |
| V. Tested logic, lean code | Pass | Pass. No new list in the sketch and no second drawing order. The loops are calculated. |
| VI. Clean-room | Pass | Pass. The idea of stored references to curves is also in SolidCraft (Apache-2.0) and in the public Figma documentation. No code is copied. `ATTRIBUTION.md` gets a row for the idea. |

## Project Structure

### Documentation

- [research.md](research.md): decisions R1 to R12 with measurements
- [data-model.md](data-model.md): types, operations and rules
- [contracts/project-file.md](contracts/project-file.md): format 2, migration and clipboard
- [contracts/commands.md](contracts/commands.md): commands, conditions, panels and settings
- [contracts/svg-profile.md](contracts/svg-profile.md): the profile in the SVG file
- [quickstart.md](quickstart.md): the validation steps

### Source code

| File | Change | Stage |
|---|---|---|
| `crates/sketch/src/connect.rs` (new) | `join`, `separate`, `move_points` with the arc rule | 1 |
| `crates/sketch/src/control.rs` | A drag uses `move_points`. The old rule for other arcs goes away. | 1 |
| `crates/sketch/src/model.rs` | `move_point` uses the arc rule. `add_line` accepts existing end points. | 1 |
| `crates/ui-egui/src/line_tool.rs`, `canvas.rs` | Snap to an end point with its mark | 1 |
| `crates/ui-egui/src/ribbon.rs`, `catalogue.rs`, `lib.rs` | Real actions with a disabled reason. Join and Separate. | 1 |
| `crates/sketch/src/profile.rs` (new) | Loops, state, rings, and the four profile operations | 2 |
| `crates/sketch/src/model.rs` | `Shape::Profile`, `Sketch::drawing`. `Style::fill` goes away. `delete_element`, `reorder_element`, `extract` and `insert` know profiles. | 2 |
| `crates/sketch/src/constraint.rs` | A constraint cannot refer to a profile | 2 |
| `crates/doc/src/lib.rs`, `projection.rs`, `validate.rs` | Pick, fill pick and extent use `drawing`. The page refuses the projection of a profile. File rule 7. | 2 |
| `crates/io/src/migrate.rs`, `clipboard.rs` | Step 1 → 2 for files and clipboard text | 2 |
| `crates/io/src/svg.rs` | The profile as one path or as a fill with elements | 2 |
| `crates/ui-egui/src/fill.rs` (new) | Rings → triangles for the canvas | 2 |
| `crates/ui-egui/src/canvas.rs`, `control.rs`, `layers.rs`, `properties.rs`, `project_tool.rs` | Fill, open ends, profile rows, profile settings, selection | 2 |
| `crates/doc/src/showcase.rs` | The structure sample contains all six types. The Mounting plate does not change. | 2 |
| `crates/ui-egui/src/settings.rs` (new), `menu_bar.rs`, `lib.rs` | The settings window and the automatic creation | 3 |
| `assets/icons/`, `ATTRIBUTION.md`, `LICENSE-BRAND`, `NOTICE`, `THIRD-PARTY-LICENSES.txt` | Four new drawings, one Phosphor icon and the new crates | 1, 2 |
| `docs/architecture.md`, contracts of specifications 002, 003, 004 and 016 | The changed rules, in the same commit as the code | 1 to 3 |

## Delivery sequence after approval

Each stage ends with the workspace checks, a screenshot and a commit for each story. The user can test after each stage. The merge comes after stage 3.

1. **Stage 1, Story 1**: the arc rule with the two changed tests of specification 012, Join, Separate, the snap of the Line tool, and the reason for a refused coordinate.
2. **Stage 2, preparation**: `drawing()`, `rows()` and `geometry()` replace the present loops. The SVG writer gets functions for a path. The behaviour does not change.
3. **Stage 2, Stories 2 and 5, one commit**: the profile type, the end of `Style.fill`, format 2, clipboard 2, the canvas fill, the properties, a simple profile row, and the SVG export. These parts must come together, because the fill changes its owner. After this commit, no function is lost.
4. **Stage 2, Create Profile and Dissolve Profile** (Stories 2 and 3).
5. **Stage 2, Story 6**: one shape in the SVG file, with shared and hidden edges.
6. **Stage 2, Stories 4 and 3**: the nested rows, the fill pick, Add, Remove, and the marks at open ends.
7. **Stage 3, Story 7**: the settings window and the automatic creation.
8. **Verification**: the quickstart, screenshots at 1× and 2×, and the timing of SC-007.

Before the icon commit, the user approves a contact sheet with the new icons and the text of `LICENSE-BRAND`.

## Risks

| Risk | Action |
|---|---|
| Two or more tests of specification 012 expect the old movement of the fillet. | Change them with the new rule. The user selected the rule on 2026-12-22. |
| A tangent corner loses its smooth transition after a drag. | Known limit until the solver exists. The specification names it. |
| The fill has no soft edge without a line above it. | Each profile has the lines of its elements. Compare the screenshots at 1×. |
| An older version of the app cannot open format 2. | The current rule applies: it refuses the file with a clear reason. The app asks before it saves an old file in the new format. |
| The branch stays open for three stages. | Merge `main` into the branch after each stage if `main` changed. |

## Complexity Tracking

No violation of the constitution.
