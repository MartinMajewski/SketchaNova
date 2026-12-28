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
    let h = f.rule(K::Horizontal, &[E(a)]);
    let v = f.rule(K::Vertical, &[E(a)]);
    let other = f.rule(K::Vertical, &[E(b)]);
    let rules = Set::from([h, v, other]);
    let before = f.g.clone();
    assert!(settle(&mut f.g, &rules, &[E(a)], &[], &[]).is_err());
    assert_eq!(
        conflict_names(&f.g, &rules, &[E(a)], &[]),
        [format!("Horizontal {}", h.0), format!("Vertical {}", v.0)]
    );
    assert_eq!(f.g, before);
}

#[test]
#[ignore = "Measure one drag picture in a release build."]
fn drag_picture() {
    use std::time::Instant;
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
