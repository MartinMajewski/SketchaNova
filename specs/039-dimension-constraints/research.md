# Research: Dimension constraints

## R1 - Present state of the data

- **Finding**: `ConstraintKind` already has Distance, Radius and Angle with a value. The reference table and the file format contain them since specification 004.
- **Finding**: the sample projects contain dimensions, for example Distance 200 mm in the mounting plate. They agree with the geometry, so they become active.
- **Finding**: Flange 01 contains no dimensions. It is thus a good reference for SC-005.

## R2 - Code of SolidCraft

- **Decision**: use no more code of SolidCraft.
- **Reason**: the iteration, the rank check and the drag already exist here. Only the equations are new, and each has one or two lines.
- **Alternative**: its start values for changed dimensions (`construct.rs`, `decompose.rs`). They have many parts for 3D and patterns. The exact target and the 8 steps are sufficient for this scope. The random test verifies this.

## R3 - Angle and its supplement

- **Decision**: the position gives the selected angle, with the two line directions as axes.
- **Reason**: no additional field, and the dimension stays in its angle when the geometry changes.
- **Alternative 1**: a flag in the file. It can contradict the position.
- **Alternative 2**: a position in X and Y. A change of the geometry can then move the dimension into the other angle, and its value changes.

## R4 - Position of the other dimensions

- **Decision**: relative to the geometry, in millimetres.
- **Reason**: the dimension must move and turn with its geometry (story 4).
- **Alternative**: a page position. Each move of the geometry then needs a second change.

## R5 - Format version

- **Decision**: version 5 without a conversion step for the data.
- **Reason**: the reader refuses unknown parts. An earlier app must thus see a newer version and not a damaged file.
