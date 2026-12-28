//! A temporary index of one sketch, for the questions that a large selection asks for each
//! element (`docs/defects/large-selection.md`).
use crate::connect::LOCKED;
use crate::profile::check_members;
use crate::{ControlKey, Element, Geometry, Id, Loops, Shape, SketchError};
use std::collections::{BTreeMap, BTreeSet};

/// Each attached constraint contributes to one state.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ConstraintCounts {
    pub satisfied: usize,
    pub not_satisfied: usize,
    pub no_effect: usize,
}

/// Finds the elements, the users of a point and the profiles of an element without a search in
/// the complete lists. It borrows the sketch, so it can never be out of date.
pub struct Index<'a> {
    pub(crate) geometry: &'a Geometry,
    /// Each list has the sequence of its ids, and then the drawing order.
    elements: Vec<(Id, &'a Element)>,
    users: Vec<(Id, &'a Element)>,
    profiles: Vec<(Id, &'a Element)>,
    /// The elements of the locked profiles.
    locked_members: BTreeSet<Id>,
    /// The points that a locked element uses.
    pub(crate) locked_points: BTreeSet<Id>,
    /// No point is locked or projected, so no drag can touch one.
    all_free: bool,
    active: std::cell::OnceCell<crate::solver::Active>,
}

/// The entries of `list` with this id.
fn find<'l, 'a>(list: &'l [(Id, &'a Element)], id: Id) -> impl Iterator<Item = &'a Element> + 'l {
    let start = list.partition_point(|x| x.0 < id);
    let rest = list.iter().skip(start);
    rest.take_while(move |x| x.0 == id).map(|x| x.1)
}

impl Geometry {
    pub fn index(&self) -> Index<'_> {
        let mut elements = Vec::with_capacity(self.elements.len());
        let mut users = Vec::with_capacity(2 * self.elements.len());
        let mut profiles = Vec::new();
        let mut locked_members = BTreeSet::new();
        for e in &self.elements {
            elements.push((e.id, e));
            users.extend(e.shape.points().into_iter().map(|p| (p, e)));
            profiles.extend(e.members().iter().map(|&m| (m, e)));
            if e.locked {
                locked_members.extend(e.members());
            }
        }
        for list in [&mut elements, &mut users, &mut profiles] {
            list.sort_by_key(|x| x.0);
        }
        let mut index = Index {
            geometry: self,
            elements,
            users,
            profiles,
            locked_members,
            locked_points: BTreeSet::new(),
            all_free: false,
            active: Default::default(),
        };
        let locked = self.elements.iter().filter(|e| index.is_locked(e));
        index.locked_points = locked.flat_map(|e| e.shape.points()).collect();
        index.all_free =
            index.locked_points.is_empty() && self.points.iter().all(|p| p.link.is_none());
        index
    }
}

impl<'a> Index<'a> {
    pub(crate) fn active(&self) -> &crate::solver::Active {
        self.active
            .get_or_init(|| crate::solver::Active::new(self.geometry))
    }
    /// Use the result of the control point check if it is available.
    pub fn constraint_state(&self, c: &crate::Constraint) -> crate::ConstraintState {
        use crate::{ConstraintKind as K, ConstraintState as S};
        match self.active.get() {
            _ if !matches!(
                c.kind,
                K::Horizontal | K::Vertical | K::Coincident | K::Perpendicular
            ) =>
            {
                S::NoEffect
            }
            active
                if active.map_or_else(
                    || crate::solver::satisfied(self, c),
                    |a| a.rules.contains(&c.id),
                ) =>
            {
                S::Satisfied
            }
            _ => S::NotSatisfied,
        }
    }

    /// Count a constraint once even if two references identify the same element.
    pub fn constraint_counts(&self) -> BTreeMap<Id, ConstraintCounts> {
        use crate::{ConstraintState as State, Ref};
        let mut counts = BTreeMap::<Id, ConstraintCounts>::new();
        let mut attached = BTreeSet::new();
        for c in &self.geometry.constraints {
            for r in &c.refs {
                match *r {
                    Ref::Point(p) => attached.extend(self.users(p).map(|e| e.id)),
                    Ref::Element(e) => {
                        attached.insert(e);
                    }
                }
            }
            let state = self.constraint_state(c);
            for &id in &attached {
                let n = counts.entry(id).or_default();
                match state {
                    State::Satisfied => n.satisfied += 1,
                    State::NotSatisfied => n.not_satisfied += 1,
                    State::NoEffect => n.no_effect += 1,
                }
            }
            attached.clear();
        }
        counts
    }

    pub fn element(&self, id: Id) -> Option<&'a Element> {
        find(&self.elements, id).next()
    }

    /// As [`Geometry::profiles_of`].
    pub fn profiles_of(&self, element: Id) -> impl Iterator<Item = &'a Element> {
        find(&self.profiles, element)
    }

    /// The elements that use the point `p`, back to front.
    pub(crate) fn users(&self, p: Id) -> impl Iterator<Item = &'a Element> {
        find(&self.users, p)
    }

    /// As [`Geometry::is_locked`].
    pub fn is_locked(&self, e: &Element) -> bool {
        e.locked || self.locked_members.contains(&e.id)
    }

    /// True if [`Geometry::separate`] has an effect on `ids`.
    pub fn can_separate(&self, ids: &[Id]) -> bool {
        ids.iter()
            .filter_map(|&id| self.element(id)?.shape.ends())
            .flatten()
            .any(|p| self.users(p).nth(1).is_some())
    }

    /// True if [`Geometry::drag_control`] passes all refusals that need no new position.
    pub fn can_drag(&self, element: Id, key: ControlKey) -> bool {
        self.element(element)
            .is_some_and(|e| self.geometry.can_drag(self, e, key))
    }

    /// As [`Geometry::check_members`].
    pub(crate) fn check_members(&self, members: &[Id]) -> Result<(), SketchError> {
        check_members(|id| self.element(id), members)
    }

    /// As [`Geometry::loops`].
    pub(crate) fn loops(&self, members: &[Id]) -> Loops {
        self.geometry.loops_in(|id| self.element(id), members)
    }

    /// Check the points of a part without active constraints.
    pub(crate) fn check_move(&self, listed: &[Id]) -> Result<(), SketchError> {
        if self.all_free {
            return Ok(());
        }
        check_free(
            self.geometry,
            &self.locked_points,
            &touched(|p| self.users(p), listed),
        )
    }
}

/// All points that a move of the points `listed` changes: both ends of an arc whose centre
/// moves, and the centre of an arc with a moved end. `users` gives the elements at a point.
pub(crate) fn touched<'a, I: Iterator<Item = &'a Element>>(
    users: impl Fn(Id) -> I,
    listed: &[Id],
) -> BTreeSet<Id> {
    let arcs = |p: Id| {
        users(p).filter_map(|e| match e.shape {
            Shape::Arc { center, start, end } => Some((center, [start, end])),
            _ => None,
        })
    };
    let mut out: BTreeSet<Id> = listed.iter().copied().collect();
    for &p in listed {
        for (center, ends) in arcs(p) {
            if center == p && !ends.iter().any(|p| listed.contains(p)) {
                out.extend(ends);
            }
        }
    }
    for p in out.clone() {
        for (center, ends) in arcs(p) {
            if ends.contains(&p) {
                out.insert(center);
            }
        }
    }
    out
}

/// Refuses a change of projected points and of the points `locked` that a locked element uses.
pub(crate) fn check_free(
    s: &Geometry,
    locked: &BTreeSet<Id>,
    points: &BTreeSet<Id>,
) -> Result<(), SketchError> {
    for &id in points {
        let p = s.point(id).ok_or(SketchError::NotFound(id))?;
        if p.link.is_some() {
            return Err(SketchError::ReadOnly(id));
        }
    }
    if points.iter().any(|p| locked.contains(p)) {
        return Err(LOCKED);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ids;
    use sketchanova_geom::Point;

    /// The rule of `touched` and `check_free` with a search in all elements.
    fn free(s: &Geometry, listed: &[Id]) -> bool {
        let arcs = || {
            s.elements.iter().filter_map(|e| match e.shape {
                Shape::Arc { center, start, end } => Some((center, [start, end])),
                _ => None,
            })
        };
        let mut out: BTreeSet<Id> = listed.iter().copied().collect();
        for (center, ends) in arcs() {
            if listed.contains(&center) && !ends.iter().any(|p| listed.contains(p)) {
                out.extend(ends);
            }
        }
        let moved = out.clone();
        for (center, ends) in arcs() {
            if ends.iter().any(|p| moved.contains(p)) {
                out.insert(center);
            }
        }
        !s.elements
            .iter()
            .any(|e| s.is_locked(e) && e.shape.points().iter().any(|p| out.contains(p)))
    }

    /// Two arcs on one centre, lines at their ends, and a profile of a triangle on one line.
    fn sample() -> Geometry {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let at = [
            (0.0, 0.0),
            (5.0, 0.0),
            (0.0, 5.0),
            (8.0, 0.0),
            (0.0, 8.0),
            (9.0, 9.0),
            (20.0, 0.0),
        ];
        let p = at.map(|(x, y)| s.add_point(&mut ids, Point::new(x, y)).unwrap());
        let arc = |start, end| Shape::Arc {
            center: p[0],
            start,
            end,
        };
        let line = |a, b| Shape::Line { a, b };
        let shapes = [
            arc(p[1], p[2]),
            arc(p[3], p[4]),
            line(p[1], p[5]),
            line(p[5], p[6]),
            line(p[6], p[1]),
            line(p[4], p[5]),
        ];
        let e = shapes.map(|shape| s.add_element(&mut ids, "E", shape).unwrap());
        s.create_profile(&mut ids, &e[2..5]).unwrap();
        s
    }

    #[test]
    fn counts_match_properties_for_shared_points_and_multiple_references() {
        use crate::{Constraint, ConstraintKind::*, Ref};
        let mut g = sample();
        let line = g.elements[4].id;
        let edge = Ref::Element(line);
        let start = Ref::Point(g.points[6].id);
        let end = Ref::Point(g.points[1].id);
        let other = Ref::Element(g.elements[2].id);
        let arc = Ref::Element(g.elements[0].id);
        let p = Ref::Point(g.points[2].id);
        for (kind, refs) in [
            (Horizontal, vec![edge]),
            (Vertical, vec![edge]),
            (Coincident, vec![start, edge]),
            (Coincident, vec![start, end]),
            (Perpendicular, vec![edge, other]),
            (Coincident, vec![end, arc]),
            (Fixed, vec![start]),
            (Parallel, vec![edge, other]),
            (Tangent, vec![edge, arc]),
            (Equal, vec![edge, other]),
            (Symmetric, vec![p, end, edge]),
            (Distance(1.), vec![p, edge]),
            (Radius(1.), vec![arc]),
            (Angle(1.), vec![edge, other]),
        ] {
            crate::check_refs(&kind, &refs, &g).unwrap();
            g.constraints.push(Constraint {
                id: Id(100 + g.constraints.len() as u64),
                kind,
                refs,
            });
        }
        let index = g.index();
        let counts = index.constraint_counts();
        assert!(index.active.get().is_none());
        for c in &g.constraints {
            assert_eq!(index.constraint_state(c), g.constraint_state(c));
        }
        // The canvas can reuse the active set after the control point check.
        index.active();
        assert_eq!(index.constraint_counts(), counts);
        for e in &g.elements {
            let n = counts.get(&e.id).copied().unwrap_or_default();
            assert_eq!(
                n.satisfied + n.not_satisfied + n.no_effect,
                g.constraints_of(e.id).len()
            );
        }
        assert_eq!(counts[&line].no_effect, 7);
        assert!(counts[&line].not_satisfied > 0);
        assert!(counts[&line].satisfied > 0);
        assert_eq!(counts[&g.elements[3].id].no_effect, 1);
    }

    #[test]
    fn the_index_gives_the_same_answers_as_a_search() {
        let base = sample();
        // One element or profile is locked in each round, and in the first round none.
        for locked in std::iter::once(None).chain(base.elements.iter().map(|e| Some(e.id))) {
            let mut s = base.clone();
            if let Some(e) = locked.and_then(|id| s.element_mut(id)) {
                e.locked = true;
            }
            let index = s.index();
            for e in &s.elements {
                assert_eq!(index.element(e.id), Some(e));
                assert_eq!(index.is_locked(e), s.is_locked(e));
                assert!(index.profiles_of(e.id).eq(s.profiles_of(e.id)));
            }
            for a in &s.points {
                let uses = |e: &&Element| e.shape.points().contains(&a.id);
                assert!(index.users(a.id).eq(s.elements.iter().filter(uses)));
                for b in &s.points {
                    let listed = [a.id, b.id];
                    let same = free(&s, &listed);
                    assert_eq!(index.check_move(&listed).is_ok(), same, "{locked:?}");
                    let points = touched(|p| index.users(p), &listed);
                    let locked = &index.locked_points;
                    assert_eq!(check_free(&s, locked, &points).is_ok(), same);
                }
            }
            assert_eq!(index.element(Id(9999)), None);
        }
    }
}
