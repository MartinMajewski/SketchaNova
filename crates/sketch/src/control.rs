//! Control points: the grab points of an element and the atomic drag of one of them
//! (`specs/012-geometry-control-points/data-model.md`, L1).
use crate::Ref;
use crate::solver::{
    self,
    Var::{Radius, X, Y},
};
use crate::{Element, Geometry, Id, Index, Shape, SketchError};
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

impl Geometry {
    /// The control points of an element, in the order of the table of the data model. Empty if
    /// the element or one of its points is not in the sketch.
    pub fn control_points(&self, element: Id) -> Vec<ControlPoint> {
        self.element(element)
            .map_or_else(Vec::new, |e| self.control_points_of(e))
    }

    /// As [`Geometry::control_points`], without the search for the element.
    pub fn control_points_of(&self, e: &Element) -> Vec<ControlPoint> {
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
            Shape::Profile { .. } => None,
        };
        list.unwrap_or_default()
    }

    /// The new positions of the sketch points for a drag of `key` to `to`. The other points
    /// follow in [`Geometry::move_points`]. Empty if the drag changes only values of the shape.
    fn drag_moves(
        &self,
        index: &Index,
        e: &Element,
        key: ControlKey,
        to: Point,
    ) -> Result<Vec<(Id, Point)>, SketchError> {
        let pos = |id| {
            self.point(id)
                .map(|p| p.pos)
                .ok_or(SketchError::NotFound(id))
        };
        let connected = |id| index.users(id).any(|o| o.id != e.id);
        match (&e.shape, key) {
            // The arc keeps its centre if its opposite end is free (spec 012, FR-019).
            (&Shape::Arc { center, start, end }, ControlKey::Point(p))
                if p == start && !connected(end) =>
            {
                let c = pos(center)?;
                let u = unit(sub(pos(end)?, c)).ok_or(ARC_AT_CENTRE)?;
                let r = c.distance(to);
                let end_pos = Point::new(c.x + r * u.x, c.y + r * u.y);
                Ok(vec![(center, c), (start, to), (end, end_pos)])
            }
            (&Shape::Arc { center, start, end }, ControlKey::Point(p))
                if p == end && !connected(start) =>
            {
                let c = pos(center)?;
                let u = unit(sub(to, c)).ok_or(ARC_AT_CENTRE)?;
                let r = c.distance(pos(start)?);
                let end_pos = Point::new(c.x + r * u.x, c.y + r * u.y);
                Ok(vec![(center, c), (end, end_pos)])
            }
            (shape, ControlKey::Point(p)) if shape.points().contains(&p) => Ok(vec![(p, to)]),
            (Shape::Circle { .. }, ControlKey::Circumference) => Ok(Vec::new()),
            (Shape::Polygon { sides, .. }, ControlKey::Corner(k)) if k < *sides => Ok(Vec::new()),
            _ => Err(SketchError::BadValue(
                "The control point is not part of this element.",
            )),
        }
    }

    /// See [`Index::can_drag`].
    pub(crate) fn can_drag(&self, index: &Index, e: &Element, key: ControlKey) -> bool {
        let at = match key {
            ControlKey::Point(p) => self.point(p).map(|p| p.pos),
            _ => None,
        };
        // The current position gives the ids of the moved points. An arc with its end at the
        // centre has no direction; the drag itself gives that error.
        let moves = match self.drag_moves(index, e, key, at.unwrap_or_default()) {
            Ok(moves) => moves,
            Err(error) => return error == ARC_AT_CENTRE,
        };
        self.drag_refusals(index, e, &moves).is_ok()
    }

    fn drag_refusals(
        &self,
        index: &Index,
        e: &Element,
        moves: &[(Id, Point)],
    ) -> Result<(), SketchError> {
        if e.link.is_some() {
            return Err(SketchError::ReadOnly(e.id));
        }
        if index.is_locked(e) {
            return Err(SketchError::BadValue("A locked element uses this point."));
        }
        let seed = if moves.is_empty() && matches!(e.shape, Shape::Circle { .. }) {
            Some(Ref::Element(e.id))
        } else {
            moves
                .iter()
                .map(|(p, _)| Ref::Point(*p))
                .find(|r| index.active().refs.contains(r))
        };
        if let Some(seed) = seed {
            let local;
            let classes = match &index.active().classes {
                Ok(all) => all,
                Err(_) => {
                    let part = solver::Part::new(self, &index.active().rules, &[seed]);
                    local = solver::Classes::local(self, &part)?;
                    &local
                }
            };
            let locked = match seed {
                Ref::Element(id) => classes.constant_radius(self, &index.active().rules, id),
                Ref::Point(p) => {
                    let id = moves.get(1).map_or(p, |m| m.0);
                    classes.constant(X(id)) && classes.constant(Y(id))
                }
            };
            if locked {
                return Err(crate::connect::LOCKED);
            }
            if matches!(seed, Ref::Point(_)) {
                return Ok(());
            }
        }
        let ids: Vec<Id> = moves.iter().map(|m| m.0).collect();
        index.check_move(&ids)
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
        let index = self.index();
        let e = index
            .element(element)
            .ok_or(SketchError::NotFound(element))?;
        let moves = self.drag_moves(&index, e, key, to)?;
        self.drag_refusals(&index, e, &moves)?;
        if index.active().refs.contains(&Ref::Element(element)) {
            let rules = index.active().rules.clone();
            match key {
                ControlKey::Point(p) => {
                    // The two ends of a full turn are one point.
                    if matches!(self.resolve(e),Some(crate::Entity::Arc{sweep_deg,..}) if sweep_deg>=360.)
                    {
                        return solver::drag(self, &rules, &[(X(p), to.x), (Y(p), to.y)], &[]);
                    }
                    let target = moves
                        .iter()
                        .find(|m| m.0 == p)
                        .ok_or(SketchError::NotFound(p))?
                        .1;
                    let values = [(X(p), target.x), (Y(p), target.y)];
                    if moves.len() > 1
                        && let Shape::Arc { center, start, .. } = e.shape
                    {
                        let mut held = vec![Ref::Point(center)];
                        if p != start {
                            held.push(Ref::Point(start));
                        }
                        let raw = [(X(p), to.x), (Y(p), to.y)];
                        return solver::drag_with_arc(
                            self,
                            &rules,
                            &raw,
                            &held,
                            Some((element, values)),
                        );
                    }
                    return solver::drag(self, &rules, &values, &[]);
                }
                ControlKey::Circumference => {
                    if let Shape::Circle { center, .. } = e.shape {
                        let radius = self
                            .point(center)
                            .ok_or(SketchError::NotFound(center))?
                            .pos
                            .distance(to);
                        return solver::drag(
                            self,
                            &rules,
                            &[(Radius(element), radius)],
                            &[Ref::Point(center)],
                        );
                    }
                }
                _ => {}
            }
        }
        if !moves.is_empty() {
            // The centre is in the list only for an arc with a free opposite end.
            let free = (moves.len() > 1).then_some(element);
            return self.move_points_except(&moves, free);
        }
        let mut changed = e.clone();
        let centre = |id| {
            self.point(id)
                .map(|p| p.pos)
                .ok_or(SketchError::NotFound(id))
        };
        match (&mut changed.shape, key) {
            (Shape::Circle { center, radius }, _) => *radius = centre(*center)?.distance(to),
            (
                Shape::Polygon {
                    center,
                    radius,
                    sides,
                    rotation_deg,
                },
                ControlKey::Corner(k),
            ) => {
                let d = sub(to, centre(*center)?);
                *radius = d.x.hypot(d.y);
                let deg = d.y.atan2(d.x).to_degrees() - 360.0 * f64::from(k) / f64::from(*sides);
                *rotation_deg = deg.rem_euclid(360.0);
            }
            _ => {}
        }
        changed.shape.check_values()?;
        if let Some(e) = self.element_mut(element) {
            *e = changed;
        }
        Ok(())
    }

    /// The value rules of an element after a move (spec 012, research Decision 3). `full`: the
    /// arc had a full turn before, so equal angles are correct.
    pub(crate) fn check_geometry(&self, e: &crate::Element, full: bool) -> Result<(), SketchError> {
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
                if !full && diff.min(360.0 - diff) <= EPS {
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
    fn sample() -> (Geometry, [Id; 5]) {
        let mut s = Geometry::default();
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

    fn pos(s: &Geometry, e: Id, key: ControlKey) -> Point {
        s.control_points(e)
            .iter()
            .find(|c| c.key == key)
            .unwrap()
            .pos
    }

    fn point_of(s: &Geometry, e: Id, i: usize) -> Id {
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
        let pk = |s: &Geometry, e, i| ControlKey::Point(point_of(s, e, i));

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
        let mut s = Geometry::default();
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
        // Start drag: the connected end stays, and the centre follows (spec 019, FR-009).
        s.drag_control(arc, ControlKey::Point(st), p(20.0, 20.0))
            .unwrap();
        assert!(near(pos(&s, le, ControlKey::Point(en)), p(0.0, 30.0)));
        assert!(near(pos(&s, arc, ControlKey::Point(m)), p(5.0, 15.0)));
        // Centre drag: both lines follow.
        s.drag_control(arc, ControlKey::Point(m), p(6.0, 16.0))
            .unwrap();
        assert!(near(pos(&s, ls, ControlKey::Point(st)), p(21.0, 21.0)));
        assert!(near(pos(&s, le, ControlKey::Point(en)), p(1.0, 31.0)));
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
        let check = |s: &mut Geometry, e, key, why: &str| {
            let before = s.clone();
            assert!(!s.index().can_drag(e, key), "{why}");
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

        assert!(s0.index().can_drag(line, la));
    }

    #[test]
    fn drag_control_moves_arcs_that_share_the_dragged_point() {
        let mut s = Geometry::default();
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
        // The other end stays, and the centre follows with the circle (spec 019, FR-009).
        assert!(near(pos(&s, arc, ControlKey::Point(en)), p(0.0, 10.0)));
        assert!(near(pos(&s, circle, ControlKey::Point(m)), p(5.0, -5.0)));
        s.drag_control(circle, ControlKey::Point(m), p(6.0, -4.0))
            .unwrap();
        assert!(near(pos(&s, arc, ControlKey::Point(st)), p(21.0, 1.0)));
        assert!(near(pos(&s, arc, ControlKey::Point(en)), p(1.0, 11.0)));
    }

    /// Spec 030, FR-014: review finding 5.
    #[test]
    fn a_locked_circle_on_the_centre_permits_an_arc_edit_with_a_fixed_centre() {
        let (mut s, mut ids) = (Geometry::default(), crate::Ids::default());
        let at = [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)];
        let [center, start, end] =
            at.map(|(x, y)| s.add_point(&mut ids, Point::new(x, y)).unwrap());
        let arc = Shape::Arc { center, start, end };
        let arc = s.add_element(&mut ids, "Arc", arc).unwrap();
        let on = crate::LineEnd::Shared(center);
        let circle = s.add_circle(&mut ids, on, 2.0).unwrap();
        s.element_mut(circle).unwrap().locked = true;
        assert!(s.index().can_drag(arc, ControlKey::Point(end)));
        assert!(!s.index().can_drag(arc, ControlKey::Point(center)));
        s.drag_control(arc, ControlKey::Point(end), Point::new(-10.0, 0.0))
            .unwrap();
        assert_eq!(s.point(center).unwrap().pos, Point::default());
        assert!(s.point(end).unwrap().pos.distance(Point::new(-10.0, 0.0)) < 1e-9);
        // The locked circle is at a different position, for example after a refresh. The check and
        // the drag agree.
        let c = s.element(circle).unwrap().shape.points()[0];
        s.point_mut(c).unwrap().pos = Point::new(3.0, 0.0);
        assert!(s.index().can_drag(arc, ControlKey::Point(end)));
        s.drag_control(arc, ControlKey::Point(end), Point::new(0., 10.))
            .unwrap();
        assert_eq!(s.point(c).unwrap().pos, Point::new(3., 0.));
    }
}
