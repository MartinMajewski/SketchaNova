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
        let radius = c.distance(p);
        let outer = radius / circle.factor(n);
        let step = TAU / n as f64;
        if radius <= SAME_MM || 2. * outer * (step / 2.).sin() <= SAME_MM {
            return Err(INVALID);
        }
        let (mut g, mut next) = (self.clone(), ids.clone());
        let round = g.add_circle(&mut next, center, radius)?;
        g.element_mut(round).ok_or(INVALID)?.style.construction = true;
        let angle = (p.y - c.y).atan2(p.x - c.x)
            - if circle == PolygonCircle::Inner {
                step / 2.
            } else {
                0.
            };
        let mut corners = Vec::with_capacity(n);
        for i in 0..n {
            let (sin, cos) = (angle + step * i as f64).sin_cos();
            let end = if i == 0 && circle == PolygonCircle::Outer {
                at
            } else {
                LineEnd::New(Point::new(c.x + outer * cos, c.y + outer * sin))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ConstraintState, solver::satisfied};
    use PolygonCircle::*;

    fn sample(circle: PolygonCircle, n: usize) -> (Geometry, Ids, Parts) {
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
}
