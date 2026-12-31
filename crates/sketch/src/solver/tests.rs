use super::*;
use crate::Ids;
use Ref::{Element as E, Point as P};

#[derive(Default)]
struct Fixture {
    g: Geometry,
    ids: Ids,
}
impl Fixture {
    fn point(&mut self, x: f64, y: f64) -> Id {
        self.g.add_point(&mut self.ids, Point::new(x, y)).unwrap()
    }
    fn element(&mut self, shape: Shape) -> Id {
        self.g.add_element(&mut self.ids, "", shape).unwrap()
    }
    fn line(&mut self, a: Id, b: Id) -> Id {
        self.element(Shape::Line { a, b })
    }
    fn rule(&mut self, k: K, refs: &[Ref]) -> Id {
        self.g
            .add_constraint(&mut self.ids, k, refs.to_vec())
            .unwrap()
    }
    fn at(&self, p: Id) -> Point {
        self.g.point(p).unwrap().pos
    }
}

#[test]
fn classes_follow_a_chain_and_stop_at_an_inactive_rule() {
    let mut f = Fixture::default();
    let a = f.point(0., 2.);
    let b = f.point(4., 2.);
    let c = f.point(4., 2.);
    let d = f.point(8., 7.);
    let l = f.line(a, b);
    let h = f.rule(K::Horizontal, &[E(l)]);
    let same = f.rule(K::Coincident, &[P(b), P(c)]);
    let other = f.rule(K::Vertical, &[P(c), P(d)]);
    let rules = active(&f.g);
    assert_eq!(rules, Set::from([h, same]));
    let part = Part::new(&f.g, &rules, &[P(a)]);
    assert!(part.refs.contains(&P(c)));
    assert!(!part.refs.contains(&P(d)));
    f.g.element_mut(l).unwrap().locked = true;
    f.g.point_mut(d).unwrap().link = Some(Id(90));
    let classes = Classes::new(&f.g, &rules).unwrap();
    assert_eq!(classes.root(Y(c)), classes.root(Y(a)));
    assert!(classes.constant(X(c)));
    assert!(Classes::new(&f.g, &Set::from([h, same, other])).is_err());
}

fn at(p: Id, x: f64, y: f64) -> [(Var, f64); 2] {
    [(X(p), x), (Y(p), y)]
}

#[test]
fn exact_change_keeps_the_other_part_and_refuses_a_zero_length() {
    let mut f = Fixture::default();
    let a = f.point(0., 2.);
    let b = f.point(4., 2.);
    let c = f.point(-0., 3.);
    let d = f.point(8., 3.);
    let l = f.line(a, b);
    let m = f.line(c, d);
    f.rule(K::Horizontal, &[E(l)]);
    f.rule(K::Horizontal, &[E(m)]);
    let rules = active(&f.g);
    settle(&mut f.g, &rules, &[], &at(a, 1., 7.), &[]).unwrap();
    assert_eq!(f.at(b), Point::new(4., 7.));
    assert_eq!(f.at(c).x.to_bits(), (-0_f64).to_bits());
    assert_eq!(f.at(d), Point::new(8., 3.));
    let before = f.g.clone();
    assert!(settle(&mut f.g, &rules, &[], &at(a, 4., 7.), &[]).is_err());
    assert_eq!(f.g, before);
}

#[test]
fn exact_radius_and_last_resort_radius_change() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let p = f.point(2., 0.);
    let circle = f.element(Shape::Circle { center, radius: 2. });
    f.rule(K::Coincident, &[P(p), E(circle)]);
    let rules = active(&f.g);
    settle(&mut f.g, &rules, &[], &[(Radius(circle), 3.)], &[P(center)]).unwrap();
    assert_eq!(Radius(circle).value(&f.g), Some(3.));
    assert!((f.at(p).x - 3.).abs() < ACCEPT);
    settle(&mut f.g, &rules, &[], &at(p, 4., 0.), &[P(center)]).unwrap();
    assert!((Radius(circle).value(&f.g).unwrap() - 4.).abs() < ACCEPT);
    let before = f.g.clone();
    assert!(settle(&mut f.g, &rules, &[], &[(Radius(circle), 0.)], &[]).is_err());
    assert_eq!(before, f.g);
}

#[test]
fn keep_the_sweep_unless_the_centre_and_start_must_stay() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let start = f.point(1., 0.);
    let end = f.point(0., 1.);
    let arc = f.element(Shape::Arc { center, start, end });
    let p = f.point(-1., 0.);
    f.rule(K::Coincident, &[P(p), E(arc)]);
    let rules = active(&f.g);
    for fixed in [false, true] {
        let mut g = f.g.clone();
        let held = if fixed {
            vec![P(center), P(start)]
        } else {
            vec![]
        };
        settle(&mut g, &rules, &[], &at(end, -1., 0.), &held).unwrap();
        let crate::Entity::Arc { sweep_deg, .. } = g.resolve(g.element(arc).unwrap()).unwrap()
        else {
            panic!()
        };
        assert!((sweep_deg - if fixed { 180. } else { 90. }).abs() < ACCEPT);
        assert_eq!(active(&g), rules);
    }
}

#[test]
fn perpendicular_chain_keeps_the_first_line_and_a_projected_coordinate() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(4., 1.);
    let c = f.point(4., 3.);
    let d = f.point(8., 3.);
    let l = f.line(a, b);
    let m = f.line(b, c);
    let n = f.line(c, d);
    f.g.element_mut(l).unwrap().locked = true;
    f.g.point_mut(d).unwrap().link = Some(Id(91));
    let rules = Set::from([
        f.rule(K::Perpendicular, &[E(l), E(m)]),
        f.rule(K::Perpendicular, &[E(m), E(n)]),
    ]);
    settle(&mut f.g, &rules, &[E(m)], &[], &[]).unwrap();
    assert_eq!(active(&f.g), rules);
    assert_eq!(f.at(a), Point::new(0., 0.));
    assert_eq!(f.at(b), Point::new(4., 1.));
    assert_eq!(f.at(d), Point::new(8., 3.));
}

impl Fixture {
    fn rectangle(&mut self) -> ([Id; 4], [Id; 4]) {
        let a = self.point(0., 0.);
        let b = self.point(4., 0.);
        let c = self.point(4., 3.);
        let d = self.point(0., 3.);
        (
            [a, b, c, d],
            [
                self.line(a, b),
                self.line(b, c),
                self.line(c, d),
                self.line(d, a),
            ],
        )
    }
}

#[test]
fn rectangle_drag_is_exact() {
    let mut f = Fixture::default();
    let ([a, b, c, d], [l, m, n, o]) = f.rectangle();
    for e in [l, n] {
        f.rule(K::Horizontal, &[E(e)]);
    }
    for e in [m, o] {
        f.rule(K::Vertical, &[E(e)]);
    }
    let rules = active(&f.g);
    let before = f.at(c);
    drag(&mut f.g, &rules, &at(a, -2.3, -4.7), &[]).unwrap();
    assert_eq!(f.at(a), Point::new(-2.3, -4.7));
    assert_eq!(f.at(c).x.to_bits(), before.x.to_bits());
    assert_eq!(f.at(c).y.to_bits(), before.y.to_bits());
    assert_eq!(f.at(b), Point::new(4., -4.7));
    assert_eq!(f.at(d), Point::new(-2.3, 3.));
}

#[test]
fn the_nearest_point_can_be_outside_the_curve() {
    for kind in 0..3 {
        let mut f = Fixture::default();
        let center = f.point(0., 0.);
        let start = f.point(2., 0.);
        let end = f.point(0., 2.);
        let p = f.point(2., 0.);
        let curve = match kind {
            0 => f.line(center, start),
            1 => f.element(Shape::Circle { center, radius: 2. }),
            _ => f.element(Shape::Arc { center, start, end }),
        };
        f.g.element_mut(curve).unwrap().locked = true;
        f.rule(K::Coincident, &[P(p), E(curve)]);
        let rules = active(&f.g);
        drag(&mut f.g, &rules, &at(p, 3., -4.), &[]).unwrap();
        let expected = if kind == 0 {
            Point::new(3., 0.)
        } else {
            Point::new(1.2, -1.6)
        };
        assert!(f.at(p).distance(expected) < ACCEPT, "{kind} {:?}", f.at(p));
        assert_eq!(active(&f.g), rules);
        if kind == 1 {
            let radius = Radius(curve);
            assert_eq!(radius.value(&f.g), Some(2.));
            f.g.element_mut(curve).unwrap().locked = false;
            drag(&mut f.g, &rules, &[(radius, 3.)], &[P(center)]).unwrap();
            assert!((radius.value(&f.g).unwrap() - 3.).abs() < ACCEPT);
            assert_eq!(active(&f.g), rules);
        }
    }
}

#[test]
fn drag_across_a_fixed_circle() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let p = f.point(2., 0.);
    let circle = f.element(Shape::Circle { center, radius: 2. });
    f.rule(K::Coincident, &[P(p), E(circle)]);
    let rules = active(&f.g);
    drag(&mut f.g, &rules, &at(p, -2., 0.), &[P(center)]).unwrap();
    assert!(
        f.at(p).distance(Point::new(-2., 0.)) < ACCEPT,
        "{:?}",
        f.at(p)
    );
    assert_eq!(Radius(circle).value(&f.g), Some(2.));
}

#[test]
fn the_fourth_right_angle_adds_no_rule() {
    let mut f = Fixture::default();
    let (_, [a, b, c, d]) = f.rectangle();
    for pair in [[a, b], [b, c], [c, d]] {
        f.rule(K::Perpendicular, &pair.map(E));
    }
    let seeds = [E(d), E(a)];
    assert_eq!(degrees_of_freedom(&f.g, &active(&f.g), &seeds), Ok(5));
    f.rule(K::Perpendicular, &seeds);
    assert_eq!(degrees_of_freedom(&f.g, &active(&f.g), &seeds), Ok(5));
}

#[test]
fn the_conflict_names_only_the_two_rules_that_collapse_a_line() {
    let mut f = Fixture::default();
    let (_, [a, b, _, _]) = f.rectangle();
    f.g.element_mut(a).unwrap().name = "Line 3".into();
    let h = f.rule(K::Horizontal, &[E(a)]);
    let v = f.rule(K::Vertical, &[E(a)]);
    let other = f.rule(K::Vertical, &[E(b)]);
    let rules = Set::from([h, v, other]);
    let before = f.g.clone();
    assert!(settle(&mut f.g, &rules, &[E(a)], &[], &[]).is_err());
    assert_eq!(
        names(
            &f.g,
            &conflict_ids(&f.g, &rules, &[E(a)], &[], &mut Budget::command())
        ),
        ["Horizontal (Line 3)", "Vertical (Line 3)"]
    );
    assert_eq!(f.g, before);
}

#[test]
#[ignore = "Measure one drag picture in a release build."]
fn drag_picture() {
    use std::time::Instant;
    let (f, points) = stairs();
    let p = points[50];
    let target = at(p, 251., 250.5);
    let mut times = vec![];
    for _ in 0..101 {
        let mut g = f.g.clone();
        let start = Instant::now();
        let rules = active(&g);
        drag(&mut g, &rules, &target, &[]).unwrap();
        times.push(start.elapsed().as_secs_f64() * 1000.);
        assert_eq!(active(&g).len(), 100);
        assert!(g.point(p).unwrap().pos.distance(Point::new(251., 250.5)) < ACCEPT);
    }
    times.remove(0);
    times.sort_by(f64::total_cmp);
    let mean = times.iter().sum::<f64>() / 100.;
    println!(
        "Drag in ms, mean {mean:.3}, median {:.3}, p95 {:.3}, maximum {:.3}",
        times[49], times[94], times[99]
    );
    assert!(mean < 8.);
}

#[test]
fn turn_a_parallel_line_and_keep_the_first_line() {
    let mut f = Fixture::default();
    let ([a, b, _, _], [l, _, m, _]) = f.rectangle();
    let id = f.rule(K::Perpendicular, &[E(l), E(m)]);
    settle(&mut f.g, &Set::from([id]), &[E(l), E(m)], &[], &[E(l)]).unwrap();
    assert_eq!(f.at(a), Point::new(0., 0.));
    assert_eq!(f.at(b), Point::new(4., 0.));
    assert_eq!(active(&f.g), Set::from([id]));
}

#[test]
fn place_a_point_at_the_centre_on_a_held_circle() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let p = f.point(0., 0.);
    let circle = f.element(Shape::Circle { center, radius: 2. });
    let id = f.rule(K::Coincident, &[P(p), E(circle)]);
    settle(&mut f.g, &Set::from([id]), &[P(p)], &[], &[E(circle)]).unwrap();
    assert_eq!(f.at(p).distance(f.at(center)), 2.);
}

#[test]
fn refuse_more_than_400_free_coordinates() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let mut b = a;
    for i in 1..=201 {
        let p = f.point(f64::from(i), 0.);
        f.line(b, p);
        b = p;
    }
    let h = f.rule(K::Horizontal, &[P(a), P(b)]);
    let before = f.g.clone();
    assert_eq!(
        drag(&mut f.g, &Set::from([h]), &at(a, -1., 0.), &[]),
        Err(LIMIT)
    );
    assert_eq!(before, f.g);
}

#[test]
fn a_point_slides_on_a_free_circle_without_a_change_of_the_circle() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let p = f.point(2., 0.);
    let circle = f.element(Shape::Circle { center, radius: 2. });
    f.rule(K::Coincident, &[P(p), E(circle)]);
    let rules = active(&f.g);
    drag(&mut f.g, &rules, &at(p, 0., 0.1), &[]).unwrap();
    assert_eq!(f.at(center), Point::new(0., 0.));
    assert_eq!(Radius(circle).value(&f.g), Some(2.));
    assert!(
        f.at(p).distance(Point::new(0., 2.)) < ACCEPT,
        "{:?}",
        f.at(p)
    );
}

#[test]
fn a_sweep_cannot_pass_through_zero() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let start = f.point(1., 0.);
    let end = f.point(0., 1.);
    let arc = f.element(Shape::Arc { center, start, end });
    let before = f.g.clone();
    assert!(
        settle(
            &mut f.g,
            &Set::new(),
            &[E(arc)],
            &at(end, 0.8, -0.6),
            &[P(center), P(start)]
        )
        .is_err()
    );
    assert_eq!(f.g, before);
}

fn random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    ((*seed >> 11) as f64 / (1u64 << 53) as f64) * 40. - 20.
}

#[test]
fn unchanged_moves_match_a92a220() {
    let mut seed = 33;
    // These expressions are the operations of connect.rs and control.rs
    // at a92a220. Compare the bits on the same platform.
    let centre = |s: Point, e: Point| {
        let k = 0.5 / (90_f64.to_radians() / 2.).tan();
        Point::new(
            (s.x + e.x) / 2. - (e.y - s.y) * k,
            (s.y + e.y) / 2. + (e.x - s.x) * k,
        )
    };
    for i in 0..1000 {
        let mut f = Fixture::default();
        let center = f.point(0., 0.);
        let start = f.point(2., 0.);
        let end = f.point(0., 2.);
        let arc = f.element(Shape::Arc { center, start, end });
        let a = f.point(3., 3.);
        let b = f.point(5., 4.);
        let l = f.line(a, b);
        let to = Point::new(random(&mut seed), random(&mut seed));
        let result = match i % 5 {
            0 => f.g.move_point(start, to),
            1 => f.g.move_point(center, to),
            2 => f.g.drag_control(arc, crate::ControlKey::Point(end), to),
            3 => f.g.drag_control(l, crate::ControlKey::Point(a), to),
            _ => f.g.move_points(&[(a, to), (end, to)]),
        };
        result.unwrap();
        let origin = Point::default();
        let s = Point::new(2., 0.);
        let e = Point::new(0., 2.);
        let line_start = Point::new(3., 3.);
        let len = to.x.hypot(to.y);
        let expected = match i % 5 {
            0 => [centre(to, e), to, e, line_start],
            1 => [
                to,
                Point::new(2. + to.x, to.y),
                Point::new(to.x, 2. + to.y),
                line_start,
            ],
            2 => [
                origin,
                s,
                Point::new(2. * (to.x / len), 2. * (to.y / len)),
                line_start,
            ],
            3 => [origin, s, e, to],
            _ => [centre(s, to), s, to, to],
        };
        let bits = |p: Point| [p.x.to_bits(), p.y.to_bits()];
        assert_eq!(
            [center, start, end, a].map(|p| bits(f.at(p))),
            expected.map(bits)
        );
        assert_eq!(bits(f.at(b)), bits(Point::new(5., 4.)));
    }
}

#[test]
#[ignore = "Measure Join with active constraints in a release build."]
fn join_many_lines() {
    let mut f = Fixture::default();
    let mut lines = vec![];
    for i in 0..5000 {
        let x = f64::from(i) * 10.;
        let a = f.point(x, 0.);
        let b = f.point(x + 9.9996, 0.);
        let l = f.line(a, b);
        f.rule(K::Horizontal, &[E(l)]);
        lines.push(l);
    }
    let start = std::time::Instant::now();
    assert_eq!(f.g.join(&mut f.ids, &lines).unwrap().len(), 4999);
    let elapsed = start.elapsed();
    println!("Join with 5000 active constraints took {elapsed:?}");
    assert!(elapsed.as_secs_f64() < 3.);
    assert_eq!(active(&f.g).len(), 5000);
}

fn stairs() -> (Fixture, Vec<Id>) {
    let mut f = Fixture::default();
    let mut points = vec![f.point(0., 0.)];
    for i in 1..=49 {
        let x = 10. * f64::from(i);
        points.push(f.point(x, x - 10.));
        points.push(f.point(x, x));
    }
    points.push(f.point(0., 490.));
    let lines: Vec<_> = (0..100)
        .map(|i| f.line(points[i], points[(i + 1) % 100]))
        .collect();
    for i in 0..100 {
        f.rule(K::Perpendicular, &[E(lines[i]), E(lines[(i + 1) % 100])]);
    }
    (f, points)
}

#[test]
#[ignore = "Measure a refusal in a release build."]
fn refusal_time() {
    let (f, points) = stairs();
    let rules = active(&f.g);
    let exact = [
        at(points[0], 0., 0.),
        at(points[1], 10., 0.),
        at(points[2], 11., 10.),
    ]
    .concat();
    let start = std::time::Instant::now();
    assert!(settle(&mut f.g.clone(), &rules, &[], &exact, &[]).is_err());
    let names = conflict_ids(&f.g, &rules, &[], &exact, &mut Budget::command());
    let elapsed = start.elapsed();
    println!("Refusal took {elapsed:?}");
    assert!(!names.is_empty());
    assert!(elapsed.as_secs_f64() < 1.);
}

#[test]
fn corners_can_pass_the_opposite_corner() {
    for tilted in [false, true] {
        let mut f = Fixture::default();
        let ([a, _, _, _], edges) = f.rectangle();
        if tilted {
            for p in &mut f.g.points {
                p.pos = Point::new(p.pos.x - p.pos.y, p.pos.x + p.pos.y);
            }
            for i in 0..4 {
                f.rule(K::Perpendicular, &[E(edges[i]), E(edges[(i + 1) % 4])]);
            }
        } else {
            for (i, e) in edges.into_iter().enumerate() {
                f.rule(
                    if i % 2 == 0 {
                        K::Horizontal
                    } else {
                        K::Vertical
                    },
                    &[E(e)],
                );
            }
        }
        let rules = active(&f.g);
        let x = if tilted { 2. } else { 8. };
        drag(&mut f.g, &rules, &at(a, x, 12.), &[]).unwrap();
        assert!(
            f.at(a).distance(Point::new(x, 12.)) < ACCEPT,
            "{:?}",
            f.at(a)
        );
        assert_eq!(active(&f.g), rules);
    }
}

#[test]
fn close_constants_keep_their_bits() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(1., 0.0000005);
    let c = f.point(3., 0.);
    let l = f.line(a, b);
    f.g.element_mut(l).unwrap().locked = true;
    f.g.point_mut(b).unwrap().link = Some(Id(91));
    f.rule(K::Horizontal, &[E(l)]);
    f.rule(K::Horizontal, &[P(b), P(c)]);
    let rules = active(&f.g);
    settle(&mut f.g, &rules, &[], &at(c, 7., 0.0000003), &[]).unwrap();
    assert_eq!(f.at(a), Point::new(0., 0.));
    assert_eq!(f.at(b), Point::new(1., 0.0000005));
    assert_eq!(f.at(c), Point::new(7., 0.0000003));
}

#[test]
fn drag_a_coincident_partner_on_a_circle() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let p = f.point(2., 0.);
    let q = f.point(2., 0.);
    let circle = f.element(Shape::Circle { center, radius: 2. });
    f.rule(K::Coincident, &[P(p), E(circle)]);
    f.rule(K::Coincident, &[P(p), P(q)]);
    let rules = active(&f.g);
    drag(&mut f.g, &rules, &at(q, 0., 4.), &[]).unwrap();
    assert_eq!(f.at(center), Point::default());
    assert!(f.at(q).distance(Point::new(0., 2.)) < ACCEPT);
    drag(&mut f.g, &rules, &at(q, 2., 0.), &[P(q)]).unwrap();
    assert!(f.at(q).distance(Point::new(2., 0.)) < ACCEPT);
}

#[test]
fn full_turn_ends_stay_together() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let start = f.point(2., 0.);
    let end = f.point(2., 0.);
    let arc = f.element(Shape::Arc { center, start, end });
    let q = f.point(3., 0.);
    f.rule(K::Horizontal, &[P(start), P(q)]);
    let rules = active(&f.g);
    settle(&mut f.g, &rules, &[], &at(q, 4., 1.), &[]).unwrap();
    assert_eq!(f.at(start), f.at(end));
    f.g.drag_control(arc, crate::ControlKey::Point(end), Point::new(2., 3.))
        .unwrap();
    assert_eq!(f.at(start), Point::new(2., 3.));
    assert_eq!(f.at(start), f.at(end));
}

#[test]
fn exact_model_changes_obey_the_active_rules() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let p = f.point(2., 0.);
    let q = f.point(2., 4.);
    let l = f.line(p, q);
    let circle = f.element(Shape::Circle { center, radius: 2. });
    f.rule(K::Vertical, &[E(l)]);
    f.rule(K::Coincident, &[P(p), E(circle)]);
    let rules = active(&f.g);
    f.g.move_point(q, Point::new(3., 5.)).unwrap();
    assert_eq!(f.at(q), Point::new(3., 5.));
    assert_eq!(active(&f.g), rules);
    f.g.set_shape(circle, Shape::Circle { center, radius: 5. })
        .unwrap();
    assert_eq!(Radius(circle).value(&f.g), Some(5.));
    assert_eq!(active(&f.g), rules);
}

#[test]
fn one_free_axis_permits_a_drag() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(3., 0.);
    let l = f.line(a, b);
    let locked = f.element(Shape::Point { p: a });
    f.g.element_mut(locked).unwrap().locked = true;
    f.rule(K::Horizontal, &[E(l)]);
    for (p, editable) in [(a, false), (b, true)] {
        let key = crate::ControlKey::Point(p);
        assert_eq!(f.g.index().can_drag(l, key), editable);
        assert_eq!(
            f.g.drag_control(l, key, Point::new(8., 4.)).is_ok(),
            editable
        );
    }
    assert_eq!(f.at(b), Point::new(8., 0.));
}

#[test]
fn a_free_arc_start_changes_the_radius_and_the_sweep() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let start = f.point(2., 0.);
    let end = f.point(0., 2.);
    let arc = f.element(Shape::Arc { center, start, end });
    let p = f.point(0., 0.);
    f.rule(K::Coincident, &[P(center), P(p)]);
    f.g.drag_control(arc, crate::ControlKey::Point(start), Point::new(3., -4.))
        .unwrap();
    assert_eq!(f.at(center), Point::default());
    assert!(f.at(start).distance(Point::new(3., -4.)) < ACCEPT);
    assert!(f.at(end).distance(Point::new(0., 5.)) < ACCEPT);
}

#[test]
fn a_projection_retries_a_rule_when_the_source_returns() {
    let mut f = Fixture::default();
    let p = f.point(0., 0.);
    let a = f.point(0., 0.);
    let b = f.point(2., 0.);
    f.g.point_mut(p).unwrap().link = Some(Id(91));
    let l = f.line(a, b);
    let h = f.rule(K::Horizontal, &[E(l)]);
    let same = f.rule(K::Coincident, &[P(p), P(a)]);
    let fixed = f.element(Shape::Point { p: b });
    f.g.element_mut(fixed).unwrap().locked = true;
    for y in [4., 0.] {
        let before = f.g.projection_state();
        let target = Point::new(1., y);
        f.g.point_mut(p).unwrap().pos = target;
        f.g.follow_projected(&[(p, target)], &before);
        assert_eq!(f.at(p), target);
        assert!(active(&f.g).contains(&h));
        assert_eq!(active(&f.g).contains(&same), y == 0.);
        assert_eq!(f.at(a), if y == 0. { target } else { Point::default() });
    }
}

use crate::{ConstraintCommand as Command, ConstraintState};

#[test]
fn the_nearer_axis_keeps_the_start_and_the_list_is_atomic() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(3., 3.);
    let c = f.point(5., 4.);
    let d = f.point(6., 9.);
    let l = f.line(a, b);
    let m = f.line(c, d);
    let command = Command::HorizontalVertical;
    let ids = f.g.constrain(&mut f.ids, command, &[E(m)]).unwrap();
    assert_eq!(f.at(c), Point::new(5., 4.));
    assert_eq!(f.at(d), Point::new(5., 9.));
    let before = (f.g.clone(), f.ids.clone());
    let error =
        f.g.constrain(&mut f.ids, command, &[E(l), E(m)])
            .unwrap_err();
    assert!(error.to_string().contains("no new rule"));
    assert_eq!((&f.g, &f.ids), (&before.0, &before.1));
    f.g.constrain(&mut f.ids, command, &[E(l)]).unwrap();
    assert_eq!(f.at(a), Point::default());
    assert_eq!(f.at(b), Point::new(3., 0.));
    let points = f.g.points.clone();
    f.g.delete_constraint(&mut f.ids, ids[0]).unwrap();
    assert_eq!(f.g.points, points);
}

#[test]
fn a_contradiction_names_both_horizontal_lines() {
    let mut f = Fixture::default();
    let (_, [a, _, b, _]) = f.rectangle();
    f.g.element_mut(a).unwrap().name = "Base".into();
    f.g.element_mut(b).unwrap().name = "Top".into();
    f.g.constrain(&mut f.ids, Command::HorizontalVertical, &[E(a), E(b)])
        .unwrap();
    let before = f.g.clone();
    let reason =
        f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(a), E(b)])
            .unwrap_err()
            .to_string();
    for part in [
        "Horizontal (Base)",
        "Horizontal (Top)",
        "Perpendicular cannot apply to Base and Top.",
    ] {
        assert!(reason.contains(part), "{reason}");
    }
    assert_eq!(f.g, before);
}

#[test]
fn a_new_rule_holds_the_correct_part_and_can_release_it() {
    let mut f = Fixture::default();
    let ([a, b, c, d], [l, _, m, _]) = f.rectangle();
    f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(l), E(m)])
        .unwrap();
    assert_eq!(f.at(a), Point::default());
    assert_eq!(f.at(b), Point::new(4., 0.));
    assert!((f.at(c).x - f.at(d).x).abs() < ACCEPT);
    let p = f.point(6., 2.);
    f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), E(l)])
        .unwrap();
    assert!(f.at(p).distance(Point::new(6., 0.)) < ACCEPT);
    assert_eq!(f.at(a), Point::default());
    let locked = f.element(Shape::Point { p });
    f.g.element_mut(locked).unwrap().locked = true;
    let q = f.point(9., 3.);
    f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), P(q)])
        .unwrap();
    assert_eq!(f.at(q), f.at(p));
    let fixed = f.rule(K::Fixed, &[P(q)]);
    assert_eq!(
        f.g.constraint_state(f.g.constraint(fixed).unwrap()),
        ConstraintState::Satisfied
    );
    let v = f.rule(K::Vertical, &[E(l)]);
    assert_eq!(
        f.g.constraint_state(f.g.constraint(v).unwrap()),
        ConstraintState::NotSatisfied
    );
}

#[test]
fn refuse_the_fourth_perpendicular_command() {
    let mut f = Fixture::default();
    let (_, edges) = f.rectangle();
    for i in 0..4 {
        let result = f.g.constrain(
            &mut f.ids,
            Command::Perpendicular,
            &[E(edges[i]), E(edges[(i + 1) % 4])],
        );
        assert_eq!(result.is_ok(), i < 3);
    }
    assert_eq!(f.g.constraints.len(), 3);
}

#[test]
fn ten_thousand_commands_and_drags() {
    let n = 10_000;
    let mut seed = 33_u64;
    let mut f = Fixture::default();
    let (corners, edges) = f.rectangle();
    f.g.constrain(&mut f.ids, Command::HorizontalVertical, &edges.map(E))
        .unwrap();
    for i in 0..n {
        let j = i % 4;
        let target = Point::new(random(&mut seed), random(&mut seed));
        let opposite = corners[(j + 2) % 4];
        let fixed = f.at(opposite);
        f.g.drag_control(edges[j], crate::ControlKey::Point(corners[j]), target)
            .unwrap();
        assert_eq!(f.at(corners[j]), target);
        assert_eq!(f.at(opposite), fixed);
        assert_eq!(active(&f.g).len(), 4);
    }
    let mut accepted = 0;
    for i in 0..n {
        let mut f = Fixture::default();
        let mut next = || random(&mut seed);
        let (x, y) = (next(), next());
        let p = f.point(x, y);
        let q = f.point(x, y);
        let r = f.point(x, y);
        f.rule(K::Coincident, &[P(p), P(q)]);
        f.rule(K::Coincident, &[P(q), P(r)]);
        let a = f.point(next(), next());
        let b = f.point(next(), next());
        let line = f.line(a, b);
        let locked = i % 3 == 0;
        f.g.element_mut(line).unwrap().locked = locked;
        let c = f.point(next(), next());
        let other = f.line(r, c);
        let radius = next().abs() + 1.;
        let center = f.point(0., 0.);
        let start = f.point(radius, 0.);
        let end = f.point(0., radius);
        let arc = f.element(Shape::Arc { center, start, end });
        let circle = f.element(Shape::Circle { center, radius });
        let projected = Point::new(next(), next());
        let link =
            f.g.add_projection(
                &mut f.ids,
                Id(900),
                P(Id(901)),
                &[projected],
                None,
                "Projection",
            )
            .unwrap();
        let copy = f.g.projection_points(link)[0];
        let (command, refs) = match i % 8 {
            0 => (Command::HorizontalVertical, vec![E(line)]),
            1 => (Command::HorizontalVertical, vec![P(copy), P(p)]),
            2 => (Command::Coincident, vec![P(p), E(line)]),
            3 => (Command::Coincident, vec![P(p), E(circle)]),
            4 => (Command::Coincident, vec![P(p), E(arc)]),
            5 => (Command::Perpendicular, vec![E(line), E(other)]),
            6 => (Command::Coincident, vec![P(p), P(copy)]),
            _ => (Command::Coincident, vec![P(copy), E(line)]),
        };
        let before = (f.g.clone(), f.ids.clone());
        match f.g.constrain(&mut f.ids, command, &refs) {
            Ok(_) => {
                accepted += 1;
                assert_eq!(active(&f.g).len(), 3);
                assert_eq!(f.at(copy), projected);
                if locked {
                    for id in [a, b] {
                        assert_eq!(f.at(id), before.0.point(id).unwrap().pos);
                    }
                }
                for e in &f.g.elements {
                    f.g.check_geometry(e, false).unwrap();
                    assert!(f.g.end_error(&e.shape) <= ACCEPT);
                }
            }
            Err(_) => assert_eq!((f.g, f.ids), before),
        }
    }
    println!("{n} rectangle drags and {n} sketches, {accepted} accepted");
    assert!(accepted > n / 2);
}

#[test]
fn an_exact_move_can_mix_a_free_arc_and_a_constrained_line() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let start = f.point(2., 0.);
    let end = f.point(0., 2.);
    f.element(Shape::Arc { center, start, end });
    let a = f.point(3., 3.);
    let b = f.point(5., 3.);
    let l = f.line(a, b);
    f.rule(K::Horizontal, &[E(l)]);
    let mut free = f.g.clone();
    free.constraints.clear();
    let to = Point::new(4., 2.);
    free.move_point(start, to).unwrap();
    f.g.move_points(&[(a, Point::new(4., 8.)), (start, to)])
        .unwrap();
    assert_eq!(f.at(b), Point::new(5., 8.));
    for p in [center, start, end] {
        assert_eq!(f.at(p), free.point(p).unwrap().pos);
    }
}

#[test]
fn release_a_curve_that_prevents_all_movement() {
    let mut f = Fixture::default();
    let p = f.point(0., 0.);
    let q = f.point(0., 0.);
    let b = f.point(2., 0.);
    let l = f.line(q, b);
    f.rule(K::Coincident, &[P(p), P(q)]);
    f.rule(K::Coincident, &[P(p), E(l)]);
    let key = crate::ControlKey::Point(q);
    assert!(f.g.index().can_drag(l, key));
    f.g.drag_control(l, key, Point::new(1., 3.)).unwrap();
    assert_eq!(f.at(q), Point::new(1., 3.));
    assert_eq!(f.at(p), f.at(q));
    assert_eq!(active(&f.g).len(), 2);
}

#[test]
fn join_holds_the_kept_point_when_the_other_line_turns() {
    let mut f = Fixture::default();
    let keep = f.point(0., 0.);
    let a = f.point(4., 0.);
    let gone = f.point(1., 1.);
    let b = f.point(1., 5.);
    let l = f.line(keep, a);
    let m = f.line(gone, b);
    let id = f.rule(K::Perpendicular, &[E(l), E(m)]);
    assert_eq!(f.g.join(&mut f.ids, &[l, m]).unwrap(), [(gone, keep)]);
    assert_eq!(f.at(keep), Point::default());
    assert!(active(&f.g).contains(&id));
}

#[test]
fn release_the_second_point_before_a_radius_change() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let fixed = f.element(Shape::Point { p: center });
    f.g.element_mut(fixed).unwrap().locked = true;
    let circle = f.element(Shape::Circle { center, radius: 2. });
    let p = f.point(2., 0.);
    let q = f.point(4., 0.);
    f.rule(K::Coincident, &[P(p), E(circle)]);
    f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), P(q)])
        .unwrap();
    assert_eq!(Radius(circle).value(&f.g), Some(2.));
    assert_eq!(f.at(q), f.at(p));
}

impl Fixture {
    fn lock_point(&mut self, p: Id) {
        let id = self.element(Shape::Point { p });
        self.g.element_mut(id).unwrap().locked = true;
    }
    fn quarter(&mut self) -> [Id; 4] {
        let center = self.point(0., 0.);
        let start = self.point(10., 0.);
        let end = self.point(0., 10.);
        let arc = self.element(Shape::Arc { center, start, end });
        [center, start, end, arc]
    }
    fn pull(&mut self, e: Id, p: Id, to: Point) {
        assert!(self.g.index().can_drag(e, crate::ControlKey::Point(p)));
        self.g
            .drag_control(e, crate::ControlKey::Point(p), to)
            .unwrap();
        assert!(
            self.at(p).distance(to) < ACCEPT,
            "{:?} != {to:?}",
            self.at(p)
        );
    }
}

#[test]
fn review_own_points_and_collapsed_curves_are_refused() {
    for own in [false, true] {
        for arc in [false, true] {
            let mut f = Fixture::default();
            let [center, _, _, a] = f.quarter();
            let curve = if arc {
                a
            } else {
                f.element(Shape::Circle { center, radius: 5. })
            };
            let p = if own {
                center
            } else {
                let p = f.point(0., 0.);
                f.lock_point(p);
                f.lock_point(center);
                p
            };
            let before = f.g.clone();
            let error =
                f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), E(curve)])
                    .unwrap_err();
            if own {
                assert!(error.to_string().contains("own"));
            }
            assert_eq!(before, f.g);
        }
    }
}

#[test]
fn review_local_classes() {
    for case in 0..4 {
        let mut f = Fixture::default();
        if case == 0 {
            let center = f.point(0., 0.);
            let start = f.point(10., 0.);
            let end = f.point(10.0005, 0.);
            let arc = f.element(Shape::Arc { center, start, end });
            f.g.element_mut(arc).unwrap().locked = true;
        } else {
            let a = f.point(0., 0.);
            let b = f.point(0., 0.9e-6);
            let c = f.point(0., 1.8e-6);
            f.lock_point(a);
            f.lock_point(c);
            if case > 1 {
                f.lock_point(b);
            }
            if case == 3 {
                f.g.points.swap(1, 2);
            }
            let kind = if case == 1 {
                K::Horizontal
            } else {
                K::Coincident
            };
            f.rule(kind.clone(), &[P(a), P(b)]);
            f.rule(kind, &[P(b), P(c)]);
            assert!(Classes::new(&f.g, &active(&f.g)).is_err());
        }
        let a = f.point(50., 50.);
        let b = f.point(60., 50.);
        let l = f.line(a, b);
        f.rule(K::Horizontal, &[E(l)]);
        f.pull(l, a, Point::new(45., 45.));
    }
}

#[test]
fn review_long_sweep() {
    let mut f = Fixture::default();
    let [o, _, e, arc] = f.quarter();
    let p = f.point(0., 0.);
    f.rule(K::Coincident, &[P(o), P(p)]);
    let a = 290_f64.to_radians();
    f.pull(arc, e, Point::new(10. * a.cos(), 10. * a.sin()));
}

#[test]
fn review_release_arc_hold() {
    for start in [true, false] {
        let mut f = Fixture::default();
        let [o, s, e, arc] = f.quarter();
        if start {
            let p = f.point(0., 10.);
            f.lock_point(p);
            f.rule(K::Horizontal, &[P(o), P(s)]);
            f.rule(K::Coincident, &[P(e), P(p)]);
            f.pull(arc, s, Point::new(15., 0.));
        } else {
            f.rule(K::Vertical, &[P(o), P(e)]);
            f.pull(arc, e, Point::new(0., 20.));
        }
    }
}

fn tangent() -> (Fixture, Id, Id, Id, Id, Id) {
    let mut f = Fixture::default();
    let c = f.point(0., 0.);
    let p = f.point(5., 0.);
    let pe = f.element(Shape::Point { p });
    let a = f.point(5., -5.);
    let b = f.point(5., 5.);
    let l = f.line(a, b);
    let circle = f.element(Shape::Circle {
        center: c,
        radius: 5.,
    });
    (f, c, p, pe, l, circle)
}

#[test]
fn review_release_both_curves() {
    let (mut f, _, p, pe, l, circle) = tangent();
    for e in [l, circle] {
        f.rule(K::Coincident, &[P(p), E(e)]);
    }
    f.pull(pe, p, Point::default());
}
#[test]
fn review_tangent_adds_a_rule() {
    let (mut f, _, p, _, l, circle) = tangent();
    for e in [l, circle] {
        f.g.element_mut(e).unwrap().locked = true;
    }
    f.rule(K::Coincident, &[P(p), E(l)]);
    f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), E(circle)])
        .unwrap();
}
#[test]
fn review_radius_keeps_center() {
    let (mut f, center, p, _, _, circle) = tangent();
    f.rule(K::Coincident, &[P(p), E(circle)]);
    f.g.set_shape(
        circle,
        Shape::Circle {
            center,
            radius: 10.,
        },
    )
    .unwrap();
    assert_eq!(f.at(center), Point::default());
    assert!((f.at(p).x - 10.).abs() < ACCEPT);
}

fn zigzag(n: usize, circles: usize) -> (Fixture, Vec<Id>) {
    let mut f = Fixture::default();
    let mut a = f.point(0., 0.);
    let mut lines = vec![];
    for i in 0..n {
        if i < circles {
            f.element(Shape::Circle {
                center: a,
                radius: 1.,
            });
        }
        let b = f.point((i / 2 + 1) as f64, i.div_ceil(2) as f64);
        let l = f.line(a, b);
        f.g.element_mut(l).unwrap().name = format!("L{i}");
        if let Some(&prev) = lines.last() {
            f.rule(K::Perpendicular, &[E(prev), E(l)]);
        }
        lines.push(l);
        a = b;
    }
    (f, lines)
}
#[test]
fn review_limit_has_no_names() {
    let (mut f, l) = zigzag(205, 0);
    assert_eq!(
        f.g.constrain(&mut f.ids, Command::HorizontalVertical, &[E(l[0])]),
        Err(LIMIT)
    );
}
#[test]
fn review_rank_accepts_free_radii() {
    let (mut f, l) = zigzag(195, 10);
    f.g.constrain(&mut f.ids, Command::HorizontalVertical, &[E(l[0])])
        .unwrap();
}
#[test]
#[ignore = "Measure a refusal near the limit in a release build."]
fn review_refusal_near_limit() {
    for n in [150, 199] {
        let (mut f, l) = zigzag(n, 0);
        f.rule(K::Horizontal, &[E(l[0])]);
        let now = std::time::Instant::now();
        let why =
            f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(l[0]), E(l[2])])
                .unwrap_err()
                .to_string();
        println!("{n} lines in {:?}: {why}", now.elapsed());
        assert!(now.elapsed().as_secs_f64() < 1.);
        assert!(
            why == "Perpendicular cannot apply to L0 and L2. These constraints prevent it: Perpendicular (L0, L1), Perpendicular (L1, L2)."
        );
    }
}

#[test]
#[ignore = "Compare 10000 reachable arc targets in a release build."]
fn ten_thousand_arc_targets() {
    reachable_arc_targets(10000);
}

#[test]
fn constrained_arc_targets() {
    reachable_arc_targets(100);
}

fn reachable_arc_targets(n: usize) {
    let mut seed = 337;
    for i in 0..n {
        let mut f = Fixture::default();
        let [_, s, e, arc] = f.quarter();
        let p = if i % 2 == 0 { s } else { e };
        let pos = f.at(p);
        let q = f.point(pos.x, pos.y);
        f.rule(K::Coincident, &[P(p), P(q)]);
        let a = (0.1 + (random(&mut seed) + 20.) * 8.995).to_radians();
        let radius = if p == s {
            random(&mut seed).abs() + 1.
        } else {
            10.
        };
        let target = Point::new(radius * a.cos(), radius * a.sin());
        let mut plain = f.g.clone();
        plain.constraints.clear();
        plain
            .drag_control(arc, crate::ControlKey::Point(p), target)
            .unwrap();
        f.pull(arc, p, target);
        assert!(f.at(q).distance(plain.point(p).unwrap().pos) < ACCEPT);
        assert_eq!(active(&f.g).len(), 1);
    }
}

#[test]
fn the_rank_check_does_not_depend_on_a_pause() {
    let (mut f, _, p, _, l, circle) = tangent();
    for e in [l, circle] {
        f.g.element_mut(e).unwrap().locked = true;
    }
    f.rule(K::Coincident, &[P(p), E(l)]);
    let rules = active(&f.g);
    let id = f.rule(K::Coincident, &[P(p), E(circle)]);
    let mut first = Budget::command();
    let mut second = Budget::command();
    assert_eq!(separates(&f.g, &rules, id, &mut first), Ok(true));
    assert_eq!(separates(&f.g, &rules, id, &mut second), Ok(true));
    assert_eq!(first.0, second.0);
    assert_eq!(separates(&f.g, &rules, id, &mut Budget(0)), Err(WORK_LIMIT));
}

#[test]
fn repeated_commands_near_the_limit() {
    let (mut f, lines) = zigzag(199, 0);
    for p in &mut f.g.points {
        let Point { x, y } = p.pos;
        p.pos = Point::new(x - 0.02 * y, y + 0.02 * x);
    }
    let run = |accept| {
        let mut g = f.g.clone();
        let mut ids = f.ids.clone();
        let result = if accept {
            g.constrain(&mut ids, Command::HorizontalVertical, &[E(lines[0])])
        } else {
            g.constrain(
                &mut ids,
                Command::Perpendicular,
                &[E(lines[0]), E(lines[2])],
            )
        };
        let text = result.as_ref().err().map(ToString::to_string);
        assert_eq!(result.is_ok(), accept, "{text:?}");
        if accept {
            assert_ne!(g.points, f.g.points);
            assert_eq!(active(&g).len(), 199);
        } else {
            assert_eq!(g, f.g);
            assert!(text.as_ref().unwrap().contains("L0 and L2"));
        }
        (g, ids, result, text)
    };
    for accept in [false, true] {
        assert_eq!(run(accept), run(accept));
    }
}

#[test]
fn tangency_and_redundancy_at_different_scales() {
    for r in [1., 50., 1000., 100000.] {
        for offset in [0., 10000.] {
            let (mut f, _, p, _, line, circle) = tangent();
            for point in &mut f.g.points {
                point.pos =
                    Point::new(offset + point.pos.x * r / 5., offset + point.pos.y * r / 5.);
            }
            if let Shape::Circle { radius, .. } = &mut f.g.element_mut(circle).unwrap().shape {
                *radius = r;
            }
            for e in [line, circle] {
                f.g.element_mut(e).unwrap().locked = true;
            }
            f.rule(K::Coincident, &[P(p), E(line)]);
            let result =
                f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), E(circle)]);
            assert!(result.is_ok(), "{r} {offset} {result:?}");
            let mut f = Fixture::default();
            let (_, edges) = f.rectangle();
            for point in &mut f.g.points {
                point.pos =
                    Point::new(offset + point.pos.x * r / 4., offset + point.pos.y * r / 4.);
            }
            for pair in edges.windows(2) {
                f.rule(K::Perpendicular, &[E(pair[0]), E(pair[1])]);
            }
            let why =
                f.g.constrain(
                    &mut f.ids,
                    Command::Perpendicular,
                    &[E(edges[3]), E(edges[0])],
                )
                .unwrap_err();
            assert!(
                why.to_string().contains("no new rule"),
                "{r} {offset} {why}"
            );
        }
    }
}

#[test]
#[ignore = "Measure a numerical refusal in a release build."]
fn numerical_refusal_near_the_limit() {
    for count in [49, 99, 149, 199] {
        let (mut f, lines) = zigzag(count, 0);
        let point = f.point(2., 2.);
        f.lock_point(point);
        f.g.element_mut(lines[0]).unwrap().locked = true;
        let before = f.g.clone();
        let now = std::time::Instant::now();
        let why =
            f.g.constrain(&mut f.ids, Command::Coincident, &[P(point), E(lines[0])])
                .unwrap_err();
        let elapsed = now.elapsed();
        println!("Numerical refusal, {count} lines in {elapsed:?}: {why}");
        assert!(why.to_string().contains("Point #"));
        assert!(elapsed.as_secs_f64() < 1.);
        assert_eq!(f.g, before);
        assert!(!why.to_string().contains("Perpendicular"));
    }
}

#[test]
fn perpendicular_turns_about_the_nearest_common_end() {
    for mode in 0..4 {
        for deg in [0_f64, 5., 30., 80., 100., 170.] {
            let mut f = Fixture::default();
            let a = f.point(0., 0.);
            let b = f.point(50., 0.);
            let first = f.line(a, b);
            let pivot = match mode {
                0 => f.point(70., 12.),
                1 | 3 => b,
                _ => f.point(50., 0.),
            };
            if mode == 2 {
                f.rule(K::Coincident, &[P(b), P(pivot)]);
            }
            let at = f.at(pivot);
            let angle = deg.to_radians();
            let tip = f.point(at.x + 40. * angle.cos(), at.y + 40. * angle.sin());
            let second = if mode == 3 {
                f.line(tip, pivot)
            } else {
                f.line(pivot, tip)
            };
            f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(first), E(second)])
                .unwrap();
            assert_eq!(f.at(a), Point::default());
            assert_eq!(f.at(b), Point::new(50., 0.));
            assert_eq!(f.at(pivot), at);
            assert!(
                f.at(tip).distance(Point::new(at.x, at.y + 40.)) < ACCEPT,
                "{mode} {deg} {:?}",
                f.at(tip)
            );
        }
    }
}

#[test]
fn perpendicular_releases_length_if_a_rule_requires_it() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(50., 0.);
    let first = f.line(a, b);
    let p = f.point(80., 10.);
    let second = f.line(b, p);
    let q = f.point(120., 10.);
    f.lock_point(q);
    f.rule(K::Horizontal, &[P(p), P(q)]);
    f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(first), E(second)])
        .unwrap();
    assert!(f.at(p).distance(Point::new(50., 10.)) < ACCEPT);
}

#[test]
fn refusal_separates_the_command_from_its_causes() {
    let mut f = Fixture::default();
    let (_, [a, _, b, _]) = f.rectangle();
    f.g.element_mut(a).unwrap().name = "Line 1".into();
    f.g.element_mut(b).unwrap().name = "Line 3".into();
    f.rule(K::Horizontal, &[E(a)]);
    f.rule(K::Horizontal, &[E(b)]);
    let error =
        f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(a), E(b)])
            .unwrap_err();
    assert_eq!(
        error.to_string(),
        "Perpendicular cannot apply to Line 1 and Line 3. These constraints prevent it: Horizontal (Line 1), Horizontal (Line 3)."
    );
}

#[test]
fn refusal_names_only_necessary_locks_and_rules() {
    for projection in [false, true] {
        let mut f = Fixture::default();
        let a = f.point(0., 0.);
        let b = f.point(50., 0.);
        let first = f.line(a, b);
        f.g.element_mut(first).unwrap().name = "Line 1".into();
        let rule = f.rule(K::Horizontal, &[E(first)]);
        let second = if projection {
            f.g.add_projection(
                &mut f.ids,
                Id(101),
                E(Id(102)),
                &[Point::new(0., 10.), Point::new(20., 10.)],
                Some(&Shape::Line { a, b }),
                "Line 2",
            )
            .unwrap();
            f.g.elements.last().unwrap().id
        } else {
            let c = f.point(0., 10.);
            let d = f.point(20., 10.);
            let line = f.line(c, d);
            let e = f.g.element_mut(line).unwrap();
            e.locked = true;
            e.name = "Line 2".into();
            line
        };
        let other = f.point(0., 15.);
        f.lock_point(other);
        let error =
            f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(first), E(second)])
                .unwrap_err();
        let SketchError::ConstraintRefused {
            constraints,
            locked,
            projected,
            text,
        } = error
        else {
            panic!("{error}")
        };
        assert_eq!(constraints, [rule], "{text}");
        assert_eq!(locked, if projection { vec![] } else { vec![second] });
        assert_eq!(projected, if projection { vec![second] } else { vec![] });
        assert!(text.contains(if projection {
            "projected: Line 2. Projected geometry is locked. The constraint can apply only if this geometry stays in position."
        } else {
            "locked: Line 2."
        }));
        f.g.delete_constraint(&mut f.ids, rule).unwrap();
        f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(first), E(second)])
            .unwrap();
    }
}

#[test]
fn refusal_with_only_locks_has_no_constraint_ids() {
    let mut f = Fixture::default();
    let (_, [a, _, b, _]) = f.rectangle();
    for (id, name) in [(a, "Base"), (b, "Top")] {
        let e = f.g.element_mut(id).unwrap();
        e.locked = true;
        e.name = name.into();
    }
    let before = f.g.clone();
    let error =
        f.g.constrain(&mut f.ids, Command::Perpendicular, &[E(a), E(b)])
            .unwrap_err();
    let SketchError::ConstraintRefused {
        constraints,
        locked,
        projected,
        text,
    } = error
    else {
        panic!("{error}")
    };
    assert!(constraints.is_empty() && projected.is_empty());
    assert_eq!(locked, [a, b]);
    assert_eq!(
        text,
        "Perpendicular cannot apply to Base and Top. These elements are locked: Base, Top."
    );
    assert_eq!(f.g, before);
}

#[test]
fn a_projected_line_explains_why_it_cannot_turn() {
    for rise in [0., 4.] {
        let mut f = Fixture::default();
        f.g.add_projection(
            &mut f.ids,
            Id(101),
            E(Id(102)),
            &[Point::new(0., 0.), Point::new(20., rise)],
            Some(&Shape::Line {
                a: Id(103),
                b: Id(104),
            }),
            "Base",
        )
        .unwrap();
        let line = f.g.elements[0].id;
        let before = f.g.clone();
        let error =
            f.g.constrain(&mut f.ids, Command::HorizontalVertical, &[E(line)])
                .unwrap_err();
        let text = error.to_string();
        assert_eq!(f.g, before);
        assert!(
            text.contains("Base") && text.contains("Projected geometry is locked"),
            "{text}"
        );
        assert_eq!(text.contains("adds no new rule"), rise == 0.);
    }
}

/// A base line from (0, 0) to (10, 0), a point at (4, `y`) and a second line from that point.
fn dimension_fixture(y: f64) -> (Fixture, [Id; 4], [Id; 2]) {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let p = f.point(4., y);
    let q = f.point(10., 2. * y);
    let base = f.line(a, b);
    let other = f.line(p, q);
    (f, [a, b, p, q], [base, other])
}

fn solve_one(f: &mut Fixture, kind: K, refs: &[Ref]) -> Result<Id, SketchError> {
    let id = f.rule(kind, refs);
    let mut rules = active(&f.g);
    rules.insert(id);
    settle(&mut f.g, &rules, refs, &[], &[])?;
    Ok(id)
}

#[test]
fn each_dimension_reaches_its_value_and_keeps_its_side() {
    for y in [3., -3.] {
        let (f, [a, _, p, _], [base, other]) = dimension_fixture(y);
        for (kind, refs) in [
            (K::Distance(8.), vec![P(a), P(p)]),
            (K::Distance(5.), vec![P(p), E(base)]),
            (K::Distance(5.), vec![E(base), P(p)]),
            (K::Angle(75.), vec![E(base), E(other)]),
        ] {
            let mut g = Fixture {
                g: f.g.clone(),
                ids: f.ids.clone(),
            };
            let id = solve_one(&mut g, kind.clone(), &refs).unwrap();
            assert!(satisfied(&g.g, g.g.constraint(id).unwrap()), "{kind:?} {y}");
            assert_eq!(g.at(p).y.signum(), y.signum(), "{kind:?} {y}");
        }
    }
}

#[test]
fn radius_of_a_circle_an_arc_and_a_full_arc() {
    for full in [false, true] {
        let mut f = Fixture::default();
        let center = f.point(1., 2.);
        let start = f.point(4., 2.);
        let end = if full {
            f.point(4., 2.)
        } else {
            f.point(1., 5.)
        };
        let arc = f.element(Shape::Arc { center, start, end });
        let circle = f.element(Shape::Circle { center, radius: 2. });
        let a = solve_one(&mut f, K::Radius(7.), &[E(arc)]).unwrap();
        let c = solve_one(&mut f, K::Radius(5.), &[E(circle)]).unwrap();
        assert_eq!(active(&f.g), Set::from([a, c]));
        assert!((f.at(center).distance(f.at(start)) - 7.).abs() <= ACCEPT);
        assert!(f.g.end_error(&f.g.element(arc).unwrap().shape) <= ACCEPT);
        assert_eq!(full_turn(&f.g, f.g.element(arc).unwrap()), full);
    }
}

#[test]
fn a_dimension_moves_no_locked_or_projected_part() {
    let (mut f, [a, _, p, _], [base, _]) = dimension_fixture(3.);
    f.g.element_mut(base).unwrap().locked = true;
    let before = f.at(a);
    solve_one(&mut f, K::Distance(5.), &[E(base), P(p)]).unwrap();
    assert_eq!(f.at(a), before);
    assert!((f.at(p).y - 5.).abs() <= ACCEPT);

    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(3., 0.);
    for p in [a, b] {
        f.g.point_mut(p).unwrap().link = Some(Id(90));
    }
    let before = f.g.clone();
    assert!(solve_one(&mut f, K::Distance(5.), &[P(a), P(b)]).is_err());
    assert_eq!(f.g.points, before.points);
}

#[test]
fn a_value_outside_the_limits_has_no_effect() {
    let (mut f, [a, _, p, _], [base, other]) = dimension_fixture(3.);
    f.rule(K::Distance(0.), &[P(a), P(p)]);
    f.rule(K::Angle(180.), &[E(base), E(other)]);
    assert!(active(&f.g).is_empty());
    for c in &f.g.constraints {
        assert_eq!(f.g.constraint_state(c), crate::ConstraintState::NoEffect);
    }
}

/// Add the dimension as a command does.
fn dimension(f: &mut Fixture, kind: K, refs: &[Ref]) -> Result<Id, SketchError> {
    let mut rules = active(&f.g);
    let id = f.rule(kind, refs);
    rules.insert(id);
    add_dimension(&mut f.g, &rules, id, &mut Budget::command())?;
    Ok(id)
}

fn close(a: Point, b: Point) -> bool {
    a.distance(b) <= ACCEPT
}

#[test]
fn a_new_value_moves_only_the_second_part() {
    // A length: the start point and the direction stay.
    let mut f = Fixture::default();
    let (a, b) = (f.point(1., 1.), f.point(4., 5.));
    f.line(a, b);
    dimension(&mut f, K::Distance(10.), &[P(a), P(b)]).unwrap();
    assert_eq!(f.at(a), Point::new(1., 1.));
    assert!(close(f.at(b), Point::new(7., 9.)), "{:?}", f.at(b));

    // A point and a line: the second part moves and stays on its side.
    for point_first in [false, true] {
        let (mut f, [a, b, p, q], [base, _]) = dimension_fixture(-3.);
        let refs = if point_first {
            [P(p), E(base)]
        } else {
            [E(base), P(p)]
        };
        dimension(&mut f, K::Distance(5.), &refs).unwrap();
        let (moved, stayed): (Point, Point) = (f.at(if point_first { a } else { p }), f.at(q));
        assert_eq!(stayed, Point::new(10., -6.));
        if point_first {
            assert_eq!(f.at(p), Point::new(4., -3.));
            assert!(close(moved, Point::new(0., 2.)), "{moved:?}");
            assert!(close(f.at(b), Point::new(10., 2.)));
        } else {
            assert_eq!(f.at(a), Point::default());
            assert!(close(moved, Point::new(4., -5.)), "{moved:?}");
        }
    }
}

#[test]
fn a_radius_keeps_the_centre_and_the_sweep() {
    let mut f = Fixture::default();
    let center = f.point(1., 1.);
    let start = f.point(3., 1.);
    let end = f.point(1., 3.);
    let arc = f.element(Shape::Arc { center, start, end });
    dimension(&mut f, K::Radius(5.), &[E(arc)]).unwrap();
    assert_eq!(f.at(center), Point::new(1., 1.));
    assert!(close(f.at(start), Point::new(6., 1.)));
    assert!(close(f.at(end), Point::new(1., 6.)));
}

#[test]
fn an_angle_turns_the_second_line_and_keeps_its_length() {
    for reversed in [false, true] {
        for (from, to) in [(5_f64, 175_f64), (175., 5.), (-40., 30.), (90., 30.)] {
            let mut f = Fixture::default();
            let a = f.point(0., 0.);
            let b = f.point(10., 0.);
            let first = f.line(a, b);
            let (sin, cos) = from.to_radians().sin_cos();
            let tip = f.point(4. * cos, 4. * sin);
            // The common point is the start or the end of the second line.
            let second = if reversed {
                f.line(tip, a)
            } else {
                f.line(a, tip)
            };
            let flip = if reversed { -1. } else { 1. };
            let now = (flip * sin).atan2(flip * cos);
            let id = dimension(&mut f, K::Angle(to), &[E(first), E(second)]).unwrap();
            assert!(satisfied(&f.g, f.g.constraint(id).unwrap()));
            assert_eq!((f.at(a), f.at(b)), (Point::default(), Point::new(10., 0.)));
            let want = to.to_radians() * now.signum();
            let want = Point::new(flip * 4. * want.cos(), flip * 4. * want.sin());
            assert!(
                close(f.at(tip), want),
                "{reversed} {from} {to} {:?}",
                f.at(tip)
            );
        }
    }
    // Without a common point the second line turns about its start point.
    let (mut f, [_, _, p, q], [base, other]) = dimension_fixture(3.);
    let length = f.at(p).distance(f.at(q));
    dimension(&mut f, K::Angle(30.), &[E(base), E(other)]).unwrap();
    assert_eq!(f.at(p), Point::new(4., 3.));
    assert!((f.at(p).distance(f.at(q)) - length).abs() <= ACCEPT);
}

#[test]
fn a_rectangle_side_and_a_parallel_line_move_as_a_whole() {
    let mut f = Fixture::default();
    let ([a, b, c, d], [l, m, n, o]) = f.rectangle();
    for (kind, e) in [
        (K::Horizontal, l),
        (K::Vertical, m),
        (K::Horizontal, n),
        (K::Vertical, o),
    ] {
        f.rule(kind, &[E(e)]);
    }
    dimension(&mut f, K::Distance(8.), &[P(a), P(b)]).unwrap();
    assert_eq!(f.at(a), Point::new(0., 0.));
    assert_eq!(f.at(b), Point::new(8., 0.));
    assert_eq!(f.at(c), Point::new(8., 3.));
    assert_eq!(f.at(d), Point::new(0., 3.));
    // The distance of the two horizontal sides.
    dimension(&mut f, K::Distance(5.), &[E(l), P(c)]).unwrap();
    assert_eq!(f.at(a), Point::new(0., 0.));
    assert_eq!(f.at(c), Point::new(8., 5.));
    assert_eq!(f.at(d), Point::new(0., 5.));

    // Without a constraint, the two ends of the parallel line move.
    let mut f = Fixture::default();
    let (_, [base, _, top, _]) = f.rectangle();
    let [c, d] = line(&f.g, top).unwrap();
    dimension(&mut f, K::Distance(7.), &[E(base), P(c)]).unwrap();
    assert!(close(f.at(c), Point::new(4., 7.)) && close(f.at(d), Point::new(0., 7.)));
}

#[test]
fn a_new_dimension_with_the_present_value_moves_nothing() {
    let (mut f, [a, _, p, _], [base, _]) = dimension_fixture(3.);
    let before = f.g.points.clone();
    let value = measure(&f.g, &K::Distance(1.), &[P(a), P(p)]).unwrap();
    dimension(&mut f, K::Distance(value), &[P(a), P(p)]).unwrap();
    dimension(&mut f, K::Distance(3.), &[E(base), P(p)]).unwrap();
    assert_eq!(f.g.points, before);
}

/// Three connected lines, a circle and an arc at random positions, with random axis rules,
/// locks and a projected point.
fn random_sketch(seed: &mut u64, i: usize) -> (Fixture, Vec<Vec<Ref>>) {
    let mut next = || random(seed);
    let mut f = Fixture::default();
    let mut at = [(0., 0.); 4].map(|_| (next(), next()));
    if i.is_multiple_of(2) {
        at[1].1 = at[0].1;
    }
    if i.is_multiple_of(3) {
        at[2].0 = at[1].0;
    }
    let p = at.map(|(x, y)| f.point(x, y));
    let l = [0, 1, 2].map(|k| f.line(p[k], p[k + 1]));
    if i.is_multiple_of(2) {
        f.rule(K::Horizontal, &[E(l[0])]);
    }
    if i.is_multiple_of(3) {
        f.rule(K::Vertical, &[E(l[1])]);
    }
    let center = f.point(next(), next());
    let radius = next().abs() + 1.;
    let circle = f.element(Shape::Circle { center, radius });
    let c = Point::new(next(), next());
    let r = next().abs() + 1.;
    let (from, sweep) = (next() * 9., (next().abs() * 15. + 10.).to_radians());
    let center = f.point(c.x, c.y);
    let start = f.point(c.x + r * from.cos(), c.y + r * from.sin());
    let end = f.point(
        c.x + r * (from + sweep).cos(),
        c.y + r * (from + sweep).sin(),
    );
    let arc = f.element(Shape::Arc { center, start, end });
    if i.is_multiple_of(5) {
        f.g.element_mut(l[0]).unwrap().locked = true;
    }
    if i.is_multiple_of(7) {
        f.g.point_mut(p[3]).unwrap().link = Some(Id(9000));
    }
    let parts = vec![
        vec![E(l[0])],
        vec![E(l[1])],
        vec![E(l[2])],
        vec![P(p[0]), P(p[2])],
        vec![P(p[3]), E(l[0])],
        vec![E(l[0]), P(p[3])],
        vec![E(l[0]), E(l[1])],
        vec![E(l[1]), E(l[2])],
        vec![E(l[0]), E(l[2])],
        vec![E(circle)],
        vec![E(arc)],
        vec![E(circle), E(l[1])],
        vec![E(circle), E(arc)],
    ];
    (f, parts)
}

/// The side of a distance to a line or of an angle, if it is clear.
fn side_of(g: &Geometry, c: &Constraint) -> Option<bool> {
    let value = match equation(g, c)?.first()?.0 {
        Rule::Offset(v) | Rule::Angle(v) => v,
        _ => return None,
    };
    let clear = match c.kind {
        K::Angle(a) => a > 0.1 && a < 179.9,
        K::Distance(d) => d > 1e-3,
        _ => false,
    };
    clear.then_some(value > 0.)
}

/// The active rules hold, each element is valid, and no side changed.
fn check_result(before: &Geometry, after: &Geometry) {
    for id in active(before) {
        let (old, new) = (
            before.constraint(id).unwrap(),
            after.constraint(id).unwrap(),
        );
        assert!(satisfied(after, new), "{new:?}");
        if old.kind == new.kind
            && let Some(side) = side_of(before, old)
        {
            assert_eq!(side_of(after, new), Some(side), "{new:?}");
        }
    }
    for e in &after.elements {
        after.check_geometry(e, false).unwrap();
        assert!(after.end_error(&e.shape) <= ACCEPT);
    }
}

#[test]
#[ignore = "Run the 10,000 sketches of SC-001 in a release build."]
fn ten_thousand_sketches_with_dimensions_and_drags() {
    random_dimensions(10_000);
}

#[test]
fn random_sketches_with_dimensions_and_drags() {
    random_dimensions(200);
}

/// A parallelogram with a length on each side. `deg` is the angle of sides 1 and 2.
fn parallelogram(w: f64, h: f64, deg: f64) -> (Fixture, [Id; 4], [Id; 4]) {
    let mut f = Fixture::default();
    let (s, c) = deg.to_radians().sin_cos();
    let p = [(0., 0.), (w, 0.), (w + h * c, h * s), (h * c, h * s)].map(|(x, y)| f.point(x, y));
    let l = [0, 1, 2, 3].map(|i| f.line(p[i], p[(i + 1) % 4]));
    for e in l {
        let d = f.g.dimension_of(&[E(e)]).unwrap();
        f.g.add_dimension(&mut f.ids, d.kind, d.refs, None).unwrap();
    }
    (f, p, l)
}

/// The diagonals of a parallelogram have one middle. A fold onto the other solution of the
/// lengths breaks this.
fn assert_parallelogram(f: &Fixture, p: [Id; 4], case: &str) {
    let [a, b, c, d] = p.map(|p| f.at(p));
    let off = (a.x + c.x - b.x - d.x).hypot(a.y + c.y - b.y - d.y);
    assert!(off < 1e-3, "{case}: {:?}", [a, b, c, d]);
}

#[test]
fn a_large_angle_change_does_not_fold_a_rhombus() {
    for (w, h) in [(30., 30.), (30., 29.9), (30., 29.), (30., 27.)] {
        let (mut f, p, l) = parallelogram(w, h, 60.);
        let d = f.g.dimension_of(&[E(l[0]), E(l[1])]).unwrap();
        let id = f.g.add_dimension(&mut f.ids, d.kind, d.refs, None).unwrap();
        for to in [135., 60., 175., 5.] {
            f.g.set_dimension(id, to).unwrap();
            assert_parallelogram(&f, p, &format!("{w} x {h} to {to}"));
        }
    }
    // The same change as a new dimension.
    let (mut f, p, l) = parallelogram(30., 30., 60.);
    let d = f.g.dimension_of(&[E(l[0]), E(l[1])]).unwrap();
    f.g.add_dimension(&mut f.ids, K::Angle(135.), d.refs, None)
        .unwrap();
    assert_parallelogram(&f, p, "new");
    assert!(
        f.at(p[3])
            .distance(Point::new(-30. / 2_f64.sqrt(), 30. / 2_f64.sqrt()))
            < 1e-3
    );
}

/// Random parallelograms with large angle changes (specification 039, review finding I1).
fn random_parallelograms(n: usize) {
    let mut seed = 139_u64;
    for i in 0..n {
        let mut next = || (random(&mut seed) + 20.) / 40.;
        let (w, h) = (10. + next() * 40., 10. + next() * 40.);
        let (from, to) = (10. + next() * 160., 5. + next() * 170.);
        // Each fourth shape is a near-rhombus.
        let h = if i % 4 == 0 {
            w * (0.97 + h / 1000.)
        } else {
            h
        };
        let (mut f, p, l) = parallelogram(w, h, from);
        let d = f.g.dimension_of(&[E(l[0]), E(l[1])]).unwrap();
        if f.g
            .add_dimension(&mut f.ids, K::Angle(to), d.refs, None)
            .is_ok()
        {
            assert_parallelogram(&f, p, &format!("{i}: {w} x {h}, {from} to {to}"));
        }
    }
}

#[test]
fn exactly_straight_links_bend_to_a_possible_distance() {
    for value in [19., 15., 5.] {
        let mut f = Fixture::default();
        let p = [0., 10., 20.].map(|x| f.point(x, 0.));
        for e in [f.line(p[0], p[1]), f.line(p[1], p[2])] {
            let d = f.g.dimension_of(&[E(e)]).unwrap();
            f.g.add_dimension(&mut f.ids, d.kind, d.refs, None).unwrap();
        }
        let refs = vec![P(p[0]), P(p[2])];
        f.g.add_dimension(&mut f.ids, K::Distance(value), refs.clone(), None)
            .unwrap();
        assert!((f.at(p[0]).distance(f.at(p[2])) - value).abs() < ACCEPT);
    }
    // A distance that is longer than the two links stays refused.
    let mut f = Fixture::default();
    let p = [0., 10., 20.].map(|x| f.point(x, 0.));
    for e in [f.line(p[0], p[1]), f.line(p[1], p[2])] {
        let d = f.g.dimension_of(&[E(e)]).unwrap();
        f.g.add_dimension(&mut f.ids, d.kind, d.refs, None).unwrap();
    }
    let before = f.g.clone();
    assert!(
        f.g.add_dimension(&mut f.ids, K::Distance(25.), vec![P(p[0]), P(p[2])], None)
            .is_err()
    );
    assert_eq!(f.g, before);
}

fn random_dimensions(n: usize) {
    random_parallelograms(n);
    let mut seed = 39_u64;
    let (mut added, mut changed, mut refused, mut dragged) = (0, 0, 0, 0);
    for i in 0..n {
        let (mut f, parts) = random_sketch(&mut seed, i);
        let mut pick = |n: usize| ((random(&mut seed) + 20.) / 40. * n as f64) as usize % n;
        // Add dimensions, then change two of them.
        let mut ids = vec![];
        for _ in 0..3 {
            let Some(d) = f.g.dimension_of(&parts[pick(parts.len())]) else {
                continue;
            };
            let now = d.kind.value().unwrap();
            let factor = 0.3 + pick(100) as f64 * 0.03;
            let value = match d.kind {
                _ if pick(5) == 0 => now,
                K::Angle(_) => 1. + pick(178) as f64,
                _ => now * factor,
            };
            let before = (f.g.clone(), f.ids.clone());
            match f
                .g
                .add_dimension(&mut f.ids, d.kind.with_value(value), d.refs, None)
            {
                Ok(id) => {
                    added += 1;
                    if f.g.constraint(id).unwrap().derived {
                        assert_eq!(before.0.points, f.g.points);
                        assert!(!active(&f.g).contains(&id));
                        continue;
                    }
                    ids.push(id);
                    check_result(&before.0, &f.g);
                    assert!(satisfied(&f.g, f.g.constraint(id).unwrap()));
                }
                Err(_) => {
                    refused += 1;
                    assert_eq!((&f.g, &f.ids), (&before.0, &before.1));
                }
            }
        }
        for _ in 0..2 {
            if ids.is_empty() {
                break;
            }
            let id = ids[pick(ids.len())];
            let kind = f.g.constraint(id).unwrap().kind.clone();
            let value = match kind {
                K::Angle(_) => 1. + pick(178) as f64,
                _ => kind.value().unwrap() * (0.3 + pick(100) as f64 * 0.03),
            };
            let before = f.g.clone();
            match f.g.set_dimension(id, value) {
                Ok(()) => {
                    changed += 1;
                    check_result(&before, &f.g);
                    assert!(satisfied(&f.g, f.g.constraint(id).unwrap()));
                }
                Err(_) => {
                    refused += 1;
                    assert_eq!(f.g, before);
                }
            }
        }
        for _ in 0..3 {
            let element = &f.g.elements[pick(f.g.elements.len())];
            let (element, keys) = (element.id, f.g.control_points(element.id));
            let key = keys[pick(keys.len())].key;
            let to = Point::new(pick(400) as f64 / 10. - 20., pick(400) as f64 / 10. - 20.);
            let before = f.g.clone();
            match f.g.drag_control(element, key, to) {
                Ok(()) => {
                    dragged += 1;
                    check_result(&before, &f.g);
                }
                Err(_) => assert_eq!(f.g, before),
            }
        }
    }
    println!("{added} added, {changed} changed, {refused} refused, {dragged} drags");
    assert!(added > n && changed > n / 2 && dragged > n);
}

/// 100 connected lines, alternately with a horizontal or a right angle rule and with a length.
fn dimensioned_chain(perpendicular: bool) -> (Fixture, Vec<Id>, Vec<Id>) {
    let mut f = Fixture::default();
    let mut points = vec![f.point(0., 0.)];
    for i in 1..=100 {
        let x = 10. * f64::from((i + 1) / 2);
        points.push(f.point(x, 10. * f64::from(i / 2)));
    }
    let lines: Vec<_> = (0..100).map(|i| f.line(points[i], points[i + 1])).collect();
    for i in 0..100 {
        if i % 2 == 1 {
            f.rule(K::Distance(10.), &[P(points[i]), P(points[i + 1])]);
        } else if perpendicular {
            f.rule(K::Perpendicular, &[E(lines[i]), E(lines[i + 1])]);
        } else {
            f.rule(K::Horizontal, &[E(lines[i])]);
        }
    }
    assert_eq!(active(&f.g).len(), 100);
    (f, points, lines)
}

#[test]
#[ignore = "Measure a drag with 50 dimensions in a release build."]
fn drag_with_50_dimensions() {
    for perpendicular in [false, true] {
        for at in [0, 50, 100] {
            let (mut f, points, lines) = dimensioned_chain(perpendicular);
            let start = f.at(points[at]);
            let element = lines[at.min(99)];
            let mut times = vec![];
            for step in 1..=60 {
                let by = f64::from(step) * 0.5;
                let to = Point::new(start.x - by, start.y + by);
                let now = std::time::Instant::now();
                f.g.drag_control(element, crate::ControlKey::Point(points[at]), to)
                    .unwrap();
                times.push(now.elapsed());
            }
            assert!(f.at(points[at]).distance(start) > 1.);
            assert_eq!(active(&f.g).len(), 100);
            let total: std::time::Duration = times.iter().sum();
            let worst = times.iter().max().unwrap();
            println!(
                "perpendicular {perpendicular}, point {at}: mean {:?}, worst {worst:?}",
                total / 60
            );
            assert!(total.as_secs_f64() / 60. < 1. / 60.);
        }
    }
}

#[test]
fn a_large_change_keeps_work_for_the_direct_solution() {
    let (mut f, _, l) = parallelogram(30., 20., 60.);
    let d = f.g.dimension_of(&[E(l[0]), E(l[1])]).unwrap();
    let id = f.g.add_dimension(&mut f.ids, d.kind, d.refs, None).unwrap();
    let mut g = f.g.clone();
    for c in g.constraints.iter_mut().filter(|c| c.id == id) {
        c.kind = c.kind.with_value(135.);
    }
    let rules: Set<Id> = g.constraints.iter().map(|c| c.id).collect();
    let mut direct = Budget::command();
    reach(&mut g.clone(), &rules, id, &mut direct, false).unwrap();
    let cost = Budget::command().0 - direct.0;
    // The steps need more work than this. The direct solution does not.
    add_dimension(&mut g, &rules, id, &mut Budget(3 * cost)).unwrap();
}

#[test]
fn pins_hold_each_point_type_and_element_fixed_has_no_effect() {
    let mut f = Fixture::default();
    let center = f.point(0., 0.);
    let start = f.point(2., 0.);
    let end = f.point(0., 2.);
    let line = f.line(start, end);
    f.element(Shape::Arc { center, start, end });
    f.element(Shape::Circle { center, radius: 2. });
    f.element(Shape::Polygon {
        center,
        radius: 2.,
        sides: 5,
        rotation_deg: 0.,
    });
    f.element(Shape::Point { p: center });
    let inert = f.rule(K::Fixed, &[E(line)]);
    assert!(!active(&f.g).contains(&inert));
    for p in [center, start, end] {
        f.rule(K::Fixed, &[P(p)]);
        let old = f.at(p);
        let rules = active(&f.g);
        assert!(drag(&mut f.g, &rules, &at(p, 4., 5.), &[]).is_err());
        assert!(f.g.move_point(p, Point::new(4., 5.)).is_err());
        assert_eq!(f.at(p), old);
    }
}

#[test]
fn pin_precedes_a_chain_when_a_projection_moves() {
    let mut f = Fixture::default();
    let [a, b, c] = std::array::from_fn(|_| f.point(0., 0.));
    f.g.point_mut(a).unwrap().link = Some(Id(90));
    f.rule(K::Coincident, &[P(a), P(b)]);
    f.rule(K::Coincident, &[P(b), P(c)]);
    f.rule(K::Fixed, &[P(c)]);
    let before = f.g.projection_state();
    let target = Point::new(4., 3.);
    assert!(f.g.move_point(b, target).is_err());
    f.g.point_mut(a).unwrap().pos = target;
    follow(&mut f.g, &[(a, target)], &before);
    assert_eq!(f.at(c), Point::new(0., 0.));
    assert_eq!(active(&f.g).len(), 2);
}

#[test]
fn coincident_moves_only_the_free_point_and_names_both_pins() {
    for reverse in [false, true] {
        let mut f = Fixture::default();
        let a = f.point(2., 3.);
        let b = f.point(5., 6.);
        let c = f.point(8., 9.);
        let pins = [f.rule(K::Fixed, &[P(a)]), f.rule(K::Fixed, &[P(c)])];
        let mut refs = [P(a), P(b)];
        if reverse {
            refs.reverse();
        }
        f.g.constrain(&mut f.ids, crate::ConstraintCommand::Coincident, &refs)
            .unwrap();
        assert_eq!(f.at(a), Point::new(2., 3.));
        assert_eq!(f.at(b), f.at(a));
        assert!(f.g.move_point(b, Point::default()).is_err());
        let error =
            f.g.constrain(
                &mut f.ids,
                crate::ConstraintCommand::Coincident,
                &[P(a), P(c)],
            )
            .unwrap_err();
        assert!(
            matches!(error,SketchError::ConstraintRefused{constraints,..} if constraints==pins)
        );
    }
}

#[test]
fn pin_command_ignores_dimensions_but_respects_other_rules() {
    use crate::ConstraintCommand::Pin;
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(6., 0.);
    let c = f.point(3., 4.);
    let d = f.point(3., 4.);
    let e = f.point(9., 0.);
    let locked = f.element(Shape::Point { p: e });
    f.g.element_mut(locked).unwrap().locked = true;
    f.g.constrain(&mut f.ids, Pin, &[P(a), P(b)]).unwrap();
    for p in [a, b] {
        f.rule(K::Distance(5.), &[P(p), P(c)]);
    }
    f.g.constrain(&mut f.ids, Pin, &[P(c)]).unwrap();
    f.rule(K::Coincident, &[P(c), P(d)]);
    let projected = f.point(2., 2.);
    f.g.point_mut(projected).unwrap().link = Some(Id(90));
    for r in [P(a), P(d), P(e), P(projected), E(locked)] {
        let before = f.g.clone();
        assert!(f.g.constrain(&mut f.ids, Pin, &[r]).is_err());
        assert_eq!(f.g, before);
    }
}

#[test]
fn either_pin_anchors_a_new_distance_and_a_changed_distance() {
    for reverse in [false, true] {
        for second in [false, true] {
            let mut f = Fixture::default();
            let (a, b) = (f.point(1., 1.), f.point(4., 5.));
            f.line(a, b);
            let mut refs = vec![P(a), P(b)];
            if reverse {
                refs.reverse();
            }
            f.rule(K::Fixed, &[P(if second { b } else { a })]);
            let id =
                f.g.add_dimension(&mut f.ids, K::Distance(10.), refs, None)
                    .unwrap();
            for scale in [2., 3.] {
                f.g.set_dimension(id, 5. * scale).unwrap();
                if second {
                    assert_eq!(f.at(b), Point::new(4., 5.));
                    assert!(close(f.at(a), Point::new(4. - 3. * scale, 5. - 4. * scale)));
                } else {
                    assert_eq!(f.at(a), Point::new(1., 1.));
                    assert!(close(f.at(b), Point::new(1. + 3. * scale, 1. + 4. * scale)));
                }
            }
        }
    }
}

#[test]
fn pin_combinations_give_the_same_dimension_state_in_both_orders() {
    for mask in 0..16 {
        for reverse in [false, true] {
            let (mut f, points @ [a, b, p, _], [base, other]) = dimension_fixture(3.);
            for (i, id) in points.into_iter().enumerate() {
                if mask & (1 << i) != 0 {
                    f.rule(K::Fixed, &[P(id)]);
                }
            }
            for (kind, mut refs, fixed) in [
                (K::Distance(12.), vec![P(a), P(b)], mask & 3 == 3),
                (K::Distance(4.), vec![P(p), E(base)], mask & 7 == 7),
                (K::Angle(40.), vec![E(base), E(other)], mask == 15),
            ] {
                let mut g = f.g.clone();
                if reverse {
                    refs.reverse();
                }
                let id = g.add_dimension(&mut f.ids, kind, refs, None).unwrap();
                let c = g.constraint(id).unwrap();
                assert_eq!(c.derived, fixed, "{mask} {reverse} {c:?}");
                assert_eq!(satisfied(&g, c), !fixed);
                for (i, id) in points.into_iter().enumerate() {
                    if fixed || mask & (1 << i) != 0 {
                        assert_eq!(g.point(id).unwrap().pos, f.at(id));
                    }
                }
            }
        }
    }
}

#[test]
fn a_circle_centre_can_stay_and_an_arc_radius_can_be_fixed() {
    for mask in 0..8 {
        let mut f = Fixture::default();
        let center = f.point(0., 0.);
        let start = f.point(3., 0.);
        let end = f.point(0., 3.);
        let arc = f.element(Shape::Arc { center, start, end });
        let circle = f.element(Shape::Circle { center, radius: 3. });
        for (i, id) in [center, start, end].into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                f.rule(K::Fixed, &[P(id)]);
            }
        }
        for e in [arc, circle] {
            let mut g = f.g.clone();
            let id = g
                .add_dimension(&mut f.ids, K::Radius(4.), vec![E(e)], None)
                .unwrap();
            assert_eq!(
                g.constraint(id).unwrap().derived,
                e == arc && mask & 1 == 1 && mask & 6 != 0,
                "{mask}"
            );
        }
    }
}

#[test]
fn pins_change_dimensions_in_order_without_a_move() {
    let (mut f, [a, b, _, _], _) = dimension_fixture(3.);
    let first = f.rule(K::Distance(10.), &[P(a), P(b)]);
    let second =
        f.g.add_dimension(&mut f.ids, K::Distance(10.), vec![P(b), P(a)], None)
            .unwrap();
    let inactive = f.rule(K::Distance(11.), &[P(a), P(b)]);
    let pins =
        f.g.constrain(&mut f.ids, crate::ConstraintCommand::Pin, &[P(a), P(b)])
            .unwrap();
    let before = f.g.points.clone();
    assert_eq!(f.g.sort_dimensions().len(), 1);
    assert_eq!(f.g.fixing(second), pins);
    assert!(f.g.constraint(first).unwrap().derived);
    assert!(!f.g.constraint(inactive).unwrap().derived);
    f.g.delete_constraint(&mut f.ids, pins[0]).unwrap();
    assert_eq!(f.g.sort_dimensions().len(), 1);
    assert!(!f.g.constraint(first).unwrap().derived);
    assert_eq!(f.g.fixing(second), [first]);
    f.g.delete_constraint(&mut f.ids, first).unwrap();
    f.g.sort_dimensions();
    assert!(!f.g.constraint(second).unwrap().derived);
    assert_eq!(f.g.points, before);
}

#[test]
fn deletion_of_a_projection_or_element_frees_a_size() {
    for projection in [false, true] {
        let (mut f, [a, b, _, _], _) = dimension_fixture(3.);
        f.rule(K::Fixed, &[P(a)]);
        let (p, key) = if projection {
            let link =
                f.g.add_projection(
                    &mut f.ids,
                    Id(90),
                    P(Id(91)),
                    &[Point::new(10., 0.)],
                    None,
                    "",
                )
                .unwrap();
            (f.g.projection_points(link)[0], link)
        } else {
            let p = f.point(10., 0.);
            let e = f.element(Shape::Point { p });
            f.rule(K::Fixed, &[P(p)]);
            (p, e)
        };
        f.rule(K::Coincident, &[P(b), P(p)]);
        let id =
            f.g.add_dimension(&mut f.ids, K::Distance(10.), vec![P(a), P(b)], None)
                .unwrap();
        assert!(f.g.constraint(id).unwrap().derived);
        if projection {
            assert!(f.g.fixing(id).contains(&key));
            f.g.remove_projection(key).unwrap();
        } else {
            f.g.delete_elements(&mut f.ids, &Set::from([key])).unwrap();
        }
        f.g.sort_dimensions();
        assert!(!f.g.constraint(id).unwrap().derived);
    }
}

#[test]
fn separate_frees_an_angle_and_keeps_the_pin_on_the_common_point() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(3., 0.);
    let c = f.point(0., 4.);
    let l = f.line(a, b);
    let m = f.line(a, c);
    for p in [a, b, c] {
        f.rule(K::Fixed, &[P(p)]);
    }
    let id =
        f.g.add_dimension(&mut f.ids, K::Angle(90.), vec![E(l), E(m)], None)
            .unwrap();
    assert!(f.g.constraint(id).unwrap().derived);
    f.g.separate(&mut f.ids, &[m]).unwrap();
    f.g.sort_dimensions();
    assert!(!f.g.constraint(id).unwrap().derived);
    assert!(f.g.move_point(a, Point::new(1., 1.)).is_err());
}

#[test]
#[ignore = "Run SC-001 of specification 042 in a release build."]
fn sc_001_ten_thousand_sketches_with_pins() {
    let mut seed = 42_u64;
    let mut moved = 0;
    for i in 0..10_000 {
        let (mut f, parts) = random_sketch(&mut seed, i);
        let mut pick = |n: usize| ((random(&mut seed) + 20.) / 40. * n as f64) as usize % n;
        // The separate lock test covers the refusal of a size between locked points.
        for element in &mut f.g.elements {
            element.locked = false;
        }
        let mut pins = Vec::new();
        let start = pick(f.g.points.len());
        for offset in 0..f.g.points.len() {
            let p = &f.g.points[(start + offset) % f.g.points.len()];
            let (id, pos) = (p.id, p.pos);
            if f.g
                .constrain(&mut f.ids, crate::ConstraintCommand::Pin, &[P(id)])
                .is_ok()
            {
                pins.push((id, pos));
                if pins.len() == 1 + i % 3 {
                    break;
                }
            }
        }
        assert!(!pins.is_empty());
        let d = f.g.dimension_of(&parts[pick(11)]).unwrap();
        let before = f.g.clone();
        f.g.add_dimension(&mut f.ids, d.kind, d.refs, None).unwrap();
        check_result(&before, &f.g);
        for _ in 0..3 {
            let e = f.g.elements[pick(f.g.elements.len())].id;
            let controls = f.g.control_points(e);
            let key = controls[pick(controls.len())].key;
            let target = Point::new(pick(400) as f64 / 10. - 20., pick(400) as f64 / 10. - 20.);
            let before = f.g.clone();
            if f.g.drag_control(e, key, target).is_ok() {
                check_result(&before, &f.g);
                moved += usize::from(f.g != before);
            } else {
                assert_eq!(f.g, before);
            }
            for &(p, at) in &pins {
                assert!(f.at(p).distance(at) <= 1e-6, "sketch {i}, point {p:?}");
            }
        }
    }
    assert!(moved > 10_000);
    println!("SC-001: {moved} changes in 30,000 drags");
}

#[test]
#[ignore = "Measure SC-008 of specification 042 in a release build."]
fn sc_008_drag_with_pins_and_derived_dimensions() {
    use std::time::Instant;
    let (mut f, points) = stairs();
    for &p in &points[..10] {
        f.rule(K::Fixed, &[P(p)]);
    }
    for i in 0..10 {
        let (a, b) = (points[i], points[(i + 1) % 10]);
        f.g.add_dimension(&mut f.ids, K::Distance(10.), vec![P(a), P(b)], None)
            .unwrap();
    }
    let start = Instant::now();
    assert!(f.g.sort_dimensions().is_empty());
    println!("SC-008 sort_dimensions: {:?}", start.elapsed());
    assert_eq!(f.g.constraints.iter().filter(|c| c.derived).count(), 10);
    let p = points[50];
    let mut times = vec![];
    for _ in 0..101 {
        let mut g = f.g.clone();
        let start = Instant::now();
        let rules = active(&g);
        drag(&mut g, &rules, &at(p, 251., 250.5), &[]).unwrap();
        times.push(start.elapsed().as_secs_f64() * 1000.);
        assert_eq!(active(&g).len(), 110);
        assert!(g.point(p).unwrap().pos.distance(Point::new(251., 250.5)) < ACCEPT);
    }
    times.remove(0);
    times.sort_by(f64::total_cmp);
    let mean = times.iter().sum::<f64>() / 100.;
    println!(
        "SC-008 drag in ms, mean {mean:.3}, median {:.3}, p95 {:.3}, maximum {:.3}",
        times[49], times[94], times[99]
    );
    assert!(mean < 8.);
}

#[test]
fn the_rank_probe_keeps_a_constraint_with_id_zero() {
    let (mut f, [a, b, _, _], _) = dimension_fixture(3.);
    f.rule(K::Fixed, &[P(a)]);
    f.g.constraints[0].id = Id(0);
    assert!(!f.g.is_fixed(&K::Distance(10.), &[P(a), P(b)]).unwrap());
}

#[test]
fn a_derived_dimension_does_not_prevent_a_join() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(4., 0.);
    let c = f.point(5., 0.);
    let d = f.point(9., 0.);
    let l = f.line(a, b);
    let m = f.line(c, d);
    let id = f.rule(K::Distance(1.), &[P(b), P(c)]);
    f.g.constraints[0].derived = true;
    f.g.join(&mut f.ids, &[l, m]).unwrap();
    assert!(f.g.constraint(id).is_none());
}

#[test]
fn review_constraints_take_priority_over_dimensions() {
    use crate::ConstraintCommand as C;
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let c = f.point(0., 10.);
    let l1 = f.line(a, b);
    let l2 = f.line(a, c);
    f.g.add_dimension(&mut f.ids, K::Angle(90.), vec![E(l1), E(l2)], None)
        .unwrap();
    let perpendicular = f.g.constrain(&mut f.ids, C::Perpendicular, &[E(l1), E(l2)]);

    let mut f2 = Fixture::default();
    let a = f2.point(0., 0.);
    let b = f2.point(10., 0.);
    let c = f2.point(0., 10.);
    let l1 = f2.line(a, b);
    let l2 = f2.line(a, c);
    f2.g.constrain(&mut f2.ids, C::HorizontalVertical, &[E(l1)])
        .unwrap();
    f2.g.add_dimension(&mut f2.ids, K::Angle(90.), vec![E(l1), E(l2)], None)
        .unwrap();
    let vertical = f2.g.constrain(&mut f2.ids, C::HorizontalVertical, &[E(l2)]);

    let mut f3 = Fixture::default();
    let a = f3.point(0., 0.);
    let b = f3.point(10., 0.);
    let p = f3.point(10., 0.);
    let l1 = f3.line(a, b);
    f3.element(Shape::Point { p });
    f3.g.constrain(&mut f3.ids, C::Pin, &[P(a), P(p)]).unwrap();
    f3.g.constrain(&mut f3.ids, C::HorizontalVertical, &[E(l1)])
        .unwrap();
    f3.g.add_dimension(&mut f3.ids, K::Distance(10.), vec![P(a), P(b)], None)
        .unwrap();
    let coincident = f3.g.constrain(&mut f3.ids, C::Coincident, &[P(b), P(p)]);

    assert!(perpendicular.is_ok());
    assert!(vertical.is_ok());
    assert!(coincident.is_ok());
    for g in [&mut f.g, &mut f2.g, &mut f3.g] {
        assert_eq!(g.sort_dimensions().first().map(|x| x.1), Some(true));
    }
}

#[test]
fn review_a_conflict_names_the_acting_angle() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let c = f.point(10., 10.);
    let l = f.line(a, b);
    let m = f.line(a, c);
    let angle =
        f.g.add_dimension(&mut f.ids, K::Angle(45.), vec![E(l), E(m)], None)
            .unwrap();
    let before = f.g.clone();
    let result = f.g.constrain(
        &mut f.ids,
        crate::ConstraintCommand::Perpendicular,
        &[E(l), E(m)],
    );
    assert!(
        matches!(result,Err(crate::SketchError::ConstraintRefused{constraints,..}) if constraints.contains(&angle))
    );
    assert_eq!(f.g, before);
}

#[test]
fn review_pin_ignores_temporary_lock_on_coincident_point() {
    use crate::ConstraintCommand as C;
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(0., 0.);
    f.element(Shape::Point { p: a });
    let eb = f.element(Shape::Point { p: b });
    f.g.constrain(&mut f.ids, C::Coincident, &[P(a), P(b)])
        .unwrap();
    f.g.element_mut(eb).unwrap().locked = true;
    let res = f.g.constrain(&mut f.ids, C::Pin, &[P(a)]);
    assert!(res.is_ok());
}

#[test]
fn review_sort_dimensions_skips_a_zero_length_line() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(0., 0.);
    let c = f.point(5., 5.);
    let l = f.line(a, b);
    f.element(Shape::Point { p: c });
    let id = f.rule(K::Distance(5.), &[P(c), E(l)]);
    f.g.constraints.last_mut().unwrap().derived = true;
    let other = f.line(a, c);
    let angle = f.rule(K::Angle(45.), &[E(l), E(other)]);
    f.g.constraints.last_mut().unwrap().derived = true;
    f.g.sort_dimensions();
    assert_eq!(f.g.constraint(angle).unwrap().kind, K::Angle(45.));
    let kind = &f.g.constraint(id).unwrap().kind;
    assert_eq!(*kind, K::Distance(5.));
}

#[test]
fn review_join_two_pinned_points_keeps_one_pin() {
    use crate::ConstraintCommand as C;
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let c = f.point(10., 0.);
    let d = f.point(20., 0.);
    let l1 = f.line(a, b);
    let l2 = f.line(c, d);
    f.g.constrain(&mut f.ids, C::Pin, &[P(a), P(b), P(c)])
        .unwrap();
    let dist =
        f.g.add_dimension(&mut f.ids, K::Distance(10.), vec![P(a), P(b)], None)
            .unwrap();
    assert!(f.g.constraint(dist).unwrap().derived);
    assert_eq!(f.g.fixing(dist).len(), 2);
    f.g.join(&mut f.ids, &[l1, l2]).unwrap();
    let pins_on_b: Vec<_> =
        f.g.constraints
            .iter()
            .filter(|x| x.kind == K::Fixed && x.refs == [P(b)])
            .collect();
    let fixing_after = f.g.fixing(dist);
    assert_eq!(pins_on_b.len(), 1);
    assert_eq!(fixing_after.len(), 2);
}

#[test]
fn review_join_removes_a_derived_distance_to_the_same_line() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let c = f.point(10., 0.);
    let d = f.point(20., 0.);
    let l = f.line(a, b);
    let m = f.line(c, d);
    let id = f.rule(K::Distance(1.), &[P(c), E(l)]);
    f.g.constraints.last_mut().unwrap().derived = true;
    f.g.join(&mut f.ids, &[l, m]).unwrap();
    assert!(f.g.constraint(id).is_none());
}

impl Fixture {
    fn curve(&mut self, x: f64, y: f64, radius: f64, arc: bool) -> Id {
        let center = self.point(x, y);
        if arc {
            let start = self.point(x + radius, y);
            let end = self.point(x, y + radius);
            self.element(Shape::Arc { center, start, end })
        } else {
            self.element(Shape::Circle { center, radius })
        }
    }
    fn radius(&self, id: Id) -> f64 {
        measure(&self.g, &K::Radius(1.), &[E(id)]).unwrap()
    }
    fn check_drags(&self, pair: [Id; 2]) {
        for e in pair {
            for p in self.g.control_points(e) {
                let mut g = self.g.clone();
                g.drag_control(e, p.key, Point::new(p.pos.x + 0.2, p.pos.y + 0.1))
                    .unwrap();
                assert_ne!(g, self.g);
                assert_eq!(active(&g).len(), g.constraints.len());
            }
        }
    }
}

#[test]
fn equal_curves_keep_the_first_radius_and_both_centres() {
    for arc in [false, true] {
        for other in [false, true] {
            let mut f = Fixture::default();
            let a = f.curve(0., 0., 5., arc);
            let b = f.curve(12., 2., 3., other);
            f.g.constrain(&mut f.ids, Command::Equal, &[E(a), E(b)])
                .unwrap();
            assert_eq!([f.radius(a), f.radius(b)], [5., 5.]);
            assert_eq!(
                f.at(f.g.element(b).unwrap().shape.points()[0]),
                Point::new(12., 2.)
            );
            f.check_drags([a, b]);
        }
    }
}

#[test]
fn equal_circles_share_each_radius_change() {
    for arc in [false, true] {
        for reverse in [false, true] {
            let mut f = Fixture::default();
            let a = f.curve(0., 0., 5., arc);
            let b = f.curve(12., 2., 3., false);
            let pair = if reverse { [b, a] } else { [a, b] };
            f.g.constrain(&mut f.ids, Command::Equal, &pair.map(E))
                .unwrap();
            if arc {
                let start = f.g.element(a).unwrap().shape.ends().unwrap()[0];
                f.g.drag_control(a, crate::ControlKey::Point(start), Point::new(8., 0.))
                    .unwrap();
                assert!((f.radius(b) - 8.).abs() < ACCEPT);
                let mut trial = f.g.clone();
                trial
                    .add_dimension(&mut f.ids, K::Radius(6.), vec![E(a)], None)
                    .unwrap();
                assert!((Radius(b).value(&trial).unwrap() - 6.).abs() < ACCEPT);
            }
            let e = if arc { b } else { pair[0] };
            let center = f.g.element(e).unwrap().shape.points()[0];
            let p = f.at(center);
            f.g.drag_control(
                e,
                crate::ControlKey::Circumference,
                Point::new(p.x + 7., p.y),
            )
            .unwrap();
            assert!((f.radius(a) - 7.).abs() < ACCEPT && (f.radius(b) - 7.).abs() < ACCEPT);
            f.g.set_shape(e, Shape::Circle { center, radius: 9. })
                .unwrap();
            assert!((f.radius(a) - 9.).abs() < ACCEPT && (f.radius(b) - 9.).abs() < ACCEPT);
            let id =
                f.g.add_dimension(&mut f.ids, K::Radius(11.), vec![E(e)], None)
                    .unwrap();
            f.g.set_dimension(id, 12.).unwrap();
            assert!((f.radius(a) - 12.).abs() < ACCEPT && (f.radius(b) - 12.).abs() < ACCEPT);
        }
    }
}

#[test]
fn equal_keeps_the_common_end_and_the_line_direction() {
    for reverse in [false, true] {
        let mut f = Fixture::default();
        let a = f.point(0., 0.);
        let b = f.point(20., 0.);
        let c = f.point(41., 28.);
        let first = f.line(a, b);
        let second = if reverse { f.line(c, b) } else { f.line(b, c) };
        f.g.constrain(&mut f.ids, Command::Equal, &[E(first), E(second)])
            .unwrap();
        assert_eq!(f.at(b), Point::new(20., 0.));
        assert_eq!(f.at(c), Point::new(32., 16.));
        f.check_drags([first, second]);
    }
}

#[test]
fn equal_batch_uses_the_first_element_and_preserves_ids_on_failure() {
    for curves in [false, true] {
        let mut f = Fixture::default();
        let mut refs = vec![];
        for i in 1..=5 {
            let x = f64::from(i);
            let e = if curves {
                f.curve(x, 0., x, i % 2 == 0)
            } else {
                let a = f.point(x, 0.);
                let b = f.point(x, x);
                f.line(a, b)
            };
            refs.push(E(e));
        }
        let before = (f.g.clone(), f.ids.next);
        let mut bad = refs.clone();
        bad.push(refs[1]);
        assert!(f.g.constrain(&mut f.ids, Command::Equal, &bad).is_err());
        assert_eq!((&f.g, f.ids.next), (&before.0, before.1));
        let ids = f.g.constrain(&mut f.ids, Command::Equal, &refs).unwrap();
        assert_eq!(ids.len(), 4);
        for (id, r) in ids.into_iter().zip(&refs[1..]) {
            assert_eq!(f.g.constraint(id).unwrap().refs, [refs[0], *r]);
        }
        assert_eq!(active(&f.g).len(), 4);
    }
}

#[test]
fn tangent_translates_the_second_element_and_keeps_each_radius() {
    for arc in [false, true] {
        for reverse in [false, true] {
            for y in [-7., 0., 7.] {
                let mut f = Fixture::default();
                let a = f.point(0., 0.);
                let b = f.point(4., 0.);
                let l = f.line(a, b);
                let e = f.curve(10., y, 3., arc);
                let pair = if reverse { [e, l] } else { [l, e] };
                let center = f.g.element(e).unwrap().shape.points()[0];
                f.g.constrain(&mut f.ids, Command::Tangent, &pair.map(E))
                    .unwrap();
                let d = if y < 0. { -3. } else { 3. };
                assert_eq!(f.at(center).y, if reverse { y } else { d });
                assert_eq!(f.at(a).y, if reverse { y - d } else { 0. });
                assert_eq!(f.at(a).y, f.at(b).y);
                assert_eq!(f.radius(e), 3.);
                f.check_drags(pair);
            }
            for d in [0., 1., 10.] {
                let mut f = Fixture::default();
                let a = f.curve(0., 0., 5., arc);
                let b = f.curve(d, 0., 2., reverse);
                let p = f.g.element(a).unwrap().shape.points()[0];
                let q = f.g.element(b).unwrap().shape.points()[0];
                f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(b)])
                    .unwrap();
                assert_eq!(f.at(p), Point::new(0., 0.));
                assert_eq!(f.at(q), Point::new(if d < 5. { 3. } else { 7. }, 0.));
                assert_eq!([f.radius(a), f.radius(b)], [5., 2.]);
                f.check_drags([a, b]);
            }
        }
    }
}

#[test]
fn tangent_refuses_identical_circles_and_an_exact_change_of_contact() {
    let mut f = Fixture::default();
    let a = f.curve(0., 0., 3., false);
    let b = f.curve(0., 0., 3., false);
    let before = f.g.clone();
    assert!(
        f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(b)])
            .is_err()
    );
    assert_eq!(before, f.g);
    let c = f.curve(4., 0., 1., false);
    let q = f.g.element(c).unwrap().shape.points()[0];
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(c)])
        .unwrap();
    let rules = active(&f.g);
    let part = Part::new(&f.g, &rules, &[E(c)]);
    let sys = System::new(
        &f.g,
        &part,
        &at(q, 2., 0.),
        &[E(a)],
        Freedom::FixedSweep,
        &[],
    )
    .unwrap();
    assert!(sys.result(&f.g, &part, &sys.initial).is_err());
}

#[test]
fn tangent_at_a_joint_uses_only_active_connections() {
    for links in 0..=2 {
        for reverse in [false, true] {
            let mut f = Fixture::default();
            let a = f.point(-10., 0.);
            let p = f.point(0., 0.);
            let l = f.line(a, p);
            let mut q = p;
            for _ in 0..links {
                let next = f.point(0., 0.);
                f.rule(K::Coincident, &[P(q), P(next)]);
                q = next;
            }
            let center = f.point(3., 4.);
            let end = f.point(7., 1.);
            let arc = f.element(Shape::Arc {
                center,
                start: q,
                end,
            });
            assert_eq!(common_end(&f.g.index(), l, arc), Some([p, q]));
            let pair = if reverse { [arc, l] } else { [l, arc] };
            f.g.constrain(&mut f.ids, Command::Tangent, &pair.map(E))
                .unwrap();
            assert_eq!(f.at(p), Point::new(0., 0.));
            assert_eq!(f.at(q), f.at(p));
            if reverse {
                assert_eq!(f.at(a), Point::new(-8., 6.));
            } else {
                assert!(f.at(center).distance(Point::new(0., 5.)) < 1e-12);
            }
            assert_eq!(active(&f.g).len(), links + 1);
            if links == 2 {
                let mid = match f.g.constraints[0].refs[1] {
                    P(id) => id,
                    _ => unreachable!(),
                };
                f.g.point_mut(mid).unwrap().pos.x = 1.;
                assert!(common_end(&f.g, l, arc).is_none());
            }
        }
    }
}

#[test]
fn join_and_separate_change_the_tangent_equation() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let p = f.point(5., 0.);
    let l = f.line(a, p);
    let center = f.point(10., 5.);
    let start = f.point(10., 0.);
    let end = f.point(15., 5.);
    let arc = f.element(Shape::Arc { center, start, end });
    let id =
        f.g.constrain(&mut f.ids, Command::Tangent, &[E(l), E(arc)])
            .unwrap()[0];
    let rule = |g: &Geometry| equation(g, g.constraint(id).unwrap()).unwrap()[0].0;
    assert!(matches!(rule(&f.g), Rule::TangentLine(..)));
    f.g.join(&mut f.ids, &[l, arc]).unwrap();
    assert!(matches!(rule(&f.g), Rule::Perpendicular));
    f.g.separate(&mut f.ids, &[arc]).unwrap();
    assert!(matches!(rule(&f.g), Rule::TangentLine(..)));
    assert!(active(&f.g).contains(&id));
}

#[test]
fn tangent_arcs_turn_about_the_joint_and_keep_the_contact_type() {
    for side in [-1., 1.] {
        let mut f = Fixture::default();
        let a = f.curve(-10., 0., 10., true);
        let p = f.g.element(a).unwrap().shape.ends().unwrap()[0];
        let center = f.point(side * 4., 3.);
        let end = f.point(side * 4. + 3., 3. - side * 4.);
        let b = f.element(Shape::Arc {
            center,
            start: p,
            end,
        });
        let refs = [E(a), E(b)];
        let mode = contact(&f.g, &refs);
        f.g.constrain(&mut f.ids, Command::Tangent, &refs).unwrap();
        assert!(f.at(center).distance(Point::new(side * 5., 0.)) < 1e-12);
        assert_eq!(contact(&f.g, &refs), mode);
        let part = Part::new(&f.g, &active(&f.g), &refs);
        let exact = [at(center, -side * 5., 0.), at(end, -side * 5., side * 5.)].concat();
        let sys = System::new(&f.g, &part, &exact, &[E(a)], Freedom::FreeSweep, &[]).unwrap();
        assert!(sys.result(&f.g, &part, &sys.initial).is_err());
    }
}

#[test]
fn unequal_dimensions_refuse_equal_and_name_both_causes() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(20., 0.);
    let c = f.point(0., 5.);
    let d = f.point(35., 5.);
    let l = f.line(a, b);
    let m = f.line(c, d);
    let first = f.rule(K::Distance(20.), &[P(a), P(b)]);
    let second = f.rule(K::Distance(35.), &[P(c), P(d)]);
    let before = (f.g.clone(), f.ids.next);
    let err =
        f.g.constrain(&mut f.ids, Command::Equal, &[E(l), E(m)])
            .unwrap_err();
    assert!(
        matches!(&err,SketchError::ConstraintRefused{constraints,..} if constraints==&[first,second]),
        "{err:?}"
    );
    assert_eq!((f.g.clone(), f.ids.next), before);
    f.g.set_dimension(second, 20.).unwrap();
    let id =
        f.g.constrain(&mut f.ids, Command::Equal, &[E(l), E(m)])
            .unwrap()[0];
    f.g.sort_dimensions();
    assert!(f.g.constraint(second).unwrap().derived);
    f.g.set_dimension(first, 24.).unwrap();
    assert!((f.at(c).distance(f.at(d)) - 24.).abs() < ACCEPT);
    f.g.delete_constraint(&mut f.ids, id).unwrap();
    f.g.sort_dimensions();
    assert!(!f.g.constraint(second).unwrap().derived);
}

#[test]
fn tangent_makes_the_offset_derived_until_deletion() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let l = f.line(a, b);
    let e = f.curve(5., 3., 3., false);
    let p = f.g.element(e).unwrap().shape.points()[0];
    f.rule(K::Radius(3.), &[E(e)]);
    let offset = f.rule(K::Distance(3.), &[E(l), P(p)]);
    let id =
        f.g.constrain(&mut f.ids, Command::Tangent, &[E(l), E(e)])
            .unwrap()[0];
    f.g.sort_dimensions();
    assert!(f.g.constraint(offset).unwrap().derived);
    f.g.delete_constraint(&mut f.ids, id).unwrap();
    f.g.sort_dimensions();
    assert!(!f.g.constraint(offset).unwrap().derived);
}

#[test]
fn locked_and_projected_curves_stay_and_duplicate_rules_fail() {
    for command in [Command::Equal, Command::Tangent] {
        for projected in [false, true] {
            let mut f = Fixture::default();
            let a = f.curve(0., 0., 5., false);
            let b = f.curve(10., 0., 2., false);
            let p = f.g.element(b).unwrap().shape.points()[0];
            if projected {
                f.g.element_mut(b).unwrap().link = Some(Id(90));
                f.g.point_mut(p).unwrap().link = Some(Id(90));
            } else {
                f.g.element_mut(b).unwrap().locked = true;
            }
            let mut blocked = f.g.clone();
            blocked.element_mut(a).unwrap().locked = true;
            let err = blocked
                .constrain(&mut f.ids, command, &[E(a), E(b)])
                .unwrap_err();
            assert!(
                matches!(&err,SketchError::ConstraintRefused{locked,projected:links,..} if locked.contains(&a) && if projected {links==&[b]} else {locked.contains(&b)}),
                "{err:?}"
            );
            f.g.constrain(&mut f.ids, command, &[E(a), E(b)]).unwrap();
            assert_eq!(f.at(p), Point::new(10., 0.));
            assert_eq!(f.radius(b), 2.);
            if command == Command::Tangent {
                assert_eq!(f.radius(a), 5.);
                assert_eq!(
                    f.at(f.g.element(a).unwrap().shape.points()[0]),
                    Point::new(3., 0.)
                );
            } else {
                assert_eq!(f.radius(a), 2.);
            }
            let before = f.g.clone();
            let err =
                f.g.constrain(&mut f.ids, command, &[E(b), E(a)])
                    .unwrap_err();
            assert!(
                matches!(&err,SketchError::ConstraintRefused{text,..} if text.contains("adds no new rule")),
                "{err:?}"
            );
            assert_eq!(f.g, before);
        }
    }
}

#[test]
fn tangent_changes_a_radius_only_if_both_centres_must_stay() {
    let mut f = Fixture::default();
    let a = f.curve(0., 0., 5., false);
    let b = f.curve(10., 0., 2., false);
    for id in [a, b] {
        let p = f.g.element(id).unwrap().shape.points()[0];
        f.rule(K::Fixed, &[P(p)]);
    }
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(b)])
        .unwrap();
    assert_eq!(f.radius(a), 5.);
    assert!((f.radius(b) - 5.).abs() < ACCEPT);
}

#[test]
#[ignore = "Run SC-001 of specification 045 in a release build."]
fn equal_tangent_random_commands() {
    let mut seed = 45;
    let mut accepted = 0;
    for i in 0..10_000 {
        let mut f = Fixture::default();
        let mut make = |kind| {
            let (x, y) = (random(&mut seed), random(&mut seed));
            let size = random(&mut seed).abs() + 1.;
            if kind == 0 {
                let p = f.point(x, y);
                let q = f.point(x + size, y + random(&mut seed));
                f.line(p, q)
            } else {
                f.curve(x, y, size, kind == 2)
            }
        };
        let (u, v) = (i % 3, i / 3 % 3);
        let a = make(u);
        let b = if matches!(u, 0 | 2) && v == 2 && i % 4 == 1 {
            let start = f.g.element(a).unwrap().shape.ends().unwrap()[1];
            let p = f.at(start);
            let (x, y) = (random(&mut seed), random(&mut seed));
            let center = f.point(p.x + x, p.y + y);
            let end = f.point(p.x + x + y, p.y + y - x);
            f.element(Shape::Arc { center, start, end })
        } else {
            make(v)
        };
        let cmd = if u == 0 && v == 0 || u != 0 && v != 0 && i % 2 == 0 {
            Command::Equal
        } else {
            Command::Tangent
        };
        if i % 11 == 0 {
            for id in [a, b] {
                f.g.element_mut(id).unwrap().locked = true;
            }
        }
        let before = (f.g.clone(), f.ids.next);
        let refs = [E(a), E(b)];
        let mode = contact(&f.g, &refs);
        if f.g.constrain(&mut f.ids, cmd, &refs).is_err() {
            assert_eq!((f.g, f.ids.next), before);
            continue;
        }
        accepted += 1;
        assert_eq!(active(&f.g).len(), 1);
        let length = |id| {
            if let Some([p, q]) = line(&f.g, id) {
                f.at(p).distance(f.at(q))
            } else {
                f.radius(id)
            }
        };
        let error = if cmd == Command::Equal {
            length(a) - length(b)
        } else {
            assert_eq!(contact(&f.g, &refs), mode);
            if let Some([p, q]) = common_end(&f.g, a, b) {
                let direction = |id, end| {
                    let [s, t] = line(&f.g, id)
                        .unwrap_or_else(|| [curve(&f.g, id).unwrap().center, end])
                        .map(|id| f.at(id));
                    ((t.x - s.x) / s.distance(t), (t.y - s.y) / s.distance(t))
                };
                let (x, y) = direction(a, p);
                let (dx, dy) = direction(b, q);
                let error = if u == 0 {
                    x * dx + y * dy
                } else {
                    x * dy - y * dx
                };
                assert!(error.abs() <= ACCEPT);
            }
            if u == 0 || v == 0 {
                let (l, e) = if u == 0 { (a, b) } else { (b, a) };
                let [p, q] = line(&f.g, l).unwrap().map(|id| f.at(id));
                let c = f.at(curve(&f.g, e).unwrap().center);
                ((q.x - p.x) * (c.y - p.y) - (q.y - p.y) * (c.x - p.x)).abs() / p.distance(q)
                    - length(e)
            } else {
                let [p, q] = [a, b].map(|id| f.at(curve(&f.g, id).unwrap().center));
                p.distance(q)
                    - if mode == Some(Contact::Outside) {
                        length(a) + length(b)
                    } else {
                        (length(a) - length(b)).abs()
                    }
            }
        };
        assert!(error.abs() <= ACCEPT, "{i} {error}");
    }
    assert_eq!(accepted, 9090);
}

#[test]
#[ignore = "Run SC-002 of specification 045 in a release build."]
fn tangent_random_drags() {
    let mut seed = 4502;
    for i in 0..10_000 {
        let mut f = Fixture::default();
        let a = f.curve(0., 0., 5., i % 2 == 0);
        let b = match i % 4 {
            0 | 1 => {
                let y = if i % 4 == 0 { -5. } else { 5. };
                let p = f.point(-10., y);
                let q = f.point(10., y);
                f.line(p, q)
            }
            _ => f.curve(if i % 4 == 2 { 3. } else { 7. }, 0., 2., i % 3 == 0),
        };
        let refs = [E(a), E(b)];
        f.rule(K::Tangent, &refs);
        let mode = contact(&f.g, &refs);
        let e = if i % 8 < 4 { a } else { b };
        let controls = f.g.control_points(e);
        let key = controls[(i / 8) % controls.len()].key;
        let target = Point::new(random(&mut seed), random(&mut seed));
        let before = controls.iter().find(|c| c.key == key).unwrap().pos;
        f.g.drag_control(e, key, target).unwrap();
        let after =
            f.g.control_points(e)
                .into_iter()
                .find(|c| c.key == key)
                .unwrap()
                .pos;
        assert!(before.distance(after) > ACCEPT, "{i} {key:?} {target:?}");
        assert_eq!(active(&f.g).len(), 1);
        assert_eq!(contact(&f.g, &refs), mode);
    }
}

#[test]
#[ignore = "Run SC-003 of specification 045 in a release build."]
fn tangent_slot_drags() {
    let mut f = Fixture::default();
    let a = f.point(0., 5.);
    let b = f.point(30., 5.);
    let c = f.point(30., -5.);
    let d = f.point(0., -5.);
    let p = f.point(0., 0.);
    let q = f.point(30., 0.);
    let top = f.line(a, b);
    let bottom = f.line(c, d);
    let left = f.element(Shape::Arc {
        center: p,
        start: a,
        end: d,
    });
    let right = f.element(Shape::Arc {
        center: q,
        start: c,
        end: b,
    });
    for l in [top, bottom] {
        for e in [left, right] {
            f.g.constrain(&mut f.ids, Command::Tangent, &[E(l), E(e)])
                .unwrap();
        }
    }
    f.g.constrain(&mut f.ids, Command::Equal, &[E(left), E(right)])
        .unwrap();
    {
        let mut slot = Fixture {
            g: f.g.clone(),
            ids: f.ids.clone(),
        };
        let circle = slot.curve(50., 0., 5., false);
        slot.g
            .constrain(&mut slot.ids, Command::Equal, &[E(left), E(circle)])
            .unwrap();
        slot.g
            .drag_control(top, crate::ControlKey::Point(a), Point::new(0., 8.))
            .unwrap();
        assert!(slot.radius(circle) > 5. + ACCEPT);
        assert_eq!(active(&slot.g).len(), 6);
    }
    let mut seed = 4503;
    let controls = [
        (top, a),
        (top, b),
        (bottom, c),
        (bottom, d),
        (left, p),
        (right, q),
    ];
    for i in 0..1000 {
        let (e, id) = controls[i % controls.len()];
        let at = f.at(id);
        let target = Point::new(
            at.x + random(&mut seed) * 0.1,
            at.y + random(&mut seed) * 0.1,
        );
        f.g.drag_control(e, crate::ControlKey::Point(id), target)
            .unwrap();
        assert!(f.at(id).distance(target) < ACCEPT);
        assert_eq!(active(&f.g).len(), 5);
        assert!((f.radius(left) - f.radius(right)).abs() <= ACCEPT);
        for (center, s, t) in [(p, a, d), (q, b, c)] {
            let (u, v, w) = (f.at(center), f.at(s), f.at(t));
            assert!(u.distance(Point::new((v.x + w.x) * 0.5, (v.y + w.y) * 0.5)) < ACCEPT);
            for (i, j) in [(a, b), (c, d)] {
                let (x, y) = (f.at(i), f.at(j));
                let dot = (y.x - x.x) * (v.x - u.x) + (y.y - x.y) * (v.y - u.y);
                assert!(dot.abs() / (x.distance(y) * u.distance(v)) <= ACCEPT);
            }
        }
    }
}

#[test]
#[ignore = "Measure SC-004 of specification 045 in a release build."]
fn tangent_polygon_drag_time() {
    let mut f = Fixture::default();
    let circle = f.curve(0., 0., 50., false);
    let center = curve(&f.g, circle).unwrap().center;
    let step = TAU / 64.;
    let r = 50. / (step / 2.).cos();
    let corners: Vec<_> = (0..64)
        .map(|i| {
            let (sin, cos) = (f64::from(i) * step).sin_cos();
            f.point(r * cos, r * sin)
        })
        .collect();
    let mut lines = vec![];
    for i in 0..64 {
        let e = f.line(corners[i], corners[(i + 1) % 64]);
        f.rule(K::Tangent, &[E(e), E(circle)]);
        if i > 0 {
            f.rule(K::Equal, &[E(lines[0]), E(e)]);
        }
        lines.push(e);
    }
    assert_eq!(active(&f.g).len(), 127);
    use crate::ControlKey::{Circumference, Point as Vertex};
    for (name, e, key, target) in [
        (
            "corner",
            lines[0],
            Vertex(corners[0]),
            Point::new(r + 1., 0.5),
        ),
        ("centre", circle, Vertex(center), Point::new(1., 0.5)),
        ("circumference", circle, Circumference, Point::new(52., 0.)),
    ] {
        let mut times = vec![];
        for _ in 0..102 {
            let mut g = f.g.clone();
            let start = std::time::Instant::now();
            g.drag_control(e, key, target).unwrap();
            times.push(start.elapsed().as_secs_f64() * 1000.);
            let control = g
                .control_points(e)
                .into_iter()
                .find(|c| c.key == key)
                .unwrap();
            assert!(control.pos.distance(target) <= ACCEPT);
            assert_eq!(active(&g).len(), 127);
        }
        times.remove(0);
        times.sort_by(f64::total_cmp);
        println!(
            "SC-004 {name} in ms, median {:.3}, maximum {:.3}",
            times[50], times[100]
        );
    }
}

#[test]
fn tangent_uses_outside_contact_for_equal_radii_except_at_one_centre() {
    for arc in [false, true] {
        for delta in [0., 0.9 * ACCEPT] {
            for x in [0., 0.1 * ACCEPT, 5.] {
                let mut f = Fixture::default();
                let a = f.curve(0., 0., 10., false);
                let b = f.curve(x, 0., 10. + delta, arc);
                let refs = [E(a), E(b)];
                let before = (f.g.clone(), f.ids.next);
                let result = f.g.constrain(&mut f.ids, Command::Tangent, &refs);
                if x == 0. {
                    assert!(
                        result
                            .unwrap_err()
                            .to_string()
                            .contains("same centre and equal radii")
                    );
                    assert_eq!((f.g, f.ids.next), before);
                } else {
                    result.unwrap();
                    assert_eq!(contact(&f.g, &refs), Some(Contact::Outside));
                    assert!((f.at(curve(&f.g, b).unwrap().center).x - 20. - delta).abs() < ACCEPT);
                }
            }
        }
    }
}

#[test]
#[ignore = "Run 10,000 mixed sketches for SC-001 and SC-002 of specification 045."]
fn mixed_equal_tangent_commands_and_drags() {
    let mut seed = 4512;
    let (mut accepted, mut refused, mut moved) = (0, 0, 0);
    for i in 0..10_000 {
        let mut f = Fixture::default();
        let x = random(&mut seed);
        let y = random(&mut seed);
        let w = 5. + random(&mut seed).abs();
        let h = 5. + random(&mut seed).abs();
        let p = f.point(x, y);
        let q = f.point(x + w, y);
        let r = f.point(x + w, y + h);
        let a = f.line(p, q);
        let b = f.line(q, r);
        let radius = 1. + random(&mut seed).abs();
        let center = f.point(x + w + radius, y + h);
        let end = f.point(x + w + radius, y + h - radius);
        let arc = f.element(Shape::Arc {
            center,
            start: r,
            end,
        });
        let circle = f.curve(x + 2. * w, y - h, 1. + random(&mut seed).abs(), false);
        let mut extras = vec![];
        let projection = (i % 10 == 3).then(|| {
            let shape = Shape::Circle {
                center: Id(902),
                radius,
            };
            let id =
                f.g.add_projection(
                    &mut f.ids,
                    Id(900),
                    E(Id(901)),
                    &[Point::new(x, y - h)],
                    Some(&shape),
                    "Source",
                )
                .unwrap();
            (id, shape, f.g.elements.last().unwrap().id)
        });
        for _ in usize::from(projection.is_some())..i % 5 {
            let other = f.curve(
                random(&mut seed),
                random(&mut seed),
                1. + random(&mut seed).abs(),
                false,
            );
            extras.push(other);
        }
        let mut commands = vec![
            (Command::HorizontalVertical, vec![E(a)]),
            (Command::HorizontalVertical, vec![E(b)]),
            (Command::Perpendicular, vec![E(a), E(b)]),
            (Command::Tangent, vec![E(b), E(arc)]),
            (Command::Equal, vec![E(arc), E(circle)]),
            (Command::Pin, vec![P(p)]),
            (Command::Equal, vec![E(a), E(b)]),
            (Command::Coincident, vec![P(p), P(q)]),
            (Command::Tangent, vec![E(a), E(circle)]),
        ];
        if let Some((_, _, e)) = &projection {
            commands.push((Command::Tangent, vec![E(circle), E(*e)]));
        }
        if let Some(&e) = extras.first() {
            commands.push((
                Command::Coincident,
                vec![P(curve(&f.g, e).unwrap().center), P(end)],
            ));
        }
        for e in extras {
            commands.push((
                if i % 2 == 0 {
                    Command::Equal
                } else {
                    Command::Tangent
                },
                vec![E(circle), E(e)],
            ));
        }
        for k in (1..commands.len()).rev() {
            let j = ((random(&mut seed) + 20.) / 40. * (k + 1) as f64) as usize;
            commands.swap(j, k);
        }
        let dimension_at = i % commands.len();
        let mut apply =
            |f: &mut Fixture,
             command: bool,
             op: &mut dyn FnMut(&mut Fixture) -> Result<(), SketchError>| {
                let old = (f.g.clone(), f.ids.next);
                let result = op(f);
                if result.is_err() {
                    refused += usize::from(command);
                    assert_eq!((&f.g, f.ids.next), (&old.0, old.1));
                } else {
                    accepted += usize::from(command);
                    for c in &old.0.constraints {
                        if satisfied(&old.0, c) {
                            assert!(satisfied(&f.g, c), "{i} {c:?}");
                            if c.kind == K::Tangent {
                                assert_eq!(contact(&f.g, &c.refs), contact(&old.0, &c.refs), "{i}");
                            }
                        }
                    }
                }
            };
        for (k, (cmd, refs)) in commands.into_iter().enumerate() {
            if k == dimension_at {
                let (kind, parts) = if i % 2 == 0 {
                    (K::Distance(w), vec![P(p), P(q)])
                } else {
                    (K::Radius(radius), vec![E(arc)])
                };
                apply(&mut f, true, &mut |f| {
                    f.g.add_dimension(&mut f.ids, kind.clone(), parts.clone(), None)
                        .map(|_| ())
                });
            }
            apply(&mut f, true, &mut |f| {
                f.g.constrain(&mut f.ids, cmd, &refs).map(|_| ())
            });
        }
        for (element, k) in [
            ([a, b, arc, circle][i % 4], i / 4),
            (circle, 0),
            (circle, 1),
            (arc, 1),
            (arc, 2),
        ] {
            let controls = f.g.control_points(element);
            let control = controls[k % controls.len()];
            let target = Point::new(
                control.pos.x + random(&mut seed) * 0.1,
                control.pos.y + random(&mut seed) * 0.1,
            );
            let before = f.g.clone();
            apply(&mut f, false, &mut |f| {
                f.g.drag_control(element, control.key, target)
            });
            moved += usize::from(before != f.g);
        }
        if i % 10 == 0 {
            apply(&mut f, true, &mut |f| {
                f.g.join(&mut f.ids, &[a, arc]).map(|_| ())
            });
        }
        if let Some((id, shape, _)) = projection {
            let old = f.g.clone();
            let before = f.g.projection_state();
            let mut changes = vec![];
            assert!(f.g.update_projection(
                id,
                Some((&[Point::new(x + w, y - h)], Some(&shape))),
                &mut changes
            ));
            f.g.follow_projected(&changes, &before);
            for c in &old.constraints {
                if c.kind == K::Tangent && satisfied(&old, c) && satisfied(&f.g, c) {
                    assert_eq!(contact(&f.g, &c.refs), contact(&old, &c.refs), "{i}");
                }
            }
        }
    }
    println!(
        "Mixed sketches, {accepted} accepted, {refused} refused, {moved} drags moved geometry."
    );
    assert!(accepted > 70_000 && refused > 10_000 && moved > 5000);
}

#[test]
fn review_1_arc_dimension_frees_only_equal_radii() {
    let mut f = Fixture::default();
    let c = f.curve(0., 0., 5., false);
    let a = f.curve(20., 0., 5., true);
    let b = f.curve(25., 5., 2., false);
    let d = f.curve(40., 0., 5., true);
    f.g.constrain(&mut f.ids, Command::Equal, &[E(a), E(c), E(d)])
        .unwrap();
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(b)])
        .unwrap();
    let id =
        f.g.add_dimension(&mut f.ids, K::Radius(5.), vec![E(d)], None)
            .unwrap();
    f.g.set_dimension(id, 8.).unwrap();
    assert!((f.radius(b) - 2.).abs() < ACCEPT);
    for e in [c, a, d] {
        assert!((f.radius(e) - 8.).abs() < ACCEPT);
    }
}

#[test]
fn review_2_coincident_connects_tangent_ends() {
    for mode in 0..3 {
        let arcs = mode != 0;
        let mut f = Fixture::default();
        let (a, b) = if arcs {
            let center = f.point(0., 0.);
            let start = f.point(0., 10.);
            let end = f.point(-10., 0.);
            (
                f.element(Shape::Arc { center, start, end }),
                if mode == 1 {
                    f.curve(15., 0., 5., true)
                } else {
                    let center = f.point(15., 0.);
                    let start = f.point(15., 5.);
                    let end = f.point(20., 0.);
                    f.element(Shape::Arc { center, start, end })
                },
            )
        } else {
            let p = f.point(0., 0.);
            let q = f.point(5., 0.);
            (f.line(p, q), f.curve(10., 5., 5., true))
        };
        let p = f.g.element(a).unwrap().shape.ends().unwrap()[usize::from(!arcs)];
        let q = f.g.element(b).unwrap().shape.ends().unwrap()[0];
        f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(b)])
            .unwrap();
        if arcs {
            f.g.clone()
                .join(&mut crate::Ids::default(), &[a, b])
                .unwrap();
        }
        f.g.constrain(&mut f.ids, Command::Coincident, &[P(p), P(q)])
            .unwrap();
        assert_eq!(active(&f.g).len(), 2);
    }
}

#[test]
fn review_3_a_chord_cannot_be_tangent() {
    for linked in [false, true] {
        for reverse in [false, true] {
            let mut f = Fixture::default();
            let arc = f.curve(0., 0., 10., true);
            let [s, t] = f.g.element(arc).unwrap().shape.ends().unwrap();
            let (p, q) = if linked {
                let p = f.point(10., 0.);
                let q = f.point(0., 10.);
                f.rule(K::Coincident, &[P(p), P(s)]);
                f.rule(K::Coincident, &[P(q), P(t)]);
                (p, q)
            } else {
                (s, t)
            };
            let l = f.line(p, q);
            let refs = if reverse {
                [E(arc), E(l)]
            } else {
                [E(l), E(arc)]
            };
            let old = f.g.clone();
            let err =
                f.g.constrain(&mut f.ids, Command::Tangent, &refs)
                    .unwrap_err();
            assert!(err.to_string().contains("both ends"));
            assert_eq!(f.g, old);
        }
    }
}

#[test]
fn review_3_a_second_connection_fails() {
    let mut f = Fixture::default();
    let arc = f.curve(0., 0., 10., true);
    let [s, t] = f.g.element(arc).unwrap().shape.ends().unwrap();
    let q = f.point(10., 10.);
    let l = f.line(s, q);
    f.rule(K::Tangent, &[E(l), E(arc)]);
    let old = f.g.clone();
    assert!(f.g.join(&mut f.ids, &[l, arc]).is_err());
    assert!(
        f.g.constrain(&mut f.ids, Command::Coincident, &[P(q), P(t)])
            .is_err()
    );
    assert_eq!(f.g, old);
}

#[test]
fn review_5_full_turn_keeps_its_radius() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let b = f.point(10., 0.);
    let l = f.line(a, b);
    let center = f.point(5., 8.);
    let start = f.point(8., 8.);
    let end = f.point(8., 8.);
    let arc = f.element(Shape::Arc { center, start, end });
    f.rule(K::Fixed, &[P(center)]);
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(l), E(arc)])
        .unwrap();
    assert!((f.radius(arc) - 3.).abs() < ACCEPT);
    assert!((f.at(a).y - 5.).abs() < ACCEPT);
}

#[test]
fn review_6_fixing_omits_the_removed_connection() {
    let mut f = Fixture::default();
    let a = f.point(0., 0.);
    let p = f.point(10., 0.);
    let l = f.line(a, p);
    let center = f.point(10., 5.);
    let start = f.point(10., 0.);
    let end = f.point(15., 5.);
    let arc = f.element(Shape::Arc { center, start, end });
    let same = f.rule(K::Coincident, &[P(p), P(start)]);
    let tangent = f.rule(K::Tangent, &[E(l), E(arc)]);
    let radius = f.rule(K::Radius(5.), &[E(arc)]);
    let offset =
        f.g.add_dimension(&mut f.ids, K::Distance(5.), vec![E(l), P(center)], None)
            .unwrap();
    let causes = f.g.fixing(offset);
    assert!(!causes.contains(&same));
    assert!(causes.contains(&tangent) && causes.contains(&radius));
}

#[test]
fn review_7_constant_circumference_has_no_drag() {
    for projected in [false, true] {
        let mut f = Fixture::default();
        let a = f.curve(0., 0., 5., false);
        let b = f.curve(20., 0., 5., false);
        f.rule(K::Equal, &[E(a), E(b)]);
        if projected {
            let p = curve(&f.g, b).unwrap().center;
            f.g.element_mut(b).unwrap().link = Some(Id(99));
            f.g.point_mut(p).unwrap().link = Some(Id(99));
        } else {
            f.g.element_mut(b).unwrap().locked = true;
        }
        assert!(!f.g.index().can_drag(a, crate::ControlKey::Circumference));
    }
}

#[test]
fn review_4_a_failed_update_does_not_choose_the_opposite_side() {
    let mut f = Fixture::default();
    let p = f.point(0., 0.);
    let q = f.point(20., 0.);
    let l = f.line(p, q);
    let circle = f.curve(10., 3., 3., false);
    f.g.element_mut(circle).unwrap().locked = true;
    for id in [p, q] {
        f.g.point_mut(id).unwrap().link = Some(Id(91));
    }
    f.g.element_mut(l).unwrap().link = Some(Id(91));
    let id = f.rule(K::Tangent, &[E(l), E(circle)]);
    for y in [10., 11.] {
        let before = f.g.projection_state();
        let moved = [(p, Point::new(0., y)), (q, Point::new(20., y))];
        for (id, pos) in moved {
            f.g.point_mut(id).unwrap().pos = pos;
        }
        f.g.follow_projected(&moved, &before);
        assert!(!active(&f.g).contains(&id));
        assert_eq!(
            f.at(curve(&f.g, circle).unwrap().center),
            Point::new(10., 3.)
        );
        f.g.element_mut(circle).unwrap().locked = false;
    }
}

#[test]
fn review_8_directions_skip_zeros_between_active_columns() {
    let j = Mat {
        rows: 2,
        cols: 5,
        data: vec![3., 0., 0., 0., 4., 0., 0., 1., 0., 0.],
    };
    let [x, y] = directions(j, &[(0, 1.), (2, 1.)]);
    assert_eq!(x, [1. - 0.6 * 0.6, 0., 0., 0., -0.6 * 0.8]);
    assert_eq!(y, [0.; 5]);
    assert_eq!(directions(Mat::zeros(0, 0), &[]), [vec![], vec![]]);
}

#[test]
fn second_equal_circle_arc_drag_arc_center_with_pinned_start() {
    use crate::ControlKey;

    let mut f = Fixture::default();
    let c = f.curve(0., 0., 5., false);
    let a = f.curve(20., 0., 5., true);
    let [center, start, _end] = [
        f.g.element(a).unwrap().shape.points()[0],
        f.g.element(a).unwrap().shape.points()[1],
        f.g.element(a).unwrap().shape.points()[2],
    ];
    f.g.constrain(&mut f.ids, Command::Equal, &[E(c), E(a)])
        .unwrap();
    f.g.constrain(&mut f.ids, Command::Pin, &[P(start)])
        .unwrap();
    let res =
        f.g.drag_control(a, ControlKey::Point(center), Point::new(17., 0.));
    res.unwrap();
    assert!(
        (f.radius(a) - 8.).abs() < ACCEPT && (f.radius(c) - 8.).abs() < ACCEPT,
        "Circle pinned arc radius during arc centre drag! center={:?}, r_a={}, r_c={}",
        f.at(center),
        f.radius(a),
        f.radius(c)
    );
}

#[test]
fn second_equal_circle_arc_drag_tangent_line() {
    use crate::ControlKey;

    let mut f = Fixture::default();
    let p0 = f.point(0., 0.);
    let p1 = f.point(10., 0.);
    let l = f.line(p0, p1);
    let a = f.curve(5., 5., 5., true);
    let a_center = f.g.element(a).unwrap().shape.points()[0];
    let c = f.curve(40., 0., 5., false);
    f.g.constrain(&mut f.ids, Command::Pin, &[P(a_center)])
        .unwrap();
    f.g.constrain(&mut f.ids, Command::HorizontalVertical, &[E(l)])
        .unwrap();
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(l), E(a)])
        .unwrap();
    f.g.constrain(&mut f.ids, Command::Equal, &[E(a), E(c)])
        .unwrap();
    let res =
        f.g.drag_control(l, ControlKey::Point(p0), Point::new(0., -3.));
    res.unwrap();
    assert!(
        (f.radius(a) - 8.).abs() < ACCEPT && (f.radius(c) - 8.).abs() < ACCEPT,
        "Free circle c pinned arc radius during tangent line drag! p0={:?}, r_a={}, r_c={}",
        f.at(p0),
        f.radius(a),
        f.radius(c)
    );
}

#[test]
fn second_can_drag_circle_equal_to_locked_or_projected_arc() {
    use crate::ControlKey;

    for projected in [false, true] {
        let mut f = Fixture::default();
        let c = f.curve(0., 0., 5., false);
        let a = f.curve(20., 0., 5., true);
        f.g.constrain(&mut f.ids, Command::Equal, &[E(c), E(a)])
            .unwrap();
        if projected {
            f.g.element_mut(a).unwrap().link = Some(Id(99));
            for p in f.g.element(a).unwrap().shape.points() {
                f.g.point_mut(p).unwrap().link = Some(Id(99));
            }
        } else {
            f.g.element_mut(a).unwrap().locked = true;
        }
        let can = f.g.index().can_drag(c, ControlKey::Circumference);
        let drag =
            f.g.drag_control(c, ControlKey::Circumference, Point::new(8., 0.));
        assert!(
            !can && drag == Err(crate::connect::LOCKED),
            "can_drag returned true for circle equal to locked/projected arc (projected={projected}), drag={drag:?}, r_c={}",
            f.radius(c)
        );
    }
}

#[test]
fn second_equal_mixed_group_and_arc_center_drag() {
    use crate::ControlKey;

    let mut f = Fixture::default();
    let c1 = f.curve(0., 0., 5., false);
    let a1 = f.curve(20., 0., 5., true);
    let c2 = f.curve(40., 0., 5., false);
    let a2 = f.curve(60., 0., 5., true);
    f.g.constrain(&mut f.ids, Command::Equal, &[E(c1), E(a1), E(c2), E(a2)])
        .unwrap();
    let a1_c = f.g.element(a1).unwrap().shape.points()[0];
    f.g.drag_control(a1, ControlKey::Point(a1_c), Point::new(23., 4.))
        .unwrap();
    assert!((f.radius(c1) - 5.).abs() < ACCEPT && (f.radius(a1) - 5.).abs() < ACCEPT);
    let c_free = f.curve(65., 5., 2., false);
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(a2), E(c_free)])
        .unwrap();
    let a1_s = f.g.element(a1).unwrap().shape.points()[1];
    let p_c = f.at(a1_c);
    f.g.drag_control(a1, ControlKey::Point(a1_s), Point::new(p_c.x + 9., p_c.y))
        .unwrap();
    for e in [c1, a1, c2, a2] {
        assert!((f.radius(e) - 9.).abs() < ACCEPT);
    }
    assert!((f.radius(c_free) - 2.).abs() < ACCEPT);
    let l0 = f.point(0., 0.);
    let l1 = f.point(10., 0.);
    let l = f.line(l0, l1);
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(l), E(a1)])
        .unwrap();
    let d_off =
        f.g.add_dimension(&mut f.ids, K::Distance(9.), vec![E(l), P(a1_c)], None)
            .unwrap();
    let res = f.g.set_dimension(d_off, 6.);
    assert!(res.is_ok());
    assert!(
        (f.radius(c_free) - 2.).abs() < ACCEPT,
        "Unrelated c_free shrank to {}!",
        f.radius(c_free)
    );
}

#[test]
fn second_two_tangent_arcs_second_connection_lens() {
    let mut f = Fixture::default();
    let c1 = f.point(0., 0.);
    let p = f.point(10., 0.);
    let e1 = f.point(0., 10.);
    let a1 = f.element(Shape::Arc {
        center: c1,
        start: p,
        end: e1,
    });
    let c2 = f.point(15., 0.);
    let e2 = f.point(15., 5.);
    let a2 = f.element(Shape::Arc {
        center: c2,
        start: p,
        end: e2,
    });
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(a1), E(a2)])
        .unwrap();
    let mut g_join = f.g.clone();
    let res_join = g_join.join(&mut crate::Ids::default(), &[a1, a2]);
    assert_eq!(g_join, f.g);
    let before = (f.g.clone(), f.ids.next);
    let res_coinc =
        f.g.constrain(&mut f.ids, Command::Coincident, &[P(e1), P(e2)]);
    assert!(
        res_join.is_err(),
        "Two tangent arcs accepted a second Join (lens)!"
    );
    assert!(
        res_coinc.is_err(),
        "Two tangent arcs accepted a second Coincident (lens)!"
    );
    assert_eq!((f.g.clone(), f.ids.next), before);
}

#[test]
fn second_can_drag_circumference_with_unrelated_classes_drift() {
    use crate::ControlKey;

    let mut f = Fixture::default();
    let p0 = f.point(0., 0.);
    let p1 = f.point(0.8 * ACCEPT, 0.);
    let p2 = f.point(1.6 * ACCEPT, 0.);
    let p0b = f.point(0., 5.);
    let p2b = f.point(1.6 * ACCEPT, 5.);
    let l0 = f.line(p0, p0b);
    let l2 = f.line(p2, p2b);
    f.g.element_mut(l0).unwrap().locked = true;
    f.g.element_mut(l2).unwrap().locked = true;
    f.rule(K::Coincident, &[P(p0), P(p1)]);
    f.rule(K::Coincident, &[P(p1), P(p2)]);
    assert!(f.g.index().active().classes.is_err());
    let a = f.curve(20., 0., 5., false);
    let b = f.curve(40., 0., 5., false);
    f.rule(K::Equal, &[E(a), E(b)]);
    f.g.element_mut(b).unwrap().locked = true;
    let can = f.g.index().can_drag(a, ControlKey::Circumference);
    let drag =
        f.g.drag_control(a, ControlKey::Circumference, Point::new(28., 0.));
    assert!(
        !can,
        "can_drag returned true when unrelated part caused Classes::new to fail, while drag returned {drag:?}"
    );
    assert_eq!(drag, Err(crate::connect::LOCKED));
}

#[test]
fn second_lens_unequal_radii_direct_tangent() {
    let mut f = Fixture::default();
    let s = f.point(0., -5.);
    let t = f.point(0., 5.);
    let c1 = f.point(0., 0.);
    let c2 = f.point(-12., 0.);
    let a1 = f.element(Shape::Arc {
        center: c1,
        start: s,
        end: t,
    });
    let a2 = f.element(Shape::Arc {
        center: c2,
        start: s,
        end: t,
    });
    let before = (f.g.clone(), f.ids.next);
    let res = f.g.constrain(&mut f.ids, Command::Tangent, &[E(a1), E(a2)]);
    assert!(
        res.is_err(),
        "Direct Tangent on unequal-radii lens succeeded!"
    );
    assert_eq!((f.g.clone(), f.ids.next), before);
}

#[test]
fn full_turn_arcs_can_touch_at_one_position() {
    let mut f = Fixture::default();
    let start = f.point(5., 0.);
    let end = f.point(5., 0.);
    let [a, b] = [0., 10.].map(|x| {
        let center = f.point(x, 0.);
        f.element(Shape::Arc { center, start, end })
    });
    f.g.constrain(&mut f.ids, Command::Tangent, &[E(a), E(b)])
        .unwrap();
    assert_eq!(active(&f.g).len(), 1);
}

#[test]
#[ignore = "Compare random mixed groups with the same arcs without equal circles."]
fn mixed_groups_reach_the_same_targets() {
    use crate::ControlKey::{Circumference, Point as Vertex};
    let mut seed = 4514;
    let mut reached = [0; 6];
    for i in 0..1000 {
        let r = 5. + random(&mut seed).abs();
        let delta = 0.25 + random(&mut seed).abs() * 0.1;
        let mut f = Fixture::default();
        let a = f.curve(0., r, r, true);
        let center = curve(&f.g, a).unwrap().center;
        let [start, end] = f.g.element(a).unwrap().shape.ends().unwrap();
        let p = f.point(-r, 0.);
        let q = f.point(r, 0.);
        let l = f.line(p, q);
        f.rule(K::Horizontal, &[E(l)]);
        f.rule(K::Tangent, &[E(l), E(a)]);
        f.rule(K::Fixed, &[P(if i % 3 == 0 { start } else { center })]);
        let n = 2 + i % 4;
        let arcs = 1 + (i / 4) % (n - 1);
        let mut last = a;
        for j in 1..arcs {
            last = f.curve(4. * r * j as f64, r, r, true);
            f.rule(K::Equal, &[E(a), E(last)]);
        }
        let outside = f.curve(4. * r * (arcs - 1) as f64 + r + 2., r, 2., false);
        f.rule(K::Tangent, &[E(last), E(outside)]);
        let offset = i % 2 == 0;
        let dim = if offset {
            f.rule(K::Distance(r), &[E(l), P(center)])
        } else {
            f.rule(K::Distance(2. * r), &[P(p), P(q)])
        };
        assert_eq!(active(&f.g).len(), f.g.constraints.len());
        let reference = f.g.clone();
        let mut circle = a;
        for j in arcs..n {
            circle = f.curve(4. * r * j as f64, r, r, false);
            f.rule(K::Equal, &[E(a), E(circle)]);
        }
        for (k, count) in reached.iter_mut().enumerate() {
            let run = |mut g: Geometry, full: bool| {
                let mut drag = |id, key, target: Point| {
                    g.drag_control(id, key, target).is_ok()
                        && g.control_points(id)
                            .iter()
                            .any(|c| c.key == key && c.pos.distance(target) <= ACCEPT)
                };
                let hit = match k {
                    0 => drag(a, Vertex(end), Point::new(0., 2. * r + delta)),
                    1 => drag(a, Vertex(center), Point::new(-delta, r)),
                    2 => drag(l, Vertex(p), Point::new(-r, -delta)),
                    3 => drag(
                        outside,
                        Circumference,
                        Point::new(f.at(curve(&f.g, outside).unwrap().center).x + 2. + delta, r),
                    ),
                    4 => g
                        .set_dimension(dim, if offset { r + delta } else { 2. * r + delta })
                        .is_ok(),
                    _ if full => drag(
                        circle,
                        Circumference,
                        Point::new(f.at(curve(&f.g, circle).unwrap().center).x + r + delta, r),
                    ),
                    _ => {
                        drag(a, Vertex(end), Point::new(0., 2. * r + delta))
                            && (curve(&g, a).unwrap().radius - r - delta).abs() < ACCEPT
                    }
                };
                (hit, curve(&g, outside).unwrap().radius)
            };
            let (hit, old) = run(reference.clone(), false);
            let (actual, new) = run(f.g.clone(), true);
            if hit {
                *count += 1;
                assert!(actual, "case {i}, target {k}");
            }
            if (old - 2.).abs() <= ACCEPT {
                assert!(
                    (new - 2.).abs() <= ACCEPT,
                    "case {i}, target {k}, radius {new}"
                );
            }
        }
    }
    println!("Mixed group targets {reached:?}");
    assert!(reached.iter().all(|n| *n > 100));
}

#[test]
fn paired_passes_match_two_separate_passes() {
    let mut seed = 4515;
    for cols in [1, 3, 8, 33, 131] {
        let mut j = Mat::zeros(cols + 3, cols);
        for (i, x) in j.data.iter_mut().enumerate() {
            if i % 7 < 3 {
                *x = random(&mut seed);
            }
        }
        // Include a zero row and a repeated row.
        j.data[..cols].fill(0.);
        j.data.copy_within(cols..2 * cols, 2 * cols);
        let mut basis: Vec<Vec<f64>> = vec![];
        let project = |v: &mut [f64], basis: &[Vec<f64>]| {
            for q in basis {
                let d: f64 = v.iter().zip(q).map(|(x, y)| x * y).sum();
                for (x, y) in v.iter_mut().zip(q) {
                    *x -= d * y;
                }
            }
        };
        for row in j.data.chunks_exact(cols) {
            let mut v = row.to_vec();
            project(&mut v, &basis);
            project(&mut v, &basis);
            let len = norm2(&v).sqrt();
            if len > norm2(row).sqrt() * 1e-7 {
                for x in &mut v {
                    *x /= len;
                }
                basis.push(v);
            }
        }
        let axes = [(0, 1.), (cols - 1, 1.)];
        for (actual, (slot, _)) in directions(j, &axes).iter().zip(axes) {
            let mut expected = vec![0.; cols];
            expected[slot] = 1.;
            project(&mut expected, &basis);
            assert_eq!(actual, &expected);
        }
    }
}

#[test]
fn polygon_solution_keeps_the_turn_and_minimum_size() {
    for n in [3, 64] {
        let mut g = Geometry::default();
        g.add_polygon(
            &mut Ids::default(),
            Point::default(),
            Point::new(10., 0.),
            n,
            crate::PolygonCircle::Outer,
        )
        .unwrap();
        let c = &g.constraints[0];
        let parts = crate::polygon::Parts::read(&g, &c.refs).unwrap();
        let part = Part::new(&g, &active(&g), &c.refs);
        let sys = System::new(&g, &part, &[], &[], Freedom::Rank, &[]).unwrap();
        for (scale, sign) in [(1., -1.), (0.0001, 1.), (0.0005, 1.)] {
            let mut values = sys.initial.clone();
            for &id in &parts.corners {
                values[sys.slots[&X(id)]] *= scale;
                values[sys.slots[&Y(id)]] *= scale * sign;
            }
            values[sys.slots[&Radius(parts.circle)]] *= scale;
            assert_eq!(
                sys.result(&g, &part, &values).is_ok(),
                n == 3 && scale == 0.0005
            );
        }
    }
}
