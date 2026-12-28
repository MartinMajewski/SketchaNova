//! The constraint solver for one connected part of a sketch (specification 033).
use crate::{Constraint, ConstraintKind as K, Geometry, Id, Ref, Shape, SketchError};
use sketchanova_geom::Point;
use std::collections::{BTreeMap as Map, BTreeSet as Set};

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

impl Var {
    fn reference(self) -> Ref {
        match self {
            X(p) | Y(p) => Ref::Point(p),
            Radius(e) => Ref::Element(e),
        }
    }
    fn value(self, g: &Geometry) -> Option<f64> {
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

fn line(g: &Geometry, id: Id) -> Option<[Id; 2]> {
    if let Shape::Line { a, b } = g.element(id)?.shape {
        Some([a, b])
    } else {
        None
    }
}

fn equal(g: &Geometry, c: &Constraint) -> Option<Vec<(Var, Var)>> {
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
enum Rule {
    Perpendicular,
    Line,
    Circle,
    Arc,
    CentreX(f64),
    CentreY(f64),
}

impl Rule {
    // Each pair of entries gives the coordinates of one point.
    fn error(self, v: &[f64]) -> f64 {
        let p = |i: usize| Point::new(v[i], v[i + 1]);
        let (a, b) = (p(0), p(2));
        if matches!(self, Self::Circle) {
            return a.distance(b) - v[4];
        }
        let c = p(4);
        let (x, y) = (b.x - a.x, b.y - a.y);
        match self {
            Self::Perpendicular => {
                let d = p(6);
                (x * (d.x - c.x) + y * (d.y - c.y)) / (a.distance(b) * c.distance(d))
            }
            Self::Line => (x * (c.y - a.y) - y * (c.x - a.x)) / a.distance(b),
            Self::Circle => a.distance(b) - v[4],
            Self::Arc => a.distance(b) - a.distance(c),
            Self::CentreX(k) => x * 0.5 - (c.y - b.y) * k + (c.x - a.x) * 0.5,
            Self::CentreY(k) => (b.y - a.y) * 0.5 + (c.y - a.y) * 0.5 + (c.x - b.x) * k,
        }
    }
}

fn equation(g: &Geometry, c: &Constraint) -> Option<(Rule, Vec<Var>)> {
    use Ref::{Element, Point};
    let pair = |p| [X(p), Y(p)];
    match (&c.kind, c.refs.as_slice()) {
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

pub(crate) fn satisfied(g: &Geometry, c: &Constraint) -> bool {
    if let Some(pairs) = equal(g, c) {
        return pairs.iter().all(|&(a, b)| {
            a.value(g)
                .zip(b.value(g))
                .is_some_and(|(x, y)| (x - y).abs() <= ACCEPT)
        });
    }
    equation(g, c).is_some_and(|(rule, vars)| {
        let values: Option<Vec<_>> = vars.iter().map(|v| v.value(g)).collect();
        values.is_some_and(|v| rule.error(&v).abs() <= ACCEPT)
    })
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
    parent: Map<Var, Var>,
    fixed: Map<Var, f64>,
}

impl Classes {
    pub(crate) fn new(g: &Geometry, rules: &Set<Id>) -> Result<Self, SketchError> {
        let mut classes = Self::default();
        for c in g.constraints.iter().filter(|c| rules.contains(&c.id)) {
            for (a, b) in equal(g, c).unwrap_or_default() {
                let (a, b) = (classes.root(a), classes.root(b));
                if a != b {
                    classes.parent.insert(a.max(b), a.min(b));
                }
            }
        }
        let index = g.index();
        for p in &g.points {
            if p.link.is_some() || index.locked_points.contains(&p.id) {
                classes.pin(X(p.id), p.pos.x)?;
                classes.pin(Y(p.id), p.pos.y)?;
            }
        }
        for e in &g.elements {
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
    fn pin(&mut self, v: Var, value: f64) -> Result<(), SketchError> {
        if !value.is_finite()
            || self
                .fixed
                .insert(self.root(v), value)
                .is_some_and(|old| old != value)
        {
            return Err(CONFLICT);
        }
        Ok(())
    }
}

struct Part {
    refs: Set<Ref>,
    rules: Set<Id>,
}

impl Part {
    fn new(g: &Geometry, rules: &Set<Id>, seeds: &[Ref]) -> Self {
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
        Self { refs, rules }
    }
}

#[cfg(test)]
mod tests;
