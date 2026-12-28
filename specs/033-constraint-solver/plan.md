# Implementation Plan: Constraint solver for four constraints

**Branch**: `033-constraint-solver` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md) | **Research**: [research.md](research.md)

**Status**: Approved. The user approved this plan on 2026-12-28.

## Summary

`crates/sketch` gets a solver. It first makes equal coordinates one unknown, and then solves the remaining rules with the iteration of SolidCraft. `move_in` and `drag_control` call it for geometry with constraints. All other geometry uses the present code. The three commands use one new tool in `ui-egui`. The project file does not change.

## Constitution Check

All principles pass.

- **I**: Constraints now control the geometry. A result is correct, or the project does not change.
- **III**: The solver is in `sketch` (L1) and uses only `geom`. There is no new crate and no new dependency.
- **IV**: The work of each solution has a fixed limit. An error leaves the document unchanged.
- **V**: The code from SolidCraft loses all parts that we do not use.
- **VI**: SolidCraft has an MIT or Apache-2.0 license. `ATTRIBUTION.md` gets a row for each source file.

## Design decisions

### Solver (`crates/sketch/src/solver.rs`, `linalg.rs`)

1. **Equal coordinates are one unknown.** Coincident between two points connects x and y. Horizontal connects y, and Vertical connects x. A union-find makes classes of coordinates. These rules thus have no rounding error, and a rectangle needs no iteration.
2. **Other rules are error values**, from `residuals` of SolidCraft: Perpendicular (cosine), point on a line (distance), point on a circle or an arc (distance to the centre minus the radius).
3. **Unknowns** are the coordinate classes and the radii of circles in the connected part. A class with a locked or projected point is a constant. Two different constants in one class are a conflict.
4. **Arcs**: normally, the centre follows from the ends and the sweep angle (`arc_centre`). These are two linear rules. If this gives no solution, only the equal distance of both ends to the centre applies (FR-009). A sweep angle must not go through 0 or 360 degrees.
5. **Active constraints** are the constraints of FR-001 that are satisfied before the change. The solver finds them again for each change. The app stores no state, so Undo and old files need no special code.
6. **Iteration**: `lm_compute` of SolidCraft with the dense equations, without budgets, cancellation, profiling, sparse and carried parts. It uses distance as the damping, so the movement is small. A point on a curve moves more easily than the curve.
7. **Write back**: a class with a movement of less than 1e-9 mm keeps its exact old value. Geometry that does not take part thus stays bit-equal.
8. **Two entry points**:
   - `settle` for exact changes (typed values, Join, a new constraint, projections). The given values are constants. It tries these steps and uses the first solution: sweep angles and radii stay, then sweep angles can change, then radii can change.
   - `drag` for the pointer. It uses the method of `cursor.rs`: it moves only in directions that the constraints permit. The target is a list of unknowns with values, so it also operates for a radius. In a drag, all other radii and sweep angles stay. The exception is the arc whose free end the user drags (decision 11).
9. **Checks after each solution**: the errors are in the limits of FR-003, each line has a length, each radius is more than zero, and `check_geometry` accepts each changed element.

### Use in the model

10. **`move_in`** (`connect.rs`) stays the one place for exact moves. If the moved part has an active constraint, it calls `settle`. If not, the present code runs without a change (FR-009). `Net` keeps the constraints of each point, so Join stays fast.
11. **`drag_control`** (`control.rs`) calls `drag` in the same case. If the user drags the free end of an arc, its centre and its other end stay on their present rules (specification 012, FR-019), and its sweep angle changes.
12. **`set_shape`** calls `settle` with the new radius as a constant if a point is on the circle.
13. **`can_drag`**: a control point with active constraints is editable if one of its coordinates is not a constant. `Index` calculates the classes one time.
14. **Projections** (`follow_projected`): the solver tries all constraints of the connected part together, also those that are not satisfied. If this fails, it adds them one after the other, first the satisfied ones, and leaves out each one that gives no solution.
15. **New constraint** (`Geometry::constrain`): it works on a copy. First, it holds the geometry that must stay (FR-015). If no solution exists, it solves without this limit.
16. **A constraint without a new rule**: the solver compares the degrees of freedom (unknowns minus rank) with and without the constraint at the solution. If they are equal, the app refuses it.
17. **Names in a refusal**: the solver removes one constraint after the other. A constraint is a part of the conflict if the refusal stays without the others. This method needs no code from `redundancy.rs`. It runs only for a refusal.

### Interface

18. **One tool** in a new file `crates/ui-egui/src/constrain_tool.rs` for the three commands: the first choice, the pick rule and the prompt for each state. It uses `DrawTarget`, `Access` and the Escape rule of the draw tools.
19. **Picks**: a point within 6 screen points has priority over a curve. A click on geometry that the command does not accept changes nothing.
20. **Selection first**: if the selection is applicable, the command runs as Join does and does not start a tool. Horizontal / Vertical accepts one or more lines. Perpendicular accepts two lines. Coincident accepts two Point elements, or one Point element and a line, a circle or an arc. For other points, the user clicks them with the tool.
21. **Symbols** in a new file `crates/ui-egui/src/constraint_marks.rs`: the present command icons in a small box at the middle of a line, beside a point or on a circle. More symbols at one place form a row. They have an offset from control points. Nothing in the canvas is clickable, only a tooltip shows.
22. **Colours**: `T.constraint` for a satisfied constraint and `T.danger` for one that is not satisfied. There is no new colour and no new icon.
23. **Properties**: each row gets the state and an X button. The pointer over a row highlights the other parts on the canvas, with the present hover look.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/linalg.rs` | New: `Mat`, linear equations, rank (from SolidCraft) |
| `crates/sketch/src/solver.rs` | New: classes, error values, iteration, `settle`, `drag`, degrees of freedom |
| `crates/sketch/src/{connect,control,index,model,constraint}.rs` | Calls of the solver, `constrain`, state of a constraint |
| `crates/doc/src/{lib,projection}.rs` | Commands on a page with lock rules, projections |
| `crates/ui-egui/src/{constrain_tool,constraint_marks}.rs` | New: tool and symbols |
| `crates/ui-egui/src/{lib,canvas,properties,ribbon,catalogue,glossary}.rs` | Routing, highlight, list, availability, terms |
| `docs/{glossary,architecture}.md`, `ATTRIBUTION.md`, `README.md` | Terms, solver, origin, status |
| `specs/002-ribbon-structure/contracts/command-catalogue.md`, specifications 004, 012, 019, 030 | References |

A data model, contracts and a quickstart are not necessary. Research R1 contains the origin.

## Tests

| Test | Requirement |
|---|---|
| Rectangle, point on each curve, perpendicular chain, two connected parts, a locked and a projected point | FR-001 to FR-006 |
| Geometry without constraints gives bit-equal results to the old code, for random moves | FR-004, FR-009 |
| 10,000 random drags of a rectangle, 10,000 random sketches with new constraints | SC-001, SC-004 |
| Arc with a fixed sweep angle, and with a sweep angle that must change | FR-009 |
| Typed coordinate and radius: exact or refused | FR-008 |
| Contradiction, no new rule, and one failed line of a selection, with the names in the notice | FR-018 |
| Old constraint that is not satisfied, source of a projection moves away and back | Edge cases |
| Each command by selection and by tool, Escape, one step, Undo, locked and hidden sketch | FR-012 to FR-019 |
| Symbols, tooltip, delete button, disabled button, SVG without symbols | FR-020 to FR-024 |
| All present tests, which include the Coincident tests of specification 030 | SC-003 |
| Time of one drag picture with 100 lines and 100 Perpendicular constraints (release build) | SC-002 |

## Risks

| Risk | Answer |
|---|---|
| The dense equations are too slow for SC-002. | Measure in phase 1, before the interface. If one picture needs more than 8 ms, take `sparse.rs` of SolidCraft too. |
| A large movement in one picture finds a mirrored solution. | Limit each step, as `cursor.rs` does. A line can change its direction, because a corner of a rectangle can go past the opposite side. Only the final length must be more than zero. |
| Join with thousands of elements becomes slow again (`docs/defects/slow-join.md`). | The present time tests must stay in their limits. |

## Limits

- A drag starts each picture from the state at the press. A point on a circle can thus go to the nearer side for a large movement.
- The dense solution has a limit of 400 unknowns in one connected part. Equal coordinates count one time. Over this limit, the app refuses the change with the reason.

## Work

The plan has three phases: solver, model, interface. Each phase ends with its tests and a commit. Codex writes the code in this worktree. I examine each phase. A model of a different provider does the independent review.
