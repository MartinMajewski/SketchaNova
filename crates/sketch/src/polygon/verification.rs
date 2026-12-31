use super::{tests::sample, *};
use crate::{ControlKey, solver};
use PolygonCircle::*;
use std::time::Instant;

pub(super) fn random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as f64 / u32::MAX as f64
}

fn verify(g: &Geometry, p: &Parts, mode: PolygonCircle) {
    let Shape::Circle { radius, .. } = g.element(p.circle).unwrap().shape else {
        unreachable!()
    };
    let center = g.point(p.center).unwrap().pos;
    let n = p.corners.len();
    let outer = radius / mode.factor(n);
    let inner = outer * (PI / n as f64).cos();
    for i in 0..n {
        let a = g.point(p.corners[i]).unwrap().pos;
        let b = g.point(p.corners[(i + 1) % n]).unwrap().pos;
        let middle = Point::new((a.x + b.x) / 2., (a.y + b.y) / 2.);
        assert!((center.distance(a) - outer).abs() < SAME_MM);
        assert!((center.distance(middle) - inner).abs() < SAME_MM);
    }
    assert!(g.constraints.iter().all(|c| solver::satisfied(g, c)));
}

#[test]
#[ignore = "Run SC-002 of specification 044 in a release build."]
fn random_polygons() {
    let mut seed = 4402;
    for i in 0..10_000 {
        let n = 3 + (random(&mut seed) * 62.) as usize % 62;
        let mode = if i % 2 == 0 { Inner } else { Outer };
        let c = Point::new(500. * random(&mut seed), 500. * random(&mut seed));
        let r = 0.1 + 500. * random(&mut seed);
        let (sin, cos) = (TAU * random(&mut seed)).sin_cos();
        let mut g = Geometry::default();
        g.add_polygon(
            &mut Ids::default(),
            c,
            Point::new(c.x + r * cos, c.y + r * sin),
            n,
            mode,
        )
        .unwrap();
        let p = Parts::read(&g, &g.constraints[0].refs).unwrap();
        if i % 4 >= 2 {
            for &id in &p.corners {
                let pos = &mut g.point_mut(id).unwrap().pos;
                pos.y = 2. * c.y - pos.y;
            }
        }
        verify(&g, &p, mode);
    }
}

#[test]
#[ignore = "Run SC-003 and SC-005 of specification 044 in a release build."]
fn random_polygon_drags() {
    let mut seed = 4403;
    for mode in [Inner, Outer] {
        for locked in [false, true] {
            let (mut g, _, p) = sample(mode, 12);
            g.set_polygon_lock(g.constraints[0].id, locked).unwrap();
            let shape = g.element(p.circle).unwrap().shape.clone();
            for i in 0..1000 {
                let a = i % 12;
                let Ref::Element(side) = g.constraints[0].refs[a + 1] else {
                    unreachable!()
                };
                let to = Point::new(random(&mut seed) * 50., random(&mut seed) * 50.);
                let c = g.point(p.center).unwrap().pos;
                g.drag_control(side, ControlKey::Point(p.corners[a]), to)
                    .unwrap();
                assert_eq!(g.point(p.center).unwrap().pos, c);
                if !locked {
                    assert!(g.point(p.corners[a]).unwrap().pos.distance(to) < SAME_MM);
                }
                verify(&g, &p, mode);
                let to = Point::new(random(&mut seed) * 10., random(&mut seed) * 10.);
                g.drag_control(p.circle, ControlKey::Point(p.center), to)
                    .unwrap();
                assert!(g.point(p.center).unwrap().pos.distance(to) < SAME_MM);
                verify(&g, &p, mode);
                if locked {
                    assert_eq!(g.element(p.circle).unwrap().shape, shape);
                }
            }
        }
    }
}

#[test]
#[ignore = "Measure SC-004 of specification 044 alone in a release build."]
fn polygon_drag_times() {
    for mode in [Inner, Outer] {
        let (base, _, p) = sample(mode, 64);
        let Ref::Element(side) = base.constraints[0].refs[1] else {
            unreachable!()
        };
        for (name, id, key) in [
            ("corner", side, ControlKey::Point(p.corners[0])),
            ("centre", p.circle, ControlKey::Point(p.center)),
            ("circumference", p.circle, ControlKey::Circumference),
        ] {
            let mut times = vec![];
            let mut g = base.clone();
            for i in 0..101 {
                let t = i as f64 / 100.;
                let to = Point::new(12. + t * 7., 5. + t * 2.);
                let start = Instant::now();
                g.drag_control(id, key, to).unwrap();
                times.push(start.elapsed());
                verify(&g, &p, mode);
            }
            times.sort();
            println!(
                "{mode:?} {name}: median {:?}, maximum {:?}",
                times[50], times[100]
            );
            assert!(times[100].as_secs_f64() < 0.016);
        }
    }
}

#[test]
#[ignore = "Run 1000 constrained drags for specification 044 in a release build."]
fn constrained_polygon_drags() {
    let mut seed = 4405;
    for case in 0..4 {
        let (mut g, mut ids, p) = sample(Inner, 4);
        let refs = g.constraints[0].refs.clone();
        let Ref::Element(side) = refs[1] else {
            unreachable!()
        };
        let (kind, parts) = match case {
            0 => (K::Horizontal, vec![refs[2]]),
            1 => (K::Fixed, vec![Ref::Point(p.center)]),
            2 => (K::Tangent, vec![refs[1], refs[0]]),
            _ => (K::Radius(10.), vec![refs[0]]),
        };
        g.add_constraint(&mut ids, kind, parts).unwrap();
        verify(&g, &p, Inner);
        for _ in 0..250 {
            let center = g.point(p.center).unwrap().pos;
            let to = Point::new(9. + random(&mut seed) * 5., -7. - random(&mut seed) * 3.);
            g.drag_control(side, ControlKey::Point(p.corners[0]), to)
                .unwrap();
            assert_eq!(g.point(p.center).unwrap().pos, center);
            verify(&g, &p, Inner);
        }
    }
}

#[test]
fn diameter_with_axis_constraints() {
    let (mut g, mut ids, _) = sample(Inner, 4);
    let c = g.constraints[0].clone();
    for i in 1..=4 {
        g.add_constraint(
            &mut ids,
            if i % 2 == 0 {
                K::Horizontal
            } else {
                K::Vertical
            },
            vec![c.refs[i]],
        )
        .unwrap();
    }
    g.set_polygon_diameter(c.id, 34.).unwrap();
    assert!(g.constraints.iter().all(|c| solver::satisfied(&g, c)));
}

#[test]
fn a_shared_corner_cannot_pull_the_centre() {
    let (mut g, mut ids, p) = sample(Outer, 6);
    let a = p.corners[0];
    let line = g
        .add_line(&mut ids, LineEnd::Shared(a), Point::new(40., 5.))
        .unwrap();
    g.set_polygon_lock(g.constraints[0].id, true).unwrap();
    g.add_constraint(&mut ids, K::Fixed, vec![Ref::Point(p.corners[2])])
        .unwrap();
    let before = g.clone();
    let _ = g.drag_control(line, ControlKey::Point(a), Point::new(-8., 31.));
    assert_eq!(g.point(p.center), before.point(p.center));
    assert_eq!(g.element(p.circle), before.element(p.circle));
    assert!(
        g.drag_control(p.circle, ControlKey::Circumference, Point::new(50., 2.))
            .is_err()
    );
    verify(&g, &p, Outer);
}

#[test]
#[ignore = "Measure constrained polygon drags alone in a release build."]
fn constrained_polygon_drag_times() {
    for case in ["Horizontal", "Distance", "Horizontal and Distance"] {
        let (mut base, mut ids, p) = sample(Inner, 64);
        let refs = base.constraints[0].refs.clone();
        let Ref::Element(side) = refs[1] else {
            unreachable!()
        };
        if case.contains("Horizontal") {
            base.add_constraint(&mut ids, K::Horizontal, vec![refs[17]])
                .unwrap();
        }
        if case.contains("Distance") {
            let a = p.corners[0];
            let b = p.corners[1];
            let d = base
                .point(a)
                .unwrap()
                .pos
                .distance(base.point(b).unwrap().pos);
            base.add_dimension(
                &mut ids,
                K::Distance(d),
                vec![Ref::Point(a), Ref::Point(b)],
                None,
            )
            .unwrap();
        }
        verify(&base, &p, Inner);
        for (name, id, point) in [
            ("corner", side, p.corners[0]),
            ("centre", p.circle, p.center),
        ] {
            let mut g = base.clone();
            let mut times = vec![];
            let mut refused = 0;
            let at = g.point(point).unwrap().pos;
            for i in 1..=101 {
                let t = i as f64 / 100.;
                let to = Point::new(at.x + t, at.y + t * 0.5);
                let start = Instant::now();
                let result = g.drag_control(id, ControlKey::Point(point), to);
                times.push(start.elapsed());
                if result.is_err() {
                    refused += 1;
                }
                verify(&g, &p, Inner);
            }
            times.sort();
            println!(
                "{case}, {name}: median {:?}, maximum {:?}, {refused} refusals",
                times[50], times[100]
            );
        }
    }
}

#[test]
#[ignore = "Compare the direct and numerical drags in release mode"]
fn compare_constrained_polygon_drags() {
    use solver::Var::*;
    let mut seed = 4408;
    let mut max_loss = 0_f64;
    let mut compared = 0;
    for i in 0..500 {
        let mode = if i % 2 == 0 { Inner } else { Outer };
        let n = 3 + (random(&mut seed) * 13.) as usize;
        let (mut g, mut ids, p) = sample(mode, n);
        let a = p.corners[0];
        let side = g.constraints[0].refs[1];
        let at = g.point(a).unwrap().pos;
        let line = g
            .add_line(&mut ids, LineEnd::Shared(a), Point::new(at.x, at.y + 10.))
            .unwrap();
        match (i / 2) % 5 {
            0 => {}
            1 => {
                let e = g.add_circle(&mut ids, Point::new(31., 2.), 10.).unwrap();
                g.add_constraint(
                    &mut ids,
                    K::Equal,
                    vec![Ref::Element(e), Ref::Element(p.circle)],
                )
                .unwrap();
            }
            2 => {
                let e = g
                    .add_circle(&mut ids, Point::new(at.x + 3., at.y + 5.), 3.)
                    .unwrap();
                g.add_constraint(
                    &mut ids,
                    K::Tangent,
                    vec![Ref::Element(line), Ref::Element(e)],
                )
                .unwrap();
            }
            3 => {
                let d = g.dimension_of(&[side]).unwrap();
                g.add_dimension(&mut ids, d.kind, d.refs, None).unwrap();
            }
            _ => {
                g.set_polygon_lock(g.constraints[0].id, true).unwrap();
                g.add_constraint(&mut ids, K::Fixed, vec![Ref::Point(p.center)])
                    .unwrap();
            }
        }
        let rules = solver::active(&g);
        for q in [a, p.center] {
            let pos = g.point(q).unwrap().pos;
            let to = Point::new(
                pos.x + random(&mut seed) * 6. - 3.,
                pos.y + random(&mut seed) * 6. - 3.,
            );
            let target = [(X(q), to.x), (Y(q), to.y)];
            let mut trial = g.clone();
            let mut numerical = g.clone();
            let first = solver::drag_attempts(&mut trial, &rules, &target, &[], None, true);
            let second = solver::drag_attempts(&mut numerical, &rules, &target, &[], None, false);
            if second.is_ok() {
                first.unwrap();
                let loss = trial.point(q).unwrap().pos.distance(to)
                    - numerical.point(q).unwrap().pos.distance(to);
                max_loss = max_loss.max(loss);
                compared += 1;
                assert!(loss <= 1e-6, "{i} {q:?} {loss}");
            }
        }
    }
    println!("{compared} successful numerical drags, maximum extra distance {max_loss} mm");
    assert!(compared >= 900);
}
