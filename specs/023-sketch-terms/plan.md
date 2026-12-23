# Implementation Plan: One name for a sketch, and a glossary in the Help menu

**Branch**: `023-sketch-terms` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-23. Stop after each step for the user test.

## Summary

In the code, `Layer` becomes `Sketch`. The present type `Sketch` contains only the points, elements, constraints and projections, so it becomes `Geometry`. The project file gets the same names and the format version 3. A migration step changes old files. The Help menu gets a window with the terms of `docs/glossary.md`.

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024 |
| Dependencies | No change. `Cargo.lock` stays the same. |
| Storage | Project file format 3. The clipboard text and the saved preferences do not change. |
| Tests | The present tests with new names. New tests for the migration, the texts and the glossary. |
| Constraints | No change of behaviour or geometry (FR-009). No panic paths. |

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The migration changes only names and no number. A test compares all values. |
| II. Spec before code | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass. No crate moves. |
| IV. Never crash | Pass. The migration works on the raw file value and gives an error for an unknown part. |
| V. Tested logic, lean code | Pass. No second set of names and no compatibility types. Only the migration knows the old names. |
| VI. Clean-room | Pass. The definitions are original text. |

## Design decisions

The [research](research.md) contains the reasons.

1. **Two types, two names**: `Sketch` has the id, the name, the states and its `geometry`. `Geometry` has the points, elements, constraints and projections.
2. **The word "layers" stays for the tree**: `Page.layers` is the layer tree. A node of the tree is a `TreeNode` with the variants `Sketch` and `Group`.
3. **Migration on raw values**: step 2 → 3 changes three names in the file: `Layer`, `sketch` and `source_layer`. The step 1 → 2 stays as it is.
4. **Clipboard**: its text stays the same. It contains the geometry of a sketch under the key `sketch`. Copy and paste thus operate between old and new versions.
5. **Texts**: a test reads the source text and refuses each text with "layer" that is not in a short list of permitted texts.
6. **Glossary**: a constant list in `glossary.rs`, as for the menus. A test compares it with the table in `docs/glossary.md`.
7. **Glossary window**: the same window type as Settings, with a scroll area and the symbols of the layer tree.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/*.rs` | `Sketch` → `Geometry`, `source_layer` → `source_sketch`, `LockedLayer` → `LockedSketch` |
| `crates/doc/src/*.rs` | `Layer` → `Sketch`, `LayerNode` → `TreeNode`, the names of the functions |
| `crates/io/src/migrate/sketches.rs` (new) | The migration step 2 → 3 |
| `crates/io/src/lib.rs`, `svg.rs`, `clipboard.rs` | New names. The output of the SVG export stays the same. |
| `crates/engine/src/*.rs` | New names, and the step name "Add Sketch" |
| `crates/ui-egui/src/*.rs` | New names and texts |
| `crates/ui-egui/src/glossary.rs` (new), `menu_bar.rs` | The glossary window and its menu entry |
| `assets/samples/*.sketchanova` (only the two files of the application) | Format 3 |
| `docs/glossary.md`, `docs/architecture.md`, `README.md`, `assets/samples/README.md`, contracts of 003 | The present state |

Documents: [research.md](research.md), [data-model.md](data-model.md), [contracts/project-file.md](contracts/project-file.md), [contracts/glossary.md](contracts/glossary.md) and [quickstart.md](quickstart.md).

## Delivery sequence after approval

| Step | Content | Reason for the position |
|---|---|---|
| 1 | Story 2: names in the code, format 3 and the migration | The texts and the glossary use the new names. It has the highest risk. |
| 2 | Story 1: texts of the application | It needs the new names |
| 3 | Story 3: glossary window | Independent and small |
| 4 | Independent review of the migration, verification and documents | Before the merge approval |

Each step gets one commit and one local build for the user test.

## Work distribution

I implement steps 1 to 3 myself, because the change of names touches the same files.
An error in the migration can damage old drawings. Thus an Orca worker of a different model family reviews it before the merge.

## Risks

| Risk | Action |
|---|---|
| The migration loses a part of an old file. | A test opens each old file, changes the names back, and compares all values with the original file. |
| A mechanical change of names also changes a behaviour. | All present tests must pass with only changed names. The SVG output of the samples must be identical. |
| A user opens a new file with an old version. | The old version refuses it. The question before the save over an old file stays. |
| A text keeps the old name. | The text test (design decision 5) and screenshots of all tools. |

## Complexity Tracking

No principle is violated.
