# Research: Constraint solver

The plan adds the other decisions to this file.

## R1 - Origin: reuse of the SolidCraft solver

The user asked on 2026-12-28 if code of SolidCraft can be used again. Source: `crates/sketch/src` of [SolidCraft](https://github.com/tangency-labs/solidcraft), upstream revision `80b6a36875` of 2026-12-26. The files below were read in revision `3e8251a58b` of 2026-11-27. The later corrections must be read before the code is taken.

**License**: MIT or Apache-2.0. The header of the crate states that the solver is an original clean-room implementation. Each file that we take needs a row in `ATTRIBUTION.md`.

**Method of SolidCraft**: Each constraint gives an error value. A Levenberg-Marquardt iteration makes the errors zero with small movements. The solver divides the sketch into connected parts and solves each part separately. For a drag, it moves the point only in directions that the constraints permit, and then corrects the remaining error.

**Full crate**: not usable directly. It has 52,000 lines, which include tests, fonts, splines and patterns. It needs the crates for the 3D kernel and the records, and it addresses points by their list position. SketchaNova uses permanent ids and common end points.

**Usable parts**:

| File | Content | Use |
|---|---|---|
| `linalg.rs` | Dense linear equations, rank | Take almost without a change |
| `union_find.rs` | Connected parts | Take without a change, or use the present `Groups` |
| `solver.rs` | Iteration (`lm_compute`), error values of the constraints, layout of the unknowns | Take the core, remove budgets, profiling, splines and dimensions |
| `cursor.rs` | Drag along the permitted directions | Take the core for one point |
| `redundancy.rs` | Which constraints give the same rule | Take the check and the names of the partners |

**Not necessary now**: `construct.rs`, `decompose.rs` and `loci.rs` (start values for changed dimensions), `sparse.rs` (parts with more than 64 unknowns), `wire*.rs` (3D). `sparse.rs` can become necessary for SC-002. The plan measures this.

**Difference**: SolidCraft keeps a constraint that adds no new rule and marks it. The user decided that SketchaNova refuses it.
