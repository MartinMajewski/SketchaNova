//! A regular polygon has one circle and a closed sequence of lines.
use crate::{
    ConstraintKind as K, Geometry, Id, Ids, LineEnd, Ref, SAME_MM, Shape, SketchError,
    solver::Lookup,
};
use sketchanova_geom::Point;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PolygonCircle {
    Outer,
    Inner,
}
impl PolygonCircle {
    /// The preview and the new polygon use the same positions.
    pub fn corners(self, c: Point, p: Point, n: usize) -> Result<Vec<Point>, SketchError> {
        if !(3..=64).contains(&n) {
            return Err(INVALID);
        }
        let radius = c.distance(p);
        let outer = radius / self.factor(n);
        let step = TAU / n as f64;
        if !outer.is_finite() || radius <= SAME_MM || 2. * outer * (step / 2.).sin() <= SAME_MM {
            return Err(INVALID);
        }
        let angle = (p.y - c.y).atan2(p.x - c.x)
            - if self == PolygonCircle::Inner {
                step / 2.
            } else {
                0.
            };
        Ok((0..n)
            .map(|i| {
                if i == 0 && self == Self::Outer {
                    return p;
                }
                let (sin, cos) = (angle + step * i as f64).sin_cos();
                Point::new(c.x + outer * cos, c.y + outer * sin)
            })
            .collect())
    }

    pub(crate) fn factor(self, n: usize) -> f64 {
        match self {
            Self::Outer => 1.,
            Self::Inner => (PI / n as f64).cos(),
        }
    }
}

pub(crate) struct Parts {
    pub circle: Id,
    pub center: Id,
    pub corners: Vec<Id>,
}

impl Parts {
    pub fn read(g: &impl Lookup, refs: &[Ref]) -> Option<Self> {
        let [Ref::Element(circle), sides @ ..] = refs else {
            return None;
        };
        if !(3..=64).contains(&sides.len()) {
            return None;
        }
        let Shape::Circle { center, .. } = g.element(*circle)?.shape else {
            return None;
        };
        g.point(center)?;
        let mut corners = Vec::with_capacity(sides.len());
        let mut end = None;
        for r in sides {
            let Ref::Element(id) = *r else { return None };
            let Shape::Line { a, b } = g.element(id)?.shape else {
                return None;
            };
            if a == center || corners.contains(&a) || end.is_some_and(|p| p != a) {
                return None;
            }
            g.point(a)?;
            corners.push(a);
            end = Some(b);
        }
        (end == corners.first().copied()).then_some(Self {
            circle: *circle,
            center,
            corners,
        })
    }
    pub fn turn(&self, g: &impl Lookup) -> Option<f64> {
        let Shape::Circle { radius, .. } = g.element(self.circle)?.shape else {
            return None;
        };
        if radius <= SAME_MM || !radius.is_finite() {
            return None;
        }
        let c = g.point(self.center)?.pos;
        let a = g.point(self.corners[0])?.pos;
        let b = g.point(self.corners[1])?.pos;
        let cross = (a.x - c.x) * (b.y - c.y) - (a.y - c.y) * (b.x - c.x);
        if cross == 0. || !cross.is_finite() {
            return None;
        }
        let mut last = a;
        for &id in self.corners.iter().skip(1).chain(self.corners.first()) {
            let next = g.point(id)?.pos;
            if last.distance(next) <= SAME_MM {
                return None;
            }
            last = next;
        }
        Some(TAU.copysign(cross) / self.corners.len() as f64)
    }
}

const INVALID: SketchError =
    SketchError::BadValue("Use 3 to 64 sides. The radius and each side must exceed 0.001 mm.");

impl Geometry {
    /// Prefer the profile with only the sides. A profile can also contain holes.
    pub fn polygon_profile(&self, c: &crate::Constraint) -> Option<Id> {
        if !matches!(c.kind, K::Polygon { .. }) {
            return None;
        }
        let (_, sides) = c.refs.split_first()?;
        let Ref::Element(first) = *sides.first()? else {
            return None;
        };
        self.profiles_of(first)
            .filter(|e| {
                sides
                    .iter()
                    .all(|r| matches!(r,Ref::Element(id) if e.members().contains(id)))
            })
            .min_by_key(|e| e.members().len() != sides.len())
            .map(|e| e.id)
    }

    /// The second point sets the first corner or the middle of the first side.
    /// The result is the profile ID.
    pub fn add_polygon(
        &mut self,
        ids: &mut Ids,
        center: impl Into<LineEnd>,
        at: impl Into<LineEnd>,
        n: usize,
        circle: PolygonCircle,
    ) -> Result<Id, SketchError> {
        if !(3..=64).contains(&n) {
            return Err(INVALID);
        }
        ids.next.checked_add(2 * n as u64 + 6).ok_or(INVALID)?;
        let (center, at) = (center.into(), at.into());
        let (c, p) = (self.line_position(center)?, self.line_position(at)?);
        let positions = circle.corners(c, p, n)?;
        let radius = c.distance(p);
        let (mut g, mut next) = (self.clone(), ids.clone());
        let round = g.add_circle(&mut next, center, radius)?;
        g.element_mut(round).ok_or(INVALID)?.style.construction = true;
        let mut corners = Vec::with_capacity(n);
        for (i, pos) in positions.into_iter().enumerate() {
            let end = if i == 0 && circle == PolygonCircle::Outer {
                at
            } else {
                LineEnd::New(pos)
            };
            corners.push(match end {
                LineEnd::New(p) => g.add_point(&mut next, p)?,
                LineEnd::Shared(id) => id,
            });
        }
        let mut sides = Vec::new();
        for i in 0..n {
            sides.push(g.add_line(
                &mut next,
                LineEnd::Shared(corners[i]),
                LineEnd::Shared(corners[(i + 1) % n]),
            )?);
        }
        let (profile, _) = g.create_profile(&mut next, &sides)?;
        g.element_mut(profile).ok_or(INVALID)?.name = g.next_name("Polygon");
        let refs = std::iter::once(round)
            .chain(sides)
            .map(Ref::Element)
            .collect();
        let id = g.add_constraint(
            &mut next,
            K::Polygon {
                circle,
                locked: false,
            },
            refs,
        )?;
        if !crate::solver::satisfied(&g, g.constraint(id).ok_or(INVALID)?) {
            return Err(INVALID);
        }
        (*self, *ids) = (g, next);
        Ok(profile)
    }
}

impl Parts {
    // Try the exact translation, rotation or scale first. System::result checks the solution.
    pub(crate) fn drag_values(
        &self,
        g: &Geometry,
        circle: PolygonCircle,
        locked: bool,
        target: &[(crate::solver::Var, f64)],
    ) -> Option<Vec<(crate::solver::Var, f64)>> {
        use crate::solver::Var::*;
        let c = g.point(self.center)?.pos;
        let Shape::Circle { radius, .. } = g.element(self.circle)?.shape else {
            return None;
        };
        let mut values = vec![];
        let (origin, scale, angle) = match *target {
            [(X(id), x), (Y(q), y)] if id == q && id == self.center => {
                values.extend([(X(id), x), (Y(id), y)]);
                (Point::new(x, y), 1., 0.)
            }
            [(X(id), x), (Y(q), y)] if id == q && self.corners.contains(&id) => {
                let a = g.point(id)?.pos;
                let d = c.distance(Point::new(x, y));
                if d == 0. {
                    return None;
                }
                let r = if locked {
                    radius
                } else {
                    d * circle.factor(self.corners.len())
                };
                values.push((Radius(self.circle), r));
                (
                    c,
                    r / radius,
                    (y - c.y).atan2(x - c.x) - (a.y - c.y).atan2(a.x - c.x),
                )
            }
            [(Radius(id), r)] if id == self.circle && !locked => {
                values.push((Radius(id), r));
                (c, r / radius, 0.)
            }
            _ => return None,
        };
        let (sin, cos) = angle.sin_cos();
        for &id in &self.corners {
            let p = g.point(id)?.pos;
            let (x, y) = (p.x - c.x, p.y - c.y);
            values.extend([
                (X(id), origin.x + scale * (cos * x - sin * y)),
                (Y(id), origin.y + scale * (sin * x + cos * y)),
            ]);
        }
        Some(values)
    }
}

impl Geometry {
    pub fn set_polygon_lock(&mut self, id: Id, value: bool) -> Result<(), SketchError> {
        let c = self.constraint(id).ok_or(SketchError::NotFound(id))?;
        if self.constraint_locked(c) {
            return Err(crate::connect::LOCKED);
        }
        let c = self
            .constraints
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or(INVALID)?;
        let K::Polygon { locked, .. } = &mut c.kind else {
            return Err(INVALID);
        };
        *locked = value;
        self.sort_dimensions();
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ConstraintState, solver::satisfied};
    use PolygonCircle::*;

    pub(super) fn sample(circle: PolygonCircle, n: usize) -> (Geometry, Ids, Parts) {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let profile = g
            .add_polygon(&mut ids, Point::new(1., 2.), Point::new(11., 2.), n, circle)
            .unwrap();
        assert_eq!(g.element(profile).unwrap().members().len(), n);
        let p = Parts::read(&g, &g.constraints[0].refs).unwrap();
        assert!(g.element(p.circle).unwrap().style.construction);
        (g, ids, p)
    }

    #[test]
    fn each_size_and_direction() {
        for n in 3..=64 {
            for circle in [Inner, Outer] {
                let (mut g, _, p) = sample(circle, n);
                assert!(satisfied(&g, &g.constraints[0]));
                for id in &p.corners {
                    let pos = &mut g.point_mut(*id).unwrap().pos;
                    pos.y = 4. - pos.y;
                }
                assert!(p.turn(&g).unwrap() < 0.);
                assert!(satisfied(&g, &g.constraints[0]));
                g.point_mut(p.corners[n - 1]).unwrap().pos.x += 0.1;
                assert_eq!(
                    g.constraint_state(&g.constraints[0]),
                    ConstraintState::NotSatisfied
                );
            }
        }
    }
    #[test]
    fn rejects_small_parts_and_bad_order() {
        let (mut g, mut ids, _) = sample(Outer, 6);
        let old = (g.clone(), ids.next);
        for (n, r) in [(2, 10.), (65, 10.), (3, 0.001), (64, 0.01)] {
            assert!(
                g.add_polygon(&mut ids, Point::new(0., 0.), Point::new(r, 0.), n, Outer)
                    .is_err()
            );
        }
        assert_eq!((g.clone(), ids.next), old);
        let c = &g.constraints[0];
        let mut refs = c.refs.clone();
        refs.swap(2, 3);
        assert!(crate::check_refs(&c.kind, &refs, &g).is_err());
    }

    #[test]
    fn polygon_drags() {
        use crate::ControlKey::*;
        for circle in [Inner, Outer] {
            let (mut g, mut ids, p) = sample(circle, 6);
            let id = g.constraints[0].id;
            let Ref::Element(side) = g.constraints[0].refs[1] else {
                unreachable!()
            };
            let a = p.corners[0];
            let start = g.point(a).unwrap().pos;
            g.drag_control(
                p.circle,
                Point(p.center),
                sketchanova_geom::Point::new(4., 8.),
            )
            .unwrap();
            let c = g.point(p.center).unwrap().pos;
            assert!(
                g.point(a)
                    .unwrap()
                    .pos
                    .distance(sketchanova_geom::Point::new(start.x + 3., start.y + 6.))
                    < 1e-8
            );
            g.drag_control(
                p.circle,
                Circumference,
                sketchanova_geom::Point::new(24., 8.),
            )
            .unwrap();
            let to = sketchanova_geom::Point::new(9., 17.);
            g.drag_control(side, Point(a), to).unwrap();
            assert!(g.point(a).unwrap().pos.distance(to) < 1e-8);
            g.set_polygon_lock(id, true).unwrap();
            let shape = g.element(p.circle).unwrap().shape.clone();
            let line = g
                .add_line(
                    &mut ids,
                    LineEnd::Shared(a),
                    sketchanova_geom::Point::new(-1., 0.),
                )
                .unwrap();
            g.drag_control(line, Point(a), sketchanova_geom::Point::new(33., 2.))
                .unwrap();
            assert_eq!(g.element(p.circle).unwrap().shape, shape);
            assert_eq!(g.point(p.center).unwrap().pos, c);
            assert!(satisfied(&g, &g.constraints[0]));
            let Shape::Circle { radius, .. } = shape else {
                unreachable!()
            };
            let d = g
                .add_dimension(
                    &mut ids,
                    K::Radius(radius),
                    vec![Ref::Element(p.circle)],
                    None,
                )
                .unwrap();
            assert!(g.constraint(d).unwrap().derived);
            g.set_polygon_lock(id, false).unwrap();
            assert!(!g.constraint(d).unwrap().derived);
        }
    }

    #[test]
    fn polygon_with_other_rules() {
        use crate::{ConstraintCommand as C, ControlKey};
        for circle in [Inner, Outer] {
            let (g, ids, p) = sample(circle, 4);
            let refs = &g.constraints[0].refs;
            let [a, b] = [p.corners[0], p.corners[1]];
            let Ref::Element(side) = refs[1] else {
                unreachable!()
            };
            for (kind, parts) in [
                (K::Fixed, vec![Ref::Point(b)]),
                (K::Equal, vec![refs[1], refs[2]]),
                (K::Perpendicular, vec![refs[1], refs[2]]),
                (K::Angle(90.), vec![refs[1], refs[2]]),
                (K::Radius(10.), vec![refs[0]]),
                (
                    K::Distance(g.point(a).unwrap().pos.distance(g.point(b).unwrap().pos)),
                    vec![Ref::Point(a), Ref::Point(b)],
                ),
                match circle {
                    Inner => (K::Tangent, vec![refs[1], refs[0]]),
                    Outer => (K::Coincident, vec![Ref::Point(b), refs[0]]),
                },
            ] {
                let (mut trial, mut next) = (g.clone(), ids.clone());
                trial.add_constraint(&mut next, kind, parts).unwrap();
                assert!(trial.constraints.iter().all(|c| satisfied(&trial, c)));
                let _ = trial.drag_control(side, ControlKey::Point(a), Point::new(8., 6.));
                assert_eq!(trial.point(p.center), g.point(p.center));
                assert!(trial.constraints.iter().all(|c| satisfied(&trial, c)));
            }
            for r in [refs[1], refs[2]] {
                let (mut trial, mut next) = (g.clone(), ids.clone());
                trial
                    .constrain(&mut next, C::HorizontalVertical, &[r])
                    .unwrap();
                assert!(trial.constraints.iter().all(|c| satisfied(&trial, c)));
            }
            let (mut trial, mut next) = (g.clone(), ids.clone());
            let d = trial
                .add_dimension(
                    &mut next,
                    K::Distance(15.),
                    vec![Ref::Point(a), Ref::Point(b)],
                    None,
                )
                .unwrap();
            trial.set_dimension(d, 17.).unwrap();
            assert!(trial.constraints.iter().all(|c| satisfied(&trial, c)));
        }
    }
}
mod edit;
mod release;

impl Geometry {
    /// A selection of all sides includes the construction circle.
    pub fn include_polygon_circles(&self, ids: &mut std::collections::BTreeSet<Id>) {
        for c in &self.constraints {
            if matches!(c.kind, K::Polygon { .. })
                && let [Ref::Element(circle), sides @ ..] = c.refs.as_slice()
                && sides.len() >= 3
                && sides
                    .iter()
                    .all(|r| matches!(r,Ref::Element(id) if ids.contains(id)))
            {
                ids.insert(*circle);
            }
        }
    }
}

#[cfg(test)]
mod full {
    use super::tests::sample;
    use super::*;
    use crate::ConstraintCommand;
    #[test]
    fn copy_and_transfer() {
        let (mut g, mut ids, p) = sample(PolygonCircle::Outer, 5);
        let profile = g
            .profiles_of(match g.constraints[0].refs[1] {
                Ref::Element(i) => i,
                _ => unreachable!(),
            })
            .next()
            .unwrap()
            .id;
        g.set_polygon_lock(g.constraints[0].id, true).unwrap();
        g.add_constraint(&mut ids, K::Fixed, vec![Ref::Point(p.center)])
            .unwrap();
        let mut deleted = g.clone();
        let before = ids.next;
        deleted
            .delete_elements(
                &mut ids,
                &g.element(profile)
                    .unwrap()
                    .members()
                    .iter()
                    .copied()
                    .collect(),
            )
            .unwrap();
        assert_eq!(deleted, Geometry::default());
        assert_eq!(ids.next, before);
        let copy = g.extract(&[profile]);
        assert_eq!(copy, g);
        let mut out = Geometry::default();
        out.insert(&mut ids, &copy).unwrap();
        assert_eq!(out.constraints.len(), 1);
        assert_eq!(out.constraints[0].kind, g.constraints[0].kind);
        assert!(crate::solver::satisfied(&out, &out.constraints[0]));
        assert!(out.element(p.circle).is_none());
        let t = g.transfer(&mut ids, &[profile]).unwrap();
        assert_eq!(t.geometry, copy);
        assert_eq!(g, Geometry::default());
    }
    #[test]
    fn refusal_names_the_lock() {
        let (mut g, mut ids, p) = sample(PolygonCircle::Outer, 5);
        g.set_polygon_lock(g.constraints[0].id, true).unwrap();
        let q = g.add_point(&mut ids, Point::new(21., 2.)).unwrap();
        for i in [p.center, q] {
            g.add_constraint(&mut ids, K::Fixed, vec![Ref::Point(i)])
                .unwrap();
        }
        let err = g
            .constrain(
                &mut ids,
                ConstraintCommand::Coincident,
                &[Ref::Point(p.corners[0]), Ref::Point(q)],
            )
            .unwrap_err();
        assert!(err.to_string().contains("locked diameter"), "{err}");
    }
}
#[cfg(test)]
mod verification;

#[cfg(test)]
mod review;
