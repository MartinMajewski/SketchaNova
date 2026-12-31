# Implementation Plan: Polygon tool and polygon constraint

**Branch**: `044-polygon-tool` | **Date**: 2026-12-31 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-31. Codex Astra writes the code.

## Summary

One new constraint type `Polygon` refers to the circle and to all sides. The solver turns the first corner around the centre to get each other corner. These equations are linear, thus a polygon stays regular and cannot change to a star. The size is the radius of the circle. The value lock holds this radius, as the solver already holds the radius of a locked circle. The tool uses the present tool modes, and the properties panel gets one new group.

## Technical Context

- **Language**: Rust, the present workspace. No new dependency.
- **Storage**: project file, format 6 → 7. Clipboard text, version 5 → 6. The older formats need no conversion.
- **Base**: `main` with specification 045 (Equal and Tangent).
- **Tests**: `cargo test --workspace`, long release tests for SC-002 to SC-005 and SC-008, screenshots of the app.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The diameter is the stored radius of the circle. A locked radius does not change. |
| II. Spec before code | Pass. The user approved the specification on 2026-12-31. |
| III. Layers | Pass. Constraint, solver and polygon changes are in `sketch`, page functions in `doc`, the format in `io`, all input in `ui-egui`. |
| IV. Never crash | Pass. The reader checks the constraint. Each command works on a copy and gives a `Result`. |
| V. Tested logic, lean code | Pass. The present solver, profile, tool modes, dimension marks and constraint list stay in use. |
| VI. Clean-room | Pass. Standard geometry. Three new original icons and two Phosphor icons (MIT). |

## Decisions

### Constraint and solver (`crates/sketch`)

1. **Data**: `ConstraintKind::Polygon { circle: Outer | Inner, locked: bool }`. The references are the circle and then the sides in their sequence. `place` gives the position of the polygon dimension. The diameter is not stored a second time.
2. **Check**: the first reference is a circle. Then follow 3 to 64 different lines. The end of each line is the start of the next line, and the last line closes the outline. The same function checks files, the clipboard and new constraints (FR-034).
3. **Equations**: for each corner after the first one, two linear equations: the corner is the first corner, turned by a constant angle around the centre. One more equation connects the first corner with the radius. For the inner circle, it has the factor cos(180° / n). The turn direction comes from the present geometry. `equation` gives one rule today, so it becomes a list of rules.
   A polygon has 4 free values: two for the centre, the size and the rotation (FR-014).
4. **Value lock**: `Classes::build` holds the radius of the circle if `locked` is on. The dimension rules of specification 042 then operate without more code, because they see a fixed radius.
5. **Drag of a corner**: the solver holds the centre. Without a lock, size and rotation follow the pointer. With a lock, only the rotation follows. The centre does not start to move if the corner cannot follow.
   A drag of the centre moves the full polygon, because this is the smallest movement.
6. **Change of a value**: one function for each field. Each one works on a copy and starts with the exact new positions.
   - **Diameter**: keeps the centre and the direction of the first corner. It works also with a lock, which stays on.
   - **Circle**: changes only the radius of the circle. All corners are held.
   - **Sides**: keeps the centre, the circle and the first corner. The first sides keep their identities. New sides get the style of the last side and go into the same profile. Constraints of removed parts go away, and the function gives their number.
7. **Replacement (FR-018, FR-019, FR-037)**: one function `release_polygon` removes the constraint and adds the normal constraints between the parts that stay. It moves nothing.

   | Circle | Constraints for n sides |
   |---|---|
   | Outer | n Coincident (corner and circle), n − 1 Equal |
   | Inner, odd n | n Tangent, n − 1 Equal |
   | Inner, even n | n Tangent, n − 2 Equal, 1 Angle |

   With an even number, one Equal less is correct: the last side is then already equal, and a constraint without an effect is not permitted. A locked diameter adds one acting Radius dimension.
   Deletion of the constraint, deletion of a part, Separate and a move of some parts all call this function before their present work.
8. **Full polygon**: the deletion, copy and move of the polygon row include the circle if all sides are included (FR-036).
9. **Refusal by the lock (FR-030)**: if the polygon constraint is a cause and the diameter is locked, the app tries the command one time without the lock. If this works, the text names the locked diameter.

### Tool (`crates/ui-egui`)

10. **Modes**: `To Corner` and `To Side`, in the present mode menu. The ribbon function that reads the mode knows only Arc today. It becomes general for all tools with modes.
11. **Number of sides**: a value in the ribbon preferences beside the modes, so the app keeps it after a restart. The up and down keys change it only if the pointer is on the canvas and no field has the focus.
12. **Drawing**: the two clicks use the present functions for the target, snap, connection, preview and cancellation. `Geometry::add_polygon` makes all parts as one change, as `add_rectangle` does.

### Properties panel and canvas (`crates/ui-egui`)

13. **Group Polygon**: one function shows Sides, Circle and Diameter. The panel of the profile, a side, the circle and the constraint all call it.
14. **Value lock**: one control in `controls.rs`: a small button with an open or closed key lock. The function for a value row gets an optional lock. Without it, the row has the present size.
15. **Polygon dimension**: `dimension_marks.rs` also draws the diameter for a polygon constraint, with the key lock if it is locked. The value field sets the diameter. A drag of the text changes `place`. A click on the key lock selects the polygon row and flashes the button in the panel for the time of the present lock reaction.
   Delete for this dimension is disabled, and the reason names the polygon constraint.
16. **Tooltip**: if the diameter is locked and the pointer is not on the reached position of the corner or the circumference, a tooltip at the pointer gives the value and the location of the lock.
17. **Symbol**: the constraint has its own icon in the list and on the canvas.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/polygon.rs` (new) | Check, creation, changes of values, replacement |
| `crates/sketch/src/{constraint,solver,control,index,model,connect,transfer,dimension}.rs` | Decisions 1 to 9 |
| `crates/doc/src/{lib,validate,delete}.rs` | Page functions, check |
| `crates/io/src/{migrate,clipboard}.rs`, `crates/io/tests/fixtures` | Format 7, clipboard 6, `format-7-sample.json` |
| `crates/ui-egui/src/{draw_tool,ribbon,catalogue,canvas,input}.rs` | Tool, modes, arrow keys, preview, tooltip |
| `crates/ui-egui/src/{properties,controls,dimension_marks,constraint_marks,constraint_list,lib}.rs` | Group, value lock, dimension, symbol |
| `crates/ui-egui/src/glossary.rs`, `docs/{glossary,architecture}.md`, `README.md` | Five terms, model |
| `specs/002-ribbon-structure/contracts/command-catalogue.md`, specifications 004, 012, 031 and 040 | Status and references |
| `assets/icons/commands/` (3 icons), `assets/icons/phosphor/` (2 icons), `ATTRIBUTION.md` | Icons |

## Tests

| Test | Requirement |
|---|---|
| 10,000 random polygons, both circles, both turn directions; save and open | SC-002, SC-007 |
| 1,000 drags of corners and centres, also with Horizontal, Pin, Tangent and dimensions | SC-003, FR-015 |
| 64 sides: time of a drag of a corner, the centre and the circumference | SC-004 |
| Locked diameter: each drag, command and typed value | SC-005, FR-028 |
| Each number of sides, both circles: delete the constraint, then drag. Each new constraint has an effect | SC-008, FR-037 |
| Sides up and down with constraints on removed and remaining parts; notice; Undo | FR-021, FR-022 |
| Circle, side and corner: delete, Separate, Join, copy, move of some parts and of all parts | FR-019, FR-036 |
| Incorrect files: missing side, 2 or 65 sides, wrong sequence, wrong type, open outline | FR-034 |
| Formats 1 to 6 and clipboard 1 to 5 open with equal geometry; an older polygon element stays | FR-033, FR-035 |
| Tool: both modes, arrow keys, limits, focus in a field, snap, connection, Escape, Undo, restart | Stories 1 and 6 |
| Panel for each of the four selections; value lock; flash; tooltip; fields without a lock keep their size | Stories 3 and 4 |

## Risks

| Risk | Answer |
|---|---|
| The replacement of a polygon with many sides makes up to 128 constraints. The list and the canvas symbols become long. | The user requested these constraints. The present symbol grid already hides symbols if it is full. |
| Other geometry holds some corners, and a change of Sides has no solution. | The app changes nothing and gives the reason. |
| Three connected polygons with 64 sides reach the limit of 400 unknowns. | The present message shows. |
| Earlier app versions cannot open format 7. | As for each new format, the earlier app shows its message for a newer version. |

## Work

There are three phases. Each phase ends with its tests, a commit and a check. You get a build after phase 2 and after phase 3.

1. **Model**: constraint, solver, changes of values, replacement, file and time measurement.
2. **Tool**: modes, arrow keys, preview, connections and the two mode icons.
3. **Panel and canvas**: group Polygon, value lock, polygon dimension, tooltip and documents.

A worker writes the code, and I examine each phase. A model of a different family does the independent review after phase 1 and after phase 3, because specification 045 showed that solver defects are easier to correct early.
