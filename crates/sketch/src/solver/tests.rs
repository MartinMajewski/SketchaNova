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
