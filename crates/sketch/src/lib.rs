//! L1: sketches. A sketch holds points, elements that refer to the points, constraints that refer
//! to points and elements, and projections. The solver applies the active constraints.
mod connect;
mod constraint;
mod control;
mod dimension;
mod entity;
mod error;
mod index;
mod linalg;
mod model;
mod profile;
mod solver;
pub use solver::ProjectionState;
mod transfer;
pub use transfer::Transfer;

pub use connect::{LineEnd, SAME_MM};
pub use constraint::{Constraint, ConstraintCommand, ConstraintKind, ConstraintState, check_refs};
pub use control::{ControlKey, ControlPoint};
pub use dimension::{Dimension, DimensionCurve, DimensionLayout};
pub use entity::Entity;
pub use error::SketchError;
pub use index::{ConstraintCounts, Index};
pub use model::{
    Element, Geometry, Id, Ids, Projection, Ref, Rgba, Shape, SketchPoint, Style, arc_through,
};
pub use profile::{Drawn, Edge, Loops, ProfileChanges, contains};
mod polygon;
pub use polygon::PolygonCircle;
