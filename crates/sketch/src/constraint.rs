//! Constraints: a kind with an optional value, and the points and elements that it binds.
use crate::{Geometry, Id, Ref, Shape, SketchError};
use serde::{Deserialize, Serialize};

/// What a constraint does. Values are millimetres (Distance, Radius) or degrees (Angle).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConstraintKind {
    Polygon {
        circle: crate::PolygonCircle,
        locked: bool,
    },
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
            ConstraintKind::Polygon { .. } => "Polygon",
            ConstraintKind::Fixed => "Pin",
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

    /// A constraint with a value.
    pub const fn is_dimension(&self) -> bool {
        matches!(
            self,
            ConstraintKind::Distance(_) | ConstraintKind::Radius(_) | ConstraintKind::Angle(_)
        )
    }

    pub const fn accepts_place(&self) -> bool {
        self.is_dimension() || matches!(self, Self::Polygon { .. })
    }

    /// The value of a dimension, in millimetres or degrees.
    pub const fn value(&self) -> Option<f64> {
        match *self {
            ConstraintKind::Distance(v) | ConstraintKind::Radius(v) | ConstraintKind::Angle(v) => {
                Some(v)
            }
            _ => None,
        }
    }

    /// The same kind with a different value. A kind without a value does not change.
    pub fn with_value(&self, v: f64) -> Self {
        match self {
            ConstraintKind::Distance(_) => ConstraintKind::Distance(v),
            ConstraintKind::Radius(_) => ConstraintKind::Radius(v),
            ConstraintKind::Angle(_) => ConstraintKind::Angle(v),
            other => other.clone(),
        }
    }

    /// True if the solver obeys the constraint. A dimension needs a value in the limits of
    /// specification 039, FR-005. A file can contain other values.
    pub const fn has_effect(&self) -> bool {
        match *self {
            ConstraintKind::Distance(v) | ConstraintKind::Radius(v) => v > 0.0 && v.is_finite(),
            ConstraintKind::Angle(v) => v > 0.0 && v < 180.0,
            ConstraintKind::Horizontal
            | ConstraintKind::Vertical
            | ConstraintKind::Coincident
            | ConstraintKind::Polygon { .. }
            | ConstraintKind::Tangent
            | ConstraintKind::Equal
            | ConstraintKind::Perpendicular => true,
            _ => false,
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
    /// The position of a dimension, relative to its geometry (specification 039).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<[f64; 2]>,
    /// A derived dimension shows the measured size and does not control the geometry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub derived: bool,
}

impl Constraint {
    /// Check the optional data before a paste or an insert.
    pub fn valid_options(&self) -> bool {
        (!self.derived || self.kind.is_dimension())
            && self
                .place
                .is_none_or(|p| self.kind.accepts_place() && p.iter().all(|v| v.is_finite()))
    }

    pub fn has_effect(&self) -> bool {
        if self.derived {
            return false;
        }
        self.kind.has_effect()
            || matches!(
                (&self.kind, self.refs.as_slice()),
                (ConstraintKind::Fixed, [Ref::Point(_)])
            )
    }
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
    if matches!(kind, ConstraintKind::Polygon { .. }) {
        return crate::polygon::Parts::read(geometry, refs)
            .map(|_| ())
            .ok_or_else(|| SketchError::WrongRefs(kind.clone()));
    }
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
            | (K::Tangent, [L, R] | [R, L | R])
            | (K::Equal, [L, L] | [R, R])
            | (K::Symmetric, [P, P, L])
            | (K::Distance(_), [P, P] | [P, L] | [L, P])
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
            (K::Tangent, vec![f.line, f.arc], vec![f.line, f.line2]),
            (K::Tangent, vec![f.arc, f.line], vec![f.arc, f.point]),
            (K::Tangent, vec![f.circle, f.arc], vec![f.polygon, f.circle]),
            (K::Equal, vec![f.line, f.line2], vec![f.line, f.circle]),
            (K::Equal, vec![f.circle, f.arc], vec![f.point, f.circle]),
            (K::Symmetric, vec![p0, p2, f.line2], vec![p0, p2, f.circle]),
            (K::Distance(5.0), vec![p0, p2], vec![f.line, f.line2]),
            (K::Distance(5.0), vec![p2, f.line], vec![p2, f.circle]),
            (K::Distance(5.0), vec![f.line, p2], vec![f.circle, p2]),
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

/// Commands of specification 033. The direction depends on the geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintCommand {
    Pin,
    HorizontalVertical,
    Coincident,
    Perpendicular,
    Equal,
    Tangent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintState {
    Satisfied,
    NotSatisfied,
    NoEffect,
}

impl Geometry {
    pub fn constraint_state(&self, c: &Constraint) -> ConstraintState {
        if !c.has_effect() {
            ConstraintState::NoEffect
        } else if crate::solver::satisfied(self, c) {
            ConstraintState::Satisfied
        } else {
            ConstraintState::NotSatisfied
        }
    }

    const PROJECTION_LIMIT: &str = " Projected geometry is locked. The constraint can apply only if this geometry stays in position.";

    fn constraint_refusal(
        &self,
        kind: &ConstraintKind,
        parts: &[Ref],
        new: Id,
        mut causes: std::collections::BTreeSet<Id>,
    ) -> SketchError {
        // A failed numerical trial can also fail without the new rule.
        // In that case the trial did not establish the cause.
        if !causes.remove(&new) {
            causes.clear();
        }
        let constraints = self
            .constraints
            .iter()
            .filter(|c| causes.contains(&c.id))
            .map(|c| c.id)
            .collect();
        let (projected, locked): (Vec<_>, Vec<_>) = self
            .elements
            .iter()
            .filter(|e| causes.contains(&e.id))
            .map(|e| e.id)
            .partition(|&id| self.element(id).is_some_and(|e| e.link.is_some()));
        let target = parts
            .iter()
            .map(|&r| self.ref_name(r))
            .collect::<Vec<_>>()
            .join(" and ");
        let mut text = format!("{} cannot apply to {target}.", kind.name());
        let names = crate::solver::names(self, &causes);
        let mut append = |items: Vec<String>, one: &str, many: &str| {
            if !items.is_empty() {
                let label = if items.len() == 1 { one } else { many };
                text.push_str(&format!(" {label}: {}.", items.join(", ")));
            }
        };
        append(
            names,
            "This constraint prevents it",
            "These constraints prevent it",
        );
        let elements = |ids: &[Id]| {
            ids.iter()
                .map(|&id| self.ref_name(Ref::Element(id)))
                .collect()
        };
        append(
            elements(&locked),
            "This element is locked",
            "These elements are locked",
        );
        append(
            elements(&projected),
            "This element is projected",
            "These elements are projected",
        );
        if !projected.is_empty() {
            text.push_str(Self::PROJECTION_LIMIT);
        }
        SketchError::ConstraintRefused {
            text,
            constraints,
            locked,
            projected,
        }
    }

    /// Solve `next` with its new or changed constraint `id`. `rules` are the other active
    /// constraints. A refusal gives the cause: a conflict, or a constraint without a new rule.
    pub(crate) fn enforce(
        &self,
        next: &mut Geometry,
        rules: &std::collections::BTreeSet<Id>,
        id: Id,
        hold: Ref,
    ) -> Result<(), SketchError> {
        let c = next.constraint(id).ok_or(SketchError::NotFound(id))?;
        let (kind, parts) = (c.kind.clone(), c.refs.clone());
        let parts = parts.as_slice();
        let mut with = rules.clone();
        with.insert(id);
        let mut budget = crate::solver::Budget::command();
        let result = if kind == ConstraintKind::Fixed {
            Ok(())
        } else if kind.is_dimension() {
            crate::solver::add_dimension(next, &with, id, &mut budget)
        } else {
            crate::solver::add_rule(next, &with, &kind, parts, hold, &mut budget)
        };
        if let Err(reason) = result {
            if reason == crate::solver::LIMIT || reason == crate::solver::WORK_LIMIT {
                return Err(reason);
            }
            let causes = crate::solver::conflict_ids(next, &with, parts, &[], &mut budget);
            let mut error = self.constraint_refusal(&kind, parts, id, causes.clone());
            let mut trial = next.clone();
            let mut circles = Vec::new();
            for c in &mut trial.constraints {
                if causes.contains(&c.id)
                    && let ConstraintKind::Polygon { locked, .. } = &mut c.kind
                    && *locked
                    && let Some(&circle) = c.refs.first()
                {
                    *locked = false;
                    circles.push(circle);
                }
            }
            if !circles.is_empty() {
                let mut budget = crate::solver::Budget::command();
                let result = if kind.is_dimension() {
                    crate::solver::add_dimension(&mut trial, &with, id, &mut budget)
                } else {
                    crate::solver::add_rule(&mut trial, &with, &kind, parts, hold, &mut budget)
                };
                if result.is_ok()
                    && let SketchError::ConstraintRefused { text, .. } = &mut error
                {
                    for circle in circles {
                        text.push_str(&format!(
                            " The locked diameter of {} prevents this change.",
                            next.ref_name(circle)
                        ));
                    }
                    text.push_str(" Unlock Diameter in the polygon properties.");
                }
            }
            return Err(error);
        }
        // The solution obeys acting dimensions. Only other rules can make a new constraint redundant.
        if !kind.is_dimension() {
            for c in &next.constraints {
                if c.kind.is_dimension() {
                    with.remove(&c.id);
                }
            }
        }
        let mut prior = with.clone();
        prior.remove(&id);
        let rules = &prior;
        let unlocked = (kind == ConstraintKind::Fixed).then(|| next.without_locks());
        let next = unlocked.as_ref().unwrap_or(next);
        let before = crate::solver::degrees_of_freedom(next, rules, parts)?;
        let after = crate::solver::degrees_of_freedom(next, &with, parts)?;
        if after >= before && !crate::solver::separates(next, rules, id, &mut budget)? {
            let projected = parts.iter().all(|&part| match part {
                Ref::Point(id) => self.point(id).is_some_and(|p| p.link.is_some()),
                Ref::Element(id) => self.element(id).is_some_and(|e| e.link.is_some()),
            });
            return Err(SketchError::ConstraintRefused {
                text: format!(
                    "{} adds no new rule for {}.{}",
                    kind.name(),
                    parts
                        .iter()
                        .map(|&r| self.ref_name(r))
                        .collect::<Vec<_>>()
                        .join(", "),
                    if projected {
                        Self::PROJECTION_LIMIT
                    } else {
                        ""
                    }
                ),
                constraints: vec![],
                locked: vec![],
                projected: vec![],
            });
        }
        Ok(())
    }

    /// Add all the constraints as one change. A refusal also preserves the next id.
    pub fn constrain(
        &mut self,
        ids: &mut crate::Ids,
        command: ConstraintCommand,
        refs: &[Ref],
    ) -> Result<Vec<Id>, SketchError> {
        use ConstraintCommand as C;
        use ConstraintKind as K;
        let mut next = self.clone();
        let mut next_ids = ids.clone();
        let mut rules = crate::solver::active(self);
        let mut added = Vec::new();
        let batch = command == C::Pin
            || command == C::HorizontalVertical && matches!(refs.first(), Some(Ref::Element(_)));
        if refs.is_empty() {
            return Err(SketchError::BadValue("Select geometry for the constraint."));
        }
        let multiple = command == C::Equal && refs.len() > 2;
        let groups = if multiple { &refs[1..] } else { refs };
        for group in groups.chunks(if batch || multiple { 1 } else { refs.len() }) {
            let pair;
            let parts = if multiple {
                pair = [refs[0], group[0]];
                &pair[..]
            } else {
                group
            };
            let (kind, hold) = match command {
                C::Pin => {
                    let [Ref::Point(p)] = parts else {
                        return Err(SketchError::WrongRefs(K::Fixed));
                    };
                    (K::Fixed, Ref::Point(*p))
                }
                C::HorizontalVertical => {
                    check_refs(&K::Horizontal, parts, self)?;
                    let [a, b] = match parts {
                        [Ref::Point(a), Ref::Point(b)] => [*a, *b],
                        [Ref::Element(id)] => self
                            .element(*id)
                            .and_then(|e| e.shape.ends())
                            .ok_or(SketchError::WrongRefs(K::Horizontal))?,
                        _ => return Err(SketchError::WrongRefs(K::Horizontal)),
                    };
                    let pos = |id| {
                        self.point(id)
                            .map(|p| p.pos)
                            .ok_or(SketchError::NotFound(id))
                    };
                    let (p, q) = (pos(a)?, pos(b)?);
                    (
                        if (p.x - q.x).abs() >= (p.y - q.y).abs() {
                            K::Horizontal
                        } else {
                            K::Vertical
                        },
                        Ref::Point(a),
                    )
                }
                C::Coincident => {
                    check_refs(&K::Coincident, parts, self)?;
                    if let [Ref::Point(p), Ref::Element(e)] = parts
                        && self
                            .element(*e)
                            .is_some_and(|e| e.shape.points().contains(p))
                    {
                        return Err(SketchError::BadValue(
                            "An element cannot have a Coincident constraint with its own point.",
                        ));
                    }
                    (K::Coincident, parts[1])
                }
                C::Tangent => {
                    check_refs(&K::Tangent, parts, self)?;
                    crate::solver::check_contact(self, parts)?;
                    (K::Tangent, parts[0])
                }
                C::Equal => {
                    check_refs(&K::Equal, parts, self)?;
                    (K::Equal, parts[0])
                }
                C::Perpendicular => {
                    check_refs(&K::Perpendicular, parts, self)?;
                    (K::Perpendicular, parts[0])
                }
            };
            if next_ids.next == u64::MAX {
                return Err(SketchError::BadValue(
                    "The project has no space for a new ID.",
                ));
            }
            let id = next.add_constraint(&mut next_ids, kind, parts.to_vec())?;
            if command == C::Pin
                && let [Ref::Point(p)] = parts
            {
                let index = self.index();
                if index.locked_points.contains(p) {
                    let mut causes = std::collections::BTreeSet::from([id]);
                    for e in self
                        .elements
                        .iter()
                        .filter(|e| e.shape.points().contains(p))
                    {
                        if e.locked {
                            causes.insert(e.id);
                        }
                        causes.extend(index.profiles_of(e.id).filter(|m| m.locked).map(|m| m.id));
                    }
                    return Err(self.constraint_refusal(&K::Fixed, parts, id, causes));
                }
            }
            let mut with = rules.clone();
            with.insert(id);
            self.enforce(&mut next, &rules, id, hold)?;
            added.push(id);
            rules = with;
        }
        *self = next;
        *ids = next_ids;
        Ok(added)
    }

    /// A locked element also protects the constraints of its points.
    pub fn constraint_locked(&self, c: &Constraint) -> bool {
        let index = self.index();
        self.elements_of_constraint(c)
            .iter()
            .any(|e| index.is_locked(e))
    }
}
