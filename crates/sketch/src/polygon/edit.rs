use super::*;
use crate::solver::{self, Var::*};
use std::collections::BTreeSet;

enum Change<'a> {
    Diameter(f64),
    Circle(PolygonCircle),
    Sides(usize, &'a mut Ids),
}

impl Geometry {
    pub fn set_polygon_diameter(&mut self, id: Id, diameter: f64) -> Result<(), SketchError> {
        self.edit_polygon(id, Change::Diameter(diameter))
            .map(|_| ())
    }
    pub fn set_polygon_circle(&mut self, id: Id, circle: PolygonCircle) -> Result<(), SketchError> {
        self.edit_polygon(id, Change::Circle(circle)).map(|_| ())
    }
    /// Return the number of constraints that the change removed.
    pub fn set_polygon_sides(
        &mut self,
        ids: &mut Ids,
        id: Id,
        n: usize,
    ) -> Result<usize, SketchError> {
        let mut next = ids.clone();
        let count = self.edit_polygon(id, Change::Sides(n, &mut next))?;
        *ids = next;
        Ok(count)
    }

    fn edit_polygon(&mut self, id: Id, change: Change) -> Result<usize, SketchError> {
        let constraint = self.constraint(id).ok_or(SketchError::NotFound(id))?;
        let K::Polygon { circle, locked } = constraint.kind else {
            return Err(INVALID);
        };
        if self.constraint_locked(constraint) {
            return Err(crate::connect::LOCKED);
        }
        let mut p = Parts::read(self, &constraint.refs).ok_or(INVALID)?;
        let turn = p.turn(self).ok_or(INVALID)?;
        let Shape::Circle { radius, .. } = self.element(p.circle).ok_or(INVALID)?.shape else {
            return Err(INVALID);
        };
        let c = self.point(p.center).ok_or(INVALID)?.pos;
        let a = self.point(p.corners[0]).ok_or(INVALID)?.pos;
        let old = p.corners.len();
        let (n, mode, r) = match change {
            Change::Sides(n, _) => (n, circle, radius),
            Change::Circle(mode) => (old, mode, radius / circle.factor(old) * mode.factor(old)),
            Change::Diameter(d) => (old, circle, d / 2.),
        };
        if !(3..=64).contains(&n) || !r.is_finite() || r <= SAME_MM {
            return Err(INVALID);
        }
        if n == old && mode == circle && r == radius {
            return Ok(0);
        }
        let outer = r / mode.factor(n);
        let step = TAU.copysign(turn) / n as f64;
        if 2. * outer * (step / 2.).sin().abs() <= SAME_MM {
            return Err(INVALID);
        }
        let mut g = self.clone();
        let mut rules = solver::active(self);
        // Exact coordinates replace the polygon equations for this command.
        rules.remove(&id);
        let mut positions = Vec::with_capacity(n);
        let angle = (a.y - c.y).atan2(a.x - c.x);
        for i in 0..n {
            let (sin, cos) = (angle + step * i as f64).sin_cos();
            positions.push(
                if mode != circle || (i == 0 && mode == PolygonCircle::Outer && r == radius) {
                    self.point(p.corners[i]).ok_or(INVALID)?.pos
                } else {
                    Point::new(c.x + outer * cos, c.y + outer * sin)
                },
            );
        }
        if let Change::Sides(_, ids) = change {
            g.resize_outline(ids, id, &mut p, &positions)?;
        }
        let mut exact = vec![
            (Radius(p.circle), r),
            (X(p.center), c.x),
            (Y(p.center), c.y),
        ];
        for (&corner, pos) in p.corners.iter().zip(positions.iter().copied()) {
            exact.extend([(X(corner), pos.x), (Y(corner), pos.y)]);
        }
        rules.retain(|&id| g.constraint(id).is_some());
        g.constraints
            .iter_mut()
            .find(|k| k.id == id)
            .ok_or(INVALID)?
            .kind = K::Polygon {
            circle: mode,
            locked,
        };
        // The rotation can give two slightly different values for one shared coordinate.
        let classes = solver::Classes::new(&g, &rules)?;
        let mut coordinates = std::collections::BTreeMap::new();
        for (v, value) in &mut exact {
            let first = *coordinates.entry(classes.root(*v)).or_insert(*value);
            if (*value - first).abs() < 1e-9 + 32. * f64::EPSILON * outer.max(first.abs()) {
                *value = first;
            }
        }
        let held: Vec<_> = if mode != circle {
            p.corners.iter().copied().map(Ref::Point).collect()
        } else {
            vec![]
        };
        if mode != circle {
            exact.truncate(3);
        }
        let mut budget = solver::Budget::command();
        let mut result =
            solver::settle_with(&mut g, &rules, &[], &exact, &held, vec![], &mut budget);
        if result.is_err() && mode == circle {
            let index = g
                .constraints
                .iter()
                .position(|k| k.id == id)
                .ok_or(INVALID)?;
            let mut active = rules.clone();
            active.insert(id);
            // At a symmetric start, the derivative of a distance can be zero.
            for fraction in [0., 1. / 16., 1. / 4.] {
                if matches!(
                    result,
                    Err(solver::WORK_LIMIT | solver::LIMIT | crate::connect::LOCKED)
                ) {
                    break;
                }
                let mut best: Option<(f64, Geometry)> = None;
                for sign in [1., -1.] {
                    if fraction == 0. && sign < 0. {
                        break;
                    }
                    let mut trial = g.clone();
                    trial.constraints[index].kind = K::Polygon {
                        circle,
                        locked: false,
                    };
                    let (sin, cos) = (sign * fraction * step.abs()).sin_cos();
                    let mut start = Vec::with_capacity(n * 2);
                    for (&q, pos) in p.corners.iter().zip(&positions) {
                        let (x, y) = (pos.x - c.x, pos.y - c.y);
                        start.extend([
                            (X(q), c.x + x * cos - y * sin),
                            (Y(q), c.y + x * sin + y * cos),
                        ]);
                    }
                    result = solver::settle_with(
                        &mut trial,
                        &active,
                        &[],
                        &exact[..3],
                        &[],
                        start,
                        &mut budget,
                    );
                    if result.is_err() || p.turn(&trial).is_none_or(|t| t.signum() != turn.signum())
                    {
                        continue;
                    }
                    trial.constraints[index].kind = K::Polygon { circle, locked };
                    let first = trial.point(p.corners[0]).ok_or(INVALID)?.pos;
                    let delta = (first.y - c.y).atan2(first.x - c.x) - angle;
                    let rotation = delta.sin().atan2(delta.cos()).to_degrees();
                    if best.as_ref().is_none_or(|(old, _)| {
                        let difference = rotation.abs() - old.abs();
                        difference < -1e-6 || (difference.abs() <= 1e-6 && rotation > *old)
                    }) {
                        best = Some((rotation, trial));
                    }
                }
                if let Some((_, trial)) = best {
                    g = trial;
                    result = Ok(());
                    break;
                }
            }
        }
        if let Err(error) = result {
            if matches!(error, solver::WORK_LIMIT | solver::LIMIT) {
                return Err(error);
            }
            // The conflict search must hold the same corners as the command.
            if mode != circle {
                for &q in &p.corners {
                    let pos = g.point(q).ok_or(INVALID)?.pos;
                    exact.extend([(X(q), pos.x), (Y(q), pos.y)]);
                }
            }
            let causes = solver::conflict_ids(&g, &rules, &[], &exact, &mut budget);
            let names = solver::names(&g, &causes);
            if names.is_empty() {
                return Err(error);
            }
            return Err(SketchError::Refused(format!(
                "These constraints prevent the change: {}.",
                names.join(", ")
            )));
        }
        rules.insert(id);
        if g.constraints
            .iter()
            .any(|k| rules.contains(&k.id) && !solver::satisfied(&g, k))
        {
            return Err(INVALID);
        }
        let count = self.constraints.len() - g.constraints.len();
        g.sort_dimensions();
        *self = g;
        Ok(count)
    }

    fn resize_outline(
        &mut self,
        ids: &mut Ids,
        id: Id,
        p: &mut Parts,
        positions: &[Point],
    ) -> Result<(), SketchError> {
        let n = positions.len();
        let mut refs = self.constraint(id).ok_or(INVALID)?.refs.clone();
        let Some(&Ref::Element(last)) = refs.last() else {
            return Err(INVALID);
        };
        let style = self.element(last).ok_or(INVALID)?.style.clone();
        let old = p.corners.len();
        ids.next
            .checked_add(2 * n.saturating_sub(old) as u64)
            .ok_or(INVALID)?;
        let mut gone: BTreeSet<_> = refs
            .iter()
            .skip(n + 1)
            .copied()
            .chain(p.corners.iter().skip(n).copied().map(Ref::Point))
            .collect();
        refs.truncate(n + 1);
        p.corners.truncate(n);
        for &pos in positions.iter().skip(old) {
            p.corners.push(self.add_point(ids, pos)?);
        }
        let mut added = vec![];
        for i in 0..n {
            let shape = Shape::Line {
                a: p.corners[i],
                b: p.corners[(i + 1) % n],
            };
            if let Some(&Ref::Element(side)) = refs.get(i + 1) {
                self.element_mut(side).ok_or(INVALID)?.shape = shape;
            } else {
                let side = self.add_element(ids, self.next_name("Line"), shape)?;
                self.element_mut(side).ok_or(INVALID)?.style = style.clone();
                added.push(side);
                refs.push(Ref::Element(side));
            }
        }
        self.elements
            .retain(|e| !gone.contains(&Ref::Element(e.id)));
        for e in &mut self.elements {
            if let Shape::Profile { elements, .. } = &mut e.shape {
                if n > old
                    && refs[1..=old]
                        .iter()
                        .all(|r| matches!(r,Ref::Element(s) if elements.contains(s)))
                    && let Some(i) = elements.iter().position(|&s| s == last)
                {
                    elements.splice(i + 1..i + 1, added.iter().copied());
                }
                elements.retain(|s| !gone.contains(&Ref::Element(*s)));
            }
        }
        self.elements
            .retain(|e| !e.is_composed() || !e.members().is_empty());
        if n < old {
            self.release_last_shapes()?;
        }
        for e in self.elements.iter().filter(|e| e.is_composed()) {
            self.check_members(e.members())?;
        }
        let used: BTreeSet<_> = self
            .elements
            .iter()
            .flat_map(|e| e.shape.points())
            .collect();
        gone.retain(|r| !matches!(r,Ref::Point(q) if used.contains(q)));
        self.points.retain(|q| !gone.contains(&Ref::Point(q.id)));
        self.constraints
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or(INVALID)?
            .refs = refs;
        self.constraints
            .retain(|k| !k.refs.iter().any(|r| gone.contains(r)));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PolygonCircle::*;
    #[test]
    fn values_and_outline() {
        for mode in [Outer, Inner] {
            let (mut g, mut ids, parts) = super::super::tests::sample(mode, 6);
            let id = g.constraints[0].id;
            let refs = g.constraints[0].refs.clone();
            let Ref::Element(last) = refs[6] else {
                unreachable!()
            };
            g.element_mut(last).unwrap().style.stroke_mm = 3.;
            g.set_polygon_lock(id, true).unwrap();
            g.set_polygon_diameter(id, 42.).unwrap();
            let shape = g.element(parts.circle).unwrap().shape.clone();
            assert!(matches!(shape, Shape::Circle { radius: 21., .. }));
            let a = g.point(parts.corners[0]).unwrap().pos;
            g.set_polygon_sides(&mut ids, id, 9).unwrap();
            assert_eq!(g.element(parts.circle).unwrap().shape, shape);
            assert_eq!(&g.constraints[0].refs[..7], refs);
            let Ref::Element(new) = g.constraints[0].refs[9] else {
                unreachable!()
            };
            assert_eq!(g.element(new).unwrap().style.stroke_mm, 3.);
            assert_eq!(g.profiles_of(new).next().unwrap().members().len(), 9);
            let p = Parts::read(&g, &g.constraints[0].refs).unwrap();
            g.add_constraint(&mut ids, K::Fixed, vec![Ref::Point(p.corners[4])])
                .unwrap();
            g.add_constraint(&mut ids, K::Horizontal, vec![Ref::Element(new)])
                .unwrap();
            assert_eq!(g.set_polygon_sides(&mut ids, id, 4).unwrap(), 2);
            assert_eq!(g.constraints[0].refs, refs[..5]);
            assert_eq!(g.element(parts.circle).unwrap().shape, shape);
            if mode == Outer {
                assert_eq!(g.point(parts.corners[0]).unwrap().pos, a)
            }
            assert!(solver::satisfied(&g, &g.constraints[0]));
            let before = g.points.clone();
            g.set_polygon_circle(id, if mode == Inner { Outer } else { Inner })
                .unwrap();
            assert_eq!(g.points, before);
            assert!(matches!(
                g.constraints[0].kind,
                K::Polygon { locked: true, .. }
            ));
            assert!(solver::satisfied(&g, &g.constraints[0]));
        }
    }
    #[test]
    fn refuses_without_change() {
        for kind in [K::Fixed, K::Radius(10.)] {
            let (mut g, mut ids, p) = super::super::tests::sample(Inner, 5);
            let id = g.constraints[0].id;
            let r = if kind == K::Fixed {
                Ref::Point(p.corners[0])
            } else {
                Ref::Element(p.circle)
            };
            g.add_constraint(&mut ids, kind.clone(), vec![r]).unwrap();
            let before = (g.clone(), ids.next);
            let err = g.set_polygon_diameter(id, 34.).unwrap_err();
            assert!(err.to_string().contains(kind.name()), "{err}");
            if kind == K::Fixed {
                assert!(g.set_polygon_sides(&mut ids, id, 9).is_err());
            }
            assert_eq!((g, ids.next), before);
        }
    }
}

#[cfg(test)]
mod random_commands;
