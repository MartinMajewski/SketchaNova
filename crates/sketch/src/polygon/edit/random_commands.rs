//! Test each command on a copy of the same sketch. Keep the copy for Undo.
use super::*;
use crate::{ControlKey, polygon::verification::random};
use PolygonCircle::*;
use Ref::{Element as E, Point as P};

#[derive(Clone, Copy, Debug)]
enum Command {
    Diameter(f64),
    Circle(PolygonCircle),
    Sides(usize),
    Corner(Point),
    Centre(Point),
    Release,
}

fn apply(g: &mut Geometry, ids: &mut Ids, command: Command) -> Result<(), SketchError> {
    let c = &g.constraints[0];
    let p = Parts::read(g, &c.refs).unwrap();
    let E(side) = c.refs[1] else { unreachable!() };
    match command {
        Command::Diameter(d) => g.set_polygon_diameter(c.id, d),
        Command::Circle(m) => g.set_polygon_circle(c.id, m),
        Command::Sides(n) => g.set_polygon_sides(ids, c.id, n).map(|_| ()),
        Command::Corner(to) => g.drag_control(side, ControlKey::Point(p.corners[0]), to),
        Command::Centre(to) => g.drag_control(p.circle, ControlKey::Point(p.center), to),
        Command::Release => g.release_polygon(ids, c.id),
    }
}

// Use a different start for each numerical check. Keep the original pins and tangent contacts.
fn alternative(mut g: Geometry, mut ids: Ids, command: Command, offset: f64) -> bool {
    let mut rules = solver::active(&g);
    let c = &g.constraints[0];
    let id = c.id;
    let mut p = Parts::read(&g, &c.refs).unwrap();
    let K::Polygon { circle, .. } = c.kind else {
        unreachable!()
    };
    let center = g.point(p.center).unwrap().pos;
    let a = g.point(p.corners[0]).unwrap().pos;
    let mut r = g.shown_value(c).unwrap() / 2.;
    let mut exact = vec![(X(p.center), center.x), (Y(p.center), center.y)];
    let mut held = Vec::new();
    let mut n = p.corners.len();
    let turn = p.turn(&g).unwrap();
    match command {
        Command::Diameter(d) => {
            r = d / 2.;
            exact.push((Radius(p.circle), r));
        }
        Command::Circle(mode) => {
            r = r / circle.factor(n) * mode.factor(n);
            exact.push((Radius(p.circle), r));
            held.extend(p.corners.iter().copied().map(P));
            rules.remove(&id);
        }
        Command::Sides(count) => {
            n = count;
            exact.push((Radius(p.circle), r));
        }
        Command::Corner(to) => {
            exact.extend([(X(p.corners[0]), to.x), (Y(p.corners[0]), to.y)]);
        }
        Command::Centre(to) => {
            exact = vec![(X(p.center), to.x), (Y(p.center), to.y)];
        }
        Command::Release => panic!("A release must succeed"),
    }
    let theta = (a.y - center.y).atan2(a.x - center.x);
    let step = TAU.copysign(turn) / n as f64;
    let at = |i: usize, angle: f64| {
        let (sin, cos) = (theta + step * i as f64 + angle).sin_cos();
        let outer = r / circle.factor(n);
        Point::new(center.x + outer * cos, center.y + outer * sin)
    };
    if n != p.corners.len() {
        let positions: Vec<_> = (0..n).map(|i| at(i, 0.)).collect();
        g.resize_outline(&mut ids, id, &mut p, &positions).unwrap();
        rules.retain(|&id| g.constraint(id).is_some());
    }
    let mut start = vec![];
    for (i, &q) in p.corners.iter().enumerate() {
        let pos = at(i, offset);
        start.extend([(X(q), pos.x), (Y(q), pos.y)]);
    }
    solver::settle_with(
        &mut g,
        &rules,
        &[],
        &exact,
        &held,
        start,
        &mut solver::Budget::command(),
    )
    .is_ok()
}

#[test]
#[ignore = "Check 5000 sketches with connected lines and extra constraints in release mode"]
fn random_polygon_commands() {
    std::thread::scope(|scope| {
        for batch in 0..8 {
            scope.spawn(move || run_batch(batch));
        }
    });
}

fn run_batch(batch: usize) {
    let mut seed = 44008 + batch as u64;
    let mut refused = [0; 6];
    let mut exceptions = vec![];
    for case in batch * 625..(batch + 1) * 625 {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let mode = if random(&mut seed) < 0.5 {
            Inner
        } else {
            Outer
        };
        let n = 3 + (random(&mut seed) * 62.) as usize % 62;
        let r = 5. + random(&mut seed) * 25.;
        let (sin, cos) = (random(&mut seed) * TAU).sin_cos();
        let center = Point::new(random(&mut seed) * 50., random(&mut seed) * 50.);
        g.add_polygon(
            &mut ids,
            center,
            Point::new(center.x + r * cos, center.y + r * sin),
            n,
            mode,
        )
        .unwrap();
        let p = Parts::read(&g, &g.constraints[0].refs).unwrap();
        let a = p.corners[0];
        let b = p.corners[1];
        let at = g.point(a).unwrap().pos;
        let length = at.distance(g.point(b).unwrap().pos);
        let line = g
            .add_line(
                &mut ids,
                LineEnd::Shared(a),
                Point::new(at.x + length, at.y),
            )
            .unwrap();
        let side = g.constraints[0].refs[1];
        let mut choices = vec![0, 1, 2, 3, 4, 5];
        for _ in 0..1 + (random(&mut seed) * 3.) as usize % 3 {
            let index = (random(&mut seed) * choices.len() as f64) as usize % choices.len();
            let (kind, refs) = match choices.swap_remove(index) {
                0 => (K::Horizontal, vec![E(line)]),
                1 => (K::Equal, vec![E(line), side]),
                2 => {
                    let e = g
                        .add_circle(&mut ids, Point::new(at.x + 2., at.y + 3.), 3.)
                        .unwrap();
                    (K::Tangent, vec![E(line), E(e)])
                }
                3 => (K::Distance(length), vec![P(a), P(b)]),
                4 => (K::Radius(r), vec![E(p.circle)]),
                _ => (K::Fixed, vec![P(p.center)]),
            };
            g.add_constraint(&mut ids, kind, refs).unwrap();
        }
        g.sort_dimensions();
        assert!(
            g.constraints
                .iter()
                .all(|c| c.derived || solver::satisfied(&g, c))
        );
        let next_n = if n == 64 || (n > 3 && case % 2 == 0) {
            n - 1
        } else {
            n + 1
        };
        let commands = [
            Command::Diameter(2.2 * r),
            Command::Circle(if mode == Inner { Outer } else { Inner }),
            Command::Sides(next_n),
            Command::Corner(Point::new(at.x + 1., at.y + 0.5)),
            Command::Centre(Point::new(center.x + 1., center.y + 1.)),
            Command::Release,
        ];
        for (i, cmd) in commands.into_iter().enumerate() {
            let (mut trial, mut next) = (g.clone(), ids.clone());
            match apply(&mut trial, &mut next, cmd) {
                Ok(()) => {
                    for old in g.constraints.iter().filter(|c| c.has_effect()) {
                        if i == 5 && old.id == g.constraints[0].id {
                            continue;
                        }
                        let current = trial.constraint(old.id).unwrap();
                        assert!(
                            solver::satisfied(
                                &trial,
                                if old.id == g.constraints[0].id {
                                    current
                                } else {
                                    old
                                }
                            ),
                            "{case} {cmd:?} {current:?}"
                        );
                    }
                    assert!(
                        trial
                            .constraints
                            .iter()
                            .all(|c| c.derived || solver::satisfied(&trial, c)),
                        "{case} {cmd:?}"
                    );
                    if i == 5 {
                        assert_eq!(trial.points, g.points);
                        assert_eq!(trial.elements, g.elements);
                    }
                }
                Err(err) => {
                    refused[i] += 1;
                    assert_eq!((&trial, next.next), (&g, ids.next));
                    for angle in [0.37, -0.71, 1.23] {
                        if alternative(g.clone(), ids.clone(), cmd, angle) {
                            exceptions.push((case, cmd, angle, err.clone()));
                        }
                    }
                }
            }
        }
    }
    println!("Batch {batch}. Refusals {refused:?}. Exceptions {exceptions:?}");
    assert!(exceptions.is_empty());
}
