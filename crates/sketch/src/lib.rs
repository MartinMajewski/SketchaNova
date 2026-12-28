//! L1: sketches. A sketch holds points, elements that refer to the points, constraints that refer
//! to points and elements, and projections. The constraint solver lands here (see `specs/`).
mod connect;
mod constraint;
mod control;
mod entity;
mod error;
mod index;
mod linalg;
mod model;
mod profile;
// Phase 2 connects the solver to the model.
#[allow(dead_code)]
mod solver;
mod transfer;
pub use transfer::Transfer;

pub use connect::{LineEnd, SAME_MM};
pub use constraint::{Constraint, ConstraintKind, check_refs};
pub use control::{ControlKey, ControlPoint};
pub use entity::Entity;
pub use error::SketchError;
pub use index::Index;
pub use model::{Element, Geometry, Id, Ids, Projection, Ref, Rgba, Shape, SketchPoint, Style};
pub use profile::{Drawn, Edge, Loops, ProfileChanges, contains};
