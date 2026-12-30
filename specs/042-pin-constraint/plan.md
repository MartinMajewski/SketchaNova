# Implementation Plan: Pin constraint and derived dimensions

**Branch**: `042-pin-constraint` | **Date**: 2026-12-30 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-30. Codex Astra writes the code.

## Summary

The stored constraint type `Fixed` on a point gets an effect in the solver, with the function that already holds locked points. A dimension gets a mark `derived`. One function decides from the present constraints which dimensions act. It runs at the one place where the app records a step. The canvas can select a dimension, and the properties panel gets one information area.

## Technical Context

- **Language**: Rust, the present workspace. No new dependency.
- **Storage**: project file, format 5 → 6. Clipboard text, version 4 → 5.
- **Tests**: `cargo test --workspace`, release time test for SC-008, screenshots of the app.
- **Platform**: as now. The feature has no platform code.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. A pin holds the exact stored position. A derived value comes from the geometry. |
| II. Spec before code | Pass. The user approved the specification on 2026-12-30. |
| III. Layers | Pass. Solver, decision and layout are in `sketch`, page functions in `doc`, the format in `io`, all input in `ui-egui`. |
| IV. Never crash | Pass. Each command works on a copy and gives a `Result`. |
| V. Tested logic, lean code | Pass. The present solver, tools, marks, list and question stay in use. |
| VI. Clean-room | Pass. No external code. The only new asset is one Phosphor icon (MIT), and `ATTRIBUTION.md` gets the new count. |

## Decisions

### Solver and model (`crates/sketch`)

1. **Pin**: `ConstraintKind::Fixed` stays the name in the code and in the file, so no conversion is necessary. The app shows "Pin". `Classes::build` holds each point with an active pin, as it already holds locked and projected points. Coincident points are already one class there, so FR-003 needs no additional code.
2. **Effect**: a new method `Constraint::has_effect` replaces the direct calls of `ConstraintKind::has_effect` for stored constraints. It is false for `Fixed` on an element and for a derived dimension. `satisfied` uses it, so a derived dimension is never an active rule and never a cause of a refusal (FR-014).
3. **Add a pin**: `ConstraintCommand::Pin` accepts one or more points. The test for a new rule compares only with the constraints that are not dimensions. Thus dimensions cannot prevent a pin (FR-008).
4. **Fixed size**: `Geometry::is_fixed(kind, refs)` tells if the active constraints and projections fix a size. It uses the present rank check and `separates`, on a copy without locks. `add_dimension` calls it first. If the size is fixed, it adds the dimension with `derived` and moves nothing.
5. **One decision for all changes**: `Geometry::sort_dimensions` starts with the active constraints that are not dimensions. Then it adds the satisfied acting dimensions, from the oldest to the newest, and then the derived ones, from the oldest to the newest. A dimension acts if its size is not fixed at its turn. This one sequence gives FR-013, FR-019 and FR-020.
6. **Anchor (FR-011)**: `reach` first tries the present target, in which the first part stays. If this fails, it tries the same target with the two parts exchanged. Then the present sequence follows. If the second part is pinned, the first part thus moves along the connection.
7. **Projection source moves**: `follow` tests pins before all other constraints. If not, a different constraint could move the pinned point.
8. **Live value**: the layout measures a derived dimension from the geometry, so its value is correct during a drag. `sort_dimensions` also writes the measured value into the stored constraint.
9. **Causes (FR-029)**: `Geometry::fixing(id)` removes one constraint or projection after the other, and keeps the ones without which the size is free. It uses the present work limit. If it reaches the limit, the text names no constraints.
10. **Copies (FR-010)**: `Geometry::insert` ignores pins. Paste and Insert from Sketch use it. A move to a different sketch uses `transfer`, which keeps pins.

### Recording a step (`crates/doc`, `crates/ui-egui/src/lib.rs`)

11. **Place**: `Tab::record` calls `Project::sort_dimensions(before)` before it makes a step. `before` is the last copy in the history. The function examines only sketches whose constraints, connections or projections are different. Each deletion, Join, Separate and Undo thus needs no code of its own, and the change is in the same step.
12. **Notice**: the function gives the names of the dimensions that changed. The app shows one notice, for example "Distance (Line 1) is now a derived dimension."

### Interface (`crates/ui-egui`)

13. **Pin tool**: one more command in `constrain_tool.rs`. One click completes it.
14. **Dimension tool**: it calls `is_fixed` once when a choice is complete, not in each frame. If the size is fixed, the preview has parentheses, and the click adds the dimension without the field.
15. **Selected dimension**: `Tab` gets the sketch, the id and the elements whose dimensions stay visible (FR-024). It goes away when an element, a sketch or a group is selected, with the present method of the selected page.
16. **Click**: a press on the text already starts a drag. If the drag does not start before the release, the click selects the dimension.
17. **Delete**: the context menu and the Delete key open the present question of the constraint list.
18. **Dimension properties**: the panel uses the value field and the element buttons of `constraint_list.rs`. No second version of them.
19. **Information area**: one function `information` in `properties.rs` gets the list of texts and draws them directly below the title. [contracts/properties-panel.md](contracts/properties-panel.md) gives all texts. The present texts at five places move there.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/{solver,constraint,dimension,index,model}.rs` | Decisions 1 to 10 |
| `crates/doc/src/{lib,validate}.rs` | `Project::sort_dimensions`, page commands, check of the mark |
| `crates/io/src/{migrate,clipboard}.rs`, `crates/io/tests/fixtures` | Format 6, clipboard 5, `format-6-sample.json` |
| `crates/ui-egui/src/{constrain_tool,dimension_tool,draw_tool}.rs` | Pin tool, derived preview |
| `crates/ui-egui/src/{constraint_marks,dimension_marks,constraint_list}.rs` | Icon, parentheses, tooltip, disabled field |
| `crates/ui-egui/src/{canvas,properties,lib,scene_tree_icons}.rs` | Selection, context menu, panel, information area, step |
| `crates/ui-egui/src/{catalogue,glossary}.rs`, `docs/{glossary,architecture}.md`, `README.md` | Command, terms, model |
| `specs/002-ribbon-structure/contracts/command-catalogue.md`, specifications 033, 037, 039 and 041 | Status and references |
| `assets/icons/phosphor/info.svg`, `ATTRIBUTION.md` | New icon |

## Tests

| Test | Requirement |
|---|---|
| Pin on each type of point; drag, typed value and Join at a pinned point | FR-001, FR-002, FR-005 |
| Chain of coincident points with one pin; two pins at different positions | FR-003 |
| Each combination of pinned ends in both click sequences, for each dimension type | FR-011, FR-012, SC-003 |
| Second width of a rectangle; pin after a distance; point with two distances | FR-012, FR-013, FR-008 |
| Delete a pin, an element and a projection; Separate; two derived dimensions; Undo in one step | FR-019, FR-020 |
| Two locked elements: the refusal stays | Edge case |
| Projection source moves against a pin | Edge case |
| 10,000 random sketches with pins, dimensions and drags | SC-001 |
| 100 lines, 100 constraints, 10 pins, 10 derived dimensions, release build | SC-008 |
| Formats 1 to 5 and clipboard 1 to 4 open with equal geometry; round trip; Paste without pins | FR-010, FR-022, SC-004, SC-005 |
| Text with unit and parentheses, tooltip, no count in the layer tree | FR-015, FR-018 |
| Click, drag and double-click on the text; Delete with a lock; selection after Undo | FR-017, FR-023 to FR-026 |
| The information area is directly below the title for each type of item | FR-027 to FR-030 |

[quickstart.md](quickstart.md) contains the checks in the app.

## Risks

| Risk | Answer |
|---|---|
| Old projects can contain `Fixed` on a point. This point can no longer move. | The specification requires this. The geometry does not change when the project opens. No sample project uses it on a point. |
| The rank check for many dimensions makes a step slow. | It runs only after a structural change and only for changed sketches. Measure it in phase 1. |
| Near a tangent, the rank check can give a different result than the user expects. | `separates` already handles this case for refusals. The same rule applies. |
| Existing tests expect the refusal "adds no new rule" for dimensions. | The worker changes only tests that the specification changes, and lists each one. |
| Earlier app versions cannot open format 6. | As for each new format, the earlier app shows its message for a newer version. |

## Limits

- The app does not name the fixing constraints if the search reaches the work limit.
- The limit of 400 unknowns in one connected part stays.

## Work

There are three phases. Each phase ends with its tests, a commit and a local build for your test.

1. **Solver, model and file**: stories 1 to 5 without the interface.
2. **Pin and derived dimensions in the interface**: command, preview, text, tooltip, list and notice.
3. **Selection and information area**: story 6.

A worker of a different provider writes the code. I examine each phase. A model of a third family does the independent review.
