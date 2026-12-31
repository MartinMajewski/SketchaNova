use super::*;
use crate::{Constraint, solver};
use std::collections::BTreeSet;

impl Geometry {
    /// Replace a polygon constraint without a change of position.
    pub fn release_polygon(&mut self, ids: &mut Ids, id: Id) -> Result<(), SketchError> {
        let c = self.constraint(id).ok_or(SketchError::NotFound(id))?;
        if self.constraint_locked(c) {
            return Err(crate::connect::LOCKED);
        }
        let (mut g, mut next) = (self.clone(), ids.clone());
        g.constraints.retain(|k| k.id != id);
        g.replace_polygon(&mut next, c, &BTreeSet::new())?;
        (*self, *ids) = (g, next);
        Ok(())
    }

    /// Call this after a change of the outline. The old references give the order of the sides.
    pub(crate) fn release_parts(
        &mut self,
        ids: &mut Ids,
        before: &Geometry,
        gone: &BTreeSet<Id>,
    ) -> Result<(), SketchError> {
        for c in &before.constraints {
            if !matches!(c.kind, K::Polygon { .. })
                || !c
                    .refs
                    .iter()
                    .any(|r| matches!(r,Ref::Element(id) if gone.contains(id) || before.element(*id).is_some_and(|e|e.shape.points().iter().any(|q|gone.contains(q)))))
            {
                continue;
            }
            if before.constraint_locked(c) {
                return Err(crate::connect::LOCKED);
            }
            // A join can replace a corner ID in both adjacent lines.
            if self.constraint(c.id).is_some()
                && Parts::read(self, &c.refs).is_some()
                && solver::satisfied(self, c)
            {
                continue;
            }
            self.constraints.retain(|k| k.id != c.id);
            self.replace_polygon(ids, c, gone)?;
        }
        Ok(())
    }

    fn replace_polygon(
        &mut self,
        ids: &mut Ids,
        c: &Constraint,
        gone: &BTreeSet<Id>,
    ) -> Result<(), SketchError> {
        use PolygonCircle::*;
        let K::Polygon { circle, locked } = c.kind else {
            return Err(INVALID);
        };
        let [round @ Ref::Element(id), outline @ ..] = c.refs.as_slice() else {
            return Err(INVALID);
        };
        let keep_circle = !gone.contains(id);
        let sides: Vec<_> = outline
            .iter()
            .copied()
            .filter(|r| matches!(r,Ref::Element(i) if !gone.contains(i)))
            .collect();
        let mut candidates = vec![];
        let mut corners = BTreeSet::new();
        for &side in &sides {
            let Ref::Element(i) = side else {
                return Err(INVALID);
            };
            let Shape::Line { a, b } = self.element(i).ok_or(INVALID)?.shape else {
                return Err(INVALID);
            };
            if keep_circle {
                match circle {
                    Outer => {
                        for p in [a, b] {
                            if corners.insert(p) {
                                candidates.push((K::Coincident, vec![Ref::Point(p), *round]));
                            }
                        }
                    }
                    Inner => candidates.push((K::Tangent, vec![side, *round])),
                }
            }
        }
        let even = circle == Inner && outline.len().is_multiple_of(2);
        let omit = even && keep_circle && sides.len() == outline.len();
        for &side in sides
            .iter()
            .skip(1)
            .take(sides.len().saturating_sub(1 + usize::from(omit)))
        {
            candidates.push((K::Equal, vec![sides[0], side]));
        }
        if even
            && let Some((a, b)) = outline
                .iter()
                .zip(outline.iter().cycle().skip(1))
                .find(|(a, b)| sides.contains(a) && sides.contains(b))
        {
            candidates.push((K::Angle(360. / outline.len() as f64), vec![*a, *b]));
        }
        if keep_circle && locked {
            let Shape::Circle { radius, .. } = self.element(*id).ok_or(INVALID)?.shape else {
                return Err(INVALID);
            };
            candidates.push((K::Radius(radius), vec![*round]));
        }
        let seeds: Vec<_> = candidates
            .iter()
            .flat_map(|(_, refs)| refs.iter().copied())
            .collect();
        let mut active = solver::active(self);
        let check_rank = !solver::Part::new(self, &active, &seeds).rules.is_empty();
        let mut rank = if check_rank {
            solver::degrees_of_freedom(&self.without_locks(), &active, &seeds)?
        } else {
            0
        };
        for (kind, refs) in candidates {
            if self.constraints.iter().any(|old| {
                std::mem::discriminant(&old.kind) == std::mem::discriminant(&kind)
                    && (!kind.is_dimension() || old.derived || solver::satisfied(self, old))
                    && old.refs.len() == refs.len()
                    && refs.iter().all(|r| old.refs.contains(r))
            }) {
                continue;
            }
            ids.next.checked_add(1).ok_or(INVALID)?;
            let new = self.add_constraint(ids, kind, refs)?;
            active.insert(new);
            if check_rank {
                let remaining = solver::degrees_of_freedom(&self.without_locks(), &active, &seeds)?;
                if remaining >= rank {
                    self.constraints.pop();
                    active.remove(&new);
                    ids.next -= 1;
                    continue;
                }
                rank = remaining;
            }
            if let Some(k) = self.constraints.last_mut()
                && matches!(k.kind, K::Radius(_))
            {
                k.place = c.place;
            }
        }
        self.sort_dimensions();
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::super::tests::sample;
    use super::*;
    use crate::{ControlKey, check_refs};
    use PolygonCircle::*;
    #[test]
    fn rank_and_drag() {
        for n in 3..=64 {
            for mode in [Outer, Inner] {
                let (mut g, mut ids, p) = sample(mode, n);
                let c = g.constraints[0].clone();
                let before = (g.elements.clone(), g.points.clone());
                g.delete_constraint(&mut ids, c.id).unwrap();
                assert_eq!(before, (g.elements.clone(), g.points.clone()));
                let rules = solver::active(&g);
                assert_eq!(rules.len(), 2 * n - 1, "{mode:?} {n}");
                assert_eq!(
                    solver::degrees_of_freedom(&g, &rules, &c.refs).unwrap(),
                    4,
                    "{mode:?} {n}"
                );
                let Ref::Element(side) = c.refs[1] else {
                    unreachable!()
                };
                let a = p.corners[0];
                let from = g.point(a).unwrap().pos;
                g.drag_control(
                    side,
                    ControlKey::Point(a),
                    Point::new(from.x + 0.3, from.y + 0.5),
                )
                .unwrap();
                assert!(
                    from.distance(g.point(a).unwrap().pos) > 0.01,
                    "{mode:?} {n}"
                );
                assert!(solver::satisfied(&g, &c), "{mode:?} {n}");
            }
        }
    }
    #[test]
    fn user_constraints_and_lock() {
        let (mut g, mut ids, p) = sample(Outer, 6);
        let c = g.constraints[0].clone();
        let eq = g
            .add_constraint(&mut ids, K::Equal, vec![c.refs[3], c.refs[2]])
            .unwrap();
        g.set_polygon_lock(c.id, true).unwrap();
        g.release_polygon(&mut ids, c.id).unwrap();
        assert!(g.constraint(eq).is_some());
        assert_eq!(g.constraints.len(), 12);
        assert!(
            g.constraints.iter().any(|k| k.kind == K::Radius(10.)
                && !k.derived
                && k.refs == [Ref::Element(p.circle)])
        );
    }
    #[test]
    fn partial_release() {
        for mode in [Outer, Inner] {
            let (g, ids, p) = sample(mode, 6);
            let Ref::Element(first) = g.constraints[0].refs[1] else {
                unreachable!()
            };
            let profile = g.profiles_of(first).next().unwrap().id;
            for action in 0..4 {
                let (mut trial, mut next) = (g.clone(), ids.clone());
                match action {
                    0 => trial.delete_element(&mut next, first).unwrap(),
                    1 => trial.separate(&mut next, &[first]).unwrap(),
                    2 => {
                        trial.dissolve_profile(profile).unwrap();
                        assert_eq!(trial.constraints, g.constraints);
                        let t = trial.transfer(&mut next, &[first]).unwrap();
                        assert_eq!(t.removed, 1);
                    }
                    _ => trial.delete_element(&mut next, p.circle).unwrap(),
                }
                assert!(
                    trial
                        .constraints
                        .iter()
                        .all(|c| check_refs(&c.kind, &c.refs, &trial).is_ok()
                            && solver::satisfied(&trial, c))
                );
                assert_eq!(
                    trial
                        .constraints
                        .iter()
                        .filter(|c| c.kind == K::Equal)
                        .count(),
                    if action == 3 { 5 } else { 4 }
                );
            }
            let mut bad = ids.clone();
            bad.next = u64::MAX;
            let mut copy = g.clone();
            assert!(copy.delete_element(&mut bad, first).is_err());
            assert_eq!(copy, g);
            assert_eq!(bad.next, u64::MAX);
        }
    }

    #[test]
    fn join_and_profile_edits() {
        let (mut g, mut ids, p) = sample(Outer, 6);
        let Ref::Element(first) = g.constraints[0].refs[1] else {
            unreachable!()
        };
        let Ref::Element(other) = g.constraints[0].refs[3] else {
            unreachable!()
        };
        let profile = g.profiles_of(first).next().unwrap().id;
        let before = (g.clone(), ids.next);
        assert!(g.join(&mut ids, &[first, other]).is_err());
        assert_eq!((g.clone(), ids.next), before);
        g.remove_from_profile(profile, &[first]).unwrap();
        assert_eq!(g.constraints, before.0.constraints);
        let line = g
            .add_line(
                &mut ids,
                g.point(p.corners[0]).unwrap().pos,
                Point::new(60., 9.),
            )
            .unwrap();
        g.join(&mut ids, &[line, first]).unwrap();
        assert!(g.point(p.corners[0]).is_none());
        assert_eq!(g.constraints, before.0.constraints);
        assert_eq!(solver::active(&g), BTreeSet::from([g.constraints[0].id]));
    }
}
