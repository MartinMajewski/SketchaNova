//! Constraints: a kind with an optional value, and the points and elements that it binds.
use crate::{Geometry, Id, Ref, Shape, SketchError};
use serde::{Deserialize, Serialize};

/// What a constraint does. Values are millimetres (Distance, Radius) or degrees (Angle).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConstraintKind {
    Fixed,
    Coincident,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Tangent,
    Equal,
    Symmetric,
    Distance(f64),
    Radius(f64),
    Angle(f64),
}

impl ConstraintKind {
    pub const fn name(&self) -> &'static str {
        match self {
            ConstraintKind::Fixed => "Fixed",
            ConstraintKind::Coincident => "Coincident",
            ConstraintKind::Horizontal => "Horizontal",
            ConstraintKind::Vertical => "Vertical",
            ConstraintKind::Parallel => "Parallel",
            ConstraintKind::Perpendicular => "Perpendicular",
            ConstraintKind::Tangent => "Tangent",
            ConstraintKind::Equal => "Equal",
            ConstraintKind::Symmetric => "Symmetric",
            ConstraintKind::Distance(_) => "Distance",
            ConstraintKind::Radius(_) => "Radius",
            ConstraintKind::Angle(_) => "Angle",
        }
    }

    pub fn label(&self) -> String {
        match self {
            ConstraintKind::Distance(d) => format!("Distance {d:.2} mm"),
            ConstraintKind::Radius(r) => format!("Radius {r:.2} mm"),
            ConstraintKind::Angle(a) => format!("Angle {a:.1}°"),
            other => other.name().to_owned(),
        }
    }

    /// The value rules (data-model.md, `Constraint.kind`).
    pub fn check_value(&self) -> Result<(), SketchError> {
        match *self {
            ConstraintKind::Distance(d) if !d.is_finite() || d < 0.0 => Err(SketchError::BadValue(
                "A distance must be a number of 0 mm or more.",
            )),
            ConstraintKind::Radius(r) if !r.is_finite() || r <= 0.0 => Err(SketchError::BadValue(
                "A radius must be a number of more than 0 mm.",
            )),
            ConstraintKind::Angle(a) if !a.is_finite() => {
                Err(SketchError::BadValue("An angle must be a number."))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraint {
    pub id: Id,
    pub kind: ConstraintKind,
    pub refs: Vec<Ref>,
}

/// The class of one reference, for the reference table.
#[derive(Clone, Copy, PartialEq)]
enum Class {
    Point,
    Line,
    /// A circle or an arc.
    Round,
    /// A point element or a polygon.
    Other,
    /// No constraint accepts a profile (spec 019).
    Profile,
}

/// Checks `refs` against the reference table of `kind` (spec FR-013, data-model.md
/// `Constraint.refs`): all refs exist in `geometry`, are different, and have the accepted classes.
pub fn check_refs(
    kind: &ConstraintKind,
    refs: &[Ref],
    geometry: &Geometry,
) -> Result<(), SketchError> {
    let mut classes = Vec::with_capacity(refs.len());
    for (i, r) in refs.iter().enumerate() {
        if refs[..i].contains(r) {
            return Err(SketchError::WrongRefs(kind.clone()));
        }
        let class = match *r {
            Ref::Point(id) => geometry.point(id).map(|_| Class::Point),
            Ref::Element(id) => geometry.element(id).map(|e| match e.shape {
                Shape::Line { .. } => Class::Line,
                Shape::Circle { .. } | Shape::Arc { .. } => Class::Round,
                Shape::Point { .. } | Shape::Polygon { .. } => Class::Other,
                Shape::Profile { .. } => Class::Profile,
            }),
        };
        classes.push(class.ok_or(SketchError::UnknownRef(*r))?);
    }
    use Class::{Line as L, Other as O, Point as P, Round as R};
    use ConstraintKind as K;
    let ok = matches!(
        (kind, classes.as_slice()),
        (K::Fixed, [P | L | R | O])
            | (K::Coincident, [P, P] | [P, L | R])
            | (K::Horizontal | K::Vertical, [L] | [P, P])
            | (K::Parallel | K::Perpendicular | K::Angle(_), [L, L])
            | (K::Tangent, [L, R] | [R, R])
            | (K::Equal, [L, L] | [R, R])
            | (K::Symmetric, [P, P, L])
            | (K::Distance(_), [P, P] | [P, L])
            | (K::Radius(_), [R])
    );
    if ok {
        Ok(())
    } else {
        Err(SketchError::WrongRefs(kind.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ids;
    use sketchanova_geom::Point;

    /// Points p0..p2 and the elements line, line2, circle, arc, polygon and a point element.
    struct Fix {
        s: Geometry,
        ids: Ids,
        p: [Ref; 3],
        line: Ref,
        line2: Ref,
        circle: Ref,
        arc: Ref,
        polygon: Ref,
        point: Ref,
    }

    fn fix() -> Fix {
        let mut ids = Ids::default();
        let mut s = Geometry::default();
        let mut pt = |x| s.add_point(&mut ids, Point::new(x, 0.0)).unwrap();
        let q = [pt(0.0), pt(1.0), pt(2.0), pt(3.0), pt(4.0), pt(5.0)];
        let mut el = |shape| Ref::Element(s.add_element(&mut ids, "e", shape).unwrap());
        let line = el(Shape::Line { a: q[0], b: q[1] });
        let line2 = el(Shape::Line { a: q[1], b: q[2] });
        let circle = el(Shape::Circle {
            center: q[3],
            radius: 1.0,
        });
        let arc = el(Shape::Arc {
            center: q[3],
            start: q[4],
            end: q[5],
        });
        let polygon = el(Shape::Polygon {
            center: q[3],
            radius: 2.0,
            sides: 5,
            rotation_deg: 0.0,
        });
        let point = el(Shape::Point { p: q[5] });
        Fix {
            s,
            ids,
            p: [Ref::Point(q[0]), Ref::Point(q[1]), Ref::Point(q[2])],
            line,
            line2,
            circle,
            arc,
            polygon,
            point,
        }
    }

    #[test]
    fn reference_table_rows() {
        let f = fix();
        let [p0, p1, p2] = f.p;
        use ConstraintKind as K;
        let rows: Vec<(ConstraintKind, Vec<Ref>, Vec<Ref>)> = vec![
            (K::Fixed, vec![p0], vec![p0, p1]),
            (K::Fixed, vec![f.polygon], vec![f.line, f.circle]),
            (K::Coincident, vec![p0, p1], vec![p0]),
            (K::Coincident, vec![p2, f.arc], vec![f.arc, p2]),
            (K::Horizontal, vec![f.line], vec![f.circle]),
            (K::Vertical, vec![p0, p1], vec![p0, f.line]),
            (K::Parallel, vec![f.line, f.line2], vec![f.line, f.circle]),
            (K::Perpendicular, vec![f.line, f.line2], vec![f.line]),
            (K::Angle(30.0), vec![f.line, f.line2], vec![f.arc, f.line]),
            (K::Tangent, vec![f.line, f.arc], vec![f.arc, f.line]),
            (K::Tangent, vec![f.circle, f.arc], vec![f.polygon, f.circle]),
            (K::Equal, vec![f.line, f.line2], vec![f.line, f.circle]),
            (K::Equal, vec![f.circle, f.arc], vec![f.point, f.circle]),
            (K::Symmetric, vec![p0, p2, f.line2], vec![p0, p2, f.circle]),
            (K::Distance(5.0), vec![p0, p2], vec![f.line, p0]),
            (K::Distance(5.0), vec![p2, f.line], vec![p2, f.circle]),
            (K::Radius(2.0), vec![f.arc], vec![f.polygon]),
        ];
        for (kind, ok, bad) in rows {
            assert_eq!(check_refs(&kind, &ok, &f.s), Ok(()), "{kind:?} {ok:?}");
            assert_eq!(
                check_refs(&kind, &bad, &f.s),
                Err(SketchError::WrongRefs(kind.clone())),
                "{kind:?} {bad:?}"
            );
        }
    }

    #[test]
    fn same_ref_twice_is_refused() {
        let f = fix();
        assert!(check_refs(&ConstraintKind::Parallel, &[f.line, f.line], &f.s).is_err());
    }

    #[test]
    fn unknown_refs_and_bad_values_are_refused() {
        let mut f = fix();
        let before = f.s.clone();
        let ghost = Ref::Element(Id(999));
        assert_eq!(
            f.s.add_constraint(&mut f.ids, ConstraintKind::Radius(1.0), vec![ghost]),
            Err(SketchError::UnknownRef(ghost))
        );
        for kind in [
            ConstraintKind::Distance(-1.0),
            ConstraintKind::Radius(0.0),
            ConstraintKind::Radius(f64::NAN),
            ConstraintKind::Angle(f64::INFINITY),
        ] {
            let refs = match kind {
                ConstraintKind::Distance(_) => vec![f.p[0], f.p[1]],
                ConstraintKind::Angle(_) => vec![f.line, f.line2],
                _ => vec![f.circle],
            };
            assert!(matches!(
                f.s.add_constraint(&mut f.ids, kind, refs),
                Err(SketchError::BadValue(_))
            ));
        }
        assert_eq!(f.s, before);
    }
}
