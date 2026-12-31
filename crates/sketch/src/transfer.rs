//! Transfer between two sketches of the same project (spec 032).
use crate::{Geometry, Id, Ids, Ref, Shape, SketchError};
use std::collections::{BTreeMap, BTreeSet};

/// The parts for the target sketch. Only parts that also stay need new ids.
pub struct Transfer {
    pub geometry: Geometry,
    pub copies: BTreeMap<Id, Id>,
    pub removed: usize,
}

fn part(r: &Ref) -> Id {
    match *r {
        Ref::Point(id) | Ref::Element(id) => id,
    }
}

impl Geometry {
    /// Take the rows and their members out of this sketch. A member of another
    /// profile stays in this sketch. The target gets a copy of that member.
    pub fn transfer(&mut self, ids: &mut Ids, rows: &[Id]) -> Result<Transfer, SketchError> {
        self.editable(rows)?;
        let mut geometry = self.extract(rows);
        let elements: Vec<_> = geometry.elements.iter().map(|e| e.id).collect();
        self.editable(&elements)?;
        let mut moved: BTreeSet<_> = elements.into_iter().collect();
        let other_profiles = self.elements.iter().filter(|e| !moved.contains(&e.id));
        let shared: BTreeSet<_> = other_profiles
            .flat_map(|e| e.members().iter().copied())
            .collect();
        let stay = self
            .elements
            .iter()
            .filter(|e| !moved.contains(&e.id) || shared.contains(&e.id));
        let used: BTreeSet<_> = stay.flat_map(|e| e.shape.points()).collect();
        moved.extend(geometry.points.iter().map(|p| p.id));

        let mut next = ids.clone();
        let mut copies = BTreeMap::new();
        let mut copy = |id| {
            let new = Id(next.next);
            next.next = next.next.checked_add(1).ok_or(SketchError::BadValue(
                "The project has no space for new IDs.",
            ))?;
            copies.insert(id, new);
            Ok::<_, SketchError>(new)
        };
        for id in shared.union(&used) {
            if !moved.contains(id) {
                continue;
            }
            copy(*id)?;
            moved.remove(id);
        }
        let stays = |c: &crate::Constraint| c.refs.iter().all(|r| !moved.contains(&part(r)));
        for c in geometry.constraints.iter_mut().filter(|c| stays(c)) {
            c.id = copy(c.id)?;
        }
        let target = |id: &Id| copies.get(id).copied().unwrap_or(*id);
        for p in &mut geometry.points {
            p.id = target(&p.id);
        }
        for e in &mut geometry.elements {
            e.id = target(&e.id);
            let points: Vec<_> = e.shape.points().iter().map(target).collect();
            e.shape = e
                .shape
                .with_points(&points)
                .ok_or(SketchError::NotFound(e.id))?;
            if let Shape::Profile { elements } = &mut e.shape {
                for id in elements {
                    *id = target(id);
                }
            }
        }
        let mut transferred = BTreeSet::new();
        for c in &mut geometry.constraints {
            transferred.insert(c.id);
            for r in &mut c.refs {
                match r {
                    Ref::Point(id) | Ref::Element(id) => *id = target(id),
                }
            }
        }
        let mut source = self.clone();
        let mut removed = 0;
        source.constraints.retain(|c| {
            let keep = stays(c);
            if !keep && !transferred.contains(&c.id) {
                removed += 1;
            }
            keep
        });
        source.elements.retain(|e| !moved.contains(&e.id));
        source.points.retain(|p| !moved.contains(&p.id));
        source.release_parts(&mut next, self, &moved)?;
        *self = source;
        *ids = next;
        Ok(Transfer {
            geometry,
            copies,
            removed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ConstraintKind::{Fixed, Parallel};
    use sketchanova_geom::Point;

    #[test]
    fn common_points_and_their_constraints_get_one_copy() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let [a, b, c, d] =
            [0., 1., 2., 3.].map(|x| g.add_point(&mut ids, Point::new(x, 0.)).unwrap());
        let [x, y, z] = [(a, b), (b, c), (b, d)].map(|(a, b)| {
            g.add_element(&mut ids, "line", Shape::Line { a, b })
                .unwrap()
        });
        let fixed = g
            .add_constraint(&mut ids, Fixed, vec![Ref::Point(b)])
            .unwrap();
        let together = g
            .add_constraint(&mut ids, Parallel, vec![Ref::Element(x), Ref::Element(y)])
            .unwrap();
        g.add_constraint(&mut ids, Parallel, vec![Ref::Element(x), Ref::Element(z)])
            .unwrap();
        let t = g.transfer(&mut ids, &[x, y]).unwrap();
        assert_eq!(t.removed, 1);
        assert_eq!(g.rows(), [z]);
        assert_eq!(g.constraints.len(), 1);
        assert!(g.constraint(fixed).is_some());
        assert_eq!(
            t.geometry.constraint(t.copies[&fixed]).unwrap().refs,
            [Ref::Point(t.copies[&b])]
        );
        assert!(t.geometry.constraint(together).is_some());
        assert_eq!(
            t.geometry.element(x).unwrap().shape.points(),
            [a, t.copies[&b]]
        );
        assert_eq!(
            t.geometry.element(y).unwrap().shape.points(),
            [t.copies[&b], c]
        );
        assert_eq!(
            g.point(b).unwrap().pos,
            t.geometry.point(t.copies[&b]).unwrap().pos
        );
    }
}
