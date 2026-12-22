# Implementation Plan: Modern interface

**Branch**: `017-modern-interface` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-22. Labels go away from the right, and the new drawings get the brand licence.

## Summary

The theme gets the new colours, sizes and one correction of the text position. One new module, `controls.rs`, contains the few controls that egui cannot style. Each command gets a drawn icon in its class colour. The Sketch tab gets the approved categories, and the View menu gets the interface size.

The research measured the text position and the ribbon width in a separate test program. It found that the ribbon does not have space for all labels at 1440 points ([research R4](research.md)). This is also true for the current ribbon.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024, minimum 1.95 |
| Dependencies | egui, eframe and epaint 0.37, resvg. No new crate. `Cargo.lock` does not change. |
| Storage | One new value in the application preferences: the interface size. The saved pins move one time. The project file does not change. |
| Tests | Unit tests in `ui-egui`. Screenshots of Flange 01 for SC-006. |
| Platforms | macOS, Windows and Linux |
| Performance | The number of icon textures increases from 23 to approximately 100. The application makes each texture at its first use. |
| Constraints | Colours only from `theme.rs`. No panic paths. Sizes in points. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass | Pass. No model value changes. SC-005 compares the export. |
| II. Spec before code | Pass | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass | Pass. All code changes are in L5. |
| IV. Never crash | Pass | Pass. A saved interface size or pin is hostile input. The application limits or ignores it. |
| V. Tested logic, lean code | Pass | Pass. One new module for controls that three or more panels use. egui styles all other controls. |
| VI. Clean-room | Pass | Pass. The new drawings are an icon set. The user selected the brand licence for them ([research R6](research.md)). |

## Project Structure

### Documentation

- [research.md](research.md): decisions R1 to R9 with measurements
- [data-model.md](data-model.md): tokens, icon data, preferences and the pin migration
- [contracts/controls.md](contracts/controls.md): the look, the size and the states of each control
- [contracts/icons.md](contracts/icons.md): the icon of each command
- [quickstart.md](quickstart.md): the validation steps

### Source code

All paths without a directory are in `crates/ui-egui/src/`.

| File | Change |
|---|---|
| `theme.rs` | New tokens, text sizes, spacing, control edges and the text offset |
| `controls.rs` (new) | Checkbox, main button, value group, drawn arrow, strong separator |
| `cards.rs` | Card edge, padding of 12 points, larger header icons |
| `lib.rs` | Heights and widths, tab bar, section heading, interface size |
| `ribbon.rs` | Button sizes, class colours, drawn arrows and pins, pin migration, label rule |
| `scene_tree_icons.rs` | Icon sizes 18, 24 and 32; the icon table; the cache key includes the size |
| `catalogue.rs` | Arrange, the six moves, the heading Position. The field `icon` contains no text character. |
| `menu_bar.rs` | Three commands in the View menu |
| `properties.rs`, `export.rs`, `page_strip.rs`, `layers.rs`, `search.rs`, `canvas.rs` | The new controls and sizes |
| `assets/icons/phosphor/` | The new Phosphor 2.1.1 files, with the fill changed to white |
| `assets/icons/commands/` (new) | The new drawings |
| `ATTRIBUTION.md`, `LICENSE-BRAND`, `NOTICE`, `docs/architecture.md` | The icons, their licence, the new module |
| `specs/002-ribbon-structure/contracts/command-catalogue.md` | In the same commit as `catalogue.rs` (FR-026) |
| `specs/002-ribbon-structure/spec.md`, `specs/014-*/spec.md`, `specs/003-main-menu/contracts/menu-bar.md` | A note at each requirement that this feature changes |

**Structure Decision**: The current structure stays. The file name `scene_tree_icons.rs` stays also, because a new name adds changes and no value.

## Delivery sequence after approval

1. **Base**: Add the new roles and class colours to the corporate token file, then to `theme.rs`. Correct the text position.
2. **Story 1 (P1)**: Control edges, separators, card edge, viewport background, checkbox, main button and value group.
3. **Story 2 (P1)**: Sizes, space and hit areas in all panels.
4. **Story 3 (P2)**: First the categories with the pin migration. Then the icons, the class colours and the drawn arrows.
5. **Story 4 (P3)**: The interface size.
6. **Verification**: The workspace checks, the quickstart steps and six screenshots for the user (SC-006).

Commit each story separately. The user can stop after each story and still has a complete application.

## Risks

| Risk | Action |
|---|---|
| The larger ribbon leaves less space for the canvas. | The ribbon becomes approximately 24 points higher. Check the canvas at 960 × 600. |
| 14 500 lines in `ui-egui` include many tests with fixed positions. | Change a test only if the specification changes its value. Name each changed test in the commit. |
| Some drawings can be unclear at 18 points. | Show one contact sheet of all icons to the user before the ribbon uses them. |
| The hit area of 28 points makes the layer list longer. | The row height is in the approved size table. The list scrolls. |

## Complexity Tracking

No principle is violated.
