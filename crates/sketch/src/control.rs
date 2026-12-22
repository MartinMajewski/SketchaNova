//! Control points: the grab points of an element and the atomic drag of one of them
//! (`specs/012-geometry-control-points/data-model.md`, L1).
use crate::{Id, Shape, Sketch, SketchError};
use sketchanova_geom::Point;

/// The identity of a control point inside one element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKey {
    /// A sketch point: a vertex or a centre.
    Point(Id),
    /// The circle radius point at 0 degrees.
    Circumference,
    /// A polygon corner, `0..sides`.
    Corner(u32),
}

/// A control point of one element, at its model position in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlPoint {
    pub key: ControlKey,
    pub pos: Point,
}

/// The error for an arc point at the arc centre.
const ARC_AT_CENTRE: SketchError =
    SketchError::BadValue("An arc point cannot be at the arc centre.");

/// The distance below which two positions count as the same position, in mm.
const EPS: f64 = 1e-9;

/// The unit vector of `v`, or `None` if `v` is shorter than [`EPS`].
fn unit(v: Point) -> Option<Point> {
    let len = v.x.hypot(v.y);
    (len > EPS).then(|| Point::new(v.x / len, v.y / len))
}

fn polar(center: Point, radius: f64, deg: f64) -> Point {
    let t = deg.to_radians();
    Point::new(center.x + radius * t.cos(), center.y + radius * t.sin())
}

fn sub(a: Point, b: Point) -> Point {
    Point::new(a.x - b.x, a.y - b.y)
}

impl Sketch {
    /// The control points of an element, in the order of the table of the data model. Empty if
    /// the element or one of its points is not in the sketch.
    pub fn control_points(&self, element: Id) -> Vec<ControlPoint> {
        let Some(e) = self.element(element) else {
            return Vec::new();
        };
        let at = |id| self.point(id).map(|p| p.pos);
        let point = |id| {
            at(id).map(|pos| ControlPoint {
                key: ControlKey::Point(id),
                pos,
            })
        };
        let list: Option<Vec<ControlPoint>> = match e.shape {
            Shape::Point { p } => point(p).map(|c| vec![c]),
            Shape::Line { a, b } => point(a).zip(point(b)).map(|(a, b)| vec![a, b]),
            Shape::Circle { center, radius } => point(center).map(|c| {
                let rim = Point::new(c.pos.x + radius, c.pos.y);
                vec![
                    c,
                    ControlPoint {
                        key: ControlKey::Circumference,
                        pos: rim,
                    },
                ]
            }),
            Shape::Arc { center, start, end } => {
                point(center)
                    .zip(point(start))
                    .zip(point(end))
                    .map(|((c, s), t)| {
                        // The stored end gives only the end angle: put it on the arc.
                        let r = c.pos.distance(s.pos);
                        let end_pos = unit(sub(t.pos, c.pos))
                            .map_or(t.pos, |u| Point::new(c.pos.x + r * u.x, c.pos.y + r * u.y));
                        vec![c, s, ControlPoint { pos: end_pos, ..t }]
                    })
            }
            Shape::Polygon {
                center,
                radius,
                sides,
                rotation_deg,
            } => point(center).map(|c| {
                let mut v = vec![c];
                v.extend((0..sides).map(|k| ControlPoint {
                    key: ControlKey::Corner(k),
                    pos: polar(
                        c.pos,
                        radius,
                        rotation_deg + 360.0 * f64::from(k) / f64::from(sides),
                    ),
                }));
                v
            }),
        };
        list.unwrap_or_default()
    }

    /// The ids of the sketch points that a drag of `key` moves. Each arc that uses the grabbed
    /// point moves its own points too (research Decision 4). Error if the key is not in the
    /// control point set of the shape.
    fn moved_points(
        &self,
        element: Id,
        shape: &Shape,
        key: ControlKey,
    ) -> Result<Vec<Id>, SketchError> {
        match (shape, key) {
            (_, ControlKey::Point(p)) if shape.points().contains(&p) => {
                let mut ids = vec![p];
                for e in &self.elements {
                    if let Shape::Arc { center, start, end } = e.shape {
                        if center == p {
                            ids.extend([start, end]);
                        } else if start == p {
                            ids.push(end);
                        } else if end == p && e.id != element {
                            ids.push(start);
                        }
                    }
                }
                Ok(ids)
            }
            (Shape::Circle { .. }, ControlKey::Circumference) => Ok(Vec::new()),
            (Shape::Polygon { sides, .. }, ControlKey::Corner(k)) if k < *sides => Ok(Vec::new()),
            _ => Err(SketchError::BadValue(
                "The control point is not part of this element.",
            )),
        }
    }

    /// The refusals that need no new position. Returns the moved points.
    fn drag_refusals(&self, element: Id, key: ControlKey) -> Result<Vec<Id>, SketchError> {
        let e = self
            .element(element)
            .ok_or(SketchError::NotFound(element))?;
        if e.link.is_some() {
            return Err(SketchError::ReadOnly(element));
        }
        let moved = self.moved_points(element, &e.shape, key)?;
        for &id in &moved {
            let p = self.point(id).ok_or(SketchError::NotFound(id))?;
            if p.link.is_some() {
                return Err(SketchError::ReadOnly(id));
            }
        }
        if self
            .affected(element, &moved)
            .iter()
            .any(|&id| self.element(id).is_some_and(|e| e.locked))
        {
            return Err(SketchError::BadValue("A locked element uses this point."));
        }
        Ok(moved)
    }

    /// The grabbed element and each element that uses a moved point.
    fn affected(&self, element: Id, moved: &[Id]) -> Vec<Id> {
        self.elements
            .iter()
            .filter(|e| e.id == element || e.shape.points().iter().any(|p| moved.contains(p)))
            .map(|e| e.id)
            .collect()
    }

    /// True if [`Sketch::drag_control`] passes all refusals that need no new position.
    pub fn can_drag(&self, element: Id, key: ControlKey) -> bool {
        self.drag_refusals(element, key).is_ok()
    }

    /// Moves or changes the element so that the control point `key` is at `to`. All shared
    /// points follow. If one affected element becomes invalid, the sketch stays unchanged.
    pub fn drag_control(
        &mut self,
        element: Id,
        key: ControlKey,
        to: Point,
    ) -> Result<(), SketchError> {
        if !to.x.is_finite() || !to.y.is_finite() {
            return Err(SketchError::BadValue("A position must be a number."));
        }
        let moved = self.drag_refusals(element, key)?;
        let mut next = self.clone();
        next.apply_drag(element, key, to)?;
        for id in self.affected(element, &moved) {
            if let Some(e) = next.element(id) {
                next.check_geometry(e)?;
            }
        }
        *self = next;
        Ok(())
    }

    /// Writes the new positions and the new shape. It does not check the result.
    fn apply_drag(&mut self, element: Id, key: ControlKey, to: Point) -> Result<(), SketchError> {
        let shape = self
            .element(element)
            .ok_or(SketchError::NotFound(element))?
            .shape
            .clone();
        let pos = |s: &Sketch, id| s.point(id).map(|p| p.pos).ok_or(SketchError::NotFound(id));
        let mut moves: Vec<(Id, Point)> = Vec::new();
        let mut new_shape = shape.clone();
        match (&mut new_shape, key) {
            (Shape::Circle { center, radius }, ControlKey::Circumference) => {
                *radius = pos(self, *center)?.distance(to);
            }
            (
                Shape::Polygon {
                    center,
                    radius,
                    sides,
                    rotation_deg,
                },
                ControlKey::Corner(k),
            ) => {
                let d = sub(to, pos(self, *center)?);
                *radius = d.x.hypot(d.y);
                let deg = d.y.atan2(d.x).to_degrees() - 360.0 * f64::from(k) / f64::from(*sides);
                *rotation_deg = deg.rem_euclid(360.0);
            }
            (_, ControlKey::Point(p)) => {
                let mut dest = to;
                // The end of the grabbed arc stays on its circle.
                if let Shape::Arc { center, start, end } = shape
                    && end == p
                {
                    let c = pos(self, center)?;
                    let u = unit(sub(to, c)).ok_or(ARC_AT_CENTRE)?;
                    let r = c.distance(pos(self, start)?);
                    dest = Point::new(c.x + r * u.x, c.y + r * u.y);
                }
                let old = pos(self, p)?;
                moves.push((p, dest));
                // Each other arc that uses the point stays joined (FR-019).
                for e in &self.elements {
                    let Shape::Arc { center, start, end } = e.shape else {
                        continue;
                    };
                    let c = pos(self, center)?;
                    if center == p {
                        let off = sub(dest, old);
                        for id in [start, end] {
                            let q = pos(self, id)?;
                            moves.push((id, Point::new(q.x + off.x, q.y + off.y)));
                        }
                    } else if start == p {
                        let u = unit(sub(pos(self, end)?, c)).ok_or(ARC_AT_CENTRE)?;
                        let r = c.distance(dest);
                        moves.push((end, Point::new(c.x + r * u.x, c.y + r * u.y)));
                    } else if end == p && e.id != element {
                        // The end follows the drag. The start keeps its ray at the new radius.
                        let u = unit(sub(pos(self, start)?, c)).ok_or(ARC_AT_CENTRE)?;
                        let r = c.distance(dest);
                        moves.push((start, Point::new(c.x + r * u.x, c.y + r * u.y)));
                    }
                }
            }
            _ => {}
        }
        for (id, at) in moves {
            if let Some(p) = self.points.iter_mut().find(|p| p.id == id) {
                p.pos = at;
            }
        }
        if let Some(e) = self.element_mut(element) {
            e.shape = new_shape;
        }
        Ok(())
    }

    /// The value rules of an element after a drag (research Decision 3).
    fn check_geometry(&self, e: &crate::Element) -> Result<(), SketchError> {
        e.shape.check_values()?;
        let Some(entity) = self.resolve(e) else {
            return Ok(());
        };
        match (&e.shape, entity) {
            (Shape::Line { .. }, crate::Entity::Line { a, b }) if a.distance(b) <= EPS => Err(
                SketchError::BadValue("A line must have two different end points."),
            ),
            (Shape::Arc { center, start, end }, _) => {
                let at = |id: &Id| self.point(*id).map(|p| p.pos);
                let (Some(c), Some(s), Some(t)) = (at(center), at(start), at(end)) else {
                    return Ok(());
                };
                if c.distance(s) <= EPS || c.distance(t) <= EPS {
                    return Err(ARC_AT_CENTRE);
                }
                let angle = |q: Point| (q.y - c.y).atan2(q.x - c.x).to_degrees();
                let diff = (angle(t) - angle(s)).rem_euclid(360.0);
                if diff.min(360.0 - diff) <= EPS {
                    return Err(SketchError::BadValue(
                        "An arc must have different start and end angles.",
                    ));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ids;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    fn near(a: Point, b: Point) -> bool {
        a.distance(b) < 1e-3
    }

    /// One of each shape. Returns the sketch and the ids of the point, line, circle, arc, polygon.
    fn sample() -> (Sketch, [Id; 5]) {
        let mut s = Sketch::default();
        let mut ids = Ids::default();
        let q = s.add_point(&mut ids, p(50.0, 50.0)).unwrap();
        let point = s.add_element(&mut ids, "P", Shape::Point { p: q }).unwrap();
        let line = s.add_line(&mut ids, p(0.0, 0.0), p(10.0, 0.0)).unwrap();
        let c = s.add_point(&mut ids, p(20.0, 20.0)).unwrap();
        let circle = s
            .add_element(
                &mut ids,
                "C",
                Shape::Circle {
                    center: c,
                    radius: 5.0,
                },
            )
            .unwrap();
        let (ac, st, en) = (
            s.add_point(&mut ids, p(0.0, 30.0)).unwrap(),
            s.add_point(&mut ids, p(10.0, 30.0)).unwrap(),
            s.add_point(&mut ids, p(0.0, 40.0)).unwrap(),
        );
        let arc = s
            .add_element(
                &mut ids,
                "A",
                Shape::Arc {
                    center: ac,
                    start: st,
                    end: en,
                },
            )
            .unwrap();
        let pc = s.add_point(&mut ids, p(-30.0, 0.0)).unwrap();
        let poly = s
            .add_element(
                &mut ids,
                "H",
                Shape::Polygon {
                    center: pc,
                    radius: 10.0,
                    sides: 6,
                    rotation_deg: 0.0,
                },
            )
            .unwrap();
        (s, [point, line, circle, arc, poly])
    }

    fn pos(s: &Sketch, e: Id, key: ControlKey) -> Point {
        s.control_points(e)
            .iter()
            .find(|c| c.key == key)
            .unwrap()
            .pos
    }

    fn point_of(s: &Sketch, e: Id, i: usize) -> Id {
        s.element(e).unwrap().shape.points()[i]
    }

    #[test]
    fn control_points_match_each_shape_set() {
        let (s, [point, line, circle, arc, poly]) = sample();
        let counts: Vec<usize> = [point, line, circle, arc, poly]
            .iter()
            .map(|&e| s.control_points(e).len())
            .collect();
        assert_eq!(counts, [1, 2, 2, 3, 7]);
        assert!(near(
            pos(&s, circle, ControlKey::Circumference),
            p(25.0, 20.0)
        ));
        // The arc end is on the arc: radius 10 on the 90 degree direction.
        assert!(near(s.control_points(arc)[2].pos, p(0.0, 40.0)));
        let corners: Vec<Point> = s.control_points(poly)[1..].iter().map(|c| c.pos).collect();
        let e = s.resolve(s.element(poly).unwrap()).unwrap();
        for (a, b) in corners.iter().zip(e.polyline(0)) {
            assert!(near(*a, b));
        }
        assert!(s.control_points(Id(999)).is_empty());
    }

    #[test]
    fn drag_control_applies_each_rule() {
        let (mut s, [point, line, circle, arc, poly]) = sample();
        let pk = |s: &Sketch, e, i| ControlKey::Point(point_of(s, e, i));

        let k = pk(&s, point, 0);
        s.drag_control(point, k, p(1.0, 2.0)).unwrap();
        assert!(near(pos(&s, point, k), p(1.0, 2.0)));

        let (ka, kb) = (pk(&s, line, 0), pk(&s, line, 1));
        s.drag_control(line, ka, p(-3.0, 4.0)).unwrap();
        assert!(near(pos(&s, line, ka), p(-3.0, 4.0)));
        assert!(near(pos(&s, line, kb), p(10.0, 0.0)));

        let kc = pk(&s, circle, 0);
        s.drag_control(circle, kc, p(30.0, 31.0)).unwrap();
        assert!(near(
            pos(&s, circle, ControlKey::Circumference),
            p(35.0, 31.0)
        ));
        s.drag_control(circle, ControlKey::Circumference, p(30.0, 40.0))
            .unwrap();
        assert!(matches!(
            s.element(circle).unwrap().shape,
            Shape::Circle { radius, .. } if (radius - 9.0).abs() < 1e-3
        ));

        // Arc centre: all three points move by the same offset.
        let (c0, s0, e0) = (pk(&s, arc, 0), pk(&s, arc, 1), pk(&s, arc, 2));
        s.drag_control(arc, c0, p(5.0, 35.0)).unwrap();
        assert!(near(pos(&s, arc, s0), p(15.0, 35.0)));
        assert!(near(pos(&s, arc, e0), p(5.0, 45.0)));
        // Arc start: end keeps its angle at the new radius (90 degrees, radius 20).
        s.drag_control(arc, s0, p(25.0, 35.0)).unwrap();
        assert!(near(pos(&s, arc, e0), p(5.0, 55.0)));
        // Arc end: on the drag direction at the current radius (20).
        s.drag_control(arc, e0, p(-10.0, 35.0)).unwrap();
        assert!(near(pos(&s, arc, e0), p(-15.0, 35.0)));

        let pc = pk(&s, poly, 0);
        s.drag_control(poly, pc, p(0.0, 0.0)).unwrap();
        assert!(near(pos(&s, poly, ControlKey::Corner(0)), p(10.0, 0.0)));
        // Corner 1 sits at 60 degrees. Drag it to (0, 20): radius 20, angle 90, rotation 30.
        s.drag_control(poly, ControlKey::Corner(1), p(0.0, 20.0))
            .unwrap();
        assert!(near(pos(&s, poly, ControlKey::Corner(1)), p(0.0, 20.0)));
        assert!(near(
            pos(&s, poly, ControlKey::Corner(0)),
            p(
                20.0 * 30f64.to_radians().cos(),
                20.0 * 30f64.to_radians().sin()
            )
        ));
    }

    #[test]
    fn drag_control_moves_shared_points() {
        let mut s = Sketch::default();
        let mut ids = Ids::default();
        let (a, b, c) = (
            s.add_point(&mut ids, p(0.0, 0.0)).unwrap(),
            s.add_point(&mut ids, p(10.0, 0.0)).unwrap(),
            s.add_point(&mut ids, p(10.0, 10.0)).unwrap(),
        );
        let l1 = s.add_element(&mut ids, "L1", Shape::Line { a, b }).unwrap();
        let l2 = s
            .add_element(&mut ids, "L2", Shape::Line { a: b, b: c })
            .unwrap();
        s.drag_control(l1, ControlKey::Point(b), p(12.0, -1.0))
            .unwrap();
        assert!(near(pos(&s, l2, ControlKey::Point(b)), p(12.0, -1.0)));

        // An arc whose start and end points are the free ends of two lines.
        let (m, st, en) = (
            s.add_point(&mut ids, p(0.0, 20.0)).unwrap(),
            s.add_point(&mut ids, p(10.0, 20.0)).unwrap(),
            s.add_point(&mut ids, p(0.0, 30.0)).unwrap(),
        );
        let far = s.add_point(&mut ids, p(40.0, 20.0)).unwrap();
        let far2 = s.add_point(&mut ids, p(40.0, 30.0)).unwrap();
        let arc = s
            .add_element(
                &mut ids,
                "A",
                Shape::Arc {
                    center: m,
                    start: st,
                    end: en,
                },
            )
            .unwrap();
        let ls = s
            .add_element(&mut ids, "LS", Shape::Line { a: st, b: far })
            .unwrap();
        let le = s
            .add_element(&mut ids, "LE", Shape::Line { a: en, b: far2 })
            .unwrap();
        // Start drag: the shared end follows the true arc end at the new radius.
        s.drag_control(arc, ControlKey::Point(st), p(20.0, 20.0))
            .unwrap();
        assert!(near(pos(&s, le, ControlKey::Point(en)), p(0.0, 40.0)));
        // Centre drag: both lines follow.
        s.drag_control(arc, ControlKey::Point(m), p(1.0, 21.0))
            .unwrap();
        assert!(near(pos(&s, ls, ControlKey::Point(st)), p(21.0, 21.0)));
        assert!(near(pos(&s, le, ControlKey::Point(en)), p(1.0, 41.0)));
    }

    #[test]
    fn drag_control_refuses_invalid_without_change() {
        let (s0, [_, line, circle, arc, poly]) = sample();
        let (la, lb) = (point_of(&s0, line, 0), point_of(&s0, line, 1));
        let k = |e, i| ControlKey::Point(point_of(&s0, e, i));
        let cases = [
            (line, ControlKey::Point(la), p(10.0, 0.0)),
            (circle, ControlKey::Circumference, p(20.0, 20.0)),
            (arc, k(arc, 1), p(0.0, 30.0)),
            (arc, k(arc, 2), p(0.0, 30.0)),
            // End on the start direction: equal angles.
            (arc, k(arc, 2), p(20.0, 30.0)),
            (poly, ControlKey::Corner(2), p(-30.0, 0.0)),
            (line, ControlKey::Point(lb), p(f64::NAN, 0.0)),
            (line, ControlKey::Point(lb), p(f64::INFINITY, 0.0)),
        ];
        for (e, key, to) in cases {
            let mut s = s0.clone();
            assert!(s.drag_control(e, key, to).is_err(), "{key:?} to {to:?}");
            assert_eq!(s, s0);
        }
    }

    #[test]
    fn drag_control_refuses_locked_projected_and_foreign_keys() {
        let (s0, [_, line, circle, ..]) = sample();
        let la = ControlKey::Point(point_of(&s0, line, 0));
        let check = |s: &mut Sketch, e, key, why: &str| {
            let before = s.clone();
            assert!(!s.can_drag(e, key), "{why}");
            assert!(s.drag_control(e, key, p(1.0, 1.0)).is_err(), "{why}");
            assert_eq!(*s, before, "{why}");
        };

        let mut s = s0.clone();
        s.element_mut(line).unwrap().locked = true;
        check(&mut s, line, la, "locked element");

        // A locked user of a shared point.
        let mut s = s0.clone();
        let mut ids = Ids { next: 100 };
        let other = s
            .add_element(
                &mut ids,
                "Other",
                Shape::Line {
                    a: point_of(&s0, line, 0),
                    b: point_of(&s0, line, 1),
                },
            )
            .unwrap();
        s.element_mut(other).unwrap().locked = true;
        check(&mut s, line, la, "locked user");

        let mut s = s0.clone();
        s.element_mut(line).unwrap().link = Some(Id(500));
        check(&mut s, line, la, "projected element");

        let mut s = s0.clone();
        s.points
            .iter_mut()
            .find(|q| q.id == point_of(&s0, line, 0))
            .unwrap()
            .link = Some(Id(500));
        check(&mut s, line, la, "projected point");

        let mut s = s0.clone();
        check(
            &mut s,
            line,
            ControlKey::Point(point_of(&s0, circle, 0)),
            "foreign point",
        );
        check(&mut s, line, ControlKey::Circumference, "foreign key");
        check(&mut s, circle, ControlKey::Corner(0), "foreign corner");
        check(&mut s, Id(999), la, "unknown element");

        assert!(s0.can_drag(line, la));
    }

    #[test]
    fn drag_control_moves_arcs_that_share_the_dragged_point() {
        let mut s = Sketch::default();
        let mut ids = Ids::default();
        let [m, st, en, far] = [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (10.0, 20.0)]
            .map(|(x, y)| s.add_point(&mut ids, p(x, y)).unwrap());
        let arc = s
            .add_element(
                &mut ids,
                "A",
                Shape::Arc {
                    center: m,
                    start: st,
                    end: en,
                },
            )
            .unwrap();
        // A line and a circle use the arc start and the arc centre. They own the dragged key.
        let line = s
            .add_element(&mut ids, "L", Shape::Line { a: st, b: far })
            .unwrap();
        let circle = s
            .add_element(
                &mut ids,
                "C",
                Shape::Circle {
                    center: m,
                    radius: 3.0,
                },
            )
            .unwrap();
        s.drag_control(line, ControlKey::Point(st), p(20.0, 0.0))
            .unwrap();
        assert!(near(pos(&s, arc, ControlKey::Point(en)), p(0.0, 20.0)));
        s.drag_control(circle, ControlKey::Point(m), p(1.0, 1.0))
            .unwrap();
        assert!(near(pos(&s, arc, ControlKey::Point(st)), p(21.0, 1.0)));
        assert!(near(pos(&s, arc, ControlKey::Point(en)), p(1.0, 21.0)));
    }
}
