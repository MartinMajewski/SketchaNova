# Implementation Plan: SVG export

**Branch**: `016-svg-export` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-22.

## Summary

A new module in the L3 crate `io` writes the current page as SVG text. The user interface shows the export options in the properties panel while the SVG command is the active tool. A worker thread writes the file from a copy of the page. The SVG command and the Exporting workspace get Phosphor icons.

The research found one problem in the present code: the point lookup is too slow for large drawings. The plan corrects it first, because Story 3 needs it ([research R5](research.md)).

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024, minimum 1.95 |
| Dependencies | No new crate in the application. `resvg` (already in `Cargo.lock`) becomes a dev-dependency of `io`, to parse the exported files in the tests. |
| Storage | One SVG 1.1 file for each export. The project format, the clipboard and the preferences do not change. |
| Tests | Unit tests in `sketch`, `io` and `ui-egui`. Manual checks in Inkscape and Chrome. |
| Platforms | macOS, Windows and Linux |
| Performance | 1 000 elements in less than 0.5 s (SC-005). No stop of more than 0.1 s at 100 000 elements (SC-006). |
| Constraints | No panic paths. Colours only from `theme.rs`. Threads and file access only from L3 upward. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass | Pass. Circles and arcs stay exact. Positions have 6 decimals in mm. The exact arc bounds replace an approximation (R4). |
| II. Spec before code | Pass | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass | Pass. The SVG text is in L3, the panel and the thread are in L5. No layer is new. |
| IV. Never crash | Pass | Pass. Names and line widths from a file are hostile input (contract, "Hostile values"). A thread that fails gives an error window. |
| V. Tested logic, lean code | Pass | Pass. One new module in `io` and one in `ui-egui`. No exporter trait, because only one format exists. |
| VI. Clean-room | Pass | Pass. The code comes from the SVG standard. The two icons are MIT and get an update in `ATTRIBUTION.md`. |

## Project Structure

### Documentation

- [research.md](research.md): decisions R1 to R9 with measurements
- [data-model.md](data-model.md): options, job and states
- [contracts/svg-file.md](contracts/svg-file.md): the content of the file
- [contracts/export-panel.md](contracts/export-panel.md): the panel and the commands
- [quickstart.md](quickstart.md): the validation steps

### Source code

| File | Change |
|---|---|
| `crates/sketch/src/model.rs` | `Sketch::point` uses a binary search, with the linear search as the fallback |
| `crates/sketch/src/entity.rs` | `Entity::bounds` gives the exact bounds of an arc |
| `crates/io/src/svg.rs` (new) | `SvgOptions`, `Area`, `has_geometry`, `to_svg`, `export_svg` |
| `crates/io/src/lib.rs` | The atomic write of `save` becomes a function that `save` and `export_svg` use |
| `crates/io/Cargo.toml`, `Cargo.lock` | `resvg` as a dev-dependency |
| `crates/ui-egui/src/export.rs` (new) | The panel, the options of the session, the worker thread and its result |
| `crates/ui-egui/src/lib.rs` | The export state, the save window, the poll of the job and the error window |
| `crates/ui-egui/src/properties.rs` | Shows the export panel while SVG is the active tool; `Ask::Export` |
| `crates/ui-egui/src/catalogue.rs` | SVG: kind Tool, status Implemented |
| `crates/ui-egui/src/ribbon.rs` | The workspace button and the workspace list paint the Exporting icon |
| `crates/ui-egui/src/scene_tree_icons.rs` | Two roles: `Export` and `FileSvg` |
| `crates/ui-egui/src/canvas.rs` | The hint text for the active SVG command (today: "SVG: placeholder tool") |
| `assets/icons/phosphor/export.svg`, `file-svg.svg` (new) | Phosphor Icons 2.1.1, fill changed to white |
| `ATTRIBUTION.md`, `docs/architecture.md` | 28 icon files; the new modules |
| `specs/002-ribbon-structure/contracts/command-catalogue.md` | The SVG row, in the same commit as `catalogue.rs` (FR-033) |

`DISCLAIMER.md` already includes exported SVG files and laser cutters. It needs no change.

## Delivery sequence after approval

1. **Base**: Correct the point lookup and the arc bounds. Add a regression test for each.
2. **Story 1 (P1)**: SVG text with the default options, the panel with Export and Cancel, the save window, the worker thread, the result and the error window.
3. **Story 4 (P2)**: The two icons.
4. **Story 2 (P2)**: The seven options with their tooltips, the disabled state and the margin.
5. **Story 3 (P3)**: The progress bar after 0.5 seconds.
6. **Verification**: The workspace checks, the quickstart steps, screenshots at 1× and 2×.

Commit each story separately. Story 1 already uses the worker thread, thus Story 3 adds only the bar.

## Risks

| Risk | Action |
|---|---|
| The canvas can stay slow at 100 000 elements for a reason other than the point lookup | Measure SC-006 after step 1. If the canvas alone needs more than 0.1 s for a frame, report the value to the user. Do not change the canvas in this feature. |
| Laser software reads layers, dashes or hidden groups in its own way | The tooltips tell the user. The quickstart has an optional check with the laser software of the user. |

## Complexity Tracking

No exception to the constitution is necessary.
