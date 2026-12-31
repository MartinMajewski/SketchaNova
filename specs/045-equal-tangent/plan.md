# Implementation Plan: Constraints Equal and Tangent

**Branch**: `045-equal-tangent` | **Date**: 2026-12-31 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-31. Codex Astra writes the code.

## Summary

The constraint types `Equal` and `Tangent` already exist in the model and in the project file. They get equations in the present solver and two commands. The side of a tangent line and the type of a contact come from the present geometry, as the side of a dimension does today. Thus the file format does not change.

## Technical Context

- **Language**: Rust, the present workspace. No new dependency, no new file format, no new icon.
- **Scope**: `crates/sketch` for the solver and the commands, `crates/ui-egui` for the tools.
- **Tests**: `cargo test --workspace`, long release tests for SC-001 to SC-004, screenshots of the app.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. Both constraints control the geometry with the tolerance of 0.000001 mm. |
| II. Spec before code | Pass. The user approved the specification on 2026-12-31. |
| III. Layers | Pass. Equations and commands are in `sketch`, all input is in `ui-egui`. |
| IV. Never crash | Pass. Each command works on a copy and gives a `Result`. |
| V. Tested logic, lean code | Pass. The present solver, tools, symbols and list stay in use. |
| VI. Clean-room | Pass. The equations are standard geometry. No external code. |

## Decisions

### Equations (`crates/sketch/src/solver.rs`)

1. **Equal**:

   | Elements | Equation |
   |---|---|
   | Two lines | Difference of the two lengths. This is a new rule with four points. |
   | Two circles | One common variable for both radii, through the present function `equal`. |
   | Circle and arc | The present rule `Circle`, with the start point of the arc. |
   | Two arcs | Difference of the two radii. This is the same new rule as for two lines, with the centres and the start points. |

2. **Radius of an equal circle**: `System::new` holds a radius that is not the target. It must test the common variable and not only the circle itself. If not, a change of one circle fails because the other circle holds the radius.
3. **Tangent without a common end**:

   | Elements | Equation |
   |---|---|
   | Line and curve | The distance with a sign from the centre to the line is equal to the radius. |
   | Two curves, contact from outside | The distance between the centres is equal to the sum of the radii. |
   | Two curves, contact from inside | The distance between the centres is equal to the difference of the radii. |

   For an arc, the distance from the centre to the start point is the radius. All variables of each case fit in the present limit of eight values for each equation.
4. **Side and type of the contact**: `equation` reads the sign and the nearer contact from the present geometry, as it does for the dimensions Distance and Angle. The equation keeps them during one solution (FR-006). No stored value is necessary.
5. **Tangent at a common end (FR-004)**: the distance equation has no slope there, thus the solver could not use it. In this case the equation is the angle at the common point:
   - Line and arc: the present rule `Perpendicular` between the line and the radius at this point.
   - Two arcs: a new rule, the sine of the angle between the two radii at this point.
   - `result` refuses a solution in which the centre changes the side of the line, or in which the contact changes between outside and inside.
6. **Common end**: two ends are common if they are the same point, or if Coincident constraints connect them. The trait `Lookup` gets one function for this. It examines the constraints only if the two ends are at the same position, so it costs almost no time.
7. **Same centre**: two circles with the same centre have no direction. `start` gives one, as it already does for the rule `Circle`.

### New constraint (`crates/sketch/src/{solver,constraint}.rs`)

8. **Preferred movement (FR-005)**: `add_rule` first tries an exact position of the second element and holds the first element:

   | Constraint | Second element |
   |---|---|
   | Equal, line | One end moves along the line. The common point stays, or else the start point. |
   | Equal, curve | The radius changes. The centre stays. |
   | Tangent, line | The full line moves at a right angle to its direction. With a common end, it turns around this end. |
   | Tangent, curve | The full curve moves. With a common end, its centre moves and the end stays. |

   If this fails, the present sequence of trials follows. It changes a radius only at the end. The present turn for Perpendicular must then apply only to Perpendicular.
9. **Commands**: `ConstraintCommand` gets `Equal` and `Tangent`. Equal with more than two elements makes one constraint between the first element and each other element (FR-007). A failure changes nothing.
10. **Dimensions and refusals**: the present rank check, the search for causes and `sort_dimensions` use the equations. They need no code of their own.

### Interface (`crates/ui-egui`)

11. **Tools**: `constrain_tool.rs` gets the two commands with their prompts. After the first click, `pick` accepts only elements that match the first one. The other tool functions do not change.
12. **Texts**: `constraint_marks.rs` gets the reason for "Not satisfied" for both types. The symbols already exist.
13. **Catalogue**: the status of both commands becomes `Implemented`. The context menu shows Equal for lines, arcs and circles, and Tangent also for lines. The contract of specification 002 changes in the same commit.

### Existing projects

14. **Effect after the opening**: a stored constraint of these types acts if the geometry obeys it. If not, the list shows "Not satisfied". The opening moves nothing (FR-012). A test opens each sample and each file of the earlier formats and compares the geometry.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/solver.rs`, `crates/sketch/src/solver/tests.rs` | Decisions 1 to 8 |
| `crates/sketch/src/{constraint,index}.rs` | Decisions 6 and 9 |
| `crates/ui-egui/src/{constrain_tool,draw_tool,lib}.rs` | Tools |
| `crates/ui-egui/src/{constraint_marks,catalogue,glossary}.rs` | Texts, status, terms |
| `docs/{glossary,architecture}.md`, `README.md` | Terms and the list of constraints with an effect |
| `specs/002-ribbon-structure/contracts/command-catalogue.md`, specification 033 | Status and references |

## Tests

| Test | Requirement |
|---|---|
| Each pair of elements for both constraints, in both sequences, with the element that stays | FR-001, FR-002, FR-005 |
| A drag of each end, centre and radius of each pair | FR-003 |
| Common end as one point, through Coincident and through a chain of Coincident; Join and Separate after it | FR-004 |
| A large drag over the line and through the centre; contact from outside and from inside | FR-006, SC-002 |
| Five lines and five curves in one step; a failure in the last pair changes nothing | FR-007 |
| Refusal with causes, a rule without an effect, locked and projected elements | FR-008 |
| Dimension on both equal lines; dimension that Tangent fixes; deletion of the constraint | FR-010 |
| Same centre, equal radii, a line through the centre | Edge cases |
| Equal circles: a change of the radius on the canvas, in the panel and with a dimension | Decision 2 |
| All samples and earlier file formats open with equal geometry | FR-012 |
| Tools: prompts, matching elements, selection first, Escape, search, context menu | FR-008, FR-011 |
| 10,000 random sketches and 10,000 random drags | SC-001, SC-002 |
| Slot with 1,000 drags; circle with 64 tangent lines and 63 Equal constraints in a release build | SC-003, SC-004 |

## Risks

| Risk | Answer |
|---|---|
| The sample projects contain Tangent and Equal, which now act. Existing tests can expect a free movement or "No effect yet". | The worker changes only tests that the specification changes, and lists each one. |
| Near a contact, the rank check can call a useful constraint "without effect". | `separates` already handles this for Coincident on a curve. The random tests examine it. |
| Equal tangent sides with an even number can become a rhombus. | This is correct geometry. Specification 044 adds one Angle for this case. |
| A drag of 64 connected sides is too slow. | The measurement is a part of phase 1, before the interface. The result decides if the solver needs a faster method. |

## Limits

- The limit of 400 unknowns in one connected part stays. The polygon with 64 sides has 131.
- A circle that is tangent from inside with an equal radius is refused.

## Work

There are two phases. Each phase ends with its tests, a commit and a local build for your test.

1. **Solver and commands in the model**: decisions 1 to 10 and 14, with the long tests and the time measurement.
2. **Interface and documents**: decisions 11 to 13.

A worker writes the code, and I examine each phase. A model of a different family does the independent review. Then I ask for your merge approval.
