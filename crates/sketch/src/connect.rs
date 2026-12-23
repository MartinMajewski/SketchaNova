//! Connections: elements that use the same end point (spec 019, FR-001 to FR-011). A move keeps
//! each connected arc on its two ends (research R3).
use crate::{ConstraintKind, Element, Geometry, Id, Ids, Ref, Shape, SketchError, check_refs};
use sketchanova_geom::Point;
use std::collections::{BTreeMap, BTreeSet};

/// Two positions within this distance are the same position (FR-004).
pub const SAME_MM: f64 = 0.001;
/// Below this length a direction has no value.
const EPS: f64 = 1e-9;
/// The permitted rounding error of a centre in mm and of a sweep in degrees.
const SAME_CENTRE: f64 = 1e-6;
const SAME_SWEEP: f64 = 1e-6;

const LOCKED: SketchError = SketchError::BadValue("A locked element uses this point.");
const FULL_TURN: SketchError =
    SketchError::BadValue("An arc with a full turn keeps its start and its end together.");
const TWO_CENTRES: SketchError =
    SketchError::BadValue("The arcs with this common centre need different centres.");

/// An end of a new line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineEnd {
    /// A new point at this position.
    New(Point),
    /// A point of the sketch, so the line is connected.
    Shared(Id),
}

impl From<Point> for LineEnd {
    fn from(p: Point) -> Self {
        LineEnd::New(p)
    }
}

impl Shape {
    /// The start and the end of a line or an arc.
    pub fn ends(&self) -> Option<[Id; 2]> {
        match *self {
            Shape::Line { a, b } => Some([a, b]),
            Shape::Arc { start, end, .. } => Some([start, end]),
            _ => None,
        }
    }

    /// As a search in [`Shape::points`], without a list. The control points of a large selection
    /// ask this for each element.
    fn uses(&self, id: Id) -> bool {
        match *self {
            Shape::Point { p } => p == id,
            Shape::Line { a, b } => a == id || b == id,
            Shape::Circle { center, .. } | Shape::Polygon { center, .. } => center == id,
            Shape::Arc { center, start, end } => center == id || start == id || end == id,
            Shape::Profile { .. } => false,
        }
    }

    fn replace(&mut self, old: Id, new: Id) {
        let ids: Vec<Id> = self
            .points()
            .into_iter()
            .map(|p| if p == old { new } else { p })
            .collect();
        if let Some(shape) = self.with_points(&ids) {
            *self = shape;
        }
    }
}

/// The centre of the counter-clockwise arc from `s` to `e` with this sweep.
fn arc_centre(sweep_deg: f64, s: Point, e: Point) -> Point {
    let k = 0.5 / (sweep_deg.to_radians() / 2.0).tan();
    Point::new(
        (s.x + e.x) / 2.0 - (e.y - s.y) * k,
        (s.y + e.y) / 2.0 + (e.x - s.x) * k,
    )
}

/// Two arcs can give a position for one point. The positions must agree.
fn place(to: &mut BTreeMap<Id, Point>, id: Id, p: Point) -> Result<(), SketchError> {
    match to.insert(id, p) {
        Some(old) if old.distance(p) > SAME_CENTRE => Err(TWO_CENTRES),
        _ => Ok(()),
    }
}

impl Geometry {
    fn sweep(&self, e: &Element) -> Option<f64> {
        match self.resolve(e)? {
            crate::Entity::Arc { sweep_deg, .. } => Some(sweep_deg),
            _ => None,
        }
    }

    /// How far the end of an arc is from its circle.
    pub fn end_error(&self, shape: &Shape) -> f64 {
        let Shape::Arc { center, start, end } = *shape else {
            return 0.0;
        };
        let at = |id| self.point(id).map(|p| p.pos);
        match (at(center), at(start), at(end)) {
            (Some(c), Some(s), Some(e)) => (c.distance(s) - c.distance(e)).abs(),
            _ => 0.0,
        }
    }

    /// Refuses an arc whose end is not on its circle (FR-011).
    pub(crate) fn check_arc(&self, shape: &Shape) -> Result<(), SketchError> {
        // The comparison also refuses a radius that is not a number.
        if self.end_error(shape) <= SAME_MM {
            Ok(())
        } else {
            Err(SketchError::BadValue(
                "The end of an arc must be on its circle.",
            ))
        }
    }

    /// All points that a move of the points `listed` changes: both ends of an arc whose centre
    /// moves, and the centre of an arc with a moved end.
    pub(crate) fn touched(&self, listed: &[Id]) -> BTreeSet<Id> {
        let mut out: BTreeSet<Id> = listed.iter().copied().collect();
        for (center, ends) in self.arcs() {
            if listed.contains(&center) && !ends.iter().any(|p| listed.contains(p)) {
                out.extend(ends);
            }
        }
        let moved = out.clone();
        for (center, ends) in self.arcs() {
            if ends.iter().any(|p| moved.contains(p)) {
                out.insert(center);
            }
        }
        out
    }

    /// The centre and the two ends of each arc.
    fn arcs(&self) -> impl Iterator<Item = (Id, [Id; 2])> {
        self.elements.iter().filter_map(|e| match e.shape {
            Shape::Arc { center, start, end } => Some((center, [start, end])),
            _ => None,
        })
    }

    /// Refuses a change of projected points and of points that a locked element uses.
    pub(crate) fn check_free(&self, points: &BTreeSet<Id>) -> Result<(), SketchError> {
        for &id in points {
            let p = self.point(id).ok_or(SketchError::NotFound(id))?;
            if p.link.is_some() {
                return Err(SketchError::ReadOnly(id));
            }
        }
        if self
            .elements
            .iter()
            .any(|e| points.iter().any(|&p| e.shape.uses(p)) && self.is_locked(e))
        {
            return Err(LOCKED);
        }
        Ok(())
    }

    /// Moves points. An arc with a moved end keeps its sweep and its other end; its centre
    /// follows. An arc with a moved centre moves as a whole. If a rule fails, the sketch stays
    /// unchanged.
    pub fn move_points(&mut self, moves: &[(Id, Point)]) -> Result<(), SketchError> {
        self.move_points_except(moves, None)
    }

    /// As [`Geometry::move_points`], but the arc `free` follows the list (spec 012, FR-019).
    pub(crate) fn move_points_except(
        &mut self,
        moves: &[(Id, Point)],
        free: Option<Id>,
    ) -> Result<(), SketchError> {
        let listed: BTreeMap<Id, Point> = moves.iter().copied().collect();
        let ids: Vec<Id> = listed.keys().copied().collect();
        self.check_free(&self.touched(&ids))?;

        // All new positions come from the old state. First the arcs that move as a whole.
        let pos = |id| {
            self.point(id)
                .map(|p| p.pos)
                .ok_or(SketchError::NotFound(id))
        };
        let mut to = listed.clone();
        let mut whole = BTreeSet::new();
        for e in self.elements.iter().filter(|e| Some(e.id) != free) {
            let Shape::Arc { center, start, end } = e.shape else {
                continue;
            };
            let Some(c) = listed.get(&center) else {
                continue;
            };
            if listed.contains_key(&start) || listed.contains_key(&end) {
                continue;
            }
            let old = pos(center)?;
            // The end of an old file can be beside its circle: use the visible end.
            for (id, p) in [(start, pos(start)?), (end, self.visible_end(e)?)] {
                place(
                    &mut to,
                    id,
                    Point::new(p.x + c.x - old.x, p.y + c.y - old.y),
                )?;
            }
            whole.insert(e.id);
        }
        // Then the centres of the arcs that have a moved end.
        let moved = to.clone();
        for e in self.elements.iter().filter(|e| Some(e.id) != free) {
            let Shape::Arc { center, start, end } = e.shape else {
                continue;
            };
            if whole.contains(&e.id) || !(moved.contains_key(&start) || moved.contains_key(&end)) {
                continue;
            }
            let new = |id| moved.get(&id).copied().map_or_else(|| pos(id), Ok);
            let (s, t) = (new(start)?, new(end)?);
            let sweep = self.sweep(e).ok_or(SketchError::NotFound(e.id))?;
            if sweep >= 360.0 {
                return Err(FULL_TURN);
            }
            if s.distance(t) <= EPS {
                return Err(SketchError::BadValue(
                    "An arc must have two different end points.",
                ));
            }
            place(&mut to, center, arc_centre(sweep, s, t))?;
        }
        if to.values().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            return Err(SketchError::BadValue("A position must be a number."));
        }

        let mut next = self.clone();
        for p in &mut next.points {
            if let Some(&at) = to.get(&p.id) {
                p.pos = at;
            }
        }
        for e in &next.elements {
            if !e.shape.points().iter().any(|p| to.contains_key(p)) {
                continue;
            }
            let before = self.sweep(e);
            next.check_geometry(e, before.is_some_and(|s| s >= 360.0))?;
            // The comparison also refuses a radius that is not a number.
            let on_circle = next.end_error(&e.shape) <= SAME_MM;
            let same_sweep = Some(e.id) == free
                || match (before, next.sweep(e)) {
                    (Some(a), Some(b)) => {
                        let d = (a - b).abs();
                        d.min(360.0 - d) <= SAME_SWEEP
                    }
                    _ => true,
                };
            if !on_circle || !same_sweep {
                return Err(SketchError::BadValue(
                    "A connected arc cannot follow this movement.",
                ));
            }
        }
        *self = next;
        Ok(())
    }

    /// The end of an arc on its circle. The stored end of an old file gives only the direction.
    fn visible_end(&self, e: &Element) -> Result<Point, SketchError> {
        self.control_points(e.id)
            .last()
            .map(|c| c.pos)
            .ok_or(SketchError::NotFound(e.id))
    }

    /// The unlocked, not projected elements `ids`, in this sequence.
    pub(crate) fn editable(&self, ids: &[Id]) -> Result<Vec<&Element>, SketchError> {
        ids.iter()
            .map(|&id| {
                let e = self.element(id).ok_or(SketchError::NotFound(id))?;
                if e.link.is_some() {
                    Err(SketchError::ReadOnly(id))
                } else if self.is_locked(e) {
                    Err(SketchError::Refused(format!(
                        "The element \"{}\" is locked.",
                        e.name
                    )))
                } else {
                    Ok(e)
                }
            })
            .collect()
    }

    /// Connects the ends of the elements `ids` (FR-004). If two elements have no ends at the same
    /// position, the nearest end of the second one moves to the first one (FR-005). Returns each
    /// removed point with the point that replaces it.
    pub fn join(&mut self, ids: &[Id]) -> Result<Vec<(Id, Id)>, SketchError> {
        let ends: Vec<[Id; 2]> = self
            .editable(ids)?
            .iter()
            .filter_map(|e| e.shape.ends())
            .collect();
        let mut next = self.clone();
        let mut merged = next.join_same(&ends)?;
        if merged.is_empty()
            && ids.len() == 2
            && let [first, second] = ends[..]
        {
            let pos = |id| {
                self.point(id)
                    .map(|p| p.pos)
                    .ok_or(SketchError::NotFound(id))
            };
            let mut best: Option<(f64, Id, Id)> = None;
            for keep in first.into_iter().filter(|p| !second.contains(p)) {
                for gone in second.into_iter().filter(|p| !first.contains(p)) {
                    let d = pos(keep)?.distance(pos(gone)?);
                    if best.is_none_or(|(b, ..)| d < b) {
                        best = Some((d, keep, gone));
                    }
                }
            }
            if let Some((_, keep, gone)) = best {
                next.merge(keep, gone)?;
                merged.push((gone, keep));
            }
        }
        if merged.is_empty() {
            return Err(SketchError::BadValue(
                "The elements have no free ends at the same position.",
            ));
        }
        next.check_joined(self, &merged)?;
        *self = next;
        Ok(merged)
    }

    /// Joins only the ends of `members` that are at the same position (FR-020). `before` is the
    /// sketch before the command.
    pub(crate) fn connect(
        &mut self,
        before: &Geometry,
        members: &[Id],
    ) -> Result<Vec<(Id, Id)>, SketchError> {
        let ends: Vec<[Id; 2]> = members
            .iter()
            .filter_map(|&id| self.element(id)?.shape.ends())
            .collect();
        let merged = self.join_same(&ends)?;
        self.check_joined(before, &merged)?;
        // A small move of an arc end can move its centre, and a line can end there.
        for id in before
            .elements
            .iter()
            .filter_map(|e| e.shape.ends())
            .flatten()
        {
            let new = merged
                .iter()
                .find(|(gone, _)| *gone == id)
                .map_or(id, |m| m.1);
            let at = |s: &Geometry, id| s.point(id).map(|p| p.pos).ok_or(SketchError::NotFound(id));
            if at(before, id)?.distance(at(self, new)?) > SAME_MM {
                return Err(SketchError::BadValue(
                    "The small gaps cannot close without a larger movement. Use Join first.",
                ));
            }
        }
        Ok(merged)
    }

    /// Joins the ends at the same position. An end joins the first end of its group only if it is
    /// near that end, so small gaps cannot add up (research R6).
    fn join_same(&mut self, ends: &[[Id; 2]]) -> Result<Vec<(Id, Id)>, SketchError> {
        let mut kept: Vec<(Id, Point)> = Vec::new();
        let mut merged = Vec::new();
        for id in ends.iter().flatten().copied() {
            if kept.iter().any(|k| k.0 == id) || merged.iter().any(|&(gone, _)| gone == id) {
                continue;
            }
            let at = self.point(id).ok_or(SketchError::NotFound(id))?.pos;
            // The two ends of one short element stay apart.
            let own = |k: Id| {
                self.elements
                    .iter()
                    .any(|e| e.shape.uses(id) && e.shape.uses(k))
            };
            match kept
                .iter()
                .find(|(k, p)| p.distance(at) <= SAME_MM && !own(*k))
            {
                Some(&(keep, _)) => {
                    self.merge(keep, id)?;
                    merged.push((id, keep));
                }
                None => kept.push((id, at)),
            }
        }
        Ok(merged)
    }

    /// Moves `gone` to `keep` and uses `keep` in its place. A Coincident constraint of the two
    /// points goes away.
    fn merge(&mut self, keep: Id, gone: Id) -> Result<(), SketchError> {
        let at = self.point(keep).ok_or(SketchError::NotFound(keep))?;
        if at.link.is_some() {
            return Err(SketchError::ReadOnly(keep));
        }
        let (at, old) = (at.pos, self.point(gone).map(|p| p.pos));
        self.check_free(&BTreeSet::from([gone]))?;
        // An equal position needs no move, and an arc with a full turn would refuse it.
        if old != Some(at) {
            self.move_points(&[(gone, at)])?;
        }
        for e in &mut self.elements {
            e.shape.replace(gone, keep);
        }
        let (k, g) = (Ref::Point(keep), Ref::Point(gone));
        self.constraints.retain(|c| {
            c.kind != ConstraintKind::Coincident || !(c.refs.contains(&k) && c.refs.contains(&g))
        });
        for r in self.constraints.iter_mut().flat_map(|c| &mut c.refs) {
            if *r == g {
                *r = k;
            }
        }
        self.points.retain(|p| p.id != gone);
        Ok(())
    }

    /// The rules for the result of a join. `before` is the sketch before it (FR-006).
    fn check_joined(&self, before: &Geometry, merged: &[(Id, Id)]) -> Result<(), SketchError> {
        let kept = |p: Id| merged.iter().any(|&(_, k)| k == p);
        for e in self
            .elements
            .iter()
            .filter(|e| e.shape.points().into_iter().any(kept))
        {
            self.check_shape(&e.shape)?;
            if let Shape::Line { a, b } = e.shape
                && self.line_between(a, b, Some(e.id)).is_some()
            {
                return Err(SAME_LINE);
            }
        }
        for e in self.elements.iter().filter(|e| e.is_profile()) {
            self.check_members(e.members())?;
        }
        // A constraint of an element with its own end has no meaning.
        let own_end = |s: &Geometry, refs: &[Ref]| {
            refs.iter().any(|r| match *r {
                Ref::Element(e) => s.element(e).is_some_and(|e| {
                    refs.iter()
                        .any(|r| matches!(*r, Ref::Point(p) if e.shape.uses(p)))
                }),
                Ref::Point(_) => false,
            })
        };
        for c in &self.constraints {
            let new = own_end(self, &c.refs)
                && !before
                    .constraint(c.id)
                    .is_some_and(|old| own_end(before, &old.refs));
            if new || check_refs(&c.kind, &c.refs, self).is_err() {
                return Err(SketchError::Refused(format!(
                    "The constraint \"{}\" does not permit this connection.",
                    c.kind.label()
                )));
            }
        }
        Ok(())
    }

    /// The line that has the two ends `a` and `b`, other than `except`.
    pub(crate) fn line_between(&self, a: Id, b: Id, except: Option<Id>) -> Option<Id> {
        self.elements
            .iter()
            .filter(|e| Some(e.id) != except)
            .find(|e| {
                matches!(e.shape, Shape::Line { a: p, b: q } if (p, q) == (a, b) || (p, q) == (b, a))
            })
            .map(|e| e.id)
    }

    /// True if [`Geometry::separate`] has an effect on `ids`.
    pub fn can_separate(&self, ids: &[Id]) -> bool {
        ids.iter()
            .filter_map(|&id| self.element(id))
            .filter_map(|e| e.shape.ends())
            .flatten()
            .any(|p| self.elements.iter().filter(|e| e.shape.uses(p)).count() > 1)
    }

    /// Gives each of the elements `ids` its own end points (FR-007). The old point and its
    /// constraints stay with the elements that are not in `ids`, or with the back element.
    pub fn separate(&mut self, ids: &mut Ids, elements: &[Id]) -> Result<(), SketchError> {
        self.editable(elements)?;
        if !self.can_separate(elements) {
            return Err(SketchError::BadValue(
                "The elements have no common end point.",
            ));
        }
        // Each element needs two new points at most.
        let needed = 2 * elements.len() as u64;
        ids.next.checked_add(needed).ok_or(SketchError::BadValue(
            "The project has no space for new IDs.",
        ))?;
        let (mut next, mut new_ids) = (self.clone(), ids.clone());
        let points: BTreeSet<Id> = self
            .elements
            .iter()
            .filter(|e| elements.contains(&e.id))
            .filter_map(|e| e.shape.ends())
            .flatten()
            .collect();
        for p in points {
            let at = self.point(p).ok_or(SketchError::NotFound(p))?.pos;
            let users: Vec<&Element> = self.elements.iter().filter(|e| e.shape.uses(p)).collect();
            // Only an end becomes separate. A centre at this point keeps it.
            let takes = |e: &Element| {
                elements.contains(&e.id) && e.shape.ends().is_some_and(|ends| ends.contains(&p))
            };
            let keeps = users.iter().find(|e| !takes(e)).or(users.first());
            for e in &users {
                if takes(e) && keeps.is_some_and(|k| k.id != e.id) {
                    let own = next.add_point(&mut new_ids, at)?;
                    if let Some(e) = next.element_mut(e.id) {
                        e.shape.replace(p, own);
                    }
                }
            }
        }
        *self = next;
        *ids = new_ids;
        Ok(())
    }
}

pub(crate) const SAME_LINE: SketchError =
    SketchError::BadValue("A line between these two points exists already.");

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    #[derive(Default)]
    struct Fix {
        s: Geometry,
        ids: Ids,
    }

    impl Fix {
        fn pt(&mut self, x: f64, y: f64) -> Id {
            self.s.add_point(&mut self.ids, p(x, y)).unwrap()
        }
        fn line(&mut self, a: Id, b: Id) -> Id {
            self.s
                .add_element(&mut self.ids, "L", Shape::Line { a, b })
                .unwrap()
        }
        fn free(&mut self, a: (f64, f64), b: (f64, f64)) -> Id {
            self.s
                .add_line(&mut self.ids, p(a.0, a.1), p(b.0, b.1))
                .unwrap()
        }
        fn arc(&mut self, center: Id, start: Id, end: Id) -> Id {
            self.s
                .add_element(&mut self.ids, "A", Shape::Arc { center, start, end })
                .unwrap()
        }
        fn at(&self, id: Id) -> Point {
            self.s.point(id).unwrap().pos
        }
        fn ends(&self, e: Id) -> [Id; 2] {
            self.s.element(e).unwrap().shape.ends().unwrap()
        }
        fn bind(&mut self, kind: ConstraintKind, refs: Vec<Ref>) {
            self.s.add_constraint(&mut self.ids, kind, refs).unwrap();
        }
        fn arcs_ok(&self) -> bool {
            self.s
                .elements
                .iter()
                .all(|e| self.s.end_error(&e.shape) <= SAME_MM)
        }
    }

    fn near(a: Point, b: Point) -> bool {
        a.distance(b) < 1e-9
    }

    #[test]
    fn a_moved_end_keeps_the_sweep_and_the_other_end() {
        let mut f = Fix::default();
        let (c, s, e) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(0.0, 10.0));
        let arc = f.arc(c, s, e);
        f.s.move_points(&[(s, p(20.0, 0.0))]).unwrap();
        assert!(near(f.at(c), p(5.0, -5.0)) && near(f.at(e), p(0.0, 10.0)));
        assert!((f.s.sweep(f.s.element(arc).unwrap()).unwrap() - 90.0).abs() < 1e-9);
        // A moved centre shifts the arc.
        f.s.move_points(&[(c, p(6.0, -4.0))]).unwrap();
        assert!(near(f.at(s), p(21.0, 1.0)) && near(f.at(e), p(1.0, 11.0)));
        // Equal ends have no arc.
        let before = f.s.clone();
        assert!(f.s.move_points(&[(s, p(1.0, 11.0))]).is_err());
        assert!(f.s.move_points(&[(s, p(f64::NAN, 0.0))]).is_err());
        assert_eq!(f.s, before);
    }

    #[test]
    fn arcs_with_common_points_stay_valid_or_refuse() {
        // Two arcs with the same ends: a lens. The shift of one centre moves both.
        let mut f = Fix::default();
        let (a, b) = (f.pt(10.0, 0.0), f.pt(0.0, 10.0));
        let (c1, c2) = (f.pt(0.0, 0.0), f.pt(10.0, 10.0));
        f.arc(c1, a, b);
        f.arc(c2, b, a);
        f.s.move_points(&[(c1, p(1.0, 1.0))]).unwrap();
        assert!(near(f.at(c2), p(11.0, 11.0)) && f.arcs_ok());

        // Two half circles with one common centre agree on the new centre.
        let mut f = Fix::default();
        let (a, b, c) = (f.pt(10.0, 0.0), f.pt(-10.0, 0.0), f.pt(0.0, 0.0));
        f.arc(c, a, b);
        f.arc(c, b, a);
        f.s.move_points(&[(a, p(20.0, 0.0))]).unwrap();
        assert!(near(f.at(c), p(5.0, 0.0)) && f.arcs_ok());

        // A second arc on the same centre with other ends cannot follow.
        let mut f = Fix::default();
        let (c, a, b) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(0.0, 10.0));
        let (d, e) = (f.pt(-10.0, 0.0), f.pt(0.0, -10.0));
        f.arc(c, a, b);
        f.arc(c, d, e);
        let before = f.s.clone();
        assert!(f.s.move_points(&[(a, p(20.0, 0.0))]).is_err());
        assert_eq!(f.s, before);
    }

    #[test]
    fn a_ring_of_arcs_stays_connected() {
        let mut f = Fix::default();
        let n = 20;
        let corner = |i: usize| {
            let t = i as f64 / n as f64 * std::f64::consts::TAU;
            p(100.0 * t.cos(), 100.0 * t.sin())
        };
        let points: Vec<Id> = (0..n).map(|i| f.pt(corner(i).x, corner(i).y)).collect();
        for i in 0..n {
            let j = (i + 1) % n;
            let sweep = [5.0, 60.0, 180.0, 270.0, 355.0][i % 5];
            let c = arc_centre(sweep, corner(i), corner(j));
            let c = f.pt(c.x, c.y);
            f.arc(c, points[i], points[j]);
        }
        let mut seed = 12345_u64;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 2000) as f64 / 10.0 - 100.0
        };
        for i in 0..1000 {
            let to = p(random(), random());
            f.s.move_points(&[(points[i % n], to)]).unwrap();
            assert!(f.arcs_ok());
        }
        assert!(f.s.constraints.is_empty());
    }

    #[test]
    fn join_connects_equal_ends_and_moves_nothing() {
        let mut f = Fix::default();
        let q = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let lines: Vec<Id> = (0..4).map(|i| f.free(q[i], q[(i + 1) % 4])).collect();
        assert_eq!(f.s.points.len(), 8);
        assert_eq!(f.s.join(&lines).unwrap().len(), 4);
        assert_eq!(f.s.points.len(), 4);
        for (i, &l) in lines.iter().enumerate() {
            assert_eq!(f.at(f.ends(l)[0]), p(q[i].0, q[i].1));
            assert_eq!(f.ends(l)[1], f.ends(lines[(i + 1) % 4])[0]);
        }
        // Everything is connected: nothing more to join.
        assert!(f.s.join(&lines).is_err());
    }

    #[test]
    fn small_gaps_do_not_add_up() {
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((10.0009, 0.0), (20.0, 5.0));
        let c = f.free((10.0018, 0.0), (20.0, -5.0));
        f.s.join(&[a, b, c]).unwrap();
        assert_eq!(f.ends(a)[1], f.ends(b)[0]);
        assert_ne!(f.ends(a)[1], f.ends(c)[0]);
        assert_eq!(f.at(f.ends(a)[1]), p(10.0, 0.0));
    }

    #[test]
    fn join_closes_a_gap_of_two_elements() {
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((13.0, 0.0), (20.0, 0.0));
        f.s.join(&[a, b]).unwrap();
        assert_eq!(f.ends(a)[1], f.ends(b)[0]);
        assert_eq!(f.at(f.ends(b)[0]), p(10.0, 0.0));

        // An arc reaches a target beside its circle and stays an arc.
        let l = f.free((0.0, 50.0), (10.0, 50.0));
        let (c, s, e) = (f.pt(10.0, 58.0), f.pt(15.0, 58.0), f.pt(10.0, 53.0));
        let arc = f.arc(c, s, e);
        f.s.join(&[l, arc]).unwrap();
        assert_eq!(f.ends(arc)[1], f.ends(l)[1]);
        assert!(f.arcs_ok() && near(f.at(s), p(15.0, 58.0)));
    }

    #[test]
    fn join_refuses_without_a_change() {
        use ConstraintKind as K;
        let pt = Ref::Point;
        let check = |f: &mut Fix, ids: &[Id], text: &str| {
            let before = f.s.clone();
            let error = f.s.join(ids).unwrap_err().to_string();
            assert!(error.contains(text), "{error}");
            assert_eq!(f.s, before);
        };
        let two = || {
            let mut f = Fix::default();
            let a = f.free((0.0, 0.0), (10.0, 0.0));
            let b = f.free((13.0, 0.0), (20.0, 5.0));
            (f, a, b)
        };

        let (mut f, a, b) = two();
        f.s.element_mut(b).unwrap().locked = true;
        check(&mut f, &[a, b], "is locked");

        // A locked neighbour that is not selected.
        let (mut f, a, b) = two();
        let (q, far) = (f.ends(b)[0], f.pt(13.0, 10.0));
        let n = f.line(q, far);
        f.s.element_mut(n).unwrap().locked = true;
        check(&mut f, &[a, b], "locked element");

        // A distance between the two ends, and from an end to the other line.
        let (mut f, a, b) = two();
        let (x, y) = (f.ends(a)[1], f.ends(b)[0]);
        f.bind(K::Distance(3.0), vec![pt(x), pt(y)]);
        check(&mut f, &[a, b], "does not permit");
        let (mut f, a, b) = two();
        let x = f.ends(a)[1];
        f.bind(K::Distance(3.0), vec![pt(x), Ref::Element(b)]);
        check(&mut f, &[a, b], "does not permit");

        // The second ends of two connected lines: the lines would be identical.
        let mut f = Fix::default();
        let (o, x, y) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(0.0, 10.0));
        let (a, b) = (f.line(o, x), f.line(o, y));
        check(&mut f, &[a, b], "exists already");
        check(&mut f, &[a], "no free ends");
    }

    #[test]
    fn join_keeps_other_constraints_and_drops_coincident() {
        use ConstraintKind as K;
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((13.0, 0.0), (20.0, 0.0));
        let (x, y) = (f.ends(a)[1], f.ends(b)[0]);
        f.bind(K::Coincident, vec![Ref::Point(x), Ref::Point(y)]);
        f.bind(K::Fixed, vec![Ref::Point(y)]);
        assert_eq!(f.s.join(&[a, b]).unwrap(), [(y, x)]);
        assert_eq!(f.s.constraints.len(), 1);
        assert_eq!(f.s.constraints[0].refs, [Ref::Point(x)]);
    }

    #[test]
    fn separate_gives_own_ends() {
        let mut f = Fix::default();
        let (o, x, y) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(0.0, 10.0));
        let (a, b) = (f.line(o, x), f.line(o, y));
        f.bind(ConstraintKind::Fixed, vec![Ref::Point(o)]);

        // The constraint stays with the element that is not selected.
        let mut one = f.s.clone();
        one.separate(&mut f.ids.clone(), &[a]).unwrap();
        let ends = |s: &Geometry, e| s.element(e).unwrap().shape.ends().unwrap();
        assert_ne!(ends(&one, a)[0], o);
        assert_eq!(ends(&one, b)[0], o);
        assert_eq!(one.point(ends(&one, a)[0]).unwrap().pos, p(0.0, 0.0));
        one.move_points(&[(ends(&one, a)[0], p(1.0, 1.0))]).unwrap();
        assert_eq!(one.point(o).unwrap().pos, p(0.0, 0.0));

        // Both are selected: the back element keeps the point.
        f.s.separate(&mut f.ids, &[b, a]).unwrap();
        assert_eq!(f.ends(a)[0], o);
        assert_ne!(f.ends(b)[0], o);
        assert!(!f.s.can_separate(&[a, b]));
        assert!(f.s.separate(&mut f.ids, &[a]).is_err());
    }

    #[test]
    fn a_second_arc_keeps_its_sweep_or_the_move_is_refused() {
        // Both arcs have one centre and one common end. The other end of the first is free.
        let mut f = Fix::default();
        let (c, a, b, d) = (
            f.pt(0.0, 0.0),
            f.pt(10.0, 0.0),
            f.pt(0.0, 10.0),
            f.pt(-10.0, 0.0),
        );
        let first = f.arc(c, a, b);
        f.arc(c, d, a);
        let before = f.s.clone();
        let key = crate::ControlKey::Point(a);
        assert!(f.s.drag_control(first, key, p(0.0, -10.0)).is_err());
        assert_eq!(f.s, before);

        // Two half circles with one centre and different ends.
        let mut f = Fix::default();
        let c = f.pt(0.0, 0.0);
        let [a, b, d, e] =
            [(10.0, 0.0), (-10.0, 0.0), (0.0, 10.0), (0.0, -10.0)].map(|(x, y)| f.pt(x, y));
        f.arc(c, a, b);
        f.arc(c, d, e);
        let before = f.s.clone();
        assert!(f.s.move_points(&[(a, p(20.0, 0.0))]).is_err());
        assert_eq!(f.s, before);
    }

    #[test]
    fn very_large_numbers_are_refused() {
        let mut f = Fix::default();
        let (c, a, b) = (f.pt(0.0, 0.0), f.pt(1e308, 0.0), f.pt(0.0, 1e308));
        f.arc(c, a, b);
        let before = f.s.clone();
        assert!(f.s.move_points(&[(c, p(1e308, 1e308))]).is_err());
        assert_eq!(f.s, before);
    }

    #[test]
    fn separate_needs_free_ids() {
        for next in [u64::MAX, u64::MAX - 1] {
            let mut f = Fix::default();
            let (o, x, y) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(0.0, 10.0));
            let (a, _) = (f.line(o, x), f.line(o, y));
            let before = f.s.clone();
            let mut ids = Ids { next };
            assert!(f.s.separate(&mut ids, &[a]).is_err());
            assert_eq!((f.s, ids.next), (before, next));
        }
    }

    #[test]
    fn a_gap_closes_only_for_exactly_two_selected_elements() {
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((13.0, 0.0), (20.0, 0.0));
        let center = f.pt(50.0, 50.0);
        let circle = Shape::Circle {
            center,
            radius: 5.0,
        };
        let c = f.s.add_element(&mut f.ids, "C", circle).unwrap();
        let before = f.s.clone();
        assert!(f.s.join(&[a, b, c]).is_err());
        assert_eq!(f.s, before);
    }

    #[test]
    fn an_arc_end_beside_its_circle_is_corrected() {
        let mut f = Fix::default();
        let (c, s, e) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(0.0, 20.0));
        f.arc(c, s, e);
        f.s.move_points(&[(c, p(1.0, 0.0))]).unwrap();
        assert!(near(f.at(e), p(1.0, 10.0)) && f.arcs_ok());
    }

    #[test]
    fn a_full_turn_accepts_a_connection_without_a_move() {
        for line_first in [true, false] {
            let mut f = Fix::default();
            let (c, s, e) = (f.pt(0.0, 0.0), f.pt(10.0, 0.0), f.pt(10.0, 0.0));
            let arc = f.arc(c, s, e);
            let line = f.free((10.0, 0.0), (20.0, 0.0));
            let ids = if line_first { [line, arc] } else { [arc, line] };
            f.s.join(&ids).unwrap();
            assert!(f.ends(arc).contains(&f.ends(line)[0]));
        }
    }
}
