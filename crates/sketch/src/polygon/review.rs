//! Regression tests for the independent review of specification 044.
use super::{tests::sample, *};
use crate::{ConstraintCommand as C, ControlKey, solver};
use PolygonCircle::*;
use Ref::{Element as E, Point as P};

fn side(g: &Geometry, i: usize) -> Id {
    let E(id) = g.constraints[0].refs[i + 1] else {
        unreachable!()
    };
    id
}

#[test]
fn finding_1_diameter_can_turn_the_polygon() {
    for case in 0..3 {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let at = if case == 0 {
            Point::new(75_f64.sqrt(), 5.)
        } else {
            Point::new(10., 0.)
        };
        g.add_polygon(&mut ids, Point::default(), at, 6, Outer)
            .unwrap();
        let p = Parts::read(&g, &g.constraints[0].refs).unwrap();
        let id = g.constraints[0].id;
        let a = P(p.corners[0]);
        match case {
            0 => {
                let l = g
                    .add_line(&mut ids, Point::new(-100., 5.), Point::new(100., 5.))
                    .unwrap();
                for q in g.element(l).unwrap().shape.points() {
                    g.constrain(&mut ids, C::Pin, &[P(q)]).unwrap();
                }
                g.constrain(&mut ids, C::Coincident, &[a, E(l)]).unwrap();
            }
            1 => {
                let q = g.add_point(&mut ids, Point::new(20., 0.)).unwrap();
                g.constrain(&mut ids, C::Pin, &[P(q)]).unwrap();
                g.add_dimension(&mut ids, K::Distance(10.), vec![a, P(q)], None)
                    .unwrap();
            }
            _ => {
                let e = g.add_circle(&mut ids, Point::new(0., 15.), 5.).unwrap();
                let Shape::Circle { center, .. } = g.element(e).unwrap().shape else {
                    unreachable!()
                };
                g.constrain(&mut ids, C::Pin, &[P(center)]).unwrap();
                g.add_dimension(&mut ids, K::Radius(5.), vec![E(e)], None)
                    .unwrap();
                g.constrain(&mut ids, C::Tangent, &[E(side(&g, 1)), E(e)])
                    .unwrap();
            }
        }
        for mirror in [false, true] {
            if mirror {
                for point in &mut g.points {
                    point.pos.y = -point.pos.y;
                }
            }
            for lock in [false, true] {
                let mut copy = g.clone();
                copy.set_polygon_lock(id, lock).unwrap();
                let diameter = if case == 2 { 16. } else { 30. };
                let before = copy.clone();
                let next = ids.next;
                if case == 2 {
                    let err = copy.set_polygon_diameter(id, 24.).unwrap_err().to_string();
                    assert!(err.contains("Tangent") && err.contains("Radius"), "{err}");
                    assert_eq!(copy, before);
                    assert_eq!(ids.next, next);
                }
                let result = copy.set_polygon_diameter(id, diameter);
                assert!(result.is_ok(), "{case} {lock} {result:?}");
                assert_eq!(copy.shown_value(&copy.constraints[0]), Some(diameter));
                assert_eq!(copy.point(p.center), before.point(p.center));
                let mut again = before.clone();
                again.set_polygon_diameter(id, diameter).unwrap();
                assert_eq!(again, copy);
                if case == 1 {
                    assert!(copy.point(p.corners[0]).unwrap().pos.y > 0.);
                }
                assert_eq!(p.turn(&copy), p.turn(&before));
                assert_eq!(
                    copy.constraints[0].kind,
                    K::Polygon {
                        circle: Outer,
                        locked: lock
                    }
                );
                assert!(copy.constraints.iter().all(|c| solver::satisfied(&copy, c)));
            }
        }
    }
}

#[test]
fn finding_9_large_axis_square() {
    let (mut g, mut ids, _) = sample(Inner, 4);
    for i in 0..4 {
        g.add_constraint(
            &mut ids,
            if i % 2 == 0 {
                K::Vertical
            } else {
                K::Horizontal
            },
            vec![E(side(&g, i))],
        )
        .unwrap();
    }
    g.set_polygon_diameter(g.constraints[0].id, 1e8).unwrap();
    assert!(g.constraints.iter().all(|c| solver::satisfied(&g, c)));
}

#[test]
fn suspicion_1_the_held_corner_names_the_conflict() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    g.constrain(&mut ids, C::Pin, &[P(p.corners[0])]).unwrap();
    g.add_constraint(&mut ids, K::Coincident, vec![P(p.corners[0]), E(p.circle)])
        .unwrap();
    let err = g
        .set_polygon_circle(g.constraints[0].id, Inner)
        .unwrap_err();
    assert!(
        err.to_string().contains("Coincident") && !err.to_string().contains("Pin"),
        "{err}"
    );
}

#[test]
fn finding_1_sides_can_turn_when_a_line_holds_a_corner() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    let y = g.point(p.corners[1]).unwrap().pos.y;
    let l = g
        .add_line(&mut ids, Point::new(-30., y), Point::new(30., y))
        .unwrap();
    for q in g.element(l).unwrap().shape.points() {
        g.constrain(&mut ids, C::Pin, &[P(q)]).unwrap();
    }
    g.constrain(&mut ids, C::Coincident, &[P(p.corners[1]), E(l)])
        .unwrap();
    let id = g.constraints[0].id;
    g.set_polygon_lock(id, true).unwrap();
    g.set_polygon_sides(&mut ids, id, 8).unwrap();
    assert_eq!(g.shown_value(&g.constraints[0]), Some(20.));
    assert!(g.constraints.iter().all(|c| solver::satisfied(&g, c)));
}

#[test]
#[ignore = "Run alone in release mode"]
fn polygon_refusal_time() {
    let (mut g, mut ids, p) = sample(Outer, 64);
    g.add_dimension(&mut ids, K::Radius(10.), vec![E(p.circle)], None)
        .unwrap();
    let now = std::time::Instant::now();
    let err = g
        .set_polygon_diameter(g.constraints[0].id, 30.)
        .unwrap_err();
    println!("64 sides, refusal: {:?}, {err}", now.elapsed());
    assert!(err.to_string().contains("Radius"));
}

#[test]
fn finding_2_keep_rules_of_a_shared_corner() {
    for locked in [false, true] {
        let (mut g, mut ids, p) = sample(Outer, 6);
        let q = p.corners[5];
        let line = g
            .add_line(&mut ids, LineEnd::Shared(q), Point::new(30., -10.))
            .unwrap();
        let Shape::Line { b, .. } = g.element(line).unwrap().shape else {
            unreachable!()
        };
        let pin = g.constrain(&mut ids, C::Pin, &[P(q)]).unwrap()[0];
        let d = g.point(q).unwrap().pos.distance(g.point(b).unwrap().pos);
        let dist = g
            .add_dimension(&mut ids, K::Distance(d), vec![P(q), P(b)], None)
            .unwrap();
        g.element_mut(line).unwrap().locked = locked;
        assert_eq!(g.set_polygon_sides(&mut ids, g.constraints[0].id, 4), Ok(0));
        assert!(g.constraint(pin).is_some() && g.constraint(dist).is_some());
    }
}

#[test]
fn finding_5_only_the_polygon_profile_gets_the_new_sides() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    let s = side(&g, 5);
    let id = g.constraints[0].id;
    let (q, _) = g.create_profile(&mut ids, &[s, p.circle]).unwrap();
    let mut more = g.clone();
    more.set_polygon_sides(&mut ids.clone(), id, 8).unwrap();
    assert_eq!(
        more.element(q).unwrap().members(),
        g.element(q).unwrap().members()
    );
    g.set_polygon_sides(&mut ids, id, 4).unwrap();
    assert!(g.element(q).is_none());
}

#[test]
fn finding_3_layer_locks_do_not_replace_a_radius() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    let l = g
        .add_line(&mut ids, LineEnd::Shared(p.corners[0]), Point::new(30., 2.))
        .unwrap();
    let m = g
        .add_line(
            &mut ids,
            LineEnd::Shared(p.corners[1]),
            Point::new(30., 20.),
        )
        .unwrap();
    g.constrain(&mut ids, C::HorizontalVertical, &[E(l)])
        .unwrap();
    let id = g.constraints[0].id;
    g.set_polygon_lock(id, true).unwrap();
    for i in [l, m] {
        g.element_mut(i).unwrap().locked = true;
    }
    g.release_polygon(&mut ids, id).unwrap();
    assert!(g.constraints.iter().any(|c| matches!(c.kind, K::Radius(_))));
}

#[test]
fn finding_4_a_locked_circle_prevents_a_change_of_parts() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    let l = g
        .add_line(&mut ids, Point::new(11., 2.), Point::new(30., 2.))
        .unwrap();
    let s = side(&g, 0);
    let row = g.profiles_of(s).next().unwrap().id;
    g.dissolve_profile(row).unwrap();
    g.element_mut(p.circle).unwrap().locked = true;
    let before = (g.clone(), ids.next);
    for order in [[l, s], [s, l]] {
        assert!(g.join(&mut ids, &order).is_err());
    }
    assert!(g.separate(&mut ids, &[s]).is_err());
    assert!(g.delete_element(&mut ids, s).is_err());
    assert!(g.transfer(&mut ids, &[s]).is_err());
    assert_eq!((g, ids.next), before);
}

#[test]
fn finding_6_join_keeps_the_polygon_in_either_order() {
    let (mut g, mut ids, _) = sample(Outer, 6);
    let l = g
        .add_line(&mut ids, Point::new(11., 2.), Point::new(30., 2.))
        .unwrap();
    let s = side(&g, 0);
    for order in [[l, s], [s, l]] {
        let mut next = g.clone();
        next.join(&mut ids.clone(), &order).unwrap();
        assert!(next.constraint(g.constraints[0].id).is_some());
    }
}

#[test]
fn finding_7_keep_an_angle_on_adjacent_sides() {
    for n in [4, 6] {
        for remove in [vec![0], vec![1], (1..n - 1).collect()] {
            let (mut g, mut ids, _) = sample(Inner, n);
            let gone = remove.into_iter().map(|i| side(&g, i)).collect();
            g.delete_elements(&mut ids, &gone).unwrap();
            assert_eq!(
                g.constraints
                    .iter()
                    .filter(|c| matches!(c.kind, K::Angle(_)))
                    .count(),
                1
            );
        }
    }
}

#[test]
fn finding_10_keep_the_existing_angle() {
    let (mut g, mut ids, _) = sample(Inner, 6);
    let refs = g.constraints[0].refs[1..3].to_vec();
    let angle = g
        .add_dimension(&mut ids, K::Angle(60.), refs, None)
        .unwrap();
    assert!(g.constraint(angle).unwrap().derived);
    g.release_polygon(&mut ids, g.constraints[0].id).unwrap();
    assert_eq!(
        g.constraints
            .iter()
            .filter(|c| matches!(c.kind, K::Angle(_)))
            .count(),
        1
    );
    assert!(!g.constraint(angle).unwrap().derived);
}

#[test]
fn finding_12_insert_checks_the_position() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    g.constrain(&mut ids, C::Pin, &[P(p.center)]).unwrap();
    for (i, x) in [(0, f64::INFINITY), (0, f64::NAN), (1, 0.)] {
        let mut bad = g.clone();
        bad.constraints[i].place = Some([x, 0.]);
        let mut dest = Geometry::default();
        let before = ids.next;
        assert!(dest.insert(&mut ids, &bad).is_err());
        assert_eq!((dest, ids.next), (Geometry::default(), before));
    }
}

#[test]
fn finding_11_name_both_locked_diameters() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    g.add_polygon(&mut ids, Point::new(51., 2.), Point::new(61., 2.), 6, Outer)
        .unwrap();
    let q = Parts::read(&g, &g.constraints[1].refs).unwrap();
    for center in [p.center, q.center] {
        g.constrain(&mut ids, C::Pin, &[P(center)]).unwrap();
    }
    g.constrain(&mut ids, C::Equal, &[E(p.circle), E(q.circle)])
        .unwrap();
    for i in 0..2 {
        g.set_polygon_lock(g.constraints[i].id, true).unwrap();
    }
    let text = g
        .constrain(&mut ids, C::Coincident, &[P(p.corners[0]), P(q.corners[0])])
        .unwrap_err()
        .to_string();
    assert_eq!(text.matches("locked diameter").count(), 2, "{text}");
}

#[test]
fn finding_13_a_corner_on_its_own_circle_can_resize_it() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    g.add_constraint(&mut ids, K::Coincident, vec![P(p.corners[0]), E(p.circle)])
        .unwrap();
    let to = Point::new(20., 5.);
    g.drag_control(side(&g, 0), ControlKey::Point(p.corners[0]), to)
        .unwrap();
    assert!(g.point(p.corners[0]).unwrap().pos.distance(to) < 1e-6);
}

#[test]
#[ignore = "Run alone in release mode"]
fn finding_8_polygon_drag_times() {
    for mode in [Outer, Inner] {
        for case in [
            "free",
            "pin and lock",
            "distance",
            "horizontal",
            "horizontal arc",
            "locked arc",
        ] {
            let (mut g, mut ids, p) = sample(mode, 64);
            let s = side(&g, 0);
            match case {
                "pin and lock" | "locked arc" => {
                    g.constrain(&mut ids, C::Pin, &[P(p.center)]).unwrap();
                    g.set_polygon_lock(g.constraints[0].id, true).unwrap();
                }
                "distance" => {
                    let d = g.dimension_of(&[E(s)]).unwrap();
                    g.add_dimension(&mut ids, d.kind, d.refs, None).unwrap();
                }
                "horizontal" | "horizontal arc" => {
                    g.constrain(&mut ids, C::HorizontalVertical, &[E(side(&g, 16))])
                        .unwrap();
                }
                _ => {}
            }
            let mut times = vec![];
            for i in 0..101 {
                let t = i as f64 / 100.;
                let r = if case == "locked arc" { 30. } else { 20. };
                let to = if case.ends_with("arc") {
                    Point::new(1. + r * (2. * t).cos(), 2. + r * (2. * t).sin())
                } else {
                    Point::new(12. + 7. * t, 5. + 2. * t)
                };
                let start = std::time::Instant::now();
                g.drag_control(s, ControlKey::Point(p.corners[0]), to)
                    .unwrap();
                times.push(start.elapsed());
            }
            times.sort();
            println!("{mode:?} {case}: {:?} {:?}", times[50], times[100]);
        }
    }
}

#[test]
fn finding_2_a_removed_side_loses_its_rule_with_a_locked_line() {
    let (mut g, mut ids, _) = sample(Outer, 6);
    let l = g
        .add_line(&mut ids, Point::new(0., 0.), Point::new(10., 0.))
        .unwrap();
    let s = side(&g, 5);
    let rule = g
        .add_constraint(&mut ids, K::Equal, vec![E(s), E(l)])
        .unwrap();
    g.element_mut(l).unwrap().locked = true;
    let mut deletion = g.clone();
    deletion.delete_element(&mut ids.clone(), s).unwrap();
    assert!(deletion.constraint(rule).is_none());
    assert_eq!(g.set_polygon_sides(&mut ids, g.constraints[0].id, 4), Ok(1));
    assert!(g.constraint(rule).is_none());
    assert_eq!(g.element(l), deletion.element(l));
}

#[test]
fn second_review_1_inactive_dimensions_do_not_replace_the_lock_or_angle() {
    let (mut g, mut ids, p) = sample(Inner, 6);
    let id = g.constraints[0].id;
    g.set_polygon_lock(id, true).unwrap();
    let pair = g.constraints[0].refs[1..3].to_vec();
    g.add_constraint(&mut ids, K::Radius(99.), vec![E(p.circle)])
        .unwrap();
    g.add_constraint(&mut ids, K::Angle(30.), pair).unwrap();
    let old = g.constraints[1..].to_vec();
    g.release_polygon(&mut ids, id).unwrap();
    assert!(old.iter().all(|c| g.constraint(c.id) == Some(c)));
    for kind in [K::Radius(10.), K::Angle(60.)] {
        assert!(
            g.constraints
                .iter()
                .any(|c| c.kind == kind && solver::satisfied(&g, c))
        );
    }
}
