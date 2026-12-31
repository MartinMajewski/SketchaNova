//! Connections: elements that use the same end point (spec 019, FR-001 to FR-011). A move keeps
//! each connected arc on its two ends (research R3).
use crate::index::{check_free, touched};
use crate::solver::{
    self,
    Var::{X, Y},
};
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

pub(crate) const LOCKED: SketchError =
    SketchError::BadValue("A locked element or a pin holds this point.");
const FULL_TURN: SketchError =
    SketchError::BadValue("An arc with a full turn keeps its start and its end together.");
const TWO_CENTRES: SketchError =
    SketchError::BadValue("The arcs with this common centre need different centres.");
pub(crate) const TWO_PLACES: SketchError =
    SketchError::BadValue("A coincident point cannot follow this movement.");

/// A dimension also has its parts, because its value can have a different unit on the screen.
fn refused_connection(g: &Geometry, c: &crate::Constraint) -> SketchError {
    let name = if c.kind.is_dimension() {
        solver::names(g, &BTreeSet::from([c.id])).join(", ")
    } else {
        c.kind.name().to_owned()
    };
    SketchError::Refused(format!(
        "The constraint \"{name}\" does not permit this connection."
    ))
}

/// An end of a new line, or the centre of a new circle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineEnd {
    /// A new point at this position.
    New(Point),
    /// A point of the sketch. A line uses it, and a circle gets a Coincident constraint to it.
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

    /// As a search in [`Shape::points`], without a list.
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

/// The elements at each point while points move and connect. It follows the connections, so one
/// step of a join needs no search in the complete sketch (`docs/defects/slow-join.md`).
#[derive(Clone)]
struct Net {
    /// The positions in [`Geometry::elements`], so each set has the drawing order.
    users: BTreeMap<Id, BTreeSet<usize>>,
    /// The points that a locked element uses. A join refuses them, so the set does not change.
    locked: BTreeSet<Id>,
    active: BTreeSet<Id>,
    rules: BTreeMap<Id, BTreeSet<usize>>,
}

impl Net {
    fn new(s: &Geometry) -> Self {
        let mut users: BTreeMap<Id, BTreeSet<usize>> = BTreeMap::new();
        for (i, e) in s.elements.iter().enumerate() {
            for p in e.shape.points() {
                users.entry(p).or_default().insert(i);
            }
        }
        let locked = s.index().locked_points;
        let active = solver::active(s);
        let mut rules = BTreeMap::<Id, BTreeSet<usize>>::new();
        for (i, c) in s
            .constraints
            .iter()
            .enumerate()
            .filter(|(_, c)| active.contains(&c.id))
        {
            for &r in &c.refs {
                match r {
                    Ref::Point(p) => {
                        rules.entry(p).or_default().insert(i);
                    }
                    Ref::Element(e) => {
                        if let Some(e) = s.element(e) {
                            for p in e.shape.points() {
                                rules.entry(p).or_default().insert(i);
                            }
                        }
                    }
                }
            }
        }
        Self {
            users,
            locked,
            active,
            rules,
        }
    }

    fn users<'a>(&self, s: &'a Geometry, p: Id) -> impl Iterator<Item = &'a Element> {
        let at = self.users.get(&p).into_iter().flatten();
        at.filter_map(|&i| s.elements.get(i))
    }

    /// The elements that use one of `points`, back to front.
    fn users_of<'a>(&self, points: impl Iterator<Item = &'a Id>) -> BTreeSet<usize> {
        let sets = points.filter_map(|p| self.users.get(p));
        sets.flatten().copied().collect()
    }
}

/// The square of a position. Two positions within [`SAME_MM`] are in the same or adjacent squares.
fn square(p: Point) -> (i64, i64) {
    let at = |v: f64| (v / (2.0 * SAME_MM)).floor() as i64;
    (at(p.x), at(p.y))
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

    /// Move the points to the exact positions. A part without active constraints
    /// keeps the arc rules of specification 019. A refusal keeps the sketch unchanged.
    pub fn move_points(&mut self, moves: &[(Id, Point)]) -> Result<(), SketchError> {
        self.move_points_except(moves, None)
    }

    /// As [`Geometry::move_points`], but the arc `free` follows the list (spec 012, FR-019).
    pub(crate) fn move_points_except(
        &mut self,
        moves: &[(Id, Point)],
        free: Option<Id>,
    ) -> Result<(), SketchError> {
        self.move_in(&Net::new(self), moves, free)
    }

    fn move_in(
        &mut self,
        net: &Net,
        moves: &[(Id, Point)],
        free: Option<Id>,
    ) -> Result<(), SketchError> {
        if net.active.is_empty() {
            return self.move_plain(net, moves, free);
        }
        if let [(p, _)] = moves {
            let part = solver::Part::new(self, &net.active, &[Ref::Point(*p)]);
            return if part.rules.is_empty() {
                self.move_plain(net, moves, free)
            } else {
                self.solve_moves(net, moves, &[])
            };
        }
        // Keep the 400-unknown limit local to each constrained part.
        let connected = solver::active_refs(self, &net.active);
        let (mut remaining, plain): (Vec<_>, Vec<_>) = moves
            .iter()
            .copied()
            .partition(|m| connected.contains(&Ref::Point(m.0)));
        if remaining.is_empty() {
            return self.move_plain(net, moves, free);
        }
        let mut next = self.clone();
        next.move_plain(net, &plain, free)?;
        while let Some(&(p, _)) = remaining.last() {
            let part = solver::Part::new(self, &net.active, &[Ref::Point(p)]);
            let (local, rest): (Vec<_>, Vec<_>) = remaining
                .into_iter()
                .partition(|m| part.refs.contains(&Ref::Point(m.0)));
            next.solve_moves(net, &local, &[])?;
            remaining = rest;
        }
        *self = next;
        Ok(())
    }

    /// Record the satisfied rules before the source updates its projections.
    pub fn active_constraints(&self) -> BTreeSet<Id> {
        solver::active(self)
    }

    /// Try all rules of the affected part. If they conflict, keep the rules
    /// that can follow, with priority for those that held before the update.
    pub fn follow_projected(&mut self, moved: &[(Id, Point)], before: &solver::ProjectionState) {
        solver::follow(self, moved, before);
    }

    fn solve_moves(
        &mut self,
        net: &Net,
        moves: &[(Id, Point)],
        held: &[Ref],
    ) -> Result<(), SketchError> {
        check_free(self, &net.locked, &moves.iter().map(|m| m.0).collect())?;
        let exact: Vec<_> = moves
            .iter()
            .flat_map(|&(id, p)| [(X(id), p.x), (Y(id), p.y)])
            .collect();
        solver::settle(self, &net.active, &[], &exact, held)
    }

    fn move_plain(
        &mut self,
        net: &Net,
        moves: &[(Id, Point)],
        free: Option<Id>,
    ) -> Result<(), SketchError> {
        let listed: BTreeMap<Id, Point> = moves.iter().copied().collect();
        let ids: Vec<_> = listed.keys().copied().collect();
        let points = touched(|p| net.users(self, p), &ids);
        check_free(self, &net.locked, &points)?;

        let to = self.new_positions(net, &listed, free)?;
        let near = net.users_of(to.keys()).into_iter();
        let sweeps: Vec<(usize, Option<f64>)> = near
            .filter_map(|i| Some((i, self.sweep(self.elements.get(i)?))))
            .collect();
        let old = self.set_positions(&to);
        let result = self.check_moved(&sweeps, free);
        if result.is_err() {
            self.set_positions(&old);
        }
        result
    }

    /// The new positions of the points `listed` and of the arcs that they change.
    fn new_positions(
        &self,
        net: &Net,
        listed: &BTreeMap<Id, Point>,
        free: Option<Id>,
    ) -> Result<BTreeMap<Id, Point>, SketchError> {
        // All new positions come from the old state. First the arcs that move as a whole.
        let pos = |id| {
            self.point(id)
                .map(|p| p.pos)
                .ok_or(SketchError::NotFound(id))
        };
        let arcs = |points: &BTreeMap<Id, Point>| {
            let near = net.users_of(points.keys()).into_iter();
            near.filter_map(|i| self.elements.get(i))
                .filter(|e| Some(e.id) != free)
        };
        let mut to = listed.clone();
        let mut whole = BTreeSet::new();
        for e in arcs(listed) {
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
        for e in arcs(&moved) {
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
        Ok(to)
    }

    /// Returns the positions before the change.
    fn set_positions(&mut self, to: &BTreeMap<Id, Point>) -> BTreeMap<Id, Point> {
        let mut old = BTreeMap::new();
        for (&id, &at) in to {
            if let Some(p) = self.point_mut(id) {
                old.insert(id, std::mem::replace(&mut p.pos, at));
            }
        }
        old
    }

    /// The rules after a move, for each changed element with its sweep before the move.
    fn check_moved(
        &self,
        sweeps: &[(usize, Option<f64>)],
        free: Option<Id>,
    ) -> Result<(), SketchError> {
        for &(i, before) in sweeps {
            let Some(e) = self.elements.get(i) else {
                continue;
            };
            self.check_geometry(e, before.is_some_and(|s| s >= 360.0))?;
            // The comparison also refuses a radius that is not a number.
            let on_circle = self.end_error(&e.shape) <= SAME_MM;
            let same_sweep = Some(e.id) == free
                || match (before, self.sweep(e)) {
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
        Ok(())
    }

    /// The end of an arc on its circle. The stored end of an old file gives only the direction.
    fn visible_end(&self, e: &Element) -> Result<Point, SketchError> {
        self.control_points_of(e)
            .last()
            .map(|c| c.pos)
            .ok_or(SketchError::NotFound(e.id))
    }

    /// The unlocked, not projected elements `ids`, in this sequence.
    pub(crate) fn editable(&self, ids: &[Id]) -> Result<Vec<&Element>, SketchError> {
        let index = self.index();
        ids.iter()
            .map(|&id| {
                let e = index.element(id).ok_or(SketchError::NotFound(id))?;
                if e.link.is_some() {
                    Err(SketchError::ReadOnly(id))
                } else if index.is_locked(e) {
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
    pub fn join(&mut self, allocator: &mut Ids, ids: &[Id]) -> Result<Vec<(Id, Id)>, SketchError> {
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
                next.merge(&mut Net::new(&next), keep, gone)?;
                merged.push((gone, keep));
                next.finish_join(&merged);
            }
        }
        if merged.is_empty() {
            return Err(SketchError::BadValue(
                "The elements have no free ends at the same position.",
            ));
        }
        next.check_joined(self, &merged)?;
        let mut new_ids = allocator.clone();
        next.release_parts(
            &mut new_ids,
            self,
            &merged
                .iter()
                .flat_map(|&(gone, keep)| [gone, keep])
                .collect(),
        )?;
        *allocator = new_ids;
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
        let index = self.index();
        let ends: Vec<[Id; 2]> = members
            .iter()
            .filter_map(|&id| index.element(id)?.shape.ends())
            .collect();
        let merged = self.join_same(&ends)?;
        self.check_joined(before, &merged)?;
        // A small move of an arc end can move its centre, and a line can end there.
        let kept: BTreeMap<Id, Id> = merged.iter().copied().collect();
        for id in before
            .elements
            .iter()
            .filter_map(|e| e.shape.ends())
            .flatten()
        {
            let new = kept.get(&id).copied().unwrap_or(id);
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
        let mut net = Net::new(self);
        let mut seen = BTreeSet::new();
        let mut kept: Vec<(Id, Point)> = Vec::new();
        let mut squares: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
        let mut merged = Vec::new();
        for id in ends.iter().flatten().copied() {
            if !seen.insert(id) {
                continue;
            }
            let at = self.point(id).ok_or(SketchError::NotFound(id))?.pos;
            // The two ends of one short element stay apart.
            let own = |k: Id| net.users(self, id).any(|e| e.shape.uses(k));
            let (x, y) = square(at);
            let near = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)));
            let first = near
                .filter_map(|(dx, dy)| squares.get(&(x.saturating_add(dx), y.saturating_add(dy))))
                .flatten()
                .copied()
                .filter(|&i| {
                    let fits = |(k, p): &(Id, Point)| p.distance(at) <= SAME_MM && !own(*k);
                    kept.get(i).is_some_and(fits)
                })
                .min();
            match first.and_then(|i| kept.get(i)) {
                Some(&(keep, _)) => {
                    self.merge(&mut net, keep, id)?;
                    merged.push((id, keep));
                }
                None => {
                    squares.entry((x, y)).or_default().push(kept.len());
                    kept.push((id, at));
                }
            }
        }
        self.finish_join(&merged);
        Ok(merged)
    }

    /// Moves `gone` to `keep` and uses `keep` in its place in the elements. After the last one,
    /// [`Geometry::finish_join`] is necessary.
    fn merge(&mut self, net: &mut Net, keep: Id, gone: Id) -> Result<(), SketchError> {
        let at = self.point(keep).ok_or(SketchError::NotFound(keep))?;
        if at.link.is_some() {
            return Err(SketchError::ReadOnly(keep));
        }
        let at = at.pos;
        let old_point = self.point(gone).ok_or(SketchError::NotFound(gone))?;
        if old_point.link.is_some() {
            return Err(SketchError::ReadOnly(gone));
        }
        if net.locked.contains(&gone) {
            return Err(LOCKED);
        }
        // An equal position needs no move, and an arc with a full turn would refuse it.
        if old_point.pos != at {
            // A move along a horizontal or vertical line keeps its rule.
            // Check only the affected rules in each step of a large Join.
            let points = touched(|p| net.users(self, p), &[gone]);
            let changes_rule = points.iter().any(|p| {
                net.rules.get(p).into_iter().flatten().any(|&i| {
                    if *p != gone {
                        return true;
                    }
                    match self.constraints.get(i).map(|c| &c.kind) {
                        Some(ConstraintKind::Horizontal) => old_point.pos.y != at.y,
                        Some(ConstraintKind::Vertical) => old_point.pos.x != at.x,
                        _ => true,
                    }
                })
            });
            if changes_rule {
                solver::join_points(self, &net.active, keep, gone, at).map_err(|e| match e {
                    solver::LIMIT => e,
                    _ => self
                        .blocking_dimension(net, (keep, gone, at))
                        .unwrap_or(TWO_PLACES),
                })?
            } else {
                self.move_plain(net, &[(gone, at)], None)?
            }
            // A coincident arc can also move the kept point.
            if self
                .point(keep)
                .is_none_or(|p| p.pos.distance(at) > SAME_CENTRE)
            {
                return Err(TWO_PLACES);
            }
        }
        let users = net.users.remove(&gone).unwrap_or_default();
        for &i in &users {
            if let Some(e) = self.elements.get_mut(i) {
                e.shape.replace(gone, keep);
            }
        }
        net.users.entry(keep).or_default().extend(users);
        if let Some(rules) = net.rules.remove(&gone) {
            for &i in &rules {
                if let Some(c) = self.constraints.get_mut(i) {
                    for r in &mut c.refs {
                        if *r == Ref::Point(gone) {
                            *r = Ref::Point(keep);
                        }
                    }
                }
            }
            net.rules.entry(keep).or_default().extend(rules);
        }
        Ok(())
    }

    /// The refusal that names a dimension, if the move of `gone` is possible without it.
    fn blocking_dimension(
        &self,
        net: &Net,
        (keep, gone, at): (Id, Id, Point),
    ) -> Option<SketchError> {
        let touches = |r: Ref| match r {
            Ref::Point(p) => p == gone || p == keep,
            Ref::Element(e) => self
                .element(e)
                .is_some_and(|e| e.shape.uses(gone) || e.shape.uses(keep)),
        };
        let found = self.constraints.iter().find(|c| {
            c.kind.is_dimension()
                && net.active.contains(&c.id)
                && c.refs.iter().any(|&r| touches(r))
                && {
                    let mut without = net.clone();
                    without.active.remove(&c.id);
                    let mut trial = self.clone();
                    trial
                        .solve_moves(&without, &[(gone, at)], &[Ref::Point(keep)])
                        .is_ok()
                }
        })?;
        Some(refused_connection(self, found))
    }

    /// Removes the points that are gone and uses the kept points in the constraints. A Coincident
    /// constraint of two joined points goes away.
    fn finish_join(&mut self, merged: &[(Id, Id)]) {
        let mut pins = BTreeSet::new();
        let kept: BTreeMap<Id, Id> = merged.iter().copied().collect();
        self.constraints.retain_mut(|c| {
            for r in &mut c.refs {
                if let Ref::Point(p) = r
                    && let Some(&keep) = kept.get(p)
                {
                    *p = keep;
                }
            }
            if c.kind == ConstraintKind::Fixed
                && let [Ref::Point(p)] = c.refs[..]
            {
                return pins.insert(p);
            }
            if c.derived
                && matches!(c.kind, ConstraintKind::Distance(_))
                && let [Ref::Point(p), Ref::Element(l)] | [Ref::Element(l), Ref::Point(p)] =
                    c.refs[..]
                && self
                    .elements
                    .iter()
                    .any(|e| e.id == l && e.shape.ends().is_some_and(|ends| ends.contains(&p)))
            {
                return false;
            }
            let one_point = matches!(c.refs[..], [a, b] if a == b);
            !(one_point && (c.derived || c.kind == ConstraintKind::Coincident))
        });
        self.points.retain(|p| !kept.contains_key(&p.id));
    }

    /// The rules for the result of a join. `before` is the sketch before it (FR-006).
    fn check_joined(&self, before: &Geometry, merged: &[(Id, Id)]) -> Result<(), SketchError> {
        let kept: BTreeSet<Id> = merged.iter().map(|m| m.1).collect();
        let line = |e: &Element| match e.shape {
            Shape::Line { a, b } => Some((a.min(b), a.max(b))),
            _ => None,
        };
        let mut lines: BTreeMap<(Id, Id), usize> = BTreeMap::new();
        for ends in self.elements.iter().filter_map(line) {
            *lines.entry(ends).or_default() += 1;
        }
        for e in self
            .elements
            .iter()
            .filter(|e| e.shape.points().iter().any(|p| kept.contains(p)))
        {
            self.check_shape(&e.shape)?;
            if line(e).is_some_and(|ends| lines.get(&ends) > Some(&1)) {
                return Err(SAME_LINE);
            }
        }
        let index = self.index();
        for e in self.elements.iter().filter(|e| e.is_composed()) {
            index.check_members(e.members())?;
        }
        let active = solver::active(before);
        if self
            .constraints
            .iter()
            .any(|c| active.contains(&c.id) && !solver::satisfied(self, c))
        {
            return Err(SketchError::BadValue(
                "The connection would break an active constraint.",
            ));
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
        // The join changed only the constraints of a kept point.
        let changed = |r: &Ref| matches!(r, Ref::Point(p) if kept.contains(p));
        for c in self
            .constraints
            .iter()
            .filter(|c| !c.derived && c.refs.iter().any(changed))
        {
            let new = own_end(self, &c.refs)
                && !before
                    .constraint(c.id)
                    .is_some_and(|old| own_end(before, &old.refs));
            if new || check_refs(&c.kind, &c.refs, self).is_err() {
                return Err(refused_connection(before, c));
            }
        }
        Ok(())
    }

    /// The line that has the two ends `a` and `b`.
    pub(crate) fn line_between(&self, a: Id, b: Id) -> Option<Id> {
        self.elements
            .iter()
            .find(|e| {
                matches!(e.shape, Shape::Line { a: p, b: q } if (p, q) == (a, b) || (p, q) == (b, a))
            })
            .map(|e| e.id)
    }

    /// Gives each of the elements `ids` its own end points (FR-007). The old point and its
    /// constraints stay with the elements that are not in `ids`, or with the back element.
    pub fn separate(&mut self, ids: &mut Ids, elements: &[Id]) -> Result<(), SketchError> {
        self.editable(elements)?;
        if !self.index().can_separate(elements) {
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
        next.release_parts(&mut new_ids, self, &elements.iter().copied().collect())?;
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

    /// Spec 030, FR-014: review finding 4.
    #[test]
    fn inactive_links_do_not_move_or_lock_a_chain() {
        let mut f = Fix::default();
        let [a, b, c] = [0.0, 1.0, 2.0].map(|x| f.pt(x, 0.0));
        for (a, b) in [(a, b), (b, c)] {
            f.bind(
                ConstraintKind::Coincident,
                vec![Ref::Point(a), Ref::Point(b)],
            );
        }
        let last =
            f.s.add_element(&mut f.ids, "P", Shape::Point { p: c })
                .unwrap();
        let before = f.s.clone();
        f.s.move_point(a, p(1.0, 0.0)).unwrap();
        assert_eq!(
            [a, b, c].map(|id| f.at(id)),
            [p(1., 0.), p(1., 0.), p(2., 0.)]
        );
        f.s = before;
        f.s.element_mut(last).unwrap().locked = true;
        f.s.move_point(a, p(1., 0.)).unwrap();
        assert_eq!(f.at(c), p(2., 0.));
    }

    /// Spec 030, FR-014: review finding 3. The second connection of one command moves the point
    /// that the first connection kept.
    #[test]
    fn a_circle_follows_each_step_of_a_join() {
        for (locked, profile) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut f = Fix::default();
            let first = f.free((0.0, 10.0), (0.0, 0.0));
            let second = f.free((0.0, 0.0), (10.0005, 0.0));
            let (kept, gone) = (f.ends(first)[1], f.ends(second)[0]);
            let circle = f.s.add_circle(&mut f.ids, LineEnd::Shared(gone), 2.0);
            let circle = circle.unwrap();
            f.s.element_mut(circle).unwrap().locked = locked;
            let (start, end) = (f.pt(10.0, 0.0), f.pt(0.0, 10.0));
            let arc = f.arc(kept, start, end);
            let members = [first, second, arc];
            let done = if profile {
                f.s.create_profile(&mut f.ids, &members).map(|_| ())
            } else {
                f.s.join(&mut crate::Ids::default(), &members).map(|_| ())
            };

            done.unwrap();
            let center = f.s.element(circle).unwrap().shape.points()[0];
            assert_eq!(f.at(kept) == p(0., 0.), locked);
            assert_eq!(f.at(center), f.at(kept));
        }
    }

    /// Spec 030, FR-014: second review, finding 1. The arc moves the point that Join keeps.
    #[test]
    fn join_refuses_a_move_of_the_point_that_it_keeps() {
        let mut f = Fix::default();
        let first = f.free((-30.0, 0.0), (0.0, 0.0));
        let second = f.free((10.0, 0.0), (40.0, 0.0));
        let (m, s, t) = (f.pt(10.0, 0.0), f.pt(0.0, 0.0), f.pt(10.0, -10.0));
        f.arc(m, s, t);
        for (a, b) in [(f.ends(first)[1], s), (f.ends(second)[0], m)] {
            f.bind(
                ConstraintKind::Coincident,
                vec![Ref::Point(a), Ref::Point(b)],
            );
        }
        let before = f.s.clone();
        assert_eq!(
            f.s.join(&mut crate::Ids::default(), &[first, second]),
            Err(TWO_PLACES)
        );
        assert_eq!(f.s, before);
    }

    /// `cargo test --release -p sketchanova-sketch 5000 -- --ignored --nocapture`
    #[test]
    #[ignore = "a time measurement"]
    fn a_chain_of_5000_points() {
        let mut f = Fix::default();
        let ids: Vec<Id> = (0..5000).map(|_| f.pt(0.0, 0.0)).collect();
        let shapes = ids.iter().map(|&center| Shape::Circle {
            center,
            radius: 1.0,
        });
        let circles: Vec<Id> = shapes
            .map(|c| f.s.add_element(&mut f.ids, "C", c).unwrap())
            .collect();
        for w in ids.windows(2) {
            f.bind(
                ConstraintKind::Coincident,
                vec![Ref::Point(w[0]), Ref::Point(w[1])],
            );
        }
        let key = crate::ControlKey::Point(ids[0]);
        for (locked, to) in [(false, p(1.0, 1.0)), (true, p(2.0, 1.0))] {
            f.s.element_mut(circles[4999]).unwrap().locked = locked;
            let index = f.s.index();
            let t = std::time::Instant::now();
            assert_eq!(index.can_drag(circles[0], key), !locked);
            let check = t.elapsed();
            let t = std::time::Instant::now();
            assert_eq!(f.s.move_point(ids[0], to).is_ok(), !locked);
            println!("locked {locked}: check {check:?}, move {:?}", t.elapsed());
        }
    }

    /// Spec 030, FR-005, FR-008, FR-012 and FR-014.
    #[test]
    fn coincident_points_follow_or_refuse_the_move() {
        let mut f = Fix::default();
        let line = f.free((0.0, 0.0), (10.0, 0.0));
        let [a, b] = f.ends(line);
        let circle = f.s.add_circle(&mut f.ids, LineEnd::Shared(b), 3.0).unwrap();
        let center = |f: &Fix, e| f.s.element(e).unwrap().shape.points()[0];
        let c = center(&f, circle);
        assert!(c != b && f.at(c) == f.at(b));
        assert_eq!(f.s.constraints.len(), 1);
        // A chain: a second line starts at the centre, and an arc has its centre at its end.
        let next = f.free((10.0, 0.0), (10.0, 5.0));
        let [d, e] = f.ends(next);
        f.bind(
            ConstraintKind::Coincident,
            vec![Ref::Point(c), Ref::Point(d)],
        );
        let (m, s, t) = (f.pt(10.0, 0.0), f.pt(12.0, 0.0), f.pt(10.0, 2.0));
        f.arc(m, s, t);
        f.bind(
            ConstraintKind::Coincident,
            vec![Ref::Point(d), Ref::Point(m)],
        );
        f.s.move_point(b, p(20.0, 1.0)).unwrap();
        for id in [b, c, d, m] {
            assert_eq!(f.at(id), p(20.0, 1.0));
        }
        assert!(f.at(a) == p(0.0, 0.0) && f.at(e) == p(10.0, 5.0));
        assert!(near(f.at(s), p(22.0, 1.0)) && near(f.at(t), p(20.0, 3.0)));
        // The other direction, with a drag of the circle.
        f.s.drag_control(circle, crate::ControlKey::Point(c), p(30.0, 0.0))
            .unwrap();
        assert_eq!(f.at(b), p(30.0, 0.0));

        // Two positions for one point, and a locked follower.
        let before = f.s.clone();
        let two = f.s.move_points(&[(b, p(1.0, 1.0)), (c, p(2.0, 2.0))]);
        assert_eq!(two, Err(TWO_PLACES));
        f.s.element_mut(next).unwrap().locked = true;
        assert!(!f.s.index().can_drag(circle, crate::ControlKey::Point(c)));
        assert_eq!(f.s.move_point(b, p(1.0, 1.0)), Err(LOCKED));
        f.s.element_mut(next).unwrap().locked = false;
        assert_eq!(f.s, before);

        // A refused circle changes nothing.
        let ids = f.ids.clone();
        for (at, radius) in [
            (LineEnd::New(p(1.0, 1.0)), 0.0),
            (LineEnd::New(p(1.0, 1.0)), f64::NAN),
            (LineEnd::New(p(f64::NAN, 1.0)), 1.0),
            (LineEnd::Shared(Id(9999)), 1.0),
        ] {
            assert!(f.s.add_circle(&mut f.ids, at, radius).is_err());
            assert!(f.s == before && f.ids == ids);
        }
        f.ids.next = u64::MAX - 2;
        assert!(f.s.add_circle(&mut f.ids, p(1.0, 1.0), 1.0).is_err());
        assert_eq!(f.s, before);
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
        assert_eq!(
            f.s.join(&mut crate::Ids::default(), &lines).unwrap().len(),
            4
        );
        assert_eq!(f.s.points.len(), 4);
        for (i, &l) in lines.iter().enumerate() {
            assert_eq!(f.at(f.ends(l)[0]), p(q[i].0, q[i].1));
            assert_eq!(f.ends(l)[1], f.ends(lines[(i + 1) % 4])[0]);
        }
        // Everything is connected: nothing more to join.
        assert!(f.s.join(&mut crate::Ids::default(), &lines).is_err());
    }

    /// Defect slow-join. The limit is wide, so that a debug build on a busy computer passes.
    #[test]
    fn a_join_of_many_arcs_with_small_gaps_is_fast() {
        let mut f = Fix::default();
        let n = 5000;
        let all: Vec<Id> = (0..n)
            .map(|i| {
                let x = f64::from(i) * 10.0;
                let (s, e) = (f.pt(x + 10.0, 0.0), f.pt(x + 0.0004, 0.0));
                let c = f.pt(x + 5.0002, 0.0);
                f.arc(c, s, e)
            })
            .collect();
        let start = std::time::Instant::now();
        let merged = f.s.join(&mut crate::Ids::default(), &all).unwrap();
        let time = start.elapsed();
        assert_eq!(merged.len(), all.len() - 1);
        assert!(f.arcs_ok());
        for pair in all.windows(2) {
            assert_eq!(f.ends(pair[0])[0], f.ends(pair[1])[1]);
        }
        println!("Join of arcs took {time:?}");
        assert!(time.as_secs_f64() < 3.0, "join: {time:?}");
    }

    #[test]
    fn small_gaps_do_not_add_up() {
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((10.0009, 0.0), (20.0, 5.0));
        let c = f.free((10.0018, 0.0), (20.0, -5.0));
        f.s.join(&mut crate::Ids::default(), &[a, b, c]).unwrap();
        assert_eq!(f.ends(a)[1], f.ends(b)[0]);
        assert_ne!(f.ends(a)[1], f.ends(c)[0]);
        assert_eq!(f.at(f.ends(a)[1]), p(10.0, 0.0));
    }

    #[test]
    fn join_closes_a_gap_of_two_elements() {
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((13.0, 0.0), (20.0, 0.0));
        f.s.join(&mut crate::Ids::default(), &[a, b]).unwrap();
        assert_eq!(f.ends(a)[1], f.ends(b)[0]);
        assert_eq!(f.at(f.ends(b)[0]), p(10.0, 0.0));

        // An arc reaches a target beside its circle and stays an arc.
        let l = f.free((0.0, 50.0), (10.0, 50.0));
        let (c, s, e) = (f.pt(10.0, 58.0), f.pt(15.0, 58.0), f.pt(10.0, 53.0));
        let arc = f.arc(c, s, e);
        f.s.join(&mut crate::Ids::default(), &[l, arc]).unwrap();
        assert_eq!(f.ends(arc)[1], f.ends(l)[1]);
        assert!(f.arcs_ok() && near(f.at(s), p(15.0, 58.0)));
    }

    #[test]
    fn join_refuses_without_a_change() {
        use ConstraintKind as K;
        let pt = Ref::Point;
        let check = |f: &mut Fix, ids: &[Id], text: &str| {
            let before = f.s.clone();
            let error =
                f.s.join(&mut crate::Ids::default(), ids)
                    .unwrap_err()
                    .to_string();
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

        // A dimension without an effect does not prevent a connection. The lock does.
        let mut f = Fix::default();
        let a = f.free((0.0, 0.0), (10.0, 0.0));
        let b = f.free((13.0, 5.0), (20.0, 9.0));
        let (start, end) = (f.ends(a)[0], f.ends(a)[1]);
        f.bind(K::Horizontal, vec![Ref::Element(a)]);
        f.bind(K::Distance(7.0), vec![pt(start), pt(end)]);
        let lock = f.pt(-5.0, 0.0);
        let holder = f.line(lock, start);
        f.s.element_mut(holder).unwrap().locked = true;
        let error =
            f.s.join(&mut crate::Ids::default(), &[b, a])
                .unwrap_err()
                .to_string();
        assert!(!error.contains("Distance"), "{error}");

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
        assert!(f.s.join(&mut crate::Ids::default(), &[a, b]).is_err());
        f.s.point_mut(x).unwrap().pos = f.s.point(y).unwrap().pos;
        assert_eq!(
            f.s.join(&mut crate::Ids::default(), &[a, b]).unwrap(),
            [(y, x)]
        );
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
        assert!(!f.s.index().can_separate(&[a, b]));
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
        assert!(f.s.join(&mut crate::Ids::default(), &[a, b, c]).is_err());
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
            f.s.join(&mut crate::Ids::default(), &ids).unwrap();
            assert!(f.ends(arc).contains(&f.ends(line)[0]));
        }
    }
}
