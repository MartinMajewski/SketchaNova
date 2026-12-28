//! Why a sketch operation was refused. The text goes to the user (ASD-STE100).
use crate::{ConstraintKind, Id, Ref};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum SketchError {
    /// A reference to a point or an element that is not in the sketch.
    UnknownRef(Ref),
    /// The references do not agree with the reference table of the constraint kind.
    WrongRefs(ConstraintKind),
    /// A value is not valid. The text tells which rule it breaks.
    BadValue(&'static str),
    /// As `BadValue`, with a name in the text.
    Refused(String),
    /// The proposed constraint is absent from the lists of causes.
    ConstraintRefused {
        text: String,
        constraints: Vec<Id>,
        locked: Vec<Id>,
        projected: Vec<Id>,
    },
    /// Projected geometry cannot change on its own.
    ReadOnly(Id),
    /// No part with this id.
    NotFound(Id),
    /// The target sketch of a projection is locked.
    LockedSketch,
    /// The projection would make a loop of projections.
    Cycle,
    /// A sketch cannot project from itself.
    SameSketch,
}

impl fmt::Display for SketchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SketchError::UnknownRef(Ref::Point(id)) => {
                write!(f, "The point {} is not in this sketch.", id.0)
            }
            SketchError::UnknownRef(Ref::Element(id)) => {
                write!(f, "The element {} is not in this sketch.", id.0)
            }
            SketchError::WrongRefs(kind) => write!(
                f,
                "The constraint {} does not accept these points and elements.",
                kind.name()
            ),
            SketchError::BadValue(why) => f.write_str(why),
            SketchError::Refused(why) | SketchError::ConstraintRefused { text: why, .. } => {
                f.write_str(why)
            }
            SketchError::ReadOnly(_) => {
                f.write_str("Projected geometry cannot change. Change its source.")
            }
            SketchError::NotFound(id) => write!(f, "The part {} does not exist.", id.0),
            SketchError::LockedSketch => f.write_str("The sketch is locked. Unlock it first."),
            SketchError::Cycle => f.write_str(
                "This projection would make a loop. The source sketch projects from this sketch.",
            ),
            SketchError::SameSketch => {
                f.write_str("A sketch cannot project from itself. Select a different sketch.")
            }
        }
    }
}

impl std::error::Error for SketchError {}
