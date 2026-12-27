# Implementation Plan: Natural and composed profiles

**Branch**: `031-profile-kinds` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27. The review of 2026-12-28 added two rules to the special cases.

## Summary

The fill moves from the profile shape to the element. Circles and polygons then own their fill, and the canvas, the picking, the export and the properties panel use one rule for all fills. The project file gets format 4, and the clipboard text gets version 3.

## Constitution Check

All principles pass. `sketch` (L1), `doc` (L2), `io`, `engine` and `ui-egui` (L5) change. There is no new dependency, no new colour and no new icon.

## Design decisions

1. **One place for the fill**: `Element` gets `fill: Option<Rgba>`. `Shape::Profile` keeps only its elements. The fill is not a part of `Shape`, because a projection copies the shape of its source and must not copy the fill.
2. **Type of an element**: the app calculates it and does not store it. `Element::is_composed()` replaces `is_profile()`. The new `Element::is_natural()` is true for a circle or a polygon that is not construction geometry and not projected. Later shapes add their case to one function, `Shape::is_closed()`.
3. **Visible fill**: one function, `Geometry::rings(element)`, gives the closed outlines of each type. It gives no outline for an open profile and for a natural shape that is construction geometry. The canvas, the click in a fill, the page bounds and the export use it.
4. **Rule for the elements of a composed profile**: `check_members` refuses one natural shape as the only element. This check already protects Create Profile, Add to Profile, the validation of a file and the paste.
5. **Last natural profile**: one function applies FR-010 after Remove from Profile and after a deletion. The remaining shape takes the position of the composed profile in the drawing order. It stays hidden if the composed profile was hidden. If the remaining shape is locked and must get the fill, the app refuses the command and gives the reason.
6. **Construction**: the switch does not change the stored fill. The panel shows the text "Construction geometry shows no fill" and disables the fill control.
7. **Layer tree**: the symbol comes from the shape, as before. The colour comes from the new type. Only the composed profile has a count, guide lines and rows below it. Projected rows do not change.
8. **Export**: a composed profile and its lines are one shape only if no element has its own fill. If one has a fill, the file gets the fill of the composed profile first. Then it gets each element with its own line and fill.
9. **Step names**: the special rule for "Change Style" goes away, because a fill no longer adds an element.

## File conversion, format 3 to 4

The step works on the raw values, as the earlier steps do. The clipboard uses the same function.

1. Move the fill of each profile to its element record.
2. Find each profile with one circle or one polygon as its only element.
3. Give the shape the name and the fill of this profile, and remove the profile.
4. Lock the shape if the profile or the shape was locked.
5. Give the shape the visible state of the profile. If only the line was hidden, make the line colour fully transparent.
6. Put the shape at the position of the profile in the drawing order.

Special cases:

- **The shape is also in a different profile**: it keeps its position, its name and its visible state there. If the removed profile was hidden, its fill goes away, because it would become visible.
- **The shape is in a hidden profile, but the removed profile was visible**: the removed profile becomes a shape of its own at the same position. The shape in the hidden profile does not change.
- **Two such profiles for one shape**: the front one with a visible fill applies. If none has a visible fill, the front visible one applies, and then the front one.
- **Construction geometry**: a hidden helper circle stays hidden and keeps its line colour.
- **Constraints and projections**: they cannot refer to a profile, so no reference changes.

## Limits

- The canvas draws the own fill of a hole together with the composed profile. In an old file, a different element could be between these two in the drawing order. In this case, the sequence changes.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/model.rs`, `profile.rs`, `constraint.rs`, `connect.rs`, `control.rs`, `index.rs` | Fill of the element, types, rings, rule for the last natural profile |
| `crates/doc/src/lib.rs`, `delete.rs`, `validate.rs`, `projection.rs`, `showcase.rs` | Picking, bounds, validation, sample |
| `crates/engine/src/name.rs` | Step names |
| `crates/io/src/migrate/natural.rs` (new), `migrate.rs`, `clipboard.rs`, `svg.rs` | Conversion and export |
| `crates/io/tests/fixtures/` | A file of format 3 with filled shapes, and the new sample |
| `crates/ui-egui/src/canvas.rs`, `layers.rs`, `properties.rs`, `lib.rs`, `project_tool.rs`, `glossary.rs` | Drawing, tree colours, fill control, command rules, terms |
| `docs/glossary.md`, `docs/architecture.md`, specifications 004, 014, 019 and 023 | Terms and references |
| `assets/samples/Flange 01.sketchanova` | No change. The app converts it when it opens |

Research, a data model, contracts and a quickstart are not necessary. This plan contains the file rules, and the contract of specification 004 gets a reference.

## Tests

| Test | Requirement |
|---|---|
| A fill of a circle and a polygon adds no element; Undo, copy and paste keep it | FR-003, story 1 |
| The type and the symbol colour for each shape, also with Construction and a projection | FR-001, FR-002, FR-005, FR-012 |
| A ring from two circles, two polygons, and lines with a polygon has one hole | FR-006, FR-007, SC-003 |
| A hole with its own fill on the canvas, in a click and in the export | FR-009, FR-015, FR-017 |
| Remove and delete of one shape of a ring, also with a locked or hidden shape | FR-010 |
| Create Profile for one circle is refused with the reason | FR-011 |
| Conversion: each step and each special case, project file and clipboard | FR-016, story 4 |
| The SVG export of the old and the converted test file is equal | SC-002 |

After the implementation, an independent review by a different model examines the conversion first, because it changes the files of the user. The merge needs the user test and the approval of the user.
