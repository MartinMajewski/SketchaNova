//! A drag of element rows is one change of a page (spec 032).
use crate::{ElementRef, Geometry, Id, Ids, Page, SketchError, projection};
use sketchanova_sketch::Ref;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveTarget {
    pub sketch: Id,
    pub profile: Option<Id>,
    /// The gap before the change, back to front.
    pub index: usize,
}

#[derive(Clone, Debug)]
pub struct MoveRequest {
    source: Id,
    /// The rows in drawing order, each with its parent profile, if any.
    rows: Vec<(Id, Option<Id>)>,
    pub target: MoveTarget,
}

pub struct Moved {
    pub page: Page,
    pub ids: Ids,
    pub selection: Vec<ElementRef>,
    pub dissolved: Vec<String>,
    pub removed: usize,
}

pub const SHARED_PROFILE: &str =
    "These elements are in more than one profile. Select the profile also.";

fn rows(g: &Geometry, profile: Option<Id>) -> Result<Vec<Id>, SketchError> {
    match profile {
        Some(id) => g.profile_rows(id),
        None => Ok(g.rows()),
    }
}

impl Page {
    /// Resolve the profile of each row once. The selection has no parent information.
    pub fn move_request(
        &self,
        dragged: ElementRef,
        profile: Option<Id>,
        selection: &[ElementRef],
        target: MoveTarget,
    ) -> Result<MoveRequest, SketchError> {
        let source = dragged.sketch;
        let g = &self
            .sketch(source)
            .ok_or(SketchError::NotFound(source))?
            .geometry;
        let selected = if selection.contains(&dragged) {
            selection
        } else {
            std::slice::from_ref(&dragged)
        };
        let index = g.index();
        let wanted: BTreeSet<_> = selected.iter().map(|r| r.element).collect();
        let mut parents = BTreeMap::new();
        for r in selected {
            let id = r.element;
            let e = index
                .element(id)
                .filter(|_| r.sketch == source)
                .ok_or(SketchError::NotFound(id))?;
            if e.link.is_some() {
                return Err(SketchError::ReadOnly(id));
            }
            if index.profiles_of(id).any(|p| wanted.contains(&p.id)) {
                continue;
            }
            let mut profiles = index.profiles_of(id).map(|p| p.id);
            let parent =
                if let Some(p) = profile.filter(|p| index.profiles_of(id).any(|e| e.id == *p)) {
                    Some(p)
                } else {
                    let one = profiles.next();
                    if profiles.next().is_some() {
                        return Err(SketchError::BadValue(SHARED_PROFILE));
                    }
                    one
                };
            parents.insert(id, parent);
        }
        let mut children = BTreeMap::<Id, Vec<_>>::new();
        for e in &g.elements {
            if let Some(&Some(p)) = parents.get(&e.id) {
                children.entry(p).or_default().push((e.id, Some(p)));
            }
        }
        let mut rows = Vec::new();
        for id in g.rows() {
            if parents.contains_key(&id) {
                rows.push((id, None));
            }
            rows.extend(children.remove(&id).unwrap_or_default());
        }
        Ok(MoveRequest {
            source,
            rows,
            target,
        })
    }

    /// Calculate the complete change before the user confirms it. Keep the original ids on error.
    pub fn moved(&self, ids: &Ids, request: &MoveRequest) -> Result<Moved, SketchError> {
        let source = request.source;
        let target = request.target;
        let (mut page, mut ids) = (self.clone(), ids.clone());
        let g = page.open_sketch(target.sketch)?;
        if let Some(p) = target.profile {
            self.check_element(ElementRef {
                sketch: target.sketch,
                element: p,
            })?;
        }
        let before = rows(g, target.profile)?;
        let behind = before.get(..target.index).ok_or(SketchError::BadValue(
            "The target element position is out of range.",
        ))?;
        let source_geometry = page.open_sketch(source)?;
        let mut parts = BTreeMap::<Id, Vec<Id>>::new();
        let mut moving = Vec::new();
        let index = source_geometry.index();
        for &(id, parent) in &request.rows {
            let e = index.element(id).ok_or(SketchError::NotFound(id))?;
            for &part in std::iter::once(&id).chain(e.members()) {
                let part = index.element(part).ok_or(SketchError::NotFound(part))?;
                if index.is_locked(part) {
                    return Err(SketchError::Refused(format!(
                        "The element \"{}\" is locked.",
                        part.name
                    )));
                }
                if part.link.is_some() {
                    return Err(SketchError::ReadOnly(part.id));
                }
            }
            if let Some(p) = parent
                && Some(p) != target.profile
            {
                parts.entry(p).or_default().push(id);
            }
            moving.push(id);
        }
        let changes = if parts.is_empty() {
            Default::default()
        } else {
            source_geometry.take_from_profiles(&parts)?
        };
        let mut removed = 0;
        let mut sources = BTreeSet::new();
        if source != target.sketch {
            let transfer = source_geometry.transfer(&mut ids, &moving)?;
            removed = transfer.removed;
            for id in &mut moving {
                if let Some(&copy) = transfer.copies.get(id) {
                    *id = copy;
                }
            }
            let moved = transfer.geometry;
            sources.extend(moved.points.iter().map(|p| Ref::Point(p.id)));
            sources.extend(moved.elements.iter().map(|e| Ref::Element(e.id)));
            let g = page.open_sketch(target.sketch)?;
            g.elements.extend(moved.elements);
            g.points.extend(moved.points);
            g.points.sort_by_key(|p| p.id);
            g.constraints.extend(moved.constraints);
        }
        let g = page.open_sketch(target.sketch)?;
        let after = rows(g, target.profile)?;
        let current: BTreeSet<_> = after.iter().copied().collect();
        let add: Vec<_> = moving
            .iter()
            .copied()
            .filter(|id| !current.contains(id))
            .collect();
        // Count the rows that stay behind the gap. A profile can become several
        // rows or one natural profile. A row in the selection can itself be the anchor.
        let mut back: BTreeSet<_> = behind.iter().copied().collect();
        for (row, old_profile) in changes.places {
            if back.contains(&old_profile) {
                back.insert(row);
            }
        }
        // The circle follows its profile. Keep the selection of the original rows.
        let mut order = moving.clone();
        if source != target.sketch && target.profile.is_none() {
            for &row in &moving {
                let Some(e) = g.element(row).filter(|e| e.is_composed()) else {
                    continue;
                };
                for c in &g.constraints {
                    if matches!(c.kind, crate::ConstraintKind::Polygon { .. })
                        && let [Ref::Element(circle), sides @ ..] = c.refs.as_slice()
                        && sides
                            .iter()
                            .all(|r| matches!(r,Ref::Element(id) if e.members().contains(id)))
                        && sources.contains(&Ref::Element(*circle))
                    {
                        order.retain(|id| id != circle);
                        if let Some(i) = order.iter().position(|&id| id == row) {
                            order.insert(i + 1, *circle);
                        }
                    }
                }
            }
        }
        place(g, &after, &order, &back, target.profile.is_some());
        let mut merged = Vec::new();
        if let Some(profile) = target.profile
            && !add.is_empty()
        {
            merged = g.add_to_profile(profile, &add)?;
        }
        if !sources.is_empty() {
            page.follow_move(source, target.sketch, &sources);
        }
        projection::retarget(&mut page.layers, target.sketch, &merged);
        page.refresh_projections();
        let selection = moving
            .into_iter()
            .map(|element| ElementRef {
                sketch: target.sketch,
                element,
            })
            .collect();
        Ok(Moved {
            page,
            ids,
            selection,
            dissolved: changes.dissolved,
            removed,
        })
    }

    /// A forbidden source stays as it was. The refresh marks the projection as lost.
    fn follow_move(&mut self, source: Id, target: Id, moved: &BTreeSet<Ref>) {
        let sketches: Vec<_> = self
            .sketches()
            .iter()
            .filter(|v| {
                v.sketch
                    .geometry
                    .projections
                    .iter()
                    .any(|p| p.source_sketch == source && moved.contains(&p.source))
            })
            .map(|v| v.sketch.id)
            .collect();
        for id in sketches {
            if !self.reaches(target, id)
                && let Some(sketch) = self.sketch_mut(id)
            {
                for p in &mut sketch.geometry.projections {
                    if p.source_sketch == source && moved.contains(&p.source) {
                        p.source_sketch = target;
                    }
                }
            }
        }
    }
}

/// Change only the slots of the target rows and the new rows. Projected elements stay in place.
fn place(g: &mut Geometry, rows: &[Id], moving: &[Id], back: &BTreeSet<Id>, in_profile: bool) {
    let moved: BTreeSet<_> = moving.iter().copied().collect();
    let mut order: Vec<_> = rows
        .iter()
        .copied()
        .filter(|id| !moved.contains(id))
        .collect();
    let gap = order.iter().filter(|id| back.contains(id)).count();
    // An edge that stays in another profile has no direct row in the sketch.
    let listed: BTreeSet<_> = rows.iter().copied().collect();
    order.splice(
        gap..gap,
        moving
            .iter()
            .copied()
            .filter(|id| in_profile || listed.contains(id)),
    );
    let mut positions = BTreeMap::new();
    let mut slots = Vec::new();
    for (i, e) in g.elements.iter().enumerate() {
        if listed.contains(&e.id) || (in_profile && moved.contains(&e.id)) {
            positions.insert(e.id, i);
            slots.push(i);
        }
    }
    for (slot, id) in slots.into_iter().zip(order) {
        if let Some(&from) = positions.get(&id) {
            positions.insert(g.elements[slot].id, from);
            g.elements.swap(slot, from);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Project, Shape, Sketch, TreeNode};
    use sketchanova_geom::Point;

    fn project() -> (Project, Id, Id, Id) {
        let mut p = Project::new("Moves");
        let a = p.pages[0].sketches()[0].sketch.id;
        let [b, c] = ["B", "C"].map(|name| {
            let s = Sketch::new(&mut p.ids, name);
            let id = s.id;
            p.pages[0].layers.push(TreeNode::Sketch(s));
            id
        });
        (p, a, b, c)
    }

    fn geometry(p: &mut Project, id: Id) -> &mut Geometry {
        &mut p.pages[0].sketch_mut(id).unwrap().geometry
    }

    fn line(p: &mut Project, s: Id, x: f64) -> Id {
        p.pages[0]
            .open_sketch(s)
            .unwrap()
            .add_line(&mut p.ids, Point::new(x, 0.), Point::new(x + 1., 0.))
            .unwrap()
    }

    fn circles(p: &mut Project, s: Id) -> [Id; 3] {
        [8., 4., 2.].map(|r| {
            p.pages[0]
                .open_sketch(s)
                .unwrap()
                .add_circle(&mut p.ids, Point::default(), r)
                .unwrap()
        })
    }

    fn profile(p: &mut Project, s: Id, ids: &[Id]) -> Id {
        p.pages[0].create_profile(&mut p.ids, s, ids).unwrap()
    }

    fn drag(
        p: &Project,
        source: Id,
        parent: Option<Id>,
        ids: &[Id],
        sketch: Id,
        profile: Option<Id>,
        index: usize,
    ) -> Result<Moved, SketchError> {
        let selection: Vec<_> = ids
            .iter()
            .map(|&element| ElementRef {
                sketch: source,
                element,
            })
            .collect();
        let target = MoveTarget {
            sketch,
            profile,
            index,
        };
        let page = &p.pages[0];
        let request = page.move_request(selection[0], parent, &selection, target)?;
        let result = page.moved(&p.ids, &request)?;
        let mut check = p.clone();
        check.pages[0] = result.page.clone();
        check.ids = result.ids.clone();
        check.validate().unwrap();
        Ok(result)
    }

    #[test]
    fn suspicion_3_the_circle_follows_the_polygon_at_the_drop_position() {
        let (mut p, a, b, _) = project();
        let row = p.pages[0]
            .open_sketch(a)
            .unwrap()
            .add_polygon(
                &mut p.ids,
                Point::default(),
                Point::new(10., 0.),
                6,
                crate::PolygonCircle::Outer,
            )
            .unwrap();
        let Ref::Element(circle) = geometry(&mut p, a).constraints[0].refs[0] else {
            unreachable!()
        };
        let [x, y] = [0., 3.].map(|v| line(&mut p, b, v));
        let out = drag(&p, a, None, &[row], b, None, 1).unwrap();
        assert_eq!(
            out.page.sketch(b).unwrap().geometry.rows(),
            [x, row, circle, y]
        );
    }

    #[test]
    fn a_dimension_keeps_its_value_and_position_in_the_target_sketch() {
        let (mut p, a, b, _) = project();
        let x = line(&mut p, a, 0.);
        let refs = geometry(&mut p, a)
            .dimension_of(&[Ref::Element(x)])
            .unwrap()
            .refs;
        let kind = crate::ConstraintKind::Distance(1.);
        p.pages[0]
            .add_dimension(&mut p.ids, a, kind.clone(), refs, Some([2., 3.]))
            .unwrap();
        let out = drag(&p, a, None, &[x], b, None, 0).unwrap();
        let g = &out.page.sketch(b).unwrap().geometry;
        assert_eq!(g.constraints.len(), 1);
        assert_eq!(g.constraints[0].kind, kind);
        assert_eq!(g.constraints[0].place, Some([2., 3.]));
    }

    #[test]
    fn selection_keeps_its_order_and_states_in_a_hidden_sketch() {
        let (mut p, a, b, _) = project();
        let [x, y, z] = [0., 3., 5.].map(|v| line(&mut p, a, v));
        let [u, v] = [7., 9.].map(|v| line(&mut p, b, v));
        let e = geometry(&mut p, a).element_mut(x).unwrap();
        e.visible = false;
        e.name = "Back".into();
        e.style.stroke_mm = 2.;
        p.pages[0].sketch_mut(b).unwrap().visible = false;
        let out = drag(&p, a, None, &[z, x], b, None, 1).unwrap();
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [y]);
        let g = &out.page.sketch(b).unwrap().geometry;
        assert_eq!(g.rows(), [u, x, z, v]);
        assert_eq!(g.element(x), geometry(&mut p, a).element(x));
        assert_eq!(out.selection[0].element, x);
        assert_eq!(
            drag(&p, a, None, &[z, x], a, None, 1)
                .unwrap()
                .page
                .sketch(a)
                .unwrap()
                .geometry
                .rows(),
            [x, z, y]
        );
    }

    #[test]
    fn projections_follow_or_lose_the_source_for_self_and_loop() {
        let (mut p, a, b, c) = project();
        let x = line(&mut p, a, 0.);
        let y = line(&mut p, c, 3.);
        let pt = geometry(&mut p, a).element(x).unwrap().shape.points()[0];
        for (target, r) in [
            (b, Ref::Element(x)),
            (c, Ref::Element(x)),
            (c, Ref::Point(pt)),
        ] {
            p.pages[0].project(&mut p.ids, target, a, r).unwrap();
        }
        let out = drag(&p, a, None, &[x], b, None, 0).unwrap();
        assert!(out.page.sketch(b).unwrap().geometry.projections[0].lost);
        assert!(
            out.page
                .sketch(c)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|q| q.source_sketch == b && !q.lost)
        );
        p.pages[0]
            .project(&mut p.ids, b, c, Ref::Element(y))
            .unwrap();
        let out = drag(&p, a, None, &[x], b, None, 0).unwrap();
        assert_eq!(out.page.lost_projections().len(), 3);
        let projected = geometry(&mut p, b).elements[0].id;
        assert!(matches!(
            drag(&p, b, None, &[projected], a, None, 0),
            Err(SketchError::ReadOnly(_))
        ));
    }

    #[test]
    fn shared_members_get_one_copy_and_a_selected_parent_takes_priority() {
        let (mut p, a, b, _) = project();
        let [x, y, z] = circles(&mut p, a);
        let ring = profile(&mut p, a, &[x, y]);
        let other = profile(&mut p, a, &[x, z]);
        geometry(&mut p, a).element_mut(ring).unwrap().fill = Some([3; 4]);
        let out = drag(&p, a, Some(ring), &[x, ring], b, None, 0).unwrap();
        let g = &out.page.sketch(b).unwrap().geometry;
        assert_eq!(out.selection.len(), 1);
        let r = g.element(ring).unwrap();
        assert_eq!(r.fill, Some([3; 4]));
        assert!(g.area(r).is_some());
        assert!(!r.members().contains(&x));
        assert_eq!(
            out.page
                .sketch(a)
                .unwrap()
                .geometry
                .element(other)
                .unwrap()
                .members(),
            [x, z]
        );
        let out = drag(&p, a, Some(ring), &[x], b, None, 0).unwrap();
        assert_ne!(out.selection[0].element, x);
        assert!(out.dissolved.is_empty());
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [y, other]);
        let single = line(&mut p, a, 10.);
        assert_eq!(
            drag(&p, a, None, &[single, x], b, None, 0).err(),
            Some(SketchError::BadValue(SHARED_PROFILE))
        );
    }

    #[test]
    fn a_gap_follows_the_last_shape_or_the_released_rows() {
        let (mut p, a, _, _) = project();
        let [x, y, z] = circles(&mut p, a);
        let ring = profile(&mut p, a, &[x, y]);
        for (gap, expected) in [(0, [y, x, z]), (1, [x, y, z])] {
            let out = drag(&p, a, Some(ring), &[y], a, None, gap).unwrap();
            assert!(out.dissolved.is_empty());
            assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), expected);
        }
        p.pages[0].add_to_profile(a, ring, &[z]).unwrap();
        let out = drag(&p, a, Some(ring), &[z], a, None, 1).unwrap();
        assert!(out.dissolved.is_empty());
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [ring, z]);
        let [u, v, w] = [1., 2., 3.].map(|x| line(&mut p, a, x));
        let chain = profile(&mut p, a, &[u, v, w]);
        let out = drag(&p, a, Some(chain), &[v], a, None, 2).unwrap();
        assert_eq!(out.dissolved.len(), 1);
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [ring, u, w, v]);
    }

    #[test]
    fn a_gap_between_two_profiles_follows_the_owner_of_a_shared_edge() {
        let (mut p, a, _, _) = project();
        let [x, y, z] = [1., 2., 3.].map(|x| line(&mut p, a, x));
        let first = profile(&mut p, a, &[x, y]);
        let second = profile(&mut p, a, &[y, z]);
        assert_eq!(geometry(&mut p, a).rows(), [first, second]);
        // Both profiles dissolve. The front profile gives the shared edge its position.
        let out = drag(&p, a, Some(first), &[x, z], a, None, 1).unwrap();
        assert_eq!(out.dissolved.len(), 2);
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [x, z, y]);
        geometry(&mut p, a).element_mut(second).unwrap().visible = false;
        let out = drag(&p, a, Some(first), &[x, z], a, None, 1).unwrap();
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [y, x, z]);
    }

    #[test]
    fn two_open_profiles_give_one_list_even_if_all_members_move() {
        let (mut p, a, b, _) = project();
        let [u, v, x, y] = [1., 2., 4., 5.].map(|x| line(&mut p, a, x));
        let first = profile(&mut p, a, &[u, v]);
        let second = profile(&mut p, a, &[x, y]);
        let out = drag(&p, a, Some(first), &[u, v, x], b, None, 0).unwrap();
        assert_eq!(out.dissolved.len(), 2);
        assert_eq!(out.page.sketch(a).unwrap().geometry.rows(), [y]);
        assert_eq!(out.page.sketch(b).unwrap().geometry.rows(), [u, v, x]);
        assert_eq!(
            p.pages[0]
                .remove_from_profile(a, second, &[x])
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn a_join_in_the_target_profile_does_not_count_as_a_removed_constraint() {
        let (mut p, a, _, _) = project();
        let [u, v, w] = [0., 1., 2.].map(|x| line(&mut p, a, x));
        let chain = profile(&mut p, a, &[u, v]);
        let g = p.pages[0].open_sketch(a).unwrap();
        let end = g.element(v).unwrap().shape.points()[1];
        let start = g.element(w).unwrap().shape.points()[0];
        assert_ne!(end, start);
        g.add_constraint(
            &mut p.ids,
            sketchanova_sketch::ConstraintKind::Coincident,
            vec![Ref::Point(end), Ref::Point(start)],
        )
        .unwrap();
        let out = drag(&p, a, None, &[w], a, Some(chain), 2).unwrap();
        let g = &out.page.sketch(a).unwrap().geometry;
        assert_eq!(
            g.element(v).unwrap().shape.points()[1],
            g.element(w).unwrap().shape.points()[0]
        );
        assert!(g.constraints.is_empty());
        assert_eq!(out.removed, 0);
    }

    #[test]
    fn add_and_reorder_keep_the_outline_and_retarget_joined_points() {
        let (mut p, a, b, c) = project();
        let u = line(&mut p, b, 0.);
        let v = line(&mut p, b, 1.);
        let chain = profile(&mut p, b, &[u, v]);
        for source in [a, b] {
            let mut p = p.clone();
            let x = line(&mut p, source, 2.);
            let end = geometry(&mut p, source).element(x).unwrap().shape.points()[0];
            p.pages[0]
                .project(&mut p.ids, c, source, Ref::Point(end))
                .unwrap();
            let out = drag(&p, source, None, &[x], b, Some(chain), 1).unwrap();
            let g = &out.page.sketch(b).unwrap().geometry;
            assert_eq!(g.profile_rows(chain).unwrap(), [u, x, v]);
            assert!(g.area(g.element(chain).unwrap()).is_none());
            let q = &out.page.sketch(c).unwrap().geometry.projections[0];
            assert_eq!(
                q.source,
                Ref::Point(g.element(v).unwrap().shape.points()[1])
            );
            assert!(!q.lost);
        }
        let rings = circles(&mut p, a);
        let ring = profile(&mut p, a, &rings);
        let out = drag(&p, a, Some(ring), &rings[..1], a, Some(ring), 3).unwrap();
        let g = &out.page.sketch(a).unwrap().geometry;
        assert_eq!(
            g.profile_rows(ring).unwrap(),
            [rings[1], rings[2], rings[0]]
        );
        let old = geometry(&mut p, a);
        assert_eq!(
            g.area(g.element(ring).unwrap()),
            old.area(old.element(ring).unwrap())
        );
    }

    #[test]
    fn locks_and_a_late_refusal_leave_every_part_unchanged() {
        let (mut p, a, b, _) = project();
        let u = line(&mut p, b, 0.);
        let v = line(&mut p, b, 1.);
        let chain = profile(&mut p, b, &[u, v]);
        let x = p.pages[0]
            .open_sketch(a)
            .unwrap()
            .add_line(&mut p.ids, Point::new(1., 0.), Point::new(1., 1.))
            .unwrap();
        let end = geometry(&mut p, a).element(x).unwrap().shape.points()[1];
        let point = p.pages[0]
            .open_sketch(a)
            .unwrap()
            .add_element(&mut p.ids, "Point", Shape::Point { p: end })
            .unwrap();
        let rings = circles(&mut p, a);
        let ring = profile(&mut p, a, &rings);
        let before = p.clone();
        for id in [x, point, ring] {
            assert!(drag(&p, a, None, &[id], b, Some(chain), 0).is_err());
            assert_eq!(p, before);
        }
        for sketch in [a, b] {
            let mut p = p.clone();
            p.pages[0].sketch_mut(sketch).unwrap().locked = true;
            assert!(drag(&p, a, None, &[x], b, None, 0).is_err());
        }
        for (s, id) in [(a, x), (a, ring), (a, rings[0]), (b, chain)] {
            let mut p = p.clone();
            geometry(&mut p, s).element_mut(id).unwrap().locked = true;
            assert!(drag(&p, a, None, &[x, ring], b, None, 0).is_err() || s == b);
            if s == b {
                assert!(drag(&p, a, None, &[rings[0]], b, Some(chain), 0).is_err());
            }
        }
    }
}
