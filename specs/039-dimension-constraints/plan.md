# Implementation Plan: Dimension constraints

**Branch**: `039-dimension-constraints` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-28.

## Summary

The solver of specification 033 gets error values for Distance, Radius and Angle. One new table decides which dimension the clicked geometry gives, and all four commands use it. A dimension stores its position relative to its geometry. The canvas draws it, and a field on the canvas changes its value.

## Technical Context

- **Language**: Rust, the present workspace. No new dependency.
- **Storage**: project file, format 4 → 5. Clipboard text, version 3 → 4.
- **Tests**: `cargo test --workspace`, release time test for SC-002, screenshots of the app.
- **Platform**: as now. The feature has no platform code.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The stored value is exact. The canvas text is only a rounded view. |
| II. Spec before code | Pass. The user approved the specification on 2026-12-28. |
| III. Layers | Pass. Solver, table and layout are in `sketch`, lock rules in `doc`, the format in `io`, input and colours in `ui-egui`. |
| IV. Never crash | Pass. Each command works on a copy and gives a `Result`. |
| V. Tested logic, lean code | Pass. The present solver, tool, warning and list stay in use. |
| VI. Clean-room | Pass. The equations are standard geometry. No new code comes from SolidCraft. |

## Decisions

### Solver (`crates/sketch/src/solver.rs`)

1. **Error values**: Distance uses the length between two points minus the value. Point-to-line uses the signed distance. Radius uses the radius of the circle, or the distance from the centre to the start of the arc. Angle uses the signed turn between the two line directions, in radians.
2. **Side**: the sign of a point-to-line distance and of an angle comes from the geometry at the start of the calculation. The point and the line thus stay on their side. The check "satisfied" uses the value without the sign.
3. **Circle radius**: a circle with an active Radius constraint has a free radius with one equation. All other radii stay constant as now.
4. **Preferred movement (FR-003)**: the solver first tries the exact target position of the second part, with the first part held. This is the present method of Perpendicular, and its function gets an angle in place of the fixed 90 degrees. If the target is not possible, the present sequence of attempts follows.
5. **Large changes**: the direct solution of a large change can be a different solution, for example a folded parallelogram. Thus the solver goes to the new value of a large change in steps first.
   - An angle step is 5 degrees at most. Near a flat angle it is 1/16 of the distance to the flat angle, and 0.25 degrees at least.
   - A length step is a factor of 1.25 at most. A change has 64 steps at most.
   - The steps get half of the present work limit. If they fail, the solver uses the direct solution.
   - A small change uses the direct solution first. If it fails, the solver goes to the new value in 8 equal steps.
   - The limits come from experiments (see `verification.md`). They do not depend on time.
   - If no attempt is successful and a distance dimension applies, the solver starts again from exactly straight links with a small fixed movement.
6. **One test for the effect**: `ConstraintKind::has_effect` replaces the three equal lists of solved types in `constraint.rs`, `index.rs` and `solver.rs`. A value outside FR-005 has no effect.
7. **One function to enforce**: the part of `Geometry::constrain` that solves, finds the conflict and checks for a new rule becomes a private function. The present commands, a new dimension and a changed value use it.

### Model (`crates/sketch/src/dimension.rs`, new)

8. **One table**: `dimension_of(parts)` gives the type, the references and the present value for the clicked parts, or nothing. It contains the table of FR-004. Each command accepts only its own type.
9. **Sequence of the references**: Distance also accepts a line before a point. The sequence is the click sequence, so that "the second part moves" also applies to a later change.
10. **Two parallel lines**: the stored parts are the first line and the start point of the second line. If the value changes, the full second line moves.
11. **Position**: see [data-model.md](data-model.md). The position of an angle uses the two line directions as its axes. The signs of the two numbers select the angle or its supplement. The dimension thus stays in its angle when the geometry changes, and no additional flag is necessary.
12. **Layout**: `dimension_layout` gives the extension lines, the dimension line or arc, and the text position in millimetres. The canvas, the hit test and the tests use the same result.

### Interface (`crates/ui-egui`)

13. **Tool** in a new file `dimension_tool.rs`: `DrawKind` gets `Dimension` with its four commands. Access, Escape, prompts and the first choice from the selection stay common with the constraint tools. A click chooses geometry only if the table accepts it together with the first part. If not, the click sets the position.
14. **Field** in the same file: one text field on a small card at the dimension. New dimensions, the double-click and the refusal of a bad text use it. The app compares the text with the text at the start. An equal text keeps the exact value.
15. **After a refusal by the solver**, the field closes and the warning of specification 033 shows. A bad number keeps the field open.
16. **Drawing** in a new file `dimension_marks.rs`: lines, arrows and text with constant screen sizes, in `T.constraint` or `T.danger`. `constraint_marks.rs` gives it the dimensions that are visible or blink, and draws no symbol for them.
17. **Pointer priority**: control point, dimension text, element. A single click on the text changes nothing.
18. **Constraint list**: the row gets the present number field for lengths or angles.
19. **Properties**: a typed radius that a dimension controls is refused with the name of the dimension.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/solver.rs` | Error values, target positions, steps for large changes |
| `crates/sketch/src/dimension.rs` | New: table, add, change, move, layout |
| `crates/sketch/src/{constraint,index,model,lib}.rs` | `place`, `has_effect`, common function, refused radius |
| `crates/doc/src/{lib,validate}.rs` | The three commands with lock rules, check of the position |
| `crates/io/src/{migrate,clipboard,lib}.rs`, `crates/io/tests/fixtures` | Format 5, clipboard 4, `format-5-sample.json` |
| `crates/ui-egui/src/{dimension_tool,dimension_marks}.rs` | New: tool, field, drawing |
| `crates/ui-egui/src/{draw_tool,constrain_tool,constraint_marks,constraint_list,canvas,properties,lib}.rs` | Routing, list field, automatic label |
| `crates/ui-egui/src/{catalogue,glossary}.rs`, `docs/{glossary,architecture}.md`, `README.md` | Status, terms, solver, format |
| `specs/002-ribbon-structure/contracts/command-catalogue.md`, specifications 004, 033, 036, 037 | Status and references |

## Tests

| Test | Requirement |
|---|---|
| Each row of FR-004, with the first part held and the second part moved | FR-001 to FR-004 |
| Rectangle with a changed side, arc in a profile, chain of angles, large change from 5 to 175 degrees | FR-003, story 1 and 2 |
| 10,000 random sketches with dimensions, changes and drags | SC-001 |
| 100 lines, 100 constraints with 50 dimensions, release build | SC-002 |
| Contradiction, no new rule, both parts locked or projected, with the names in the warning | FR-012 |
| All samples, formats 1 to 4 and clipboard 1 to 3 open with equal geometry; round trip with positions | FR-021, SC-004, SC-005 |
| Values 0, negative, "abc", decimal comma, inches, unchanged text | FR-005, FR-008 |
| Tool by clicks and by selection, Escape at each level, one step, Undo | FR-006 to FR-011 |
| Layout for each type, the supplement, a dimension without a position | FR-013 to FR-016 |
| Double-click, drag, locked sketch, automatic label, SVG without dimensions | FR-017 to FR-020 |

[quickstart.md](quickstart.md) contains the checks in the app.

## Risks

| Risk | Answer |
|---|---|
| Stored dimensions of the sample projects now control the geometry. Tests that drag these samples can fail. | The worker lists each such test. It changes an expected value only if the specification requires the new result. |
| The solver finds a mirrored solution. | The sign of decision 2 and the check of the result refuse it. The random test includes this case. |
| More equations make the drag slower. | Measure SC-002 after phase 1, before the interface. |
| An earlier app cannot open a format 5 file. | The user approved this. The earlier app shows its present message for a newer version. |

## Limits

- The limit of 400 unknowns in one connected part stays.
- If no constraint keeps two parallel lines parallel, a later drag can turn the second line.

## Work

There are three phases. Each phase ends with its tests and a commit.

1. **Solver and model**: no visible change, except that stored dimensions have an effect.
2. **File format and page commands**.
3. **Interface**: Distance and Radius / Diameter first, then Angle, then Dimension.

Claude Sonnet 5.6 writes the code in this worktree, as the user decided on 2026-12-28. I examine each phase. Claude Opus 5.6 with medium effort does the review.
