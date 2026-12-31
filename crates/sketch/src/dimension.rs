//! Dimensions: constraints with a value and a position (specification 039).
//! The canvas, the hit test and the tests use the same table and the same layout.
use crate::solver::{Lookup, active, measure, satisfied};
use crate::{Constraint, ConstraintKind as K, Geometry, Id, Ids, Ref, Shape, SketchError};
use sketchanova_geom::Point;

/// The distance of a dimension without a stored position from its geometry, in millimetres.
const OFFSET: f64 = 8.0;

/// The type and the references of a dimension for the chosen parts.
#[derive(Clone, Debug, PartialEq)]
pub struct Dimension {
    /// The value is the present value of the geometry, in the stored form. It can be 0.
    pub kind: K,
    pub refs: Vec<Ref>,
}

/// The curve with the arrows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DimensionCurve {
    Line([Point; 2]),
    /// Counter-clockwise from `start_deg` by `sweep_deg`.
    Arc {
        center: Point,
        radius: f64,
        start_deg: f64,
        sweep_deg: f64,
    },
}

/// The parts of a drawn dimension, in millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionLayout {
    pub extensions: Vec<[Point; 2]>,
    pub curve: DimensionCurve,
    /// The tip of each arrow, and the unit direction in which it points.
    pub arrows: Vec<(Point, (f64, f64))>,
    pub text: Point,
    /// The shown value: a diameter for a circle, or the supplement of an angle.
    pub value: f64,
}

fn along(p: Point, (x, y): (f64, f64), by: f64) -> Point {
    Point::new(p.x + x * by, p.y + y * by)
}

/// The unit direction from `a` to `b`.
fn unit(a: Point, b: Point) -> Option<(f64, f64)> {
    let length = a.distance(b);
    (length > 0.).then(|| ((b.x - a.x) / length, (b.y - a.y) / length))
}

/// The point on the infinite line through `a` and `b` that is nearest to `p`, with its
/// position: 0 at `a` and 1 at `b`.
fn foot(p: Point, [a, b]: [Point; 2]) -> (Point, f64) {
    let (x, y) = (b.x - a.x, b.y - a.y);
    let t = ((p.x - a.x) * x + (p.y - a.y) * y) / (x * x + y * y);
    (along(a, (x, y), t), t)
}

/// An extension line from a segment to a point on its infinite line, if the segment is short.
fn extension(p: Point, ends: [Point; 2]) -> Option<[Point; 2]> {
    let (at, t) = foot(p, ends);
    if t < 0. {
        Some([ends[0], at])
    } else {
        (t > 1.).then_some([ends[1], at])
    }
}

fn value_error(kind: &K) -> SketchError {
    SketchError::BadValue(match kind {
        K::Distance(_) => "A distance must be more than 0 mm.",
        K::Radius(_) => "A radius must be more than 0 mm.",
        K::Angle(_) => "An angle must be more than 0 and less than 180 degrees.",
        _ => "This constraint is not a dimension.",
    })
}

impl crate::Index<'_> {
    /// As [`Geometry::dimension_layout`], without a search in the complete lists.
    pub fn dimension_layout(&self, c: &Constraint) -> Option<DimensionLayout> {
        layout(self, c)
    }
}

const BAD_PLACE: SketchError = SketchError::BadValue("A position must be a number.");

impl Geometry {
    /// The table of specification 039, FR-004: the dimension for one or two chosen parts.
    pub fn dimension_of(&self, parts: &[Ref]) -> Option<Dimension> {
        use Ref::{Element as E, Point as P};
        let pair = parts.len() > 1;
        // A point element is its point. A circle or an arc with a second part is its centre.
        let parts = parts
            .iter()
            .map(|&r| match r {
                P(_) => Some(r),
                E(id) => match self.element(id)?.shape {
                    Shape::Point { p } => Some(P(p)),
                    Shape::Circle { center, .. } | Shape::Arc { center, .. } if pair => {
                        Some(P(center))
                    }
                    _ => Some(r),
                },
            })
            .collect::<Option<Vec<_>>>()?;
        let line = |id| match self.element(id)?.shape {
            Shape::Line { a, b } => Some((a, b)),
            _ => None,
        };
        let (kind, refs) = match parts.as_slice() {
            [E(e)] => match line(*e) {
                Some((a, b)) => (K::Distance(0.), vec![P(a), P(b)]),
                None => (K::Radius(0.), parts.clone()),
            },
            [E(l), E(m)] => {
                let ((a, b), (c, d)) = (line(*l)?, line(*m)?);
                let pos = |id| Some(self.point(id)?.pos);
                let (u, v) = (unit(pos(a)?, pos(b)?)?, unit(pos(c)?, pos(d)?)?);
                if (u.0 * v.1 - u.1 * v.0).abs() <= 1e-6 {
                    (K::Distance(0.), vec![E(*l), P(c)])
                } else {
                    (K::Angle(0.), parts.clone())
                }
            }
            _ => (K::Distance(0.), parts.clone()),
        };
        crate::check_refs(&kind, &refs, self).ok()?;
        let kind = kind.with_value(measure(self, &kind, &refs)?);
        Some(Dimension { kind, refs })
    }

    /// Test the present size without temporary locks. Keep all projections.
    pub fn is_fixed(&self, kind: &K, refs: &[Ref]) -> Result<bool, SketchError> {
        crate::check_refs(kind, refs, self)?;
        let value = measure(self, kind, refs).ok_or_else(|| value_error(kind))?;
        let kind = kind.with_value(value);
        if !kind.has_effect() {
            return Err(value_error(&kind));
        }
        let mut trial = self.without_locks();
        // An earlier file can use zero as a constraint ID.
        let id = (0..=self.constraints.len() as u64)
            .map(Id)
            .find(|&id| self.constraint(id).is_none())
            .ok_or(SketchError::BadValue(
                "The sketch has no free constraint ID.",
            ))?;
        trial.constraints.push(Constraint {
            id,
            kind,
            refs: refs.to_vec(),
            place: None,
            derived: false,
        });
        trial.fixed_by(&active(self), id, &mut crate::solver::Budget::command())
    }

    pub(crate) fn without_locks(&self) -> Self {
        let mut trial = self.clone();
        for e in &mut trial.elements {
            e.locked = false;
        }
        trial
    }

    fn fixed_by(
        &self,
        rules: &std::collections::BTreeSet<Id>,
        id: Id,
        budget: &mut crate::solver::Budget,
    ) -> Result<bool, SketchError> {
        use crate::solver::{degrees_of_freedom, separates};
        let refs = &self.constraint(id).ok_or(SketchError::NotFound(id))?.refs;
        let mut with = rules.clone();
        with.insert(id);
        Ok(
            degrees_of_freedom(self, &with, refs)? >= degrees_of_freedom(self, rules, refs)?
                && !separates(self, rules, id, budget)?,
        )
    }

    /// Give acting dimensions priority. Return each changed name and its new derived state.
    pub fn sort_dimensions(&mut self) -> Vec<(String, bool)> {
        self.sort_with_budget(&mut crate::solver::Budget::command())
    }

    fn sort_with_budget(&mut self, budget: &mut crate::solver::Budget) -> Vec<(String, bool)> {
        let mut trial = self.without_locks();
        let mut rules = std::collections::BTreeSet::new();
        let mut order = Vec::new();
        for (i, c) in self.constraints.iter().enumerate() {
            if c.derived || satisfied(self, c) {
                if c.kind.is_dimension() {
                    order.push(i);
                } else {
                    rules.insert(c.id);
                }
            }
        }
        order.sort_by_key(|&i| self.constraints[i].derived);
        let mut changes = Vec::new();
        for i in order {
            let old = &self.constraints[i];
            let Some(value) = measure(self, &old.kind, &old.refs) else {
                continue;
            };
            let measured = old.kind.with_value(value);
            if measured.check_value().is_err() {
                continue;
            }
            let c = &mut trial.constraints[i];
            if old.derived {
                c.kind = measured.clone();
                if !measured.has_effect() {
                    continue;
                }
                c.derived = false;
            }
            // A failed check must preserve the edit and the previous rule.
            let fixed = trial
                .fixed_by(&rules, old.id, budget)
                .unwrap_or(old.derived);
            let c = &mut trial.constraints[i];
            c.derived = fixed;
            if fixed {
                c.kind = measured;
            } else {
                rules.insert(c.id);
            }
            if fixed != old.derived {
                for name in crate::solver::names(self, &[old.id].into()) {
                    changes.push((name, fixed));
                }
            }
        }
        self.constraints = trial.constraints;
        changes
    }

    /// The constraint and projection IDs whose removal would free this size.
    /// An incomplete search gives no causes.
    pub fn fixing(&self, id: Id) -> Vec<Id> {
        self.fixing_with_budget(id, &mut crate::solver::Budget::command())
            .unwrap_or_default()
    }

    fn fixing_with_budget(
        &self,
        id: Id,
        budget: &mut crate::solver::Budget,
    ) -> Result<Vec<Id>, SketchError> {
        let mut trial = self.without_locks();
        let Some(c) = trial
            .constraints
            .iter_mut()
            .find(|c| c.id == id && c.derived)
        else {
            return Ok(vec![]);
        };
        let Some(value) = measure(self, &c.kind, &c.refs) else {
            return Ok(vec![]);
        };
        c.kind = c.kind.with_value(value);
        c.derived = false;
        if !c.has_effect() {
            return Ok(vec![]);
        }
        let rules = active(self);
        let part = crate::solver::Part::new(self, &rules, &c.refs);
        let links = part
            .refs
            .iter()
            .filter_map(|r| match *r {
                Ref::Point(p) => self.point(p)?.link,
                Ref::Element(e) => self.element(e)?.link,
            })
            .collect::<std::collections::BTreeSet<_>>();
        let mut causes = Vec::new();
        for key in part.rules.iter().chain(&links) {
            budget.charge(
                2_000_000_u64.saturating_add(
                    (part.refs.len() as u64)
                        .saturating_pow(2)
                        .saturating_mul(32),
                ),
            )?;
            let mut without = rules.clone();
            let mut test = trial.clone();
            if !without.remove(key) {
                for p in test.points.iter_mut().filter(|p| p.link == Some(*key)) {
                    p.link = None;
                }
                for e in test.elements.iter_mut().filter(|e| e.link == Some(*key)) {
                    e.link = None;
                }
            }
            if !test.fixed_by(&without, id, budget)? {
                causes.push(*key);
            }
        }
        Ok(causes)
    }

    /// Adds a dimension and moves the geometry to its value, as one change. A refusal
    /// keeps the sketch and the next id.
    pub fn add_dimension(
        &mut self,
        ids: &mut Ids,
        kind: K,
        refs: Vec<Ref>,
        place: Option<[f64; 2]>,
    ) -> Result<Id, SketchError> {
        if !kind.is_dimension() || !kind.has_effect() {
            return Err(value_error(&kind));
        }
        if place.is_some_and(|p| !p.iter().all(|v| v.is_finite())) {
            return Err(BAD_PLACE);
        }
        if ids.next == u64::MAX {
            return Err(SketchError::BadValue(
                "The project has no space for a new ID.",
            ));
        }
        let derived = self.is_fixed(&kind, &refs)?;
        let kind = if derived {
            kind.with_value(measure(self, &kind, &refs).ok_or_else(|| value_error(&kind))?)
        } else {
            kind
        };
        let (mut next, mut next_ids) = (self.clone(), ids.clone());
        let rules = active(self);
        let hold = *refs.first().ok_or(SketchError::WrongRefs(kind.clone()))?;
        let id = next.add_constraint(&mut next_ids, kind, refs)?;
        if let Some(c) = next.constraints.last_mut() {
            c.place = place;
            c.derived = derived;
        }
        if !derived {
            self.enforce(&mut next, &rules, id, hold)?;
        }
        *self = next;
        *ids = next_ids;
        Ok(id)
    }

    /// The dimension `id`, if no locked element uses it.
    fn free_dimension(&self, id: Id) -> Result<&Constraint, SketchError> {
        let c = self.constraint(id).ok_or(SketchError::NotFound(id))?;
        if !c.kind.accepts_place() {
            return Err(value_error(&c.kind));
        }
        if self.constraint_locked(c) {
            return Err(SketchError::BadValue(
                "A locked element uses this constraint.",
            ));
        }
        Ok(c)
    }

    /// Gives the dimension `id` a new stored value and moves the geometry. It also applies a
    /// value that was "Not satisfied" before.
    pub fn set_dimension(&mut self, id: Id, value: f64) -> Result<(), SketchError> {
        let c = self.free_dimension(id)?;
        if matches!(c.kind, K::Polygon { .. }) {
            return self.set_polygon_diameter(id, value);
        }
        if c.derived {
            return Err(SketchError::BadValue(
                "A derived dimension cannot control the geometry.",
            ));
        }
        let kind = c.kind.with_value(value);
        if !kind.has_effect() {
            return Err(value_error(&kind));
        }
        if kind == c.kind && satisfied(self, c) {
            return Ok(());
        }
        let hold = *c.refs.first().ok_or(SketchError::NotFound(id))?;
        let mut rules = active(self);
        rules.remove(&id);
        let mut next = self.clone();
        if let Some(c) = next.constraints.iter_mut().find(|c| c.id == id) {
            c.kind = kind;
        }
        self.enforce(&mut next, &rules, id, hold)?;
        *self = next;
        Ok(())
    }

    /// Moves only the dimension. An angle keeps the signs of its position, so that a drag
    /// stops at a line and cannot change to the supplement.
    pub fn place_dimension(&mut self, id: Id, mut place: [f64; 2]) -> Result<(), SketchError> {
        if !place.iter().all(|v| v.is_finite()) {
            return Err(BAD_PLACE);
        }
        let c = self.free_dimension(id)?;
        if matches!(c.kind, K::Angle(_)) {
            let old = c.place.unwrap_or([OFFSET; 2]);
            for (new, old) in place.iter_mut().zip(old) {
                *new = if old < 0. {
                    new.min(-1e-6)
                } else {
                    new.max(1e-6)
                };
            }
        }
        if let Some(c) = self.constraints.iter_mut().find(|c| c.id == id) {
            c.place = Some(place);
        }
        Ok(())
    }

    /// The stored position of a dimension text at `at`. `None` for an angle of parallel lines.
    pub fn dimension_place(&self, c: &Constraint, at: Point) -> Option<[f64; 2]> {
        let (origin, x, y) = frame(self, c)?;
        let det = x.0 * y.1 - x.1 * y.0;
        if det.abs() <= 1e-9 {
            return None;
        }
        let (dx, dy) = (at.x - origin.x, at.y - origin.y);
        Some([(dx * y.1 - dy * y.0) / det, (x.0 * dy - x.1 * dx) / det])
    }

    /// The drawing of a dimension. `c` can be a preview that is not in the sketch.
    pub fn dimension_layout(&self, c: &Constraint) -> Option<DimensionLayout> {
        layout(self, c)
    }

    /// The value that the user sees: a diameter for a circle, or the supplement of an angle.
    pub fn shown_value(&self, c: &Constraint) -> Option<f64> {
        Some(convert(self, c, current_value(self, c)?, 2.))
    }

    /// The stored value for the value that the user typed.
    pub fn stored_value(&self, c: &Constraint, shown: f64) -> f64 {
        convert(self, c, shown, 0.5)
    }
}

fn line_ends(g: &impl Lookup, id: Id) -> Option<[Point; 2]> {
    match g.element(id)?.shape {
        Shape::Line { a, b } => Some([g.point(a)?.pos, g.point(b)?.pos]),
        _ => None,
    }
}

/// The centre and the radius of a circle or an arc. `true` for a circle.
fn round(g: &impl Lookup, id: Id) -> Option<(Point, f64, bool)> {
    match g.element(id)?.shape {
        Shape::Circle { center, radius } => Some((g.point(center)?.pos, radius, true)),
        Shape::Arc { center, start, .. } => {
            let c = g.point(center)?.pos;
            Some((c, c.distance(g.point(start)?.pos), false))
        }
        _ => None,
    }
}

/// The two points of a distance, from the first part to the second part.
fn measured(g: &impl Lookup, c: &Constraint) -> Option<[Point; 2]> {
    use Ref::{Element as E, Point as P};
    let pos = |id| Some(g.point(id)?.pos);
    match c.refs.as_slice() {
        [P(a), P(b)] => Some([pos(*a)?, pos(*b)?]),
        [P(p), E(l)] => {
            let p = pos(*p)?;
            Some([p, foot(p, line_ends(g, *l)?).0])
        }
        [E(l), P(p)] => {
            let p = pos(*p)?;
            Some([foot(p, line_ends(g, *l)?).0, p])
        }
        _ => None,
    }
}

/// The origin and the two axes of the position (data-model.md, "Meaning of `place`").
#[allow(clippy::type_complexity)]
fn frame(g: &impl Lookup, c: &Constraint) -> Option<(Point, (f64, f64), (f64, f64))> {
    match (&c.kind, c.refs.as_slice()) {
        (K::Distance(_), refs) => {
            let [a, b] = measured(g, c)?;
            let (x, y) = unit(a, b).or_else(|| {
                // A distance of 0 to a line has the direction of its normal.
                let line = refs.iter().find_map(|r| match *r {
                    Ref::Element(l) => line_ends(g, l),
                    Ref::Point(_) => None,
                });
                Some(
                    line.and_then(|[s, t]| unit(s, t))
                        .map_or((1., 0.), |(x, y)| (-y, x)),
                )
            })?;
            let middle = Point::new((a.x + b.x) / 2., (a.y + b.y) / 2.);
            Some((middle, (x, y), (-y, x)))
        }
        (K::Radius(_), [Ref::Element(e)]) | (K::Polygon { .. }, [Ref::Element(e), ..]) => {
            Some((round(g, *e)?.0, (1., 0.), (0., 1.)))
        }
        (K::Angle(_), [Ref::Element(l), Ref::Element(m)]) => {
            let ([a, b], [s, t]) = (line_ends(g, *l)?, line_ends(g, *m)?);
            let (u, v) = (unit(a, b)?, unit(s, t)?);
            let cross = u.0 * v.1 - u.1 * v.0;
            // Parallel lines have no intersection. Use the start of the second line.
            let origin = if cross.abs() <= 1e-9 {
                s
            } else {
                along(a, u, ((s.x - a.x) * v.1 - (s.y - a.y) * v.0) / cross)
            };
            Some((origin, u, v))
        }
        _ => None,
    }
}

fn place_of(g: &impl Lookup, c: &Constraint) -> Option<[f64; 2]> {
    if c.place.is_some() {
        return c.place;
    }
    Some(match (&c.kind, c.refs.as_slice()) {
        (K::Radius(_), [Ref::Element(e)]) | (K::Polygon { .. }, [Ref::Element(e), ..]) => {
            [(round(g, *e)?.1 + OFFSET) * std::f64::consts::FRAC_1_SQRT_2; 2]
        }
        (K::Angle(_), _) => [OFFSET; 2],
        _ => [0., OFFSET],
    })
}

/// The stored value of a dimension that shows `shown`. The same rule gives the shown
/// value from the stored value, except for the factor of a diameter.
fn convert(g: &impl Lookup, c: &Constraint, value: f64, diameter: f64) -> f64 {
    match (&c.kind, c.refs.as_slice()) {
        (K::Radius(_), [Ref::Element(e)]) if round(g, *e).is_some_and(|r| r.2) => value * diameter,
        (K::Angle(_), _) if c.place.is_some_and(|[a, b]| (a < 0.) != (b < 0.)) => 180. - value,
        _ => value,
    }
}

fn current_value(g: &impl Lookup, c: &Constraint) -> Option<f64> {
    if let (K::Polygon { .. }, Some(Ref::Element(id))) = (&c.kind, c.refs.first()) {
        return Some(round(g, *id)?.1 * 2.);
    }
    if c.derived {
        measure(g, &c.kind, &c.refs)
    } else {
        c.kind.value()
    }
}

/// The drawing of a dimension. `c` can be a preview that is not in the sketch.
fn layout(g: &impl Lookup, c: &Constraint) -> Option<DimensionLayout> {
    let (origin, x, y) = frame(g, c)?;
    let [p, q] = place_of(g, c)?;
    let text = along(along(origin, x, p), y, q);
    let value = convert(g, c, current_value(g, c)?, 2.);
    let mut extensions = Vec::new();
    let (curve, arrows) = match (&c.kind, c.refs.as_slice()) {
        (K::Distance(_), refs) => {
            let [a, b] = measured(g, c)?;
            let half = a.distance(b) / 2.;
            let ends = [along(a, y, q), along(b, y, q)];
            extensions.extend([[a, ends[0]], [b, ends[1]]]);
            // A distance to a line is to the infinite line.
            for r in refs {
                if let Ref::Element(l) = *r {
                    let at = if c.refs.first() == Some(r) { a } else { b };
                    extensions.extend(extension(at, line_ends(g, l)?));
                }
            }
            let on = along(origin, y, q);
            let line = [along(on, x, p.min(-half)), along(on, x, p.max(half))];
            let arrows = vec![(ends[0], (-x.0, -x.1)), (ends[1], x)];
            (DimensionCurve::Line(line), arrows)
        }
        (K::Radius(_), [Ref::Element(e)]) | (K::Polygon { .. }, [Ref::Element(e), ..]) => {
            let (center, radius, circle) = round(g, *e)?;
            let d = unit(center, text).unwrap_or((1., 0.));
            let from = along(center, d, if circle { -radius } else { 0. });
            let to = along(center, d, center.distance(text).max(radius));
            let mut arrows = vec![(along(center, d, radius), d)];
            if circle {
                arrows.push((from, (-d.0, -d.1)));
            }
            (DimensionCurve::Line([from, to]), arrows)
        }
        (K::Angle(_), [Ref::Element(l), Ref::Element(m)]) => {
            let radius = origin.distance(text);
            let side = |d: (f64, f64), s: f64| if s < 0. { (-d.0, -d.1) } else { d };
            let (a, b) = (side(x, p), side(y, q));
            let from = a.1.atan2(a.0).to_degrees();
            let turn = (b.1.atan2(b.0).to_degrees() - from + 180.).rem_euclid(360.) - 180.;
            let way = if turn < 0. { -1. } else { 1. };
            let ends = [along(origin, a, radius), along(origin, b, radius)];
            for (end, line) in ends.into_iter().zip([*l, *m]) {
                extensions.extend(extension(end, line_ends(g, line)?));
            }
            let arrows = vec![
                (ends[0], (way * a.1, -way * a.0)),
                (ends[1], (-way * b.1, way * b.0)),
            ];
            let arc = DimensionCurve::Arc {
                center: origin,
                radius,
                start_deg: if turn < 0. { from + turn } else { from },
                sweep_deg: turn.abs(),
            };
            (arc, arrows)
        }
        _ => return None,
    };
    Some(DimensionLayout {
        extensions,
        curve,
        arrows,
        text,
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Ref::{Element as E, Point as P};

    /// Two lines from the origin along x and y, a parallel line, a circle, an arc and a point.
    struct Fix {
        g: Geometry,
        ids: Ids,
        p: Vec<Id>,
        /// Base, up, parallel, circle, arc, point element.
        e: Vec<Id>,
    }

    fn fix() -> Fix {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let p: Vec<_> = [
            (0., 0.),
            (10., 0.),
            (0., 10.),
            (2., 4.),
            (12., 4.),
            (30., 0.),
            (33., 0.),
            (30., 3.),
            (5., 7.),
        ]
        .into_iter()
        .map(|(x, y)| g.add_point(&mut ids, Point::new(x, y)).unwrap())
        .collect();
        let e = [
            Shape::Line { a: p[0], b: p[1] },
            Shape::Line { a: p[0], b: p[2] },
            Shape::Line { a: p[3], b: p[4] },
            Shape::Circle {
                center: p[5],
                radius: 2.,
            },
            Shape::Arc {
                center: p[5],
                start: p[6],
                end: p[7],
            },
            Shape::Point { p: p[8] },
        ]
        .into_iter()
        .map(|s| g.add_element(&mut ids, "", s).unwrap())
        .collect();
        Fix { g, ids, p, e }
    }

    fn probe(d: &Dimension, place: Option<[f64; 2]>) -> Constraint {
        Constraint {
            derived: false,
            id: Id(0),
            kind: d.kind.clone(),
            refs: d.refs.clone(),
            place,
        }
    }

    #[test]
    fn each_row_of_the_table() {
        let f = fix();
        let [base, up, parallel, circle, arc, point] = f.e[..] else {
            panic!()
        };
        let p = |i: usize| P(f.p[i]);
        let rows = [
            (vec![E(base)], K::Distance(10.), vec![p(0), p(1)]),
            (
                vec![p(1), p(2)],
                K::Distance(200_f64.sqrt()),
                vec![p(1), p(2)],
            ),
            (vec![p(3), E(base)], K::Distance(4.), vec![p(3), E(base)]),
            (
                vec![E(base), E(point)],
                K::Distance(7.),
                vec![E(base), p(8)],
            ),
            (
                vec![E(base), E(parallel)],
                K::Distance(4.),
                vec![E(base), p(3)],
            ),
            (vec![E(base), E(up)], K::Angle(90.), vec![E(base), E(up)]),
            (vec![E(circle)], K::Radius(2.), vec![E(circle)]),
            (vec![E(arc)], K::Radius(3.), vec![E(arc)]),
            (vec![E(circle), p(0)], K::Distance(30.), vec![p(5), p(0)]),
            (vec![E(base), E(arc)], K::Distance(0.), vec![E(base), p(5)]),
        ];
        for (parts, kind, refs) in rows {
            let d = f.g.dimension_of(&parts).unwrap();
            assert_eq!(d, Dimension { kind, refs }, "{parts:?}");
        }
        for parts in [
            vec![p(0)],
            vec![p(0), p(0)],
            vec![E(circle), E(circle)],
            vec![],
        ] {
            assert_eq!(f.g.dimension_of(&parts), None, "{parts:?}");
        }
    }

    #[test]
    fn layout_of_each_type_without_and_with_a_position() {
        let f = fix();
        let [base, up, _, circle, arc, _] = f.e[..] else {
            panic!()
        };
        let layout = |parts: &[Ref], place| {
            let d = f.g.dimension_of(parts).unwrap();
            f.g.dimension_layout(&probe(&d, place)).unwrap()
        };
        let length = layout(&[E(base)], None);
        assert_eq!(length.text, Point::new(5., 8.));
        assert_eq!(
            length.curve,
            DimensionCurve::Line([Point::new(0., 8.), Point::new(10., 8.)])
        );
        assert_eq!(length.extensions.len(), 2);

        // A diameter has two arrows, a radius has one.
        let diameter = layout(&[E(circle)], None);
        assert_eq!((diameter.value, diameter.arrows.len()), (4., 2));
        assert!((diameter.text.distance(Point::new(30., 0.)) - 10.).abs() < 1e-9);
        let radius = layout(&[E(arc)], None);
        assert_eq!((radius.value, radius.arrows.len()), (3., 1));

        // Equal signs give the angle, different signs give its supplement.
        for (place, sweep) in [([3., 3.], 90.), ([-3., -3.], 90.), ([-3., 3.], 90.)] {
            let angle = layout(&[E(base), E(up)], Some(place));
            let DimensionCurve::Arc { sweep_deg, .. } = angle.curve else {
                panic!()
            };
            assert!((sweep_deg - sweep).abs() < 1e-9);
            assert_eq!(angle.text, Point::new(place[0], place[1]));
        }
    }

    #[test]
    fn the_position_gives_the_supplement_and_the_place_is_its_inverse() {
        let mut f = fix();
        let base = f.e[0];
        let (a, b) = (
            f.p[0],
            f.g.add_point(&mut f.ids, Point::new(8., 6.)).unwrap(),
        );
        let slope =
            f.g.add_element(&mut f.ids, "", Shape::Line { a, b })
                .unwrap();
        let d = f.g.dimension_of(&[E(base), E(slope)]).unwrap();
        let K::Angle(value) = d.kind else { panic!() };
        for (at, shown) in [
            (Point::new(9., 2.), value),
            (Point::new(-2., 5.), 180. - value),
        ] {
            let mut c = probe(&d, None);
            c.place = f.g.dimension_place(&c, at);
            let layout = f.g.dimension_layout(&c).unwrap();
            assert!(layout.text.distance(at) < 1e-9);
            assert!(
                (layout.value - shown).abs() < 1e-9,
                "{at:?} {}",
                layout.value
            );
            assert!((f.g.stored_value(&c, shown) - value).abs() < 1e-9);
            let DimensionCurve::Arc { sweep_deg, .. } = layout.curve else {
                panic!()
            };
            assert!((sweep_deg - shown).abs() < 1e-9);
        }
    }

    #[test]
    fn add_change_and_move() {
        let mut f = fix();
        let d = f.g.dimension_of(&[E(f.e[0])]).unwrap();
        let before = f.g.points.clone();
        let id =
            f.g.add_dimension(&mut f.ids, d.kind, d.refs, Some([1., 2.]))
                .unwrap();
        assert_eq!(f.g.points, before);
        f.g.set_dimension(id, 20.).unwrap();
        let end = f.g.point(f.p[1]).unwrap().pos;
        assert!(end.distance(Point::new(20., 0.)) <= 1e-6);
        let points = f.g.points.clone();
        f.g.place_dimension(id, [3., -4.]).unwrap();
        assert_eq!(f.g.constraint(id).unwrap().place, Some([3., -4.]));
        assert_eq!(f.g.points, points);

        let angle = f.g.dimension_of(&[E(f.e[0]), E(f.e[1])]).unwrap();
        let id =
            f.g.add_dimension(&mut f.ids, angle.kind, angle.refs, Some([3., 3.]))
                .unwrap();
        f.g.place_dimension(id, [-5., 2.]).unwrap();
        assert_eq!(f.g.constraint(id).unwrap().place, Some([1e-6, 2.]));

        let kept = (f.g.clone(), f.ids.clone());
        for (value, text) in [(0., "more than 0"), (180., "less than 180")] {
            let why = f.g.set_dimension(id, value).unwrap_err().to_string();
            assert!(why.contains(text), "{why}");
        }
        assert!(f.g.place_dimension(id, [f64::NAN, 0.]).is_err());
        f.g.element_mut(f.e[0]).unwrap().locked = true;
        assert!(f.g.set_dimension(id, 45.).is_err());
        assert!(f.g.place_dimension(id, [1., 1.]).is_err());
        f.g.element_mut(f.e[0]).unwrap().locked = false;
        assert_eq!((f.g, f.ids), kept);
    }

    #[test]
    fn a_copy_keeps_the_position() {
        let mut f = fix();
        let d = f.g.dimension_of(&[E(f.e[0])]).unwrap();
        f.g.add_dimension(&mut f.ids, d.kind, d.refs, Some([1., 2.]))
            .unwrap();
        let copy = f.g.extract(&[f.e[0]]);
        let mut other = Geometry::default();
        other.insert(&mut f.ids, &copy).unwrap();
        assert_eq!(other.constraints[0].place, Some([1., 2.]));
    }

    /// A rectangle of 4 mm by 3 mm with its axis constraints.
    fn rectangle() -> (Geometry, Ids, [Ref; 4], [Ref; 4]) {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        g.add_rectangle(
            &mut ids,
            crate::LineEnd::New(Point::default()),
            Point::new(4., 3.),
        )
        .unwrap();
        let p = std::array::from_fn(|i| P(g.points[i].id));
        let e = std::array::from_fn(|i| E(g.elements[i].id));
        for (i, e) in g.elements.iter_mut().take(4).enumerate() {
            e.name = format!("Side {}", i + 1);
        }
        (g, ids, p, e)
    }

    #[test]
    fn a_failed_check_keeps_the_rule_and_checks_the_next_dimension() {
        let (mut g, mut ids, [a, b, c, d], _) = rectangle();
        let width = g
            .add_constraint(&mut ids, K::Distance(4.), vec![a, b])
            .unwrap();
        let opposite = g
            .add_constraint(&mut ids, K::Distance(4.), vec![d, c])
            .unwrap();
        let height = g
            .add_constraint(&mut ids, K::Distance(3.), vec![b, c])
            .unwrap();
        g.constraints.last_mut().unwrap().derived = true;
        let mut budget = crate::solver::Budget::command();
        budget.charge(10_000_000_000).unwrap();
        let mut rules = active(&g);
        rules.remove(&opposite);
        assert_eq!(
            g.fixed_by(&rules, opposite, &mut budget),
            Err(crate::solver::WORK_LIMIT)
        );
        assert_eq!(g.sort_with_budget(&mut budget).len(), 1);
        assert!(active(&g).is_superset(&[width, opposite, height].into()));
    }

    #[test]
    fn a_refused_value_names_the_cause_and_changes_nothing() {
        let (mut g, mut ids, [a, b, c, d], _) = rectangle();
        let width = g
            .add_dimension(&mut ids, K::Distance(4.), vec![a, b], None)
            .unwrap();
        let before = g.points.clone();
        let counts = g.index().constraint_counts();
        let other = g
            .add_dimension(&mut ids, K::Distance(6.), vec![d, c], None)
            .unwrap();
        assert_eq!(g.points, before);
        assert!(g.constraint(other).unwrap().derived);
        assert_eq!(g.index().constraint_counts(), counts);
        assert!(g.set_dimension(other, 6.).is_err());
        g.set_dimension(width, 6.).unwrap();
        let label = g.constraint(other).unwrap();
        assert_eq!(g.shown_value(label), Some(6.));
        assert_eq!(g.dimension_layout(label).unwrap().value, 6.);
        g.set_dimension(width, 4.).unwrap();
        // A changed value: the diagonal cannot be shorter than the width.
        let diagonal = g
            .add_dimension(&mut ids, K::Distance(5.), vec![a, c], None)
            .unwrap();
        let before = g.clone();
        let SketchError::ConstraintRefused {
            constraints, text, ..
        } = g.set_dimension(diagonal, 3.).unwrap_err()
        else {
            panic!()
        };
        assert!(constraints.contains(&width), "{text}");
        assert!(
            text.contains("Distance (Side 1 start, Side 1 end)"),
            "{text}"
        );
        assert_eq!(g, before);
        g.set_dimension(diagonal, 8.).unwrap();
        assert!(g.constraints.iter().all(|c| c.derived || satisfied(&g, c)));
    }

    #[test]
    fn locks_refuse_a_value_and_projections_give_a_derived_dimension() {
        for projected in [false, true] {
            let (mut g, mut ids) = (Geometry::default(), Ids::default());
            let line = if projected {
                g.add_projection(
                    &mut ids,
                    Id(90),
                    E(Id(91)),
                    &[Point::default(), Point::new(4., 0.)],
                    Some(&Shape::Line {
                        a: Id(92),
                        b: Id(93),
                    }),
                    "Base",
                )
                .unwrap();
                g.elements[0].id
            } else {
                let line = g
                    .add_line(&mut ids, Point::default(), Point::new(4., 0.))
                    .unwrap();
                g.element_mut(line).unwrap().locked = true;
                g.element_mut(line).unwrap().name = "Base".into();
                line
            };
            let before = g.clone();
            let refs = g.dimension_of(&[E(line)]).unwrap().refs;
            if projected {
                let id = g
                    .add_dimension(&mut ids, K::Distance(9.), refs, None)
                    .unwrap();
                assert!(g.constraint(id).unwrap().derived);
                assert_eq!(g.points, before.points);
                continue;
            }
            let why = g
                .add_dimension(&mut ids, K::Distance(9.), refs, None)
                .unwrap_err()
                .to_string();
            assert!(why.contains("element is locked: Base"), "{why}");
            assert_eq!(g, before);
        }
    }

    #[test]
    fn a_typed_radius_cannot_change_a_dimension() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let circle = g.add_circle(&mut ids, Point::default(), 3.).unwrap();
        g.element_mut(circle).unwrap().name = "Circle 1".into();
        let id = g
            .add_dimension(&mut ids, K::Radius(4.), vec![E(circle)], None)
            .unwrap();
        let before = g.clone();
        let mut shape = g.element(circle).unwrap().shape.clone();
        if let Shape::Circle { radius, .. } = &mut shape {
            *radius = 6.;
        }
        let why = g.set_shape(circle, shape.clone()).unwrap_err();
        assert_eq!(
            why.to_string(),
            "The dimension Radius (Circle 1) controls this radius."
        );
        assert_eq!(g, before);
        g.delete_constraint(&mut crate::Ids::default(), id).unwrap();
        g.set_shape(circle, shape).unwrap();
    }
}

#[cfg(test)]
#[test]
fn the_polygon_dimension_moves_and_accepts_a_diameter_with_a_lock() {
    let (mut g, mut ids) = (Geometry::default(), crate::Ids::default());
    g.add_polygon(
        &mut ids,
        Point::new(1., 2.),
        Point::new(11., 2.),
        6,
        crate::PolygonCircle::Outer,
    )
    .unwrap();
    let id = g.constraints[0].id;
    g.set_polygon_lock(id, true).unwrap();
    let at = Point::new(5., 18.);
    let place = g.dimension_place(&g.constraints[0], at).unwrap();
    g.place_dimension(id, place).unwrap();
    g.set_dimension(id, 24.).unwrap();
    let c = &g.constraints[0];
    assert!(matches!(c.kind, K::Polygon { locked: true, .. }));
    let layout = g.dimension_layout(c).unwrap();
    assert_eq!(layout.text, at);
    assert_eq!(layout.value, 24.);
}
