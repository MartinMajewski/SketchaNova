//! Resolved geometry: an element with the positions of its points. Drawing, picking and bounds
//! use it.
use sketchanova_geom::{Point, Rect};
use std::f64::consts::TAU;

#[derive(Clone, Debug, PartialEq)]
pub enum Entity {
    Point(Point),
    Line {
        a: Point,
        b: Point,
    },
    Circle {
        center: Point,
        radius: f64,
    },
    /// Counter-clockwise from `start_deg` by `sweep_deg`.
    Arc {
        center: Point,
        radius: f64,
        start_deg: f64,
        sweep_deg: f64,
    },
    /// Regular polygon inscribed in a circle.
    Polygon {
        center: Point,
        radius: f64,
        sides: u32,
        rotation_deg: f64,
    },
}

impl Entity {
    pub const fn kind(&self) -> &'static str {
        match self {
            Entity::Point(_) => "Point",
            Entity::Line { .. } => "Line",
            Entity::Circle { .. } => "Circle",
            Entity::Arc { .. } => "Arc",
            Entity::Polygon { .. } => "Polygon",
        }
    }

    /// The outline as a polyline, `segments` per full turn for curves. Empty for a circle, which
    /// front ends draw natively.
    pub fn polyline(&self, segments: u32) -> Vec<Point> {
        match *self {
            Entity::Point(p) => vec![p],
            Entity::Line { a, b } => vec![a, b],
            Entity::Circle { .. } => Vec::new(),
            Entity::Arc {
                center,
                radius,
                start_deg,
                sweep_deg,
            } => {
                let n = ((sweep_deg.abs() / 360.0 * f64::from(segments)).ceil() as u32).max(2);
                (0..=n)
                    .map(|i| {
                        let t = (start_deg + sweep_deg * f64::from(i) / f64::from(n)).to_radians();
                        Point::new(center.x + radius * t.cos(), center.y + radius * t.sin())
                    })
                    .collect()
            }
            Entity::Polygon {
                center,
                radius,
                sides,
                rotation_deg,
            } => {
                let sides = sides.max(3);
                (0..=sides)
                    .map(|i| {
                        let t = rotation_deg.to_radians() + TAU * f64::from(i) / f64::from(sides);
                        Point::new(center.x + radius * t.cos(), center.y + radius * t.sin())
                    })
                    .collect()
            }
        }
    }

    pub fn bounds(&self) -> Option<Rect> {
        match *self {
            Entity::Circle { center, radius } => Some(Rect {
                min: Point::new(center.x - radius, center.y - radius),
                max: Point::new(center.x + radius, center.y + radius),
            }),
            // The two ends and each quadrant point inside the sweep.
            Entity::Arc {
                center,
                radius,
                start_deg,
                sweep_deg,
            } => {
                let quadrants = (0..4)
                    .map(|i| (f64::from(i) * 90.0 - start_deg).rem_euclid(360.0))
                    .filter(|turn| *turn < sweep_deg);
                Rect::around([0.0, sweep_deg].into_iter().chain(quadrants).map(|turn| {
                    let t = (start_deg + turn).to_radians();
                    Point::new(center.x + radius * t.cos(), center.y + radius * t.sin())
                }))
            }
            _ => Rect::around(self.polyline(72)),
        }
    }

    /// Distance from `p` to the entity's outline, for picking.
    pub fn distance(&self, p: Point) -> f64 {
        match *self {
            Entity::Circle { center, radius } => (p.distance(center) - radius).abs(),
            Entity::Point(q) => p.distance(q),
            _ => self
                .polyline(144)
                .windows(2)
                .map(|w| p.distance_to_segment(w[0], w[1]))
                .fold(f64::INFINITY, f64::min),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_bounds_are_exact() {
        let bounds = |start_deg, sweep_deg| {
            let arc = Entity::Arc {
                center: Point::new(1.0, 2.0),
                radius: 100.0,
                start_deg,
                sweep_deg,
            };
            let b = arc.bounds().unwrap();
            [b.min.x, b.min.y, b.max.x, b.max.y]
        };
        let d = 100.0 * 45_f64.to_radians().cos();
        for (got, want) in [
            (bounds(45.0, 90.0), [1.0 - d, 2.0 + d, 1.0 + d, 102.0]),
            (bounds(-45.0, 90.0), [1.0 + d, 2.0 - d, 101.0, 2.0 + d]),
            (bounds(0.0, 90.0), [1.0, 2.0, 101.0, 102.0]),
            (bounds(90.0, 270.0), [-99.0, -98.0, 101.0, 102.0]),
            (bounds(17.0, 360.0), [-99.0, -98.0, 101.0, 102.0]),
        ] {
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 1e-9, "{got:?} {want:?}");
            }
        }
    }

    #[test]
    fn picking_distance() {
        let c = Entity::Circle {
            center: Point::new(0.0, 0.0),
            radius: 10.0,
        };
        assert_eq!(c.distance(Point::new(12.0, 0.0)), 2.0);
        let l = Entity::Line {
            a: Point::new(0.0, 0.0),
            b: Point::new(10.0, 0.0),
        };
        assert_eq!(l.distance(Point::new(5.0, 1.0)), 1.0);
        let arc = Entity::Arc {
            center: Point::new(0.0, 0.0),
            radius: 5.0,
            start_deg: 0.0,
            sweep_deg: 90.0,
        };
        assert!(arc.distance(Point::new(0.0, 5.0)) < 1e-9);
        assert!(arc.distance(Point::new(0.0, -5.0)) > 5.0);
    }

    #[test]
    fn polygon_bounds_and_closure() {
        let hex = Entity::Polygon {
            center: Point::new(0.0, 0.0),
            radius: 10.0,
            sides: 6,
            rotation_deg: 0.0,
        };
        let pts = hex.polyline(0);
        assert_eq!(pts.len(), 7);
        assert!(pts[0].distance(pts[6]) < 1e-9);
        let b = hex.bounds().unwrap();
        assert!((b.width() - 20.0).abs() < 1e-9);
    }
}
