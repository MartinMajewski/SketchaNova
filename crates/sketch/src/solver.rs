//! The constraint solver for one connected part of a sketch (specification 033).
use crate::linalg::{Mat, rref, solve};
use crate::{Constraint, ConstraintKind as K, Geometry, Id, Ref, Shape, SketchError};
use sketchanova_geom::Point;
use std::collections::{BTreeMap as Map, BTreeSet as Set, VecDeque};
use std::f64::consts::TAU;

const ACCEPT: f64 = 1e-6;
const CONFLICT: SketchError =
    SketchError::BadValue("The geometry cannot satisfy these constraints.");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Var {
    X(Id),
    Y(Id),
    Radius(Id),
}
use Var::*;

/// The solver reads geometry directly. Bulk display queries use the sketch index.
pub(crate) trait Lookup {
    fn constraints(&self) -> &[Constraint];
    fn element(&self, id: Id) -> Option<&crate::Element>;
    fn point(&self, id: Id) -> Option<&crate::SketchPoint>;
}

impl Lookup for Geometry {
    fn constraints(&self) -> &[Constraint] {
        &self.constraints
    }
    fn element(&self, id: Id) -> Option<&crate::Element> {
        self.element(id)
    }
    fn point(&self, id: Id) -> Option<&crate::SketchPoint> {
        self.point(id)
    }
}

impl Lookup for crate::Index<'_> {
    fn constraints(&self) -> &[Constraint] {
        &self.geometry.constraints
    }
    fn element(&self, id: Id) -> Option<&crate::Element> {
        self.element(id)
    }
    fn point(&self, id: Id) -> Option<&crate::SketchPoint> {
        self.geometry.point(id)
    }
}

impl Var {
    fn reference(self) -> Ref {
        match self {
            X(p) | Y(p) => Ref::Point(p),
            Radius(e) => Ref::Element(e),
        }
    }
    fn value(self, g: &impl Lookup) -> Option<f64> {
        match self {
            X(p) => Some(g.point(p)?.pos.x),
            Y(p) => Some(g.point(p)?.pos.y),
            Radius(e) => match g.element(e)?.shape {
                Shape::Circle { radius, .. } => Some(radius),
                _ => None,
            },
        }
    }
}

#[derive(Default)]
struct Joints(Map<Id, Id>);
impl Joints {
    fn root(&self, mut p: Id) -> Id {
        while let Some(&next) = self.0.get(&p) {
            p = next
        }
        p
    }
    fn connect(&mut self, a: Id, b: Id) {
        let (u, v) = (self.root(a), self.root(b));
        if u != v {
            self.0.insert(u.max(v), u.min(v));
        }
    }
    fn add(&mut self, c: &Constraint) {
        if let (K::Coincident, [Ref::Point(a), Ref::Point(b)]) = (&c.kind, c.refs.as_slice()) {
            self.connect(*a, *b)
        }
    }
    fn shared(&self, first: [Id; 2], second: [Id; 2]) -> Option<[Id; 2]> {
        for p in first {
            for q in second {
                if self.root(p) == self.root(q) {
                    return Some([p, q]);
                }
            }
        }
        None
    }
    fn chord(&self, g: &impl Lookup, a: Id, b: Id) -> bool {
        let ends = |id| g.element(id).and_then(|e| e.shape.ends());
        let (Some([p, q]), Some([s, t])) = (ends(a), ends(b)) else {
            return false;
        };
        let separate = |x, y| {
            g.point(x)
                .zip(g.point(y))
                .is_some_and(|(x, y)| x.pos.distance(y.pos) > ACCEPT)
        };
        if !separate(p, q) || !separate(s, t) {
            return false;
        }
        let [p, q, s, t] = [p, q, s, t].map(|p| self.root(p));
        (p == s && q == t) || (p == t && q == s)
    }
}
fn present_joints(g: &impl Lookup, first: [Id; 2], second: [Id; 2]) -> Joints {
    let mut joints = Joints::default();
    if first.iter().any(|&a| {
        second.iter().any(|&b| {
            a != b
                && g.point(a)
                    .zip(g.point(b))
                    .is_some_and(|(p, q)| p.pos.distance(q.pos) <= ACCEPT)
        })
    }) {
        for c in g.constraints().iter().filter(|c| {
            c.kind == K::Coincident
                && matches!(c.refs.as_slice(), [Ref::Point(_), Ref::Point(_)])
                && satisfied(g, c)
        }) {
            joints.add(c)
        }
    }
    joints
}
fn common_end(g: &impl Lookup, a: Id, b: Id) -> Option<[Id; 2]> {
    let first = g.element(a)?.shape.ends()?;
    let second = g.element(b)?.shape.ends()?;
    present_joints(g, first, second).shared(first, second)
}

fn line(g: &impl Lookup, id: Id) -> Option<[Id; 2]> {
    if let Shape::Line { a, b } = g.element(id)?.shape {
        Some([a, b])
    } else {
        None
    }
}

fn equal(g: &impl Lookup, c: &Constraint) -> Option<Vec<(Var, Var)>> {
    if let (K::Equal, [Ref::Element(a), Ref::Element(b)]) = (&c.kind, c.refs.as_slice()) {
        Radius(*a).value(g)?;
        Radius(*b).value(g)?;
        return Some(vec![(Radius(*a), Radius(*b))]);
    }
    let [a, b] = match c.refs.as_slice() {
        [Ref::Point(a), Ref::Point(b)] => [*a, *b],
        [Ref::Element(e)] => line(g, *e)?,
        _ => return None,
    };
    match c.kind {
        K::Horizontal => Some(vec![(Y(a), Y(b))]),
        K::Vertical => Some(vec![(X(a), X(b))]),
        K::Coincident => Some(vec![(X(a), X(b)), (Y(a), Y(b))]),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct Curve {
    center: Id,
    start: Option<Id>,
    radius: f64,
}

fn curve(g: &impl Lookup, id: Id) -> Option<Curve> {
    match g.element(id)?.shape {
        Shape::Circle { center, radius } => Some(Curve {
            center,
            start: None,
            radius,
        }),
        Shape::Arc { center, start, .. } => Some(Curve {
            center,
            start: Some(start),
            radius: g.point(center)?.pos.distance(g.point(start)?.pos),
        }),
        _ => None,
    }
}

impl Curve {
    fn append_radius(self, id: Id, vars: &mut Vec<Var>) {
        if let Some(p) = self.start {
            vars.extend([X(p), Y(p)])
        } else {
            vars.push(Radius(id))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Contact {
    Line(f64),
    Outside,
    Inside(f64),
}

impl Contact {
    fn distance(self, a: f64, b: f64) -> f64 {
        match self {
            Self::Line(sign) => sign * b,
            Self::Outside => a + b,
            Self::Inside(sign) => sign * (a - b),
        }
    }
}

fn contact(g: &impl Lookup, refs: &[Ref]) -> Option<Contact> {
    let [Ref::Element(a), Ref::Element(b)] = *refs else {
        return None;
    };
    let pos = |id| Some(g.point(id)?.pos);
    if let Some([s, t]) = line(g, a).or_else(|| line(g, b)) {
        let c = pos(curve(g, a).or_else(|| curve(g, b))?.center)?;
        let (p, q) = (pos(s)?, pos(t)?);
        let cross = (q.x - p.x) * (c.y - p.y) - (q.y - p.y) * (c.x - p.x);
        return Some(Contact::Line(if cross < 0. { -1. } else { 1. }));
    }
    let (u, v) = (curve(g, a)?, curve(g, b)?);
    let d = pos(u.center)?.distance(pos(v.center)?);
    if (u.radius - v.radius).abs() <= ACCEPT {
        (d > 0.).then_some(Contact::Outside)
    } else if d >= u.radius.max(v.radius) {
        Some(Contact::Outside)
    } else {
        Some(Contact::Inside((u.radius - v.radius).signum()))
    }
}

pub(crate) fn check_contact(g: &Geometry, refs: &[Ref]) -> Result<(), SketchError> {
    if let [Ref::Element(a), Ref::Element(b)] = *refs
        && let Some(first) = g.element(a).and_then(|e| e.shape.ends())
        && let Some(second) = g.element(b).and_then(|e| e.shape.ends())
        && present_joints(g, first, second).chord(g, a, b)
    {
        return Err(SketchError::BadValue(
            "Two elements with both ends in common cannot be tangent.",
        ));
    }
    if contact(g, refs).is_none() {
        return Err(SketchError::BadValue(
            "Two curves with the same centre and equal radii cannot have one point of contact.",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Rule {
    RotateX(f64, f64),
    RotateY(f64, f64),
    PolygonRadius(f64),
    TangentLine(f64, bool),
    TangentCurves(Contact, bool, bool),
    EqualLength,
    ParallelRadii,
    Perpendicular,
    Line,
    Circle,
    Arc,
    Direction(f64, f64),
    CentreX(f64),
    CentreY(f64),
    /// The distance between two points.
    Distance(f64),
    /// The distance from a line to a point. The sign gives the side.
    Offset(f64),
    Radius(f64),
    /// The turn from the first line to the second line, in radians. The sign gives the side.
    Angle(f64),
}

impl Rule {
    // Each pair of entries gives the coordinates of one point.
    fn error(self, v: &[f64; 8]) -> f64 {
        let p = |i: usize| Point::new(v[i], v[i + 1]);
        let (a, b) = (p(0), p(2));
        let c = p(4);
        let (x, y) = (b.x - a.x, b.y - a.y);
        match self {
            Self::TangentLine(sign, arc) => {
                let r = if arc { c.distance(p(6)) } else { v[6] };
                (x * (c.y - a.y) - y * (c.x - a.x)) / a.distance(b) - sign * r
            }
            Self::TangentCurves(contact, first_arc, second_arc) => {
                let r = if first_arc { a.distance(c) } else { v[4] };
                let i = if first_arc { 6 } else { 5 };
                let s = if second_arc { b.distance(p(i)) } else { v[i] };
                a.distance(b) - contact.distance(r, s)
            }
            Self::ParallelRadii => {
                let d = p(6);
                (x * (d.y - c.y) - y * (d.x - c.x)) / (a.distance(b) * c.distance(d))
            }
            Self::EqualLength => a.distance(b) - c.distance(p(6)),
            Self::Perpendicular => {
                let d = p(6);
                (x * (d.x - c.x) + y * (d.y - c.y)) / (a.distance(b) * c.distance(d))
            }
            Self::Line => (x * (c.y - a.y) - y * (c.x - a.x)) / a.distance(b),
            Self::RotateX(cos, sin) => a.x + x * cos - y * sin - c.x,
            Self::RotateY(cos, sin) => a.y + x * sin + y * cos - c.y,
            Self::PolygonRadius(factor) => a.distance(b) * factor - v[4],
            Self::Circle => a.distance(b) - v[4],
            Self::Arc => a.distance(b) - a.distance(c),
            Self::Direction(dx, dy) => dx * y - dy * x,
            Self::CentreX(k) => x * 0.5 - (c.y - b.y) * k + (c.x - a.x) * 0.5,
            Self::CentreY(k) => (b.y - a.y) * 0.5 + (c.y - a.y) * 0.5 + (c.x - b.x) * k,
            Self::Distance(value) => a.distance(b) - value,
            Self::Offset(value) => (x * (c.y - a.y) - y * (c.x - a.x)) / a.distance(b) - value,
            Self::Radius(value) => v[0] - value,
            Self::Angle(value) => {
                let d = p(6);
                let (u, w) = (d.x - c.x, d.y - c.y);
                let error = (x * w - y * u).atan2(x * u + y * w) - value;
                error - TAU * (error / TAU).round()
            }
        }
    }
}

type Equation = (Rule, Vec<Var>);
fn equation(g: &impl Lookup, c: &Constraint) -> Option<Vec<Equation>> {
    constraint_equations(g, c, None, None)
}
fn constraint_equations(
    g: &impl Lookup,
    c: &Constraint,
    joints: Option<&Joints>,
    part: Option<&Part>,
) -> Option<Vec<Equation>> {
    let K::Polygon { circle, .. } = c.kind else {
        return equation_for(g, c, joints, part).map(|eq| vec![eq]);
    };
    let p = crate::polygon::Parts::read(g, &c.refs)?;
    let turn = p.turn(g)?;
    let first = p.corners[0];
    let mut rows = Vec::with_capacity(2 * p.corners.len() - 1);
    let base = [X(p.center), Y(p.center), X(first), Y(first)];
    for (i, &id) in p.corners.iter().enumerate().skip(1) {
        let (sin, cos) = (turn * i as f64).sin_cos();
        let mut vars = base.to_vec();
        vars.extend([X(id), Y(id)]);
        rows.push((Rule::RotateX(cos, sin), vars.clone()));
        rows.push((Rule::RotateY(cos, sin), vars));
    }
    let mut vars = base.to_vec();
    vars.push(Radius(p.circle));
    rows.push((Rule::PolygonRadius(circle.factor(p.corners.len())), vars));
    Some(rows)
}
fn equation_for(
    g: &impl Lookup,
    c: &Constraint,
    joints: Option<&Joints>,
    part: Option<&Part>,
) -> Option<(Rule, Vec<Var>)> {
    use Ref::{Element, Point};
    let pair = |p| [X(p), Y(p)];
    // The sign of a side comes from the present geometry. Thus `satisfied` tests the value
    // without a sign, and a solution cannot change the side.
    let side = |rule: fn(f64) -> Rule, value: f64, vars: &[Var]| {
        let mut now = [0.; 8];
        for (slot, v) in now.iter_mut().zip(vars) {
            *slot = v.value(g)?;
        }
        let sign = if rule(0.).error(&now) < 0. { -1. } else { 1. };
        Some(rule(sign * value))
    };
    match (&c.kind, c.refs.as_slice()) {
        _ if !c.has_effect() => None,
        (K::Tangent, [Element(a), Element(b)]) => {
            let contact = part.map_or_else(|| contact(g, &c.refs), |p| p.contact(g, c))?;
            let mut shared = None;
            if let (Some(first), Some(second)) =
                (g.element(*a)?.shape.ends(), g.element(*b)?.shape.ends())
            {
                let present;
                let joints = if let Some(joints) = joints {
                    joints
                } else {
                    present = present_joints(g, first, second);
                    &present
                };
                if joints.chord(g, *a, *b) {
                    return None;
                }
                shared = joints.shared(first, second);
            }
            if let Some([p, q]) = shared {
                let direction = |id, end| line(g, id).or_else(|| Some([curve(g, id)?.center, end]));
                let vars = direction(*a, p)?
                    .into_iter()
                    .chain(direction(*b, q)?)
                    .flat_map(pair)
                    .collect();
                let rule = if matches!(contact, Contact::Line(_)) {
                    Rule::Perpendicular
                } else {
                    Rule::ParallelRadii
                };
                return Some((rule, vars));
            }
            tangent_distance(g, a, b, contact)
        }
        (K::Equal, [Element(a), Element(b)]) => {
            let segment = |id| match g.element(id)?.shape {
                Shape::Arc { center, start, .. } => Some([center, start]),
                _ => line(g, id),
            };
            match (segment(*a), segment(*b)) {
                (Some(u), Some(v)) => Some((
                    Rule::EqualLength,
                    u.into_iter().chain(v).flat_map(pair).collect(),
                )),
                (Some(u), None) | (None, Some(u)) => {
                    let circle = if segment(*a).is_none() { *a } else { *b };
                    Some((
                        Rule::Circle,
                        u.into_iter()
                            .flat_map(pair)
                            .chain([Radius(circle)])
                            .collect(),
                    ))
                }
                _ => None,
            }
        }
        (K::Distance(value), [Point(a), Point(b)]) => Some((
            Rule::Distance(*value),
            [*a, *b].into_iter().flat_map(pair).collect(),
        )),
        (K::Distance(value), [Point(p), Element(l)] | [Element(l), Point(p)]) => {
            let [a, b] = line(g, *l)?;
            let vars: Vec<_> = [a, b, *p].into_iter().flat_map(pair).collect();
            Some((side(Rule::Offset, *value, &vars)?, vars))
        }
        (K::Radius(value), [Element(e)]) => match g.element(*e)?.shape {
            Shape::Circle { .. } => Some((Rule::Radius(*value), vec![Radius(*e)])),
            Shape::Arc { center, start, .. } => Some((
                Rule::Distance(*value),
                [center, start].into_iter().flat_map(pair).collect(),
            )),
            _ => None,
        },
        (K::Angle(value), [Element(l), Element(m)]) => {
            let ends = line(g, *l)?.into_iter().chain(line(g, *m)?);
            let vars: Vec<_> = ends.flat_map(pair).collect();
            Some((side(Rule::Angle, value.to_radians(), &vars)?, vars))
        }
        (K::Perpendicular, [Element(l), Element(m)]) => Some((
            Rule::Perpendicular,
            line(g, *l)?
                .into_iter()
                .chain(line(g, *m)?)
                .flat_map(pair)
                .collect(),
        )),
        (K::Coincident, [Point(p), Element(e)]) => Some(match g.element(*e)?.shape {
            Shape::Line { a, b } => (Rule::Line, [a, b, *p].into_iter().flat_map(pair).collect()),
            Shape::Circle { center, .. } => (
                Rule::Circle,
                vec![X(center), Y(center), X(*p), Y(*p), Radius(*e)],
            ),
            Shape::Arc { center, start, .. } => (
                Rule::Arc,
                [center, *p, start].into_iter().flat_map(pair).collect(),
            ),
            _ => return None,
        }),
        _ => None,
    }
}

pub(crate) fn satisfied(g: &impl Lookup, c: &Constraint) -> bool {
    if !c.has_effect() || c.kind == K::Fixed {
        return c.has_effect();
    }
    if let (K::Coincident, [Ref::Point(a), Ref::Point(b)]) = (&c.kind, c.refs.as_slice()) {
        return g
            .point(*a)
            .zip(g.point(*b))
            .is_some_and(|(a, b)| a.pos.distance(b.pos) <= ACCEPT);
    }
    if let Some(pairs) = equal(g, c) {
        return pairs.iter().all(|&(a, b)| {
            a.value(g)
                .zip(b.value(g))
                .is_some_and(|(x, y)| (x - y).abs() <= ACCEPT)
        });
    }
    let accepts = |(rule, vars): (Rule, Vec<Var>)| {
        let mut values = [0.; 8];
        for (slot, v) in values.iter_mut().zip(vars) {
            let Some(value) = v.value(g) else {
                return false;
            };
            *slot = value;
        }
        rule.error(&values).abs() <= ACCEPT
    };
    let Some(eq) = equation(g, c) else {
        return false;
    };
    if let (K::Tangent, [Ref::Element(a), Ref::Element(b)]) = (&c.kind, c.refs.as_slice())
        && matches!(
            eq.first(),
            Some((Rule::Perpendicular | Rule::ParallelRadii, _))
        )
        && !contact(g, &c.refs)
            .and_then(|mode| tangent_distance(g, a, b, mode))
            .is_some_and(accepts)
    {
        return false;
    }
    eq.into_iter().all(accepts)
}

pub(crate) fn active(g: &Geometry) -> Set<Id> {
    g.constraints
        .iter()
        .filter(|c| satisfied(g, c))
        .map(|c| c.id)
        .collect()
}

#[derive(Default)]
pub(crate) struct Classes {
    joints: Joints,
    parent: Map<Var, Var>,
    fixed: Map<Var, f64>,
    upper: Map<Var, f64>,
    protected: Set<Var>,
}

fn full_turn(g: &Geometry, e: &crate::Element) -> bool {
    matches!(g.resolve(e),Some(crate::Entity::Arc{sweep_deg,..}) if sweep_deg>=360.)
}

impl Classes {
    pub(crate) fn new(g: &Geometry, rules: &Set<Id>) -> Result<Self, SketchError> {
        Self::build(g, rules, None)
    }
    pub(crate) fn local(g: &Geometry, part: &Part) -> Result<Self, SketchError> {
        Self::build(g, &part.rules, Some(&part.refs))
    }
    fn build(g: &Geometry, rules: &Set<Id>, refs: Option<&Set<Ref>>) -> Result<Self, SketchError> {
        let contains = |r| refs.is_none_or(|set| set.contains(&r));
        let mut classes = Self::default();
        for c in g.constraints.iter().filter(|c| rules.contains(&c.id)) {
            classes.joints.add(c);
            for (a, b) in equal(g, c).unwrap_or_default() {
                let (a, b) = (classes.root(a), classes.root(b));
                if a != b {
                    classes.parent.insert(a.max(b), a.min(b));
                }
            }
        }
        for e in g.elements.iter().filter(|e| contains(Ref::Element(e.id))) {
            if let Shape::Arc { start, end, .. } = e.shape
                && full_turn(g, e)
            {
                for (a, b) in [(X(start), X(end)), (Y(start), Y(end))] {
                    let (a, b) = (classes.root(a), classes.root(b));
                    if a != b {
                        classes.parent.insert(a.max(b), a.min(b));
                    }
                }
            }
        }
        for c in g.constraints.iter().filter(|c| rules.contains(&c.id)) {
            if let (K::Polygon { locked: true, .. }, Some(Ref::Element(id))) =
                (&c.kind, c.refs.first())
            {
                let v = Radius(*id);
                classes.pin(v, v.value(g).ok_or(CONFLICT)?)?;
            }
            if let (K::Fixed, [Ref::Point(id)]) = (&c.kind, c.refs.as_slice()) {
                let p = g.point(*id).ok_or(SketchError::NotFound(*id))?;
                classes.pin(X(*id), p.pos.x)?;
                classes.pin(Y(*id), p.pos.y)?;
            }
        }
        let index = g.index();
        for p in g.points.iter().filter(|p| contains(Ref::Point(p.id))) {
            if p.link.is_some() || index.locked_points.contains(&p.id) {
                classes.pin(X(p.id), p.pos.x)?;
                classes.pin(Y(p.id), p.pos.y)?;
            }
        }
        for e in g.elements.iter().filter(|e| contains(Ref::Element(e.id))) {
            if (e.link.is_some() || index.is_locked(e))
                && let Shape::Circle { radius, .. } = e.shape
            {
                classes.pin(Radius(e.id), radius)?;
            }
        }
        Ok(classes)
    }
    pub(crate) fn root(&self, mut v: Var) -> Var {
        while let Some(&next) = self.parent.get(&v) {
            v = next;
        }
        v
    }
    pub(crate) fn constant(&self, v: Var) -> bool {
        self.fixed.contains_key(&self.root(v))
    }
    pub(crate) fn constant_radius(&self, g: &Geometry, rules: &Set<Id>, id: Id) -> bool {
        if self.constant(Radius(id)) {
            return true;
        }
        let mut group = Joints::default();
        for c in &g.constraints {
            if let (K::Equal, [Ref::Element(a), Ref::Element(b)]) = (&c.kind, c.refs.as_slice())
                && rules.contains(&c.id)
            {
                group.connect(*a, *b);
            }
        }
        let root = group.root(id);
        let fixed = |p| self.constant(X(p)) && self.constant(Y(p));
        g.elements.iter().any(|e| {
            group.root(e.id) == root
                && match e.shape {
                    Shape::Circle { .. } => self.constant(Radius(e.id)),
                    Shape::Arc { center, start, end } => {
                        fixed(center) && (fixed(start) || fixed(end))
                    }
                    _ => false,
                }
        })
    }
    fn pin(&mut self, v: Var, value: f64) -> Result<(), SketchError> {
        self.protected.insert(v);
        let root = self.root(v);
        let lo = self.fixed.entry(root).or_insert(value);
        let hi = self.upper.entry(root).or_insert(value);
        *lo = lo.min(value);
        *hi = hi.max(value);
        if !value.is_finite() || *hi - *lo > ACCEPT {
            return Err(CONFLICT);
        }
        Ok(())
    }
}

pub(crate) fn active_refs(g: &Geometry, rules: &Set<Id>) -> Set<Ref> {
    let seeds: Vec<_> = g
        .constraints
        .iter()
        .filter(|c| rules.contains(&c.id))
        .flat_map(|c| c.refs.iter().copied())
        .collect();
    if seeds.is_empty() {
        Set::new()
    } else {
        Part::new(g, rules, &seeds).refs
    }
}

pub(crate) struct Active {
    pub(crate) rules: Set<Id>,
    pub(crate) refs: Set<Ref>,
    pub(crate) classes: Result<Classes, SketchError>,
}
impl Active {
    pub(crate) fn new(g: &Geometry) -> Self {
        let rules = active(g);
        let refs = active_refs(g, &rules);
        let classes = if rules.is_empty() {
            Ok(Classes::default())
        } else {
            Classes::new(g, &rules)
        };
        Self {
            rules,
            refs,
            classes,
        }
    }
}

pub(crate) struct Part {
    start: Vec<(Var, f64)>,
    contacts: Map<Id, Contact>,
    join: Option<(Id, Id)>,
    pub(crate) refs: Set<Ref>,
    pub(crate) rules: Set<Id>,
}

impl Part {
    fn mixed(&self, g: &Geometry) -> bool {
        g.constraints.iter().any(|c| {
            let [Ref::Element(a), Ref::Element(b)] = c.refs[..] else {
                return false;
            };
            c.kind == K::Equal
                && self.rules.contains(&c.id)
                && matches!(
                    (
                        g.element(a).map(|e| &e.shape),
                        g.element(b).map(|e| &e.shape)
                    ),
                    (Some(Shape::Arc { .. }), Some(Shape::Circle { .. }))
                        | (Some(Shape::Circle { .. }), Some(Shape::Arc { .. }))
                )
        })
    }

    fn contact(&self, g: &impl Lookup, c: &Constraint) -> Option<Contact> {
        self.contacts
            .get(&c.id)
            .copied()
            .or_else(|| contact(g, &c.refs))
    }

    pub(crate) fn new(g: &Geometry, rules: &Set<Id>, seeds: &[Ref]) -> Self {
        let mut edges = Map::<Ref, Vec<Ref>>::new();
        let mut connect = |a, b| {
            edges.entry(a).or_default().push(b);
            edges.entry(b).or_default().push(a);
        };
        for e in &g.elements {
            for p in e.shape.points() {
                connect(Ref::Element(e.id), Ref::Point(p));
            }
        }
        for c in g.constraints.iter().filter(|c| rules.contains(&c.id)) {
            for pair in c.refs.windows(2) {
                connect(pair[0], pair[1]);
            }
        }
        let mut refs = Set::new();
        let mut stack = seeds.to_vec();
        while let Some(r) = stack.pop() {
            if refs.insert(r)
                && let Some(next) = edges.get(&r)
            {
                stack.extend(next);
            }
        }
        let rules = g
            .constraints
            .iter()
            .filter(|c| rules.contains(&c.id) && c.refs.iter().any(|r| refs.contains(r)))
            .map(|c| c.id)
            .collect();
        Self {
            refs,
            rules,
            join: None,
            start: Vec::new(),
            contacts: Map::new(),
        }
    }
}

pub(crate) const WORK_LIMIT: SketchError =
    SketchError::BadValue("The solver reached the calculation limit.");

/// One command shares this work allowance across all trials and the conflict search.
/// Use u64 on all targets so the limit is the same on 32-bit and 64-bit machines.
pub(crate) struct Budget(u64);

impl Budget {
    pub(crate) fn command() -> Self {
        Self(10_000_000_000)
    }

    pub(crate) fn charge(&mut self, cost: u64) -> Result<(), SketchError> {
        self.0 = self.0.checked_sub(cost).ok_or(WORK_LIMIT)?;
        Ok(())
    }
}

pub(crate) const LIMIT: SketchError =
    SketchError::BadValue("The connected part has more than 400 unknowns.");

fn variables(g: &Geometry, r: Ref) -> Result<Vec<Var>, SketchError> {
    match r {
        Ref::Point(p) if g.point(p).is_some() => Ok(vec![X(p), Y(p)]),
        Ref::Element(id) => {
            let e = g.element(id).ok_or(SketchError::UnknownRef(r))?;
            let mut vars: Vec<_> = e
                .shape
                .points()
                .into_iter()
                .flat_map(|p| [X(p), Y(p)])
                .collect();
            if matches!(e.shape, Shape::Circle { .. }) {
                vars.push(Radius(id));
            }
            Ok(vars)
        }
        _ => Err(SketchError::UnknownRef(r)),
    }
}

struct Row {
    rule: Rule,
    slots: Vec<usize>,
}
impl Row {
    fn error(&self, x: &[f64]) -> f64 {
        let mut v = [0.; 8];
        for (value, &i) in v.iter_mut().zip(&self.slots) {
            *value = x[i];
        }
        self.rule.error(&v)
    }
}

#[derive(Clone, Copy)]
enum Freedom {
    FixedSweep,
    KeepRadii,
    FreeEnd(Id),
    FreeSweep,
    Mixed,
    FreeRadii,
    // A rank check includes the radii that the solution kept constant.
    Rank,
}

impl Freedom {
    fn keeps(self, id: Id) -> bool {
        match self {
            Self::FixedSweep => true,
            Self::FreeEnd(e) => e != id,
            _ => false,
        }
    }
}

struct System {
    slots: Map<Var, usize>,
    initial: Vec<f64>,
    // The free coordinates precede the constants.
    weight: Vec<f64>,
    rows: Vec<Row>,
    freedom: Freedom,
    protected: Set<Var>,
}

impl System {
    fn new(
        g: &Geometry,
        part: &Part,
        exact: &[(Var, f64)],
        held: &[Ref],
        freedom: Freedom,
        targets: &[Var],
    ) -> Result<Self, SketchError> {
        let mut classes = Classes::local(g, part)?;
        if let Some((a, b)) = part.join {
            classes.joints.connect(a, b);
        }
        for &r in held {
            for v in variables(g, r)? {
                classes.pin(v, v.value(g).ok_or(CONFLICT)?)?;
            }
        }
        let mut given = Map::new();
        for &(v, value) in exact {
            let old = v.value(g).ok_or(SketchError::UnknownRef(v.reference()))?;
            if classes.protected.contains(&v) && value != old {
                return Err(crate::connect::LOCKED);
            }
            let root = classes.root(v);
            if given
                .insert(root, value)
                .is_some_and(|prior| prior != value)
            {
                return Err(crate::connect::TWO_PLACES);
            }
            if classes.constant(v)
                && classes
                    .fixed
                    .get(&root)
                    .is_some_and(|prior| (prior - value).abs() > ACCEPT)
            {
                return Err(crate::connect::LOCKED);
            }
            if !value.is_finite() {
                return Err(CONFLICT);
            }
            classes.fixed.insert(root, value);
        }
        // A circle with a Radius dimension has a free radius with one equation.
        let mut sized: Set<_> = g
            .constraints
            .iter()
            .filter(|c| {
                part.rules.contains(&c.id) && matches!(c.kind, K::Radius(_) | K::Polygon { .. })
            })
            .filter_map(|c| match c.refs.as_slice() {
                [Ref::Element(e), ..] => Some(classes.root(Radius(*e))),
                _ => None,
            })
            .collect();
        // A radius can pass through several arcs before it reaches a circle.
        let mut links = Map::<Var, Vec<Var>>::new();
        for c in g
            .constraints
            .iter()
            .filter(|c| part.rules.contains(&c.id) && c.kind == K::Equal)
        {
            let [Ref::Element(a), Ref::Element(b)] = c.refs[..] else {
                continue;
            };
            if line(g, a).is_some() {
                continue;
            }
            let [u, v] = [a, b].map(|id| classes.root(Radius(id)));
            links.entry(u).or_default().push(v);
            links.entry(v).or_default().push(u);
            for id in [a, b] {
                if let Some(Shape::Arc { start, end, .. }) = g.element(id).map(|e| &e.shape)
                    && (matches!(freedom, Freedom::Mixed)
                        || [X(*start), Y(*start), X(*end), Y(*end)]
                            .into_iter()
                            .any(|v| {
                                let root = classes.root(v);
                                given.contains_key(&root)
                                    || targets.iter().any(|&t| classes.root(t) == root)
                            }))
                {
                    sized.insert(Radius(id));
                }
            }
        }
        sized.extend(
            targets
                .iter()
                .map(|&v| classes.root(v))
                .chain(given.keys().copied())
                .filter(|v| matches!(v, Radius(_))),
        );
        let mut stack: Vec<_> = sized.iter().copied().collect();
        while let Some(v) = stack.pop() {
            for &next in links.get(&v).into_iter().flatten() {
                if sized.insert(next) {
                    stack.push(next)
                }
            }
        }
        let mut vars = Set::new();
        let mut equations = Vec::new();
        let mut slide = Set::new();
        for &r in &part.refs {
            match r {
                Ref::Point(p) => {
                    vars.extend([X(p), Y(p)]);
                }
                Ref::Element(id) => {
                    let e = g.element(id).ok_or(SketchError::NotFound(id))?;
                    match e.shape {
                        Shape::Circle { radius, .. } => {
                            let v = Radius(id);
                            vars.insert(v);
                            if !matches!(freedom, Freedom::FreeRadii | Freedom::Rank)
                                && !sized.contains(&classes.root(v))
                                && !classes.constant(v)
                            {
                                classes.pin(v, radius)?;
                            }
                        }
                        Shape::Arc { center, start, end } => {
                            let coords =
                                vec![X(center), Y(center), X(start), Y(start), X(end), Y(end)];
                            if matches!(freedom, Freedom::KeepRadii) {
                                let radius = curve(g, id).ok_or(CONFLICT)?.radius;
                                equations.push((Rule::Distance(radius), coords[..4].to_vec()));
                            }
                            if full_turn(g, e) {
                                continue;
                            }
                            if freedom.keeps(id) {
                                let Some(crate::Entity::Arc { sweep_deg, .. }) = g.resolve(e)
                                else {
                                    return Err(CONFLICT);
                                };
                                if sweep_deg >= 360. {
                                    return Err(CONFLICT);
                                }
                                let k = 0.5 / (sweep_deg.to_radians() * 0.5).tan();
                                equations.push((Rule::CentreX(k), coords.clone()));
                                equations.push((Rule::CentreY(k), coords));
                            } else {
                                equations.push((Rule::Arc, coords));
                                if matches!(freedom, Freedom::FreeEnd(_))
                                    && held.contains(&Ref::Point(center))
                                    && targets.contains(&X(start))
                                {
                                    let c = g.point(center).ok_or(CONFLICT)?.pos;
                                    let p = g.point(end).ok_or(CONFLICT)?.pos;
                                    let r = c.distance(p);
                                    equations.push((
                                        Rule::Direction((p.x - c.x) / r, (p.y - c.y) / r),
                                        vec![X(center), Y(center), X(end), Y(end)],
                                    ));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        for c in g.constraints.iter().filter(|c| part.rules.contains(&c.id)) {
            if let Some(rows) = constraint_equations(g, c, Some(&classes.joints), Some(part)) {
                if c.kind == K::Coincident
                    && let Some(Ref::Point(p)) = c.refs.first()
                {
                    slide.extend([classes.root(X(*p)), classes.root(Y(*p))]);
                }
                equations.extend(rows);
            } else if c.kind != K::Fixed && equal(g, c).is_none() {
                return Err(SketchError::WrongRefs(c.kind.clone()));
            }
        }
        let roots: Set<_> = vars.iter().map(|&v| classes.root(v)).collect();
        let mut slots = Map::new();
        let mut initial = vec![];
        let mut weight = vec![];
        for fixed in [false, true] {
            for &v in &roots {
                if classes.constant(v) != fixed {
                    continue;
                }
                if !fixed {
                    weight.push(if slide.contains(&v) { 0.01 } else { 1. });
                }
                slots.insert(v, initial.len());
                initial.push(
                    classes
                        .fixed
                        .get(&v)
                        .copied()
                        .or_else(|| v.value(g))
                        .ok_or(CONFLICT)?,
                );
            }
        }
        if weight.len() > 400 && !matches!(freedom, Freedom::Rank) {
            return Err(LIMIT);
        }
        for v in vars {
            slots.insert(v, slots[&classes.root(v)]);
        }
        // Start a move of an arc centre with a translation of the arc.
        // Another constraint can still change either end.
        for &r in &part.refs {
            let Ref::Element(e) = r else { continue };
            let Some(Shape::Arc { center, start, end }) = g.element(e).map(|e| &e.shape) else {
                continue;
            };
            for axis in [X as fn(Id) -> Var, Y] {
                let c = axis(*center);
                if let Some(value) = given.get(&classes.root(c)) {
                    let delta = value - c.value(g).ok_or(CONFLICT)?;
                    for v in [axis(*start), axis(*end)] {
                        let i = slots[&v];
                        if i < weight.len() {
                            initial[i] = v.value(g).ok_or(CONFLICT)? + delta;
                        }
                    }
                }
            }
        }
        // A new connection can put both radii on the wrong side of the joint.
        // Start the free arc at the required angle before the first correction.
        for c in g
            .constraints
            .iter()
            .filter(|c| c.kind == K::Tangent && part.rules.contains(&c.id))
        {
            let [Ref::Element(a), Ref::Element(b)] = c.refs[..] else {
                continue;
            };
            let ends = |id| g.element(id)?.shape.ends();
            let (Some(u), Some(v)) = (ends(a), ends(b)) else {
                continue;
            };
            let Some([p, q]) = classes.joints.shared(u, v) else {
                continue;
            };
            if p == q
                || g.point(p)
                    .ok_or(CONFLICT)?
                    .pos
                    .distance(g.point(q).ok_or(CONFLICT)?.pos)
                    <= ACCEPT
            {
                continue;
            }
            for (fixed, free, s, t) in [(a, b, p, q), (b, a, q, p)] {
                if line(g, free).is_some() {
                    continue;
                }
                let at = g.point(t).ok_or(CONFLICT)?.pos;
                let dx = initial[slots[&X(t)]] - at.x;
                let dy = initial[slots[&Y(t)]] - at.y;
                if dx == 0. && dy == 0. {
                    continue;
                }
                if let Some((_, target)) =
                    joint_target(g, fixed, free, [s, t], part.contact(g, c).ok_or(CONFLICT)?)
                {
                    for (v, value) in target {
                        let slot = slots[&v];
                        if slot < weight.len() {
                            initial[slot] = value + if matches!(v, X(_)) { dx } else { dy };
                        }
                    }
                    break;
                }
            }
        }
        let mut rows = vec![];
        for (rule, vars) in equations {
            let indices = vars
                .iter()
                .map(|v| slots.get(v).copied())
                .collect::<Option<_>>()
                .ok_or(CONFLICT)?;
            rows.push(Row {
                rule,
                slots: indices,
            });
        }
        Ok(Self {
            slots,
            initial,
            weight,
            rows,
            protected: classes.protected,
            freedom,
        })
    }

    fn residuals(&self, x: &[f64]) -> Vec<f64> {
        self.rows.iter().map(|r| r.error(x)).collect()
    }

    fn jacobian(&self, x: &mut [f64]) -> Mat {
        let mut j = Mat::zeros(self.rows.len(), self.weight.len());
        for (i, row) in self.rows.iter().enumerate() {
            for (k, &col) in row.slots.iter().enumerate() {
                if col >= j.cols || row.slots[..k].contains(&col) {
                    continue;
                }
                let old = x[col];
                let h = 1e-6_f64.max(old.abs() * 1e-14);
                x[col] = old + h;
                let plus = row.error(x);
                x[col] = old - h;
                let minus = row.error(x);
                x[col] = old;
                j.set(i, col, (plus - minus) / ((old + h) - (old - h)));
            }
        }
        j
    }

    // At parallel lines the cosine has no slope. At a centre the distance
    // has no direction. Give the iteration a direction in these two cases.
    fn start(&self) -> Vec<f64> {
        let mut x = self.initial.clone();
        for row in &self.rows {
            let s = &row.slots;
            match row.rule {
                Rule::Perpendicular if row.error(&x).abs() > 1. - 1e-12 => {
                    for offset in [4, 0] {
                        let dx = x[s[offset + 2]] - x[s[offset]];
                        let dy = x[s[offset + 3]] - x[s[offset + 1]];
                        let mut moved = false;
                        for (i, d) in [(2, -dy), (3, dx), (0, dy), (1, -dx)] {
                            let slot = s[offset + i];
                            if slot < self.weight.len()
                                && d != 0.
                                && s[offset + i % 2] != s[offset + 2 + i % 2]
                            {
                                x[slot] += 0.25 * d;
                                moved = true;
                            }
                        }
                        if moved {
                            break;
                        }
                    }
                }
                Rule::Circle | Rule::Arc | Rule::Distance(_) | Rule::TangentCurves(..)
                    if x[s[0]] == x[s[2]] && x[s[1]] == x[s[3]] =>
                {
                    for i in [2, 3, 0, 1] {
                        if s[i] < self.weight.len() && s[i] != s[(i + 2) % 4] {
                            x[s[i]] += row.error(&x).abs();
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        x
    }

    /// Moves one end of each distance at a right angle. Exactly straight links have no slope,
    /// thus the solver cannot bend them. The sides alternate, so that a chain makes a zigzag.
    fn bend(&self, x: &mut [f64]) {
        let rows = self
            .rows
            .iter()
            .filter(|r| matches!(r.rule, Rule::Distance(_)));
        for (i, row) in rows.enumerate() {
            let s = &row.slots;
            let (dx, dy) = (
                self.initial[s[2]] - self.initial[s[0]],
                self.initial[s[3]] - self.initial[s[1]],
            );
            let by = if i % 2 == 0 { 0.01 } else { -0.01 };
            let end = if s[2].max(s[3]) < self.weight.len() {
                2
            } else {
                0
            };
            for (k, d) in [(0, -dy), (1, dx)] {
                if s[end + k] < self.weight.len() {
                    x[s[end + k]] += by * d;
                }
            }
        }
    }

    fn correct(&self, x: &mut Vec<f64>, iterations: usize) -> bool {
        self.correct_with(x, iterations, &mut Budget(u64::MAX))
            .unwrap_or(false)
    }

    fn correct_with(
        &self,
        x: &mut Vec<f64>,
        iterations: usize,
        budget: &mut Budget,
    ) -> Result<bool, SketchError> {
        let n = self.weight.len();
        let mut lambda = 1e-3;
        let mut r = self.residuals(x);
        for _ in 0..iterations {
            if r.iter().all(|v| v.abs() < 1e-10) {
                return Ok(true);
            }
            let cost = norm2(&r);
            if !cost.is_finite() || n == 0 {
                break;
            }
            let square = (n as u64).saturating_pow(2);
            budget.charge(square.saturating_mul(r.len() as u64))?;
            let mut gradient = vec![0.; n];
            let a = normal_equations(&self.jacobian(x), &r, n, &mut gradient);
            let mut improved = false;
            for _ in 0..16 {
                budget.charge(square.saturating_mul(n as u64))?;
                let mut m = a.clone();
                for (i, w) in self.weight.iter().enumerate() {
                    m.add(i, i, lambda * w + 1e-12);
                }
                let Some(step) = solve(m, gradient.iter().map(|v| -v).collect()) else {
                    lambda *= 10.;
                    continue;
                };
                let mut trial = x.clone();
                for (v, d) in trial.iter_mut().zip(step) {
                    *v += d;
                }
                let next = self.residuals(&trial);
                if norm2(&next) < cost {
                    *x = trial;
                    r = next;
                    lambda = (lambda / 3.).max(1e-12);
                    improved = true;
                    break;
                }
                lambda *= 4.;
            }
            if !improved {
                break;
            }
        }
        Ok(r.iter().all(|v| v.abs() <= ACCEPT))
    }

    fn result(&self, g: &Geometry, part: &Part, x: &[f64]) -> Result<Geometry, SketchError> {
        let mut out = g.clone();
        for (&v, &i) in &self.slots {
            if self.protected.contains(&v) {
                continue;
            }
            let mut value = x[i];
            if !value.is_finite() {
                return Err(CONFLICT);
            }
            if i < self.weight.len() && (value - self.initial[i]).abs() < 1e-9 {
                value = self.initial[i];
            }
            match v {
                X(p) => out.point_mut(p).ok_or(CONFLICT)?.pos.x = value,
                Y(p) => out.point_mut(p).ok_or(CONFLICT)?.pos.y = value,
                Radius(e) => {
                    if let Shape::Circle { radius, .. } =
                        &mut out.element_mut(e).ok_or(CONFLICT)?.shape
                    {
                        if value != *radius && value <= ACCEPT {
                            return Err(CONFLICT);
                        }
                        *radius = value
                    }
                }
            }
        }
        for e in out
            .elements
            .iter()
            .filter(|e| part.refs.contains(&Ref::Element(e.id)))
        {
            let full = matches!(e.shape, Shape::Arc { .. }) && full_turn(g, e);
            out.check_geometry(e, full)?;
            if full && !full_turn(&out, e) {
                return Err(CONFLICT);
            }
            if let Shape::Arc { center, start, .. } = e.shape {
                let radius = |model: &Geometry| -> Result<f64, SketchError> {
                    Ok(model
                        .point(center)
                        .ok_or(CONFLICT)?
                        .pos
                        .distance(model.point(start).ok_or(CONFLICT)?.pos))
                };
                if radius(&out)? <= ACCEPT && radius(&out)? != radius(g)? {
                    return Err(CONFLICT);
                }
                let angles = |model: &Geometry| match model.resolve(e) {
                    Some(crate::Entity::Arc {
                        start_deg,
                        sweep_deg,
                        ..
                    }) => Ok((start_deg, sweep_deg)),
                    _ => Err(CONFLICT),
                };
                let (old_start, old_sweep) = angles(g)?;
                let (start, sweep) = angles(&out)?;
                // Follow each end through its shorter turn. A full turn
                // of difference means that the ends passed each other.
                let turn = |d: f64| (d + 180.).rem_euclid(360.) - 180.;
                let change = sweep - old_sweep;
                let rotation = start - old_start;
                if out.end_error(&e.shape) > ACCEPT
                    || (self.freedom.keeps(e.id) && change.abs() > ACCEPT)
                    || (!self.freedom.keeps(e.id)
                        && (turn(rotation + change) - turn(rotation) - change).abs() > 180.)
                {
                    return Err(CONFLICT);
                }
            }
        }
        if out.constraints.iter().any(|c| {
            part.rules.contains(&c.id)
                && (!satisfied(&out, c)
                    || matches!(c.kind, K::Polygon { .. })
                        && crate::polygon::Parts::read(g, &c.refs)
                            .is_none_or(|p| p.turn(g) != p.turn(&out))
                    || c.kind == K::Tangent && part.contact(g, c) != contact(&out, &c.refs))
        }) {
            return Err(CONFLICT);
        }
        Ok(out)
    }
}

fn norm2(x: &[f64]) -> f64 {
    x.iter().map(|v| v * v).sum()
}
fn normal_equations(j: &Mat, r: &[f64], n: usize, g: &mut [f64]) -> Mat {
    let mut a = Mat::zeros(n, n);
    let mut nz = Vec::new();
    for row in 0..j.rows {
        let ri = r.get(row).copied().unwrap_or(0.0);
        nz.clear();
        nz.extend(
            (0..n)
                .map(|li| (li, j.get(row, li)))
                .filter(|(_, d)| *d != 0.0),
        );
        for &(li, di) in &nz {
            if let Some(gi) = g.get_mut(li) {
                *gi += di * ri;
            }
            for &(lk, dk) in &nz {
                a.add(li, lk, di * dk);
            }
        }
    }
    a
}

/// Supply the references of a new constraint as seeds, even if it has no exact values.
pub(crate) fn settle(
    g: &mut Geometry,
    rules: &Set<Id>,
    seeds: &[Ref],
    exact: &[(Var, f64)],
    held: &[Ref],
) -> Result<(), SketchError> {
    settle_with(g, rules, seeds, exact, held, vec![], &mut Budget(u64::MAX))
}

pub(crate) fn settle_with(
    g: &mut Geometry,
    rules: &Set<Id>,
    seeds: &[Ref],
    exact: &[(Var, f64)],
    held: &[Ref],
    start: Vec<(Var, f64)>,
    budget: &mut Budget,
) -> Result<(), SketchError> {
    use Freedom::*;
    let mut refs = seeds.to_vec();
    refs.extend(exact.iter().map(|(v, _)| v.reference()));
    let mut part = Part::new(g, rules, &refs);
    part.start = start;
    attempts_in(
        g,
        &part,
        exact,
        &[
            (held, FixedSweep),
            (held, FreeSweep),
            (held, Mixed),
            (held, FreeRadii),
        ],
        budget,
        false,
    )
}

/// The frame for a turn of the second line about a point. The first line does not move.
struct Turn {
    pivot: Id,
    tip: Id,
    at: Point,
    far: Point,
    /// The direction of the first line, not normalised.
    first: (f64, f64),
    /// The pivot is the end of the second line, not its start.
    reversed: bool,
}

// The pivot is the common point, or else the start point of the second line.
fn turn(g: &Geometry, rules: &Set<Id>, seeds: &[Ref]) -> Option<Turn> {
    let [Ref::Element(first), Ref::Element(second)] = *seeds else {
        return None;
    };
    let [a, b] = line(g, first)?;
    let [s, t] = line(g, second)?;
    let part = Part::new(g, rules, seeds);
    let classes = Classes::local(g, &part).ok()?;
    let shared = |p| {
        [a, b].iter().any(|&q| {
            classes.root(X(p)) == classes.root(X(q)) && classes.root(Y(p)) == classes.root(Y(q))
        })
    };
    let reversed = shared(t) && !shared(s);
    let (pivot, tip) = if reversed { (t, s) } else { (s, t) };
    let (a, b) = (g.point(a)?.pos, g.point(b)?.pos);
    Some(Turn {
        pivot,
        tip,
        at: g.point(pivot)?.pos,
        far: g.point(tip)?.pos,
        first: (b.x - a.x, b.y - a.y),
        reversed,
    })
}

// The two possible positions of the other end preserve the length. Try the nearer one first.
fn turn_targets(g: &Geometry, rules: &Set<Id>, seeds: &[Ref]) -> Option<(Id, Id, [Point; 2])> {
    let Turn {
        pivot,
        tip,
        at: p,
        far: q,
        first: (dx, dy),
        ..
    } = turn(g, rules, seeds)?;
    let cross = dx * (q.y - p.y) - dy * (q.x - p.x);
    let dot = dx * (q.x - p.x) + dy * (q.y - p.y);
    // For parallel lines turn the outgoing segment counter-clockwise.
    let sign = if cross.abs() <= f64::EPSILON * dot.abs() * 8. {
        dot.signum()
    } else {
        cross.signum()
    };
    let scale = sign * p.distance(q) / dx.hypot(dy);
    Some((
        pivot,
        tip,
        [scale, -scale].map(|d| Point::new(p.x - d * dy, p.y + d * dx)),
    ))
}

/// The present value of a dimension with the kind and the references of `c`. It is positive.
pub(crate) fn measure(g: &impl Lookup, kind: &K, refs: &[Ref]) -> Option<f64> {
    let probe = Constraint {
        derived: false,
        id: Id(0),
        kind: kind.with_value(1.),
        refs: refs.to_vec(),
        place: None,
    };
    let (rule, vars) = equation(g, &probe)?.pop()?;
    let mut values = [0.; 8];
    for (slot, v) in values.iter_mut().zip(vars) {
        *slot = v.value(g)?;
    }
    let zero = match rule {
        Rule::Distance(_) => Rule::Distance(0.),
        Rule::Offset(_) => Rule::Offset(0.),
        Rule::Radius(_) => Rule::Radius(0.),
        Rule::Angle(_) => Rule::Angle(0.),
        _ => return None,
    };
    let value = zero.error(&values).abs();
    let value = if matches!(zero, Rule::Angle(_)) {
        if values[..2] == values[2..4] || values[4..6] == values[6..8] {
            return None;
        }
        value.to_degrees()
    } else {
        value
    };
    value.is_finite().then_some(value)
}

/// The parts that stay, and the exact values of the part that moves.
type Target = (Vec<Ref>, Vec<(Var, f64)>);

/// The exact position of the second part for a dimension, and the first part that stays
/// (specification 039, FR-003).
fn dimension_target(g: &Geometry, rules: &Set<Id>, c: &Constraint) -> Option<Target> {
    use Ref::{Element, Point as P};
    let pos = |p| Some(g.point(p)?.pos);
    let at = |p, to: Point| [(X(p), to.x), (Y(p), to.y)];
    let first = vec![*c.refs.first()?];
    // The equation has the side of a signed value.
    let (rule, _) = equation(g, c)?.pop()?;
    Some(match (&c.kind, c.refs.as_slice()) {
        (K::Distance(d), [P(a), P(b)]) => {
            let (from, to) = (pos(*a)?, pos(*b)?);
            let length = from.distance(to);
            let (x, y) = if length > 0. {
                ((to.x - from.x) / length, (to.y - from.y) / length)
            } else {
                (1., 0.)
            };
            let to = Point::new(from.x + d * x, from.y + d * y);
            (first, at(*b, to).to_vec())
        }
        (K::Distance(_), [P(p), Element(l)] | [Element(l), P(p)]) => {
            let Rule::Offset(value) = rule else {
                return None;
            };
            let [a, b] = line(g, *l)?;
            let (from, to) = (pos(a)?, pos(b)?);
            let length = from.distance(to);
            let (x, y) = ((to.x - from.x) / length, (to.y - from.y) / length);
            let part = pos(*p)?;
            let offset = x * (part.y - from.y) - y * (part.x - from.x);
            // The part that moves, and the direction along the normal of the line.
            let (moved, by) = if c.refs.first() == Some(&P(*p)) {
                (Set::from([a, b]), offset - value)
            } else {
                // A line at the point that is parallel to the first line moves as a whole.
                // shortcut: the stored parts do not show if the user chose the point or its
                // line. Store the second line if users need the difference.
                let parallel = g.elements.iter().filter_map(|e| {
                    let ends = line(g, e.id)?;
                    let (s, t) = (pos(ends[0])?, pos(ends[1])?);
                    let cross = x * (t.y - s.y) - y * (t.x - s.x);
                    (ends.contains(p) && cross.abs() <= ACCEPT * s.distance(t)).then_some(ends)
                });
                let mut moved: Set<_> = parallel.flatten().collect();
                moved.insert(*p);
                moved.remove(&a);
                moved.remove(&b);
                (moved, value - offset)
            };
            let mut exact = vec![];
            for p in moved {
                let q = pos(p)?;
                exact.extend(at(p, Point::new(q.x - by * y, q.y + by * x)));
            }
            (first, exact)
        }
        (K::Radius(r), [Element(e)]) => {
            let element = g.element(*e)?;
            match element.shape {
                Shape::Circle { center, .. } => (vec![P(center)], vec![(Radius(*e), *r)]),
                Shape::Arc { center, start, end } => {
                    let from = pos(center)?;
                    let ends = if full_turn(g, element) {
                        vec![start]
                    } else {
                        vec![start, end]
                    };
                    let mut exact = vec![];
                    for p in ends {
                        let q = pos(p)?;
                        let by = r / from.distance(q);
                        let to =
                            Point::new(from.x + (q.x - from.x) * by, from.y + (q.y - from.y) * by);
                        exact.extend(at(p, to));
                    }
                    (vec![P(center)], exact)
                }
                _ => return None,
            }
        }
        (K::Angle(_), _) => {
            let Rule::Angle(value) = rule else {
                return None;
            };
            let t = turn(g, rules, &c.refs)?;
            let (dx, dy) = t.first;
            let scale = t.at.distance(t.far) / dx.hypot(dy);
            let scale = if t.reversed { -scale } else { scale };
            let (sin, cos) = value.sin_cos();
            let to = Point::new(
                t.at.x + scale * (cos * dx - sin * dy),
                t.at.y + scale * (sin * dx + cos * dy),
            );
            (vec![first[0], P(t.pivot)], at(t.tip, to).to_vec())
        }
        _ => return None,
    })
}

// Try the preferred movement, then the usual sequence.
fn reach(
    g: &mut Geometry,
    rules: &Set<Id>,
    id: Id,
    budget: &mut Budget,
    bend: bool,
) -> Result<(), SketchError> {
    use Freedom::*;
    let c = g.constraint(id).ok_or(SketchError::NotFound(id))?.clone();
    let mut target = c.clone();
    for reverse in [false, true] {
        if reverse {
            if target.refs.len() != 2 {
                break;
            }
            target.refs.reverse();
        }
        let Some((held, exact)) = dimension_target(g, rules, &target) else {
            continue;
        };
        let held = held.as_slice();
        match attempts(
            g,
            rules,
            &c.refs,
            &exact,
            &[(held, FixedSweep), (held, FreeSweep)],
            budget,
            bend,
        ) {
            Ok(()) => return Ok(()),
            Err(WORK_LIMIT) => return Err(WORK_LIMIT),
            Err(_) => {}
        }
    }
    let first = c.refs.first().copied();
    let centre = match (first, &c.kind) {
        (Some(Ref::Element(e)), K::Radius(_)) => g.element(e).and_then(|e| match e.shape {
            Shape::Circle { center, .. } | Shape::Arc { center, .. } => Some(Ref::Point(center)),
            _ => None,
        }),
        _ => first,
    };
    let held = centre.as_slice();
    attempts(
        g,
        rules,
        &c.refs,
        &[],
        &[
            (held, FixedSweep),
            (held, FreeSweep),
            (&[], FixedSweep),
            (&[], FreeSweep),
            (held, Mixed),
            (&[], Mixed),
            (held, FreeRadii),
            (&[], FreeRadii),
        ],
        budget,
        bend,
    )
}

/// The values on the way to `to`, for a large change. A small change has none.
///
/// The direct solution of a large change can be the other solution of the same equations, for
/// example a folded parallelogram. The limits come from experiments with parallelograms and
/// quadrilaterals (verification.md): angle steps of 5 degrees and length steps of 25 percent
/// stay on their side. Near a flat angle the two solutions are close, thus an angle step is
/// 1/16 of the distance to the flat angle. This limit gave no fold for side ratios up to 10.
fn large_steps(kind: &K, from: f64, to: f64) -> Vec<f64> {
    let mut values = Vec::new();
    if matches!(kind, K::Angle(_)) {
        let step = |v: f64| (v.min(180. - v) / 16.).clamp(0.25, 5.);
        let mut v = from;
        while (to - v).abs() > step(v) {
            v += step(v).copysign(to - v);
            values.push(v);
        }
    } else if from > 0. {
        let ratio = to / from;
        // shortcut: 64 steps at most, use smaller steps if a fold occurs above a ratio of 1e6.
        let n = (ratio.ln().abs() / 1.25_f64.ln()).ceil().min(64.) as u32;
        values.extend((1..n).map(|i| from * ratio.powf(f64::from(i) / f64::from(n))));
    }
    if !values.is_empty() {
        values.push(to);
    }
    values
}

/// Goes to each value in turn. A failure changes nothing.
fn stepped(
    g: &mut Geometry,
    rules: &Set<Id>,
    id: Id,
    values: &[f64],
    budget: &mut Budget,
    bend: bool,
) -> Result<(), SketchError> {
    let mut trial = g.clone();
    for &value in values {
        if let Some(c) = trial.constraints.iter_mut().find(|c| c.id == id) {
            c.kind = c.kind.with_value(value);
        }
        reach(&mut trial, rules, id, budget, bend)?;
    }
    *g = trial;
    Ok(())
}

/// A large change goes in `steps` first, then directly. A small change goes directly, then in
/// 8 equal steps from `from`. The large steps get half of the work, thus a large sketch keeps
/// work for the direct solution.
// shortcut: a fold is possible if the steps need more than half of the work (large linked
// sketches), make the steps cheaper if this occurs in use.
fn drive(
    g: &mut Geometry,
    rules: &Set<Id>,
    id: Id,
    (from, steps): (Option<f64>, &[f64]),
    budget: &mut Budget,
    bend: bool,
) -> Result<(), SketchError> {
    if !steps.is_empty() {
        let mut share = Budget(budget.0 / 2);
        let result = stepped(g, rules, id, steps, &mut share, bend);
        budget.0 -= budget.0 / 2 - share.0;
        return result.or_else(|_| reach(g, rules, id, budget, bend));
    }
    let reason = match reach(g, rules, id, budget, bend) {
        Err(e) if e != WORK_LIMIT => e,
        result => return result,
    };
    let to = g.constraint(id).and_then(|c| c.kind.value());
    let (Some(from), Some(to)) = (from, to) else {
        return Err(reason);
    };
    let values: Vec<_> = (1..8)
        .map(|step| from + (to - from) * f64::from(step) / 8.)
        .chain([to])
        .collect();
    stepped(g, rules, id, &values, budget, bend).map_err(|e| match e {
        WORK_LIMIT => e,
        _ => reason,
    })
}

/// Move the geometry to the value of the dimension `id`. All trials share `budget`.
pub(crate) fn add_dimension(
    g: &mut Geometry,
    rules: &Set<Id>,
    id: Id,
    budget: &mut Budget,
) -> Result<(), SketchError> {
    let c = g.constraint(id).ok_or(SketchError::NotFound(id))?;
    // The present value needs no movement, and thus no rounding error.
    if satisfied(g, c) {
        return Ok(());
    }
    let from = measure(g, &c.kind, &c.refs);
    let steps = from
        .zip(c.kind.value())
        .map(|(from, to)| large_steps(&c.kind, from, to))
        .unwrap_or_default();
    let way = (from, steps.as_slice());
    let reason = match drive(g, rules, id, way, budget, false) {
        Err(e) if e != WORK_LIMIT => e,
        result => return result,
    };
    // Exactly straight links can need a start beside their line. Only after a failure, so
    // that a present result does not change.
    let distance = g
        .constraints
        .iter()
        .any(|c| matches!(c.kind, K::Distance(_)) && (c.id == id || rules.contains(&c.id)));
    if !distance {
        return Err(reason);
    }
    drive(g, rules, id, way, budget, true).map_err(|e| match e {
        WORK_LIMIT => e,
        _ => reason,
    })
}

fn equal_target(g: &Geometry, rules: &Set<Id>, seeds: &[Ref]) -> Option<Target> {
    let [Ref::Element(a), Ref::Element(b)] = *seeds else {
        return None;
    };
    if let Some(t) = turn(g, rules, seeds) {
        let scale = t.first.0.hypot(t.first.1) / t.at.distance(t.far);
        return Some((
            vec![seeds[0], Ref::Point(t.pivot)],
            vec![
                (X(t.tip), t.at.x + scale * (t.far.x - t.at.x)),
                (Y(t.tip), t.at.y + scale * (t.far.y - t.at.y)),
            ],
        ));
    }
    let radius = measure(g, &K::Radius(1.), &[Ref::Element(a)])?;
    let probe = Constraint {
        id: Id(0),
        kind: K::Radius(radius),
        refs: vec![Ref::Element(b)],
        place: None,
        derived: false,
    };
    let (mut held, exact) = dimension_target(g, rules, &probe)?;
    held.push(seeds[0]);
    Some((held, exact))
}

fn tangent_distance(g: &impl Lookup, a: &Id, b: &Id, contact: Contact) -> Option<(Rule, Vec<Var>)> {
    let pair = |p| [X(p), Y(p)];
    if let Contact::Line(sign) = contact {
        let (l, e) = if line(g, *a).is_some() {
            (*a, *b)
        } else {
            (*b, *a)
        };
        let u = curve(g, e)?;
        let mut vars = line(g, l)?
            .into_iter()
            .chain([u.center])
            .flat_map(pair)
            .collect();
        u.append_radius(e, &mut vars);
        Some((Rule::TangentLine(sign, u.start.is_some()), vars))
    } else {
        let (u, v) = (curve(g, *a)?, curve(g, *b)?);
        let mut vars = [u.center, v.center].into_iter().flat_map(pair).collect();
        u.append_radius(*a, &mut vars);
        v.append_radius(*b, &mut vars);
        Some((
            Rule::TangentCurves(contact, u.start.is_some(), v.start.is_some()),
            vars,
        ))
    }
}

// Turn the second element about the common end. Keep its size and its sweep.
fn joint_target(g: &Geometry, a: Id, b: Id, [p, q]: [Id; 2], contact: Contact) -> Option<Target> {
    let pos = |id| Some(g.point(id)?.pos);
    let pivot = pos(q)?;
    let dir = |s, t| {
        let (u, v) = (pos(s)?, pos(t)?);
        Some(((v.x - u.x) / u.distance(v), (v.y - u.y) / u.distance(v)))
    };
    let (to, tip) = if let Some([s, t]) = line(g, a) {
        let Contact::Line(sign) = contact else {
            return None;
        };
        let (x, y) = dir(s, t)?;
        ((-sign * y, sign * x), curve(g, b)?.center)
    } else {
        let (x, y) = dir(p, curve(g, a)?.center)?;
        if let Some([s, t]) = line(g, b) {
            let Contact::Line(sign) = contact else {
                return None;
            };
            if q == s {
                ((sign * y, -sign * x), t)
            } else {
                ((-sign * y, sign * x), s)
            }
        } else {
            let sign = if contact == Contact::Outside { -1. } else { 1. };
            ((sign * x, sign * y), curve(g, b)?.center)
        }
    };
    let (x, y) = dir(q, tip)?;
    let (cos, sin) = (x * to.0 + y * to.1, x * to.1 - y * to.0);
    let mut exact = vec![];
    for id in g.element(b)?.shape.points() {
        if id == q {
            continue;
        }
        let at = pos(id)?;
        let (x, y) = (at.x - pivot.x, at.y - pivot.y);
        exact.extend([
            (X(id), pivot.x + cos * x - sin * y),
            (Y(id), pivot.y + sin * x + cos * y),
        ]);
    }
    Some((vec![Ref::Element(a), Ref::Point(q)], exact))
}

fn tangent_target(g: &Geometry, seeds: &[Ref]) -> Option<Target> {
    let [Ref::Element(a), Ref::Element(b)] = *seeds else {
        return None;
    };
    let pos = |id| Some(g.point(id)?.pos);
    let contact = contact(g, seeds)?;
    if let Some(ends) = common_end(g, a, b) {
        return joint_target(g, a, b, ends, contact);
    }
    let (dx, dy) = if let Contact::Line(sign) = contact {
        let [s, t] = line(g, a).or_else(|| line(g, b))?;
        let u = curve(g, a).or_else(|| curve(g, b))?;
        let (p, q, c) = (pos(s)?, pos(t)?, pos(u.center)?);
        let (nx, ny) = ((p.y - q.y) / p.distance(q), (q.x - p.x) / p.distance(q));
        let by = sign * u.radius - nx * (c.x - p.x) - ny * (c.y - p.y);
        let by = if line(g, b).is_some() { -by } else { by };
        (nx * by, ny * by)
    } else {
        let (u, v) = (curve(g, a)?, curve(g, b)?);
        let (p, q) = (pos(u.center)?, pos(v.center)?);
        let d = p.distance(q);
        let by = contact.distance(u.radius, v.radius) - d;
        if d == 0. {
            (by, 0.)
        } else {
            ((q.x - p.x) * by / d, (q.y - p.y) * by / d)
        }
    };
    let mut exact = vec![];
    for id in g.element(b)?.shape.points() {
        let p = pos(id)?;
        exact.extend([(X(id), p.x + dx), (Y(id), p.y + dy)]);
    }
    Some((vec![seeds[0]], exact))
}

/// Release the preferred hold before a change of radius.
pub(crate) fn add_rule(
    g: &mut Geometry,
    rules: &Set<Id>,
    kind: &K,
    seeds: &[Ref],
    hold: Ref,
    budget: &mut Budget,
) -> Result<(), SketchError> {
    use Freedom::*;
    if direction_conflict(g, rules).is_some() {
        // The size limit takes priority over a direction conflict.
        let part = Part::new(g, rules, seeds);
        if matches!(
            System::new(g, &part, &[], &[hold], FixedSweep, &[]),
            Err(LIMIT)
        ) {
            return Err(LIMIT);
        }
        return Err(CONFLICT);
    }
    if *kind == K::Tangent {
        let reverse = [seeds[1], seeds[0]];
        for pair in [seeds, &reverse] {
            if let Some((held, exact)) = tangent_target(g, pair) {
                match attempts(
                    g,
                    rules,
                    seeds,
                    &exact,
                    &[(&held, FixedSweep), (&held, KeepRadii)],
                    budget,
                    false,
                ) {
                    Ok(()) => return Ok(()),
                    Err(WORK_LIMIT) => return Err(WORK_LIMIT),
                    Err(_) => {}
                }
            }
            match attempts(
                g,
                rules,
                seeds,
                &[],
                &[(&pair[..1], KeepRadii)],
                budget,
                false,
            ) {
                Ok(()) => return Ok(()),
                Err(WORK_LIMIT) => return Err(WORK_LIMIT),
                Err(_) => {}
            }
        }
        match attempts(g, rules, seeds, &[], &[(&[], KeepRadii)], budget, false) {
            Ok(()) => return Ok(()),
            Err(WORK_LIMIT) => return Err(WORK_LIMIT),
            Err(_) => {}
        }
    }
    if *kind == K::Equal
        && let Some((held, exact)) = equal_target(g, rules, seeds)
    {
        match attempts(
            g,
            rules,
            seeds,
            &exact,
            &[(&held, FixedSweep), (&held, FreeSweep)],
            budget,
            false,
        ) {
            Ok(()) => return Ok(()),
            Err(WORK_LIMIT) => return Err(WORK_LIMIT),
            Err(_) => {}
        }
    }
    if *kind == K::Perpendicular
        && let Some((pivot, tip, targets)) = turn_targets(g, rules, seeds)
    {
        let fixed = &[hold, Ref::Point(pivot)][..];
        for p in targets {
            let exact = [(X(tip), p.x), (Y(tip), p.y)];
            match attempts(
                g,
                rules,
                seeds,
                &exact,
                &[(fixed, FixedSweep), (fixed, FreeSweep)],
                budget,
                false,
            ) {
                Ok(()) => return Ok(()),
                Err(WORK_LIMIT) => return Err(WORK_LIMIT),
                Err(_) => {}
            }
        }
    }
    let held = &[hold][..];
    attempts(
        g,
        rules,
        seeds,
        &[],
        &[
            (held, FixedSweep),
            (held, FreeSweep),
            (&[], FixedSweep),
            (&[], FreeSweep),
            (held, Mixed),
            (&[], Mixed),
            (held, FreeRadii),
            (&[], FreeRadii),
        ],
        budget,
        false,
    )
}

fn attempts(
    g: &mut Geometry,
    rules: &Set<Id>,
    seeds: &[Ref],
    exact: &[(Var, f64)],
    options: &[(&[Ref], Freedom)],
    budget: &mut Budget,
    bend: bool,
) -> Result<(), SketchError> {
    let mut refs = seeds.to_vec();
    refs.extend(exact.iter().map(|(v, _)| v.reference()));
    let part = Part::new(g, rules, &refs);
    attempts_in(g, &part, exact, options, budget, bend)
}

pub(crate) fn join_points(
    g: &mut Geometry,
    rules: &Set<Id>,
    keep: Id,
    gone: Id,
    at: Point,
) -> Result<(), SketchError> {
    use Freedom::*;
    let held = &[Ref::Point(keep)][..];
    let mut part = Part::new(g, rules, &[Ref::Point(gone), Ref::Point(keep)]);
    part.join = Some((keep, gone));
    attempts_in(
        g,
        &part,
        &[(X(gone), at.x), (Y(gone), at.y)],
        &[
            (held, FixedSweep),
            (held, FreeSweep),
            (held, Mixed),
            (held, FreeRadii),
        ],
        &mut Budget(u64::MAX),
        false,
    )
}

fn attempts_in(
    g: &mut Geometry,
    part: &Part,
    exact: &[(Var, f64)],
    options: &[(&[Ref], Freedom)],
    budget: &mut Budget,
    bend: bool,
) -> Result<(), SketchError> {
    let mut arc = false;
    let mut circle = false;
    for e in g
        .elements
        .iter()
        .filter(|e| part.refs.contains(&Ref::Element(e.id)))
    {
        arc |= matches!(e.shape, Shape::Arc { .. }) && !full_turn(g, e);
        circle |= matches!(e.shape, Shape::Circle { .. });
    }
    let mut reason = CONFLICT;
    for &(held, freedom) in options {
        if (matches!(freedom, Freedom::Mixed) && (!circle || !part.mixed(g)))
            || (!arc && matches!(freedom, Freedom::FreeSweep))
            || (!circle && matches!(freedom, Freedom::FreeRadii))
        {
            continue;
        }

        let sys = match System::new(g, part, exact, held, freedom, &[]) {
            Ok(sys) => sys,
            Err(error) => {
                reason = error;
                continue;
            }
        };
        let mut x = sys.start();
        // A start value must not change a pin, an exact value or a tangent contact.
        for &(var, value) in &part.start {
            if let Some(&slot) = sys.slots.get(&var)
                && slot < sys.weight.len()
            {
                x[slot] = value;
            }
        }
        if bend {
            sys.bend(&mut x);
        }
        if sys.correct_with(&mut x, 64, budget)? {
            match sys.result(g, part, &x) {
                Ok(out) => {
                    *g = out;
                    return Ok(());
                }
                Err(error) => reason = error,
            }
        }
    }
    Err(reason)
}

// Project only the cursor axes onto the null space. A full basis costs more
// when the sketch has many free coordinates.
fn directions(j: Mat, axes: &[(usize, f64)]) -> [Vec<f64>; 2] {
    type BasisRow = (Vec<f64>, [std::ops::Range<usize>; 3]);
    let mut basis: Vec<BasisRow> = vec![];
    let remove = |v: &mut [f64], (q, ranges): &BasisRow| {
        let mut d = 0.;
        for r in ranges {
            for (a, b) in v[r.clone()].iter().zip(&q[r.clone()]) {
                d += a * b;
            }
        }
        if d != 0. {
            for r in ranges {
                for (a, b) in v[r.clone()].iter_mut().zip(&q[r.clone()]) {
                    *a -= d * b;
                }
            }
        }
    };
    // The second pass of one row and the first pass of the next row
    // use the same basis. Keep the order of the products in each sum.
    let mut rows = j
        .data
        .chunks_exact(j.cols.max(1))
        .map(|r| (r.to_vec(), norm2(r).sqrt()));
    let mut pending = rows.next();
    while let Some((mut v, initial)) = pending {
        pending = rows.next();
        if let Some((next, _)) = &mut pending {
            for (q, ranges) in &basis {
                let (mut d, mut e) = (0., 0.);
                for r in ranges {
                    for ((a, b), c) in v[r.clone()].iter().zip(&next[r.clone()]).zip(&q[r.clone()])
                    {
                        d += a * c;
                        e += b * c;
                    }
                }
                if d != 0. || e != 0. {
                    for r in ranges {
                        for ((a, b), c) in v[r.clone()]
                            .iter_mut()
                            .zip(&mut next[r.clone()])
                            .zip(&q[r.clone()])
                        {
                            *a -= d * c;
                            *b -= e * c;
                        }
                    }
                }
            }
        } else {
            for q in &basis {
                remove(&mut v, q);
            }
        }
        let len = norm2(&v).sqrt();
        if len > initial * 1e-7 {
            for a in &mut v {
                *a /= len;
            }
            // Skip the two longest runs of zeros in the X and Y coordinates.
            let (mut first, mut second) = (0..0, 0..0);
            let mut start = 0;
            for i in 0..=v.len() {
                if v.get(i) == Some(&0.) {
                    continue;
                }
                let gap = start..i;
                if gap.len() > first.len() {
                    second = first;
                    first = gap;
                } else if gap.len() > second.len() {
                    second = gap;
                }
                start = i + 1;
            }
            if second.end < first.end {
                std::mem::swap(&mut first, &mut second);
            }
            let ranges = [0..first.start, first.end..second.start, second.end..v.len()];
            let row = (v, ranges);
            if let Some((next, _)) = &mut pending {
                remove(next, &row);
            }
            basis.push(row);
        }
    }
    std::array::from_fn(|i| {
        let mut v = vec![0.; j.cols];
        if let Some(&(slot, _)) = axes.get(i) {
            v[slot] = 1.;
            for q in &basis {
                remove(&mut v, q);
            }
        }
        v
    })
}

// Use the inverse on the axes that permit a movement.
fn target_step([u, v]: &[Vec<f64>; 2], [x, y]: [f64; 2]) -> Vec<f64> {
    let a = norm2(u);
    let b: f64 = u.iter().zip(v).map(|(p, q)| p * q).sum();
    let c = norm2(v);
    let high = 0.5 * (a + c + (a - c).hypot(2. * b));
    let det = a * c - b * b;
    let (s, t) = if high < 1e-12 {
        (0., 0.)
    } else if det > high * high * 1e-8 {
        ((c * x - b * y) / det, (a * y - b * x) / det)
    } else {
        (
            (a * x + b * y) / (high * high),
            (b * x + c * y) / (high * high),
        )
    };
    u.iter().zip(v).map(|(p, q)| s * p + t * q).collect()
}

/// The target has one radius or up to two coordinates of a point.
/// The caller can hold the centre of an arc.
pub(crate) fn drag(
    g: &mut Geometry,
    rules: &Set<Id>,
    target: &[(Var, f64)],
    held: &[Ref],
) -> Result<(), SketchError> {
    drag_with_arc(g, rules, target, held, None)
}

pub(crate) fn drag_with_arc(
    g: &mut Geometry,
    rules: &Set<Id>,
    target: &[(Var, f64)],
    held: &[Ref],
    free: Option<(Id, [(Var, f64); 2])>,
) -> Result<(), SketchError> {
    drag_attempts(g, rules, target, held, free, true)
}

pub(crate) fn drag_attempts(
    g: &mut Geometry,
    rules: &Set<Id>,
    target: &[(Var, f64)],
    held: &[Ref],
    free: Option<(Id, [(Var, f64); 2])>,
    direct: bool,
) -> Result<(), SketchError> {
    let freedom = free.map_or(Freedom::FixedSweep, |(id, _)| Freedom::FreeEnd(id));
    if target.is_empty() || target.len() > 2 || target.iter().any(|(_, v)| !v.is_finite()) {
        return Err(CONFLICT);
    }
    let seeds: Vec<_> = target.iter().map(|(v, _)| v.reference()).collect();
    let part = Part::new(g, rules, &seeds);
    let vars: Vec<_> = target.iter().map(|&(v, _)| v).collect();
    // A point slides on its curve. If the curve itself is the target,
    // its points and radius must remain available to the solver.
    let classes = Classes::local(g, &part)?;
    let mut centers = vec![];
    let mut own_circles = Set::new();
    for c in g.constraints.iter().filter(|c| part.rules.contains(&c.id)) {
        if let K::Polygon { .. } = c.kind {
            let p = crate::polygon::Parts::read(g, &c.refs).ok_or(CONFLICT)?;
            if let Some(Ref::Point(q)) = seeds.first()
                && p.corners.iter().any(|&v| {
                    classes.root(X(v)) == classes.root(X(*q))
                        && classes.root(Y(v)) == classes.root(Y(*q))
                })
            {
                centers.push(Ref::Point(p.center));
                own_circles.insert(p.circle);
            }
        }
    }
    let mut required = held.to_vec();
    required.extend(&centers);
    let held = required.as_slice();
    if direct && free.is_none() {
        for c in g.constraints.iter().filter(|c| part.rules.contains(&c.id)) {
            let K::Polygon { circle, locked } = c.kind else {
                continue;
            };
            let p = crate::polygon::Parts::read(g, &c.refs).ok_or(CONFLICT)?;
            let corner = matches!(seeds.first(),Some(Ref::Point(q)) if p.corners.contains(q));
            if !corner
                && !matches!(seeds.first(),Some(Ref::Point(q)) if *q==p.center)
                && part.rules.len() != 1
            {
                continue;
            }
            let Some(values) = p.drag_values(g, circle, locked, target) else {
                continue;
            };
            let sys = System::new(g, &part, &[], held, freedom, &vars)?;
            let attempt = |values: Vec<(Var, f64)>| -> Option<Geometry> {
                let mut x = sys.initial.clone();
                for &(v, t) in &values {
                    let i = *sys.slots.get(&v)?;
                    if i < sys.weight.len() {
                        x[i] = t;
                    }
                }
                let out = sys.result(g, &part, &x).ok()?;
                values
                    .iter()
                    .all(|&(v, t)| v.value(&out).is_some_and(|a| (a - t).abs() < 1e-8))
                    .then_some(out)
            };
            if let Some(out) = attempt(values) {
                *g = out;
                return Ok(());
            }
            // The nearest point on a fixed circle has the direction of the pointer.
            if corner
                && !locked
                && let Some(values) = p.drag_values(g, circle, true, target)
                && let Some(out) = attempt(values)
                && radius_fixed(g, &part, held, p.circle)?
            {
                *g = out;
                return Ok(());
            }
        }
    }
    let mut fixed = held.to_vec();
    let mut goal = free.map_or_else(|| target.to_vec(), |(_, values)| values.to_vec());
    for c in g.constraints.iter().filter(|c| part.rules.contains(&c.id)) {
        if let (K::Coincident, [Ref::Point(p), Ref::Element(e)]) = (&c.kind, c.refs.as_slice())
            && let Some(Ref::Point(q)) = seeds.first()
            && classes.root(X(*p)) == classes.root(X(*q))
            && classes.root(Y(*p)) == classes.root(Y(*q))
            && !g
                .element(*e)
                .is_some_and(|curve| curve.shape.points().contains(p))
        {
            if own_circles.contains(e) {
                continue;
            }
            fixed.push(Ref::Element(*e));
            // On a fixed circle the nearest direction gives the same
            // minimum. It also gives a useful step near the centre.
            if let Some(
                crate::Entity::Circle { center, radius }
                | crate::Entity::Arc { center, radius, .. },
            ) = g.element(*e).and_then(|e| g.resolve(e))
                && let Some(&(_, x)) = target.iter().find(|(v, _)| *v == X(*q))
                && let Some(&(_, y)) = target.iter().find(|(v, _)| *v == Y(*q))
            {
                let d = center.distance(Point::new(x, y));
                if d > 0. {
                    goal = vec![
                        (X(*q), center.x + (x - center.x) / d * radius),
                        (Y(*q), center.y + (y - center.y) / d * radius),
                    ];
                } else {
                    goal = vec![
                        (X(*q), X(*q).value(g).ok_or(CONFLICT)?),
                        (Y(*q), Y(*q).value(g).ok_or(CONFLICT)?),
                    ];
                }
            }
        }
    }
    if !fixed.is_empty() {
        let initial: Vec<_> = vars.iter().map(|v| v.value(g)).collect();
        let changed = |model: &Geometry| {
            vars.iter()
                .zip(&initial)
                .any(|(v, old)| v.value(model) != *old)
        };
        if let Some((id, _)) = free
            && let Some(trial) = arc_path(g, id, &goal, &part, &fixed, &vars, freedom)
        {
            *g = trial;
            return Ok(());
        }
        match drag_in(g, &part, &goal, &fixed, &vars, freedom) {
            Ok(()) if changed(g) || target.iter().all(|(v, t)| v.value(g) == Some(*t)) => {
                return Ok(());
            }
            Ok(()) if free.is_none() && fixed.len() == 1 && goal != target => return Ok(()),
            Ok(()) | Err(crate::connect::LOCKED) | Err(CONFLICT) => {}
            Err(e) => return Err(e),
        }
        if free.is_some()
            && fixed != held
            && drag_in(g, &part, &goal, held, &vars, freedom).is_ok()
            && changed(g)
        {
            return Ok(());
        }
    }
    drag_in(g, &part, target, &centers, &vars, freedom)
}

// A long turn can first increase the distance to the pointer. Use intermediate
// targets on the same side of the other end and check each step separately.
fn arc_path(
    g: &Geometry,
    id: Id,
    goal: &[(Var, f64)],
    part: &Part,
    fixed: &[Ref],
    vars: &[Var],
    freedom: Freedom,
) -> Option<Geometry> {
    let [(X(p), x), (Y(_), y)] = *goal else {
        return None;
    };
    let e = g.element(id)?;
    let Shape::Arc { start, .. } = e.shape else {
        return None;
    };
    let crate::Entity::Arc {
        center,
        radius,
        start_deg,
        sweep_deg,
    } = g.resolve(e)?
    else {
        return None;
    };
    let angle = (y - center.y).atan2(x - center.x).to_degrees();
    let (from, change) = if p == start {
        (
            start_deg,
            sweep_deg - (start_deg + sweep_deg - angle).rem_euclid(360.),
        )
    } else {
        (
            start_deg + sweep_deg,
            (angle - start_deg).rem_euclid(360.) - sweep_deg,
        )
    };
    if change.abs() < 150. {
        return None;
    }
    let mut out = g.clone();
    let n = (change.abs() / 75.).ceil() as i32;
    for i in 1..n {
        let a = (from + change * f64::from(i) / f64::from(n)).to_radians();
        let target = [
            (X(p), center.x + radius * a.cos()),
            (Y(p), center.y + radius * a.sin()),
        ];
        drag_in(&mut out, part, &target, fixed, vars, freedom).ok()?;
        if target
            .iter()
            .any(|(v, t)| v.value(&out).is_none_or(|x| (x - t).abs() > ACCEPT))
        {
            return None;
        }
    }
    drag_in(&mut out, part, goal, fixed, vars, freedom).ok()?;
    Some(out)
}

fn drag_in(
    g: &mut Geometry,
    part: &Part,
    goal: &[(Var, f64)],
    fixed: &[Ref],
    vars: &[Var],
    freedom: Freedom,
) -> Result<(), SketchError> {
    let solve = |freedom| drag_solution(g, part, goal, fixed, vars, freedom);
    let best = solve(freedom);
    let distance = |model: &Geometry| {
        goal.iter()
            .map(|(v, t)| (v.value(model).unwrap_or(f64::INFINITY) - t).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let error = best.as_ref().map_or(f64::INFINITY, distance);
    *g = if error > ACCEPT
        && part.mixed(g)
        && let Ok(other) = solve(Freedom::Mixed)
        && distance(&other) + ACCEPT < error
    {
        other
    } else {
        best?
    };

    Ok(())
}

fn drag_solution(
    g: &Geometry,
    part: &Part,
    goal: &[(Var, f64)],
    fixed: &[Ref],
    vars: &[Var],
    freedom: Freedom,
) -> Result<Geometry, SketchError> {
    let mut sys = System::new(g, part, &[], fixed, freedom, vars)?;
    let mut axes = vec![];
    for &(v, value) in goal {
        let &slot = sys.slots.get(&v).ok_or(CONFLICT)?;
        if slot < sys.weight.len() {
            axes.push((slot, value));
        }
    }
    if axes.is_empty() {
        return Err(crate::connect::LOCKED);
    }
    let error = |x: &[f64]| {
        let mut e = [0.; 2];
        for (i, &(s, t)) in axes.iter().enumerate() {
            e[i] = t - x[s];
        }
        e
    };
    let mut x = sys.initial.clone();
    if !sys.correct(&mut x, 16) {
        return Err(CONFLICT);
    }
    let mut best = sys.result(g, part, &x)?;
    let max_step = 2. * norm2(&error(&x)).sqrt().max(1.);
    let mut gain = 1_f64;
    for _ in 0..96 {
        let e = error(&x);
        let cost = norm2(&e);
        if cost < 1e-14 {
            for &(slot, value) in &axes {
                x[slot] = value;
            }
            // The target can move each row by 1e-7. A dimension needs a second correction.
            if let Ok(candidate) = sys.result(&best, part, &x) {
                best = candidate
            }
            break;
        }
        let dirs = directions(sys.jacobian(&mut x), &axes);
        if !fixed.is_empty() && dirs.iter().all(|d| norm2(d) < 1e-14) {
            return Err(CONFLICT);
        }
        let step = target_step(&dirs, e);
        // A radial error can stay after a full tangent step. Permit a
        // larger step only if the tangent cannot reach the target.
        let limited = axes
            .iter()
            .enumerate()
            .any(|(i, &(s, _))| (step[s] - e[i]).abs() > 1e-7);
        let max_gain = if limited { 1e8 } else { 1. };
        let mut accepted = false;
        // Probe both signs if the pointer is opposite a point on a circle.
        'search: for (i, d) in [&step, &dirs[0], &dirs[1]].into_iter().enumerate() {
            let len = norm2(d).sqrt();
            if len < 1e-12 {
                continue;
            }
            let scale = if i == 0 {
                gain.min(max_step / len)
            } else {
                0.25 * max_step / len
            };
            for k in 0..if i == 0 { 8 } else { 2 } {
                let alpha = scale
                    * if i == 0 {
                        0.5_f64.powi(k)
                    } else if k == 0 {
                        1.
                    } else {
                        -1.
                    };
                let mut trial = x.clone();
                for (t, delta) in trial.iter_mut().zip(d) {
                    *t += alpha * delta;
                }
                if sys.rows.is_empty() && i == 0 && k == 0 {
                    for &(s, t) in &axes {
                        trial[s] = t;
                    }
                }
                if !sys.correct(&mut trial, 12)
                    || norm2(&error(&trial)) >= cost - 1e-14 * cost.max(1.)
                {
                    continue;
                }
                let Ok(candidate) = sys.result(&best, part, &trial) else {
                    continue;
                };

                x = trial;
                best = candidate;
                gain = if i == 0 {
                    (alpha * 1.5).clamp(1e-8, max_gain)
                } else {
                    1.
                };
                accepted = true;
                break 'search;
            }
        }
        if !accepted {
            break;
        }
    }
    let dimensioned = sys.rows.iter().any(|row| {
        use Rule::*;
        matches!(row.rule, Distance(_) | Offset(_) | Radius(_) | Angle(_))
    });
    if dimensioned {
        // Hold the pointer axes and close the small errors of the other coordinates.
        for &(slot, _) in &axes {
            sys.weight[slot] = 1e150;
        }
        if sys.correct(&mut x, 16)
            && let Ok(candidate) = sys.result(&best, part, &x)
        {
            best = candidate;
        }
    }
    Ok(best)
}

/// The corner drag already holds the centre. Check whether the radius removes another degree of freedom.
fn radius_fixed(g: &Geometry, part: &Part, held: &[Ref], circle: Id) -> Result<bool, SketchError> {
    let sys = System::new(g, part, &[], held, Freedom::Rank, &[])?;
    let col = *sys.slots.get(&Radius(circle)).ok_or(CONFLICT)?;
    if col >= sys.weight.len() {
        return Ok(true);
    }
    let mut fixed = held.to_vec();
    fixed.push(Ref::Element(circle));
    let restricted = System::new(g, part, &[], &fixed, Freedom::Rank, &[])?;
    let free = |sys: &System| sys.weight.len() - reduced(sys).1.len();
    Ok(free(&sys) == free(&restricted))
}

/// Use the same seeds and the same solution for both rank checks.
/// Count all possible changes, which include changes of a radius or a sweep.
pub(crate) fn degrees_of_freedom(
    g: &Geometry,
    rules: &Set<Id>,
    seeds: &[Ref],
) -> Result<usize, SketchError> {
    let part = Part::new(g, rules, seeds);
    let sys = System::new(g, &part, &[], &[], Freedom::Rank, &[])?;
    let (j, pivots) = reduced(&sys);
    Ok(j.cols - pivots.len())
}

fn reduced(sys: &System) -> (Mat, Vec<usize>) {
    let mut j = sys.jacobian(&mut sys.initial.clone());
    for row in j.data.chunks_exact_mut(j.cols.max(1)) {
        let length = norm2(row).sqrt();
        if length > 0. {
            for value in row {
                *value /= length;
            }
        }
    }
    let pivots = rref(&mut j, 1e-7);
    (j, pivots)
}

// At a tangent the gradients can agree at only one point. Move along
// each free direction and restore the old rules before the second check.
pub(crate) fn separates(
    g: &Geometry,
    rules: &Set<Id>,
    id: Id,
    budget: &mut Budget,
) -> Result<bool, SketchError> {
    let new = g.constraint(id).ok_or(SketchError::NotFound(id))?;
    let part = Part::new(g, rules, &new.refs);
    let sys = System::new(g, &part, &[], &[], Freedom::Rank, &[])?;
    let (j, pivots) = reduced(&sys);
    // At a tangent the normal error is approximately step² / (2 × radius).
    // Use the size of the connected part, independent of its position.
    let bounds = part
        .refs
        .iter()
        .filter_map(|&r| match r {
            Ref::Point(id) => {
                let p = g.point(id)?.pos;
                Some(sketchanova_geom::Rect { min: p, max: p })
            }
            Ref::Element(id) => g.resolve(g.element(id)?)?.bounds(),
        })
        .reduce(sketchanova_geom::Rect::union);
    let extent = bounds.map_or(0., |b| b.width().max(b.height()));
    let distance = (32. * ACCEPT * extent.max(ACCEPT)).sqrt();
    let mut columns = Set::new();
    for &r in &new.refs {
        for v in variables(g, r)? {
            if let Some(&slot) = sys.slots.get(&v) {
                columns.insert(slot);
            }
        }
    }
    for col in (0..j.cols).filter(|i| pivots.binary_search(i).is_err()) {
        let mut delta = vec![0.; j.cols];
        delta[col] = 1.;
        for (row, &p) in pivots.iter().enumerate() {
            delta[p] = -j.get(row, col);
        }
        if !columns
            .iter()
            .any(|&i| delta.get(i).is_some_and(|x| x.abs() > 1e-9))
        {
            continue;
        }
        let step = distance / norm2(&delta).sqrt();
        for sign in [1., -1.] {
            let mut x = sys.initial.clone();
            for (v, d) in x.iter_mut().zip(&delta) {
                *v += sign * step * d;
            }
            budget.charge((j.cols as u64).saturating_pow(2))?;
            if sys.correct_with(&mut x, 12, budget)?
                && let Ok(trial) = sys.result(g, &part, &x)
                && !satisfied(&trial, new)
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

// A quarter turn changes the direction class. The horizontal axis is the
// reference for both axis constraints. A shortest path needs each of its edges.
fn direction_conflict(g: &Geometry, rules: &Set<Id>) -> Option<Set<Id>> {
    let edge = |c: &Constraint| match (&c.kind, c.refs.as_slice()) {
        (K::Perpendicular, [Ref::Element(a), Ref::Element(b)]) => Some((Some(*a), Some(*b), true)),
        (K::Horizontal | K::Vertical, [Ref::Element(a)]) => {
            Some((Some(*a), None, c.kind == K::Vertical))
        }
        _ => None,
    };
    let last = g.constraints.last()?;
    if !rules.contains(&last.id) {
        return None;
    }
    let (a, b, turn) = edge(last)?;
    let mut graph = Map::new();
    for c in g
        .constraints
        .iter()
        .filter(|c| c.id != last.id && rules.contains(&c.id))
    {
        if let Some((x, y, t)) = edge(c) {
            for (p, q) in [(x, y), (y, x)] {
                graph.entry(p).or_insert_with(Vec::new).push((q, t, c.id));
            }
        }
    }
    let mut queue = VecDeque::from([(a, false)]);
    let mut parent = Map::new();
    while let Some((v, parity)) = queue.pop_front() {
        if v == b {
            if parity == turn {
                return None;
            }
            let mut ids = Set::from([last.id]);
            let mut at = b;
            while at != a {
                let &(prev, id) = parent.get(&at)?;
                ids.insert(id);
                at = prev;
            }
            return Some(ids);
        }
        for &(next, t, id) in graph.get(&v).into_iter().flatten() {
            if next != a && !parent.contains_key(&next) {
                parent.insert(next, (v, id));
                queue.push_back((next, parity != t));
            }
        }
    }
    None
}

pub(crate) fn names(g: &Geometry, remaining: &Set<Id>) -> Vec<String> {
    g.constraints
        .iter()
        .filter(|c| remaining.contains(&c.id))
        .map(|c| {
            format!(
                "{} ({})",
                c.kind.name(),
                c.refs
                    .iter()
                    .map(|&r| g.ref_name(r))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect()
}

/// Constraint and element IDs share one namespace. Remove each rule, lock
/// or projection that the refusal does not need.
pub(crate) fn conflict_ids(
    g: &Geometry,
    rules: &Set<Id>,
    seeds: &[Ref],
    exact: &[(Var, f64)],
    budget: &mut Budget,
) -> Set<Id> {
    let mut refs = seeds.to_vec();
    refs.extend(exact.iter().map(|(v, _)| v.reference()));

    if exact.is_empty()
        && let Some(ids) = direction_conflict(g, rules)
    {
        return ids;
    }
    let part = Part::new(g, rules, &refs);
    // If both axes must be equal, test that cause directly. A trial with
    // only one rule can still collapse a line at its initial position.
    let collapse = |ids: &Set<Id>| {
        Classes::build(g, ids, Some(&part.refs)).is_ok_and(|classes| {
            part.refs.iter().any(|r| {
                let Ref::Element(e) = *r else { return false };
                line(g, e).is_some_and(|[a, b]| {
                    classes.root(X(a)) == classes.root(X(b))
                        && classes.root(Y(a)) == classes.root(Y(b))
                })
            })
        })
    };
    let forced = collapse(&part.rules);
    let fixed: Vec<_> = g
        .elements
        .iter()
        .filter(|e| {
            (e.locked || e.link.is_some())
                && (part.refs.contains(&Ref::Element(e.id))
                    || e.members()
                        .iter()
                        .any(|id| part.refs.contains(&Ref::Element(*id))))
        })
        .map(|e| (e.id, e.link))
        .collect();
    let mut remaining = part.rules;
    if !forced {
        remaining.extend(fixed.iter().map(|(id, _)| *id));
    }
    let mut fails = |ids: &Set<Id>| -> Option<bool> {
        // A trial also builds the index and the connected part, even with no equations.
        budget
            .charge(
                2_000_000_u64.saturating_add(
                    (part.refs.len() as u64)
                        .saturating_pow(2)
                        .saturating_mul(32),
                ),
            )
            .ok()?;
        if forced {
            return Some(collapse(ids));
        }
        use Freedom::*;
        let mut trial = g.clone();
        for &(id, link) in &fixed {
            if !ids.contains(&id) {
                let e = trial.element_mut(id)?;
                e.locked = false;
                e.link = None;
                if link.is_some() {
                    for p in trial.points.iter_mut().filter(|p| p.link == link) {
                        p.link = None;
                    }
                }
            }
        }
        let open = trial
            .constraints
            .iter()
            .find(|c| c.kind.is_dimension() && ids.contains(&c.id) && !satisfied(&trial, c))
            .map(|c| c.id);
        let result = match open {
            Some(id) if exact.is_empty() => add_dimension(&mut trial, ids, id, budget),
            _ => attempts(
                &mut trial,
                ids,
                seeds,
                exact,
                &[
                    (&[], FixedSweep),
                    (&[], FreeSweep),
                    (&[], Mixed),
                    (&[], FreeRadii),
                ],
                budget,
                false,
            ),
        };
        match result {
            Err(LIMIT) | Err(WORK_LIMIT) => None,
            result => Some(result.is_err()),
        }
    };
    // Remove groups first. If a smaller test cannot confirm the conflict,
    // the command gives the refusal without a list of names.
    let mut width = remaining.len().div_ceil(2);
    while width > 0 {
        let ids: Vec<_> = remaining.iter().copied().collect();
        for group in ids.chunks(width) {
            let mut trial = remaining.clone();
            for id in group {
                trial.remove(id);
            }
            match fails(&trial) {
                Some(true) => remaining = trial,
                Some(false) => {}
                None => return Set::new(),
            }
        }
        width /= 2;
    }
    for id in &remaining {
        let mut trial = remaining.clone();
        trial.remove(id);
        if fails(&trial) != Some(false) {
            return Set::new();
        }
    }
    remaining
}

/// Active rules and tangent contacts before a projection update.
pub struct ProjectionState {
    rules: Set<Id>,
    contacts: Map<Id, Contact>,
}

impl Geometry {
    pub fn projection_state(&self) -> ProjectionState {
        let rules = active(self);
        let contacts = self
            .constraints
            .iter()
            .filter(|c| c.kind == K::Tangent && rules.contains(&c.id))
            .filter_map(|c| Some((c.id, contact(self, &c.refs)?)))
            .collect();
        ProjectionState { rules, contacts }
    }
}

pub(crate) fn follow(g: &mut Geometry, moved: &[(Id, Point)], state: &ProjectionState) {
    use Freedom::*;
    let before = &state.rules;
    let solve = |g: &mut Geometry, part: &Part| {
        attempts_in(
            g,
            part,
            &[],
            &[
                (&[], FixedSweep),
                (&[], FreeSweep),
                (&[], Mixed),
                (&[], FreeRadii),
            ],
            &mut Budget(u64::MAX),
            false,
        )
    };

    let all: Set<_> = g
        .constraints
        .iter()
        // An inactive tangent has no reliable side after a failed update.
        .filter(|c| {
            c.has_effect()
                && (!(c.kind.is_dimension() || c.kind == K::Tangent) || before.contains(&c.id))
        })
        .map(|c| c.id)
        .collect();
    if all.is_empty() {
        return;
    }
    let mut visited = Set::new();
    for &(p, _) in moved {
        let seed = Ref::Point(p);
        if visited.contains(&seed) {
            continue;
        }
        let mut part = Part::new(g, &all, &[seed]);
        part.contacts = part
            .rules
            .iter()
            .filter_map(|id| Some((*id, *state.contacts.get(id)?)))
            .collect();
        visited.extend(part.refs.iter().copied());
        if part.rules.is_empty() || solve(g, &part).is_ok() {
            continue;
        }
        let mut order: Vec<_> = g
            .constraints
            .iter()
            .filter(|c| part.rules.contains(&c.id))
            .map(|c| (c.kind != K::Fixed, !before.contains(&c.id), c.id))
            .collect();
        order.sort_by_key(|&(other, inactive, _)| (other, inactive));
        part.rules.clear();
        let mut best = g.clone();
        for (_, _, id) in order {
            part.rules.insert(id);
            let mut trial = g.clone();
            if solve(&mut trial, &part).is_ok() {
                best = trial;
            } else {
                part.rules.remove(&id);
            }
        }
        *g = best;
    }
}

#[cfg(test)]
mod tests;
