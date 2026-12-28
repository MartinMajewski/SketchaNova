# Implementation Plan: Constraint list and numbered names

**Branch**: `037-constraint-list` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-28, without a separate independent review.

## Summary

`sketch` gives each new element a numbered name and tells which elements a constraint connects. The properties panel gets one list for single elements and composed profiles. The deletion uses the present dialog function at the position of the pointer. The project file format does not change.

## Constitution Check

All principles pass. `sketch` (L1) and `ui-egui` (L5) change. There is no new dependency, colour, icon or setting.

## Design decisions

### Names (`crates/sketch`)

1. **One function**: `Geometry::next_name(base)` looks for names of the form "base N" and gives the highest number plus one. `add_line`, `add_circle`, `add_rectangle` and `insert_profiles` use it. More than one new profile in one change gets consecutive numbers with one search.
2. **Number format**: only decimal digits without a leading zero count. "Hole 06" is thus a different name and does not count for "Hole". A number that is too large does not count.
3. **Paste**: `paste_into` in `ui-egui` gives copies new names after `Geometry::insert`. If the name of a copy already exists, its base is the name without " N". Two copies in one paste also get different names. `insert` itself does not change names, because moves and Insert from Sketch use it or an equal function.
4. **`add_element` keeps the given name**, because files, samples and tests use it.
5. **Speed**: one search for each new element is linear, as the present searches are. The present time tests must stay in their limits.

### Constraint list (`crates/ui-egui/src/constraint_list.rs`, new)

6. **Related elements**: `Geometry::elements_of_constraint(c)` gives the elements of the references and all elements that use a referenced point, in drawing order and without repetition. The list, the dialog and the lock rule use this one function.
7. **Items**: `Geometry::constraints_of` for one element, and the union for the members of a composed profile, in the sequence of the constraints in the sketch.
8. **Layout**: the symbol at the left, the buttons in a wrapped area in the middle, and the X at the right edge. The buttons use the present small button style and `theme` text space. A long name is cut with the present truncation.
9. **Symbol**: `constraint_marks.rs` gives its paint code for one symbol (icon part, colour) to the canvas and to the list. The tooltip text also comes from there.
10. **Select**: a new `Ask::Select(ElementRef)`. The app uses the present functions for a selection and for the rows of an element, as a click on the canvas does (specification 028, FR-005).
11. **Highlight**: the present `Tab.constraint_hover` for the canvas. The layer tree reads it too and uses its present look for the element under the pointer. The pointer over a button gives one element. The pointer over the rest of an item gives all its related elements.
12. **Dialog**: a new `Modal::DeleteConstraint` with the tab, the page, the sketch, the constraint and the pointer position. `show_modal` puts this dialog with its corner at the pointer and moves it into the window. All other dialogs stay in the centre. The dialog closes if the constraint does not exist any more. Cancel, Escape and a click outside use the present path.
13. **Text**: "Delete Perpendicular? These elements lose the constraint: Line 1, Line 2." For one element: "Delete Horizontal? This element loses the constraint: Line 1." More than ten names end with the number of the others.

### Samples

14. **Flange 01**: the six names change in the sample file, in its description and in the glossary example (both glossary files, if they contain it). The old test fixture `Flange 01.sketchcraft` stays, because it is an old file. A new test checks that each name appears one time in each sketch of all sample projects and that no number has a leading zero.

## Parallel work

Specification 036 changes `canvas.rs`, `constraint_marks.rs`, `layers.rs` and the glossary at the same time. Keep the changes in these files small. The feature that merges second takes `main` first and repeats all checks.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/{model,profile}.rs` | `next_name`, `elements_of_constraint` |
| `crates/ui-egui/src/constraint_list.rs` | New: list |
| `crates/ui-egui/src/{properties,constraint_marks,layers,lib}.rs` | Call of the list, common symbol, highlight, dialog, selection, paste |
| `crates/ui-egui/src/glossary.rs`, `docs/glossary.md`, `docs/architecture.md` | Term, module, example |
| `assets/samples/Flange 01.sketchanova`, `assets/samples/README.md` | Names |
| Specifications 029, 030, 031, 033 and 035 | References |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Items for a line, a circle, a common point, two parts of one element and a rectangle | FR-001 to FR-003 |
| Click and highlight for a button, also for hidden, locked and projected elements | FR-004 |
| Tooltip and state texts | FR-005 |
| Dialog: position at each window edge, Delete, Cancel, Escape, click outside, Undo while it is open | FR-006, FR-007 |
| Disabled X, focus with the keyboard | FR-008, FR-009 |
| Long names and ten related elements: the X stays visible | Edge cases |
| Names for each tool, after a deletion, Undo, paste and paste of two copies | FR-010 to FR-012 |
| Old fixtures keep their names, and all samples obey the rule | FR-013, FR-014 |
| 1,000 random commands | SC-003 |

## Work

One phase with one worker, Codex Astra 6.3 with low effort. I examine the result. I propose no separate independent review, because the feature does not change the geometry.
