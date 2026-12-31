//! Projections between the sketches of one page (data-model.md `Projection`, research D6).
use crate::{Ids, Page, TreeNode};
use sketchanova_geom::Point;
use sketchanova_sketch::{Geometry, Id, Ref, Shape, SketchError};
use std::collections::BTreeSet;

/// The positions and the shape that a projection of `source` copies, or `None` if the source
/// is gone (research D16).
fn source_geometry(geometry: &Geometry, source: Ref) -> Option<(Vec<Point>, Option<Shape>)> {
    match source {
        Ref::Point(id) => Some((vec![geometry.point(id)?.pos], None)),
        Ref::Element(id) => {
            let shape = &geometry.element(id)?.shape;
            // A profile has no geometry of its own (spec 019).
            if matches!(shape, Shape::Profile { .. }) {
                return None;
            }
            let at = shape
                .points()
                .iter()
                .map(|&p| geometry.point(p).map(|p| p.pos))
                .collect::<Option<Vec<_>>>()?;
            Some((at, Some(shape.clone())))
        }
    }
}

type SourceGeometry = Option<(Vec<Point>, Option<Shape>)>;

/// Changes the source of each projection of a removed point: `merged` has the removed points of
/// the sketch `source` with their replacements.
pub(crate) fn retarget(nodes: &mut [TreeNode], source: Id, merged: &[(Id, Id)]) {
    for node in nodes {
        match node {
            TreeNode::Sketch(l) => {
                for p in l.geometry.projections.iter_mut() {
                    if p.source_sketch == source
                        && let Some(&(_, keep)) = merged
                            .iter()
                            .find(|(gone, _)| p.source == Ref::Point(*gone))
                    {
                        p.source = Ref::Point(keep);
                    }
                }
            }
            TreeNode::Group(g) => retarget(&mut g.children, source, merged),
        }
    }
}

impl Page {
    /// Projects a point or an element of `source_sketch` into the sketch `target`
    /// (FR-018, FR-019).
    pub fn project(
        &mut self,
        ids: &mut Ids,
        target: Id,
        source_sketch: Id,
        source: Ref,
    ) -> Result<Id, SketchError> {
        self.can_project_from(target, source_sketch)?;
        let s = self
            .sketch(source_sketch)
            .ok_or(SketchError::NotFound(source_sketch))?;
        let (at, shape) =
            source_geometry(&s.geometry, source).ok_or(SketchError::UnknownRef(source))?;
        let name = s.geometry.ref_name(source);
        let sketch = self
            .sketch_mut(target)
            .ok_or(SketchError::NotFound(target))?;
        sketch
            .geometry
            .add_projection(ids, source_sketch, source, &at, shape.as_ref(), name)
    }

    /// The checks of [`Page::project`] that do not depend on the source part: refuses the same
    /// sketch (FR-025), a locked target, and a loop of projections (FR-024). Changes nothing.
    pub fn can_project_from(&self, target: Id, source_sketch: Id) -> Result<(), SketchError> {
        if target == source_sketch {
            return Err(SketchError::SameSketch);
        }
        let views = self.sketches();
        let t = views
            .iter()
            .find(|v| v.sketch.id == target)
            .ok_or(SketchError::NotFound(target))?;
        if t.locked {
            return Err(SketchError::LockedSketch);
        }
        if self.sketch(source_sketch).is_none() {
            return Err(SketchError::NotFound(source_sketch));
        }
        if self.reaches(source_sketch, target) {
            return Err(SketchError::Cycle);
        }
        Ok(())
    }

    /// True if `from` projects from `to`, directly or through other sketches (depth-first).
    pub(crate) fn reaches(&self, from: Id, to: Id) -> bool {
        let mut stack = vec![from];
        let mut seen = Vec::new();
        while let Some(id) = stack.pop() {
            if id == to {
                return true;
            }
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            if let Some(l) = self.sketch(id) {
                stack.extend(l.geometry.projections.iter().map(|p| p.source_sketch));
            }
        }
        false
    }

    /// Removes a projection, its parts and the constraints that bind them. The source does not
    /// change.
    /// A locked target sketch or a locked group above it refuses this.
    pub fn remove_projection(&mut self, target: Id, id: Id) -> Result<(), SketchError> {
        self.check_node(target)?;
        self.sketch_mut(target)
            .ok_or(SketchError::NotFound(target))?
            .geometry
            .remove_projection(id)
    }

    /// Copies the source positions into all projections of the page, or marks them lost.
    /// The visible and locked states of the source do not matter. Returns true on a change.
    pub fn refresh_projections(&mut self) -> bool {
        // Each sketch with the sources that are not up to date. A sketch waits for all of them, so
        // its points get their new positions together. There are no loops (FR-024).
        let views = self.sketches();
        let ids: BTreeSet<Id> = views.iter().map(|v| v.sketch.id).collect();
        let mut waiting: Vec<(Id, bool, BTreeSet<Id>)> = views
            .iter()
            .map(|v| {
                let projections = v.sketch.geometry.projections.iter();
                let sources = projections.map(|p| p.source_sketch);
                let sources = sources.filter(|s| ids.contains(s)).collect();
                (v.sketch.id, v.locked, sources)
            })
            .collect();
        let mut any = false;
        while !waiting.is_empty() {
            let ready = waiting.iter().position(|w| w.2.is_empty());
            let (sketch, locked, _) = waiting.remove(ready.unwrap_or(0));
            for w in &mut waiting {
                w.2.remove(&sketch);
            }
            let Some(target) = self.sketch(sketch) else {
                continue;
            };
            let updates: Vec<(Id, SourceGeometry)> = target
                .geometry
                .projections
                .iter()
                .map(|p| {
                    let source = self.sketch(p.source_sketch);
                    let at = source.and_then(|s| source_geometry(&s.geometry, p.source));
                    (p.id, at)
                })
                .collect();
            let Some(target) = self.sketch_mut(sketch) else {
                continue;
            };
            if updates.is_empty() {
                continue;
            }
            let before = target.geometry.projection_state();
            let mut moved = Vec::new();
            for (id, at) in updates {
                let at = at.as_ref().map(|(p, s)| (p.as_slice(), s.as_ref()));
                any |= target.geometry.update_projection(id, at, &mut moved);
            }
            // A locked sketch keeps its own points (spec 030, FR-014).
            if !locked && !moved.is_empty() {
                target.geometry.follow_projected(&moved, &before);
            }
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Sketch, TreeNode};
    use sketchanova_sketch::ConstraintKind;

    /// A page with sketches A (a line) and B (empty), and the line id.
    fn page() -> (Page, Ids, Id, Id, Id) {
        let mut ids = Ids::default();
        let mut page = Page::new(&mut ids, "p");
        let mut a = Sketch::new(&mut ids, "A");
        let p0 = a
            .geometry
            .add_point(&mut ids, Point::new(0.0, 0.0))
            .unwrap();
        let p1 = a
            .geometry
            .add_point(&mut ids, Point::new(10.0, 0.0))
            .unwrap();
        let line = a
            .geometry
            .add_element(&mut ids, "Edge", Shape::Line { a: p0, b: p1 })
            .unwrap();
        let b = Sketch::new(&mut ids, "B");
        let (aid, bid) = (a.id, b.id);
        page.layers = vec![TreeNode::Sketch(a), TreeNode::Sketch(b)];
        (page, ids, aid, bid, line)
    }

    fn line_of(page: &Page, sketch: Id, pr: Id) -> Vec<Point> {
        let s = &page.sketch(sketch).unwrap().geometry;
        s.projection_points(pr)
            .iter()
            .map(|&p| s.point(p).unwrap().pos)
            .collect()
    }

    #[test]
    fn projection_follows_its_source() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let first = page
            .sketch(a)
            .unwrap()
            .geometry
            .element(line)
            .unwrap()
            .shape
            .points()[0];
        page.sketch_mut(a)
            .unwrap()
            .geometry
            .move_point(first, Point::new(5.0, 5.0))
            .unwrap();
        assert!(page.refresh_projections());
        assert_eq!(
            line_of(&page, b, pr),
            [Point::new(5.0, 5.0), Point::new(10.0, 0.0)]
        );
        assert!(!page.refresh_projections());
    }

    #[test]
    fn projected_parts_are_read_only_and_take_constraints() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.sketch_mut(b).unwrap().geometry;
        let pts = s.projection_points(pr);
        let el = s.elements[0].id;
        let before = s.clone();
        assert_eq!(
            s.move_point(pts[0], Point::new(1.0, 1.0)),
            Err(SketchError::ReadOnly(pts[0]))
        );
        assert_eq!(
            s.delete_element(&mut sketchanova_sketch::Ids::default(), el),
            Err(SketchError::ReadOnly(el))
        );
        let q = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        assert_eq!(
            s.add_element(&mut ids, "x", Shape::Line { a: q, b: pts[0] }),
            Err(SketchError::ReadOnly(pts[0]))
        );
        s.points.retain(|p| p.id != q);
        assert_eq!(*s, before);
        let c = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        let circle = s
            .add_element(
                &mut ids,
                "Hole",
                Shape::Circle {
                    center: c,
                    radius: 1.0,
                },
            )
            .unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Distance(4.0),
            vec![Ref::Point(c), Ref::Element(el)],
        )
        .unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Tangent,
            vec![Ref::Element(el), Ref::Element(circle)],
        )
        .unwrap();
    }

    /// Spec 030, FR-004 and FR-014.
    #[test]
    fn a_circle_snaps_to_a_projected_end_and_follows_it() {
        let (mut page, mut ids, a, b, line) = page();
        page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let near = Point::new(10.1, 0.0);
        assert!(matches!(
            page.snap_end(near, 0.5, b, false),
            Some((_, None))
        ));
        let (at, end) = page.snap_end(near, 0.5, b, true).unwrap();
        assert_eq!(at, Point::new(10.0, 0.0));
        let end = sketchanova_sketch::LineEnd::Shared(end.unwrap());
        let mut circles = Vec::new();
        for _ in 0..2 {
            let s = &mut page.sketch_mut(b).unwrap().geometry;
            circles.push(s.add_circle(&mut ids, end, 2.0).unwrap());
        }
        let center = |page: &Page, i: usize| {
            let s = &page.sketch(b).unwrap().geometry;
            let id = s.element(circles[i]).unwrap().shape.points()[0];
            s.point(id).unwrap().pos
        };
        // Only the option finds a centre.
        let s = &mut page.sketch_mut(b).unwrap().geometry;
        s.element_mut(circles[1]).unwrap().locked = true;
        let s = &mut page.sketch_mut(a).unwrap().geometry;
        s.add_circle(&mut ids, Point::new(50.0, 50.0), 2.0).unwrap();
        let middle = Point::new(50.0, 50.1);
        assert_eq!(page.snap_end(middle, 0.5, a, false), None);
        assert!(page.snap_end(middle, 0.5, a, true).is_some());

        let s = &mut page.sketch_mut(a).unwrap().geometry;
        let end = s.element(line).unwrap().shape.ends().unwrap()[1];
        s.move_point(end, Point::new(20.0, 5.0)).unwrap();
        assert!(page.refresh_projections());
        assert_eq!(center(&page, 0), Point::new(20.0, 5.0));
        assert_eq!(center(&page, 1), Point::new(10.0, 0.0));
        assert!(!page.refresh_projections());
    }

    /// Spec 030, FR-014: review findings 1 and 2. The first end moves to the old position of the
    /// second end, so the ends cannot follow one after the other.
    #[test]
    fn a_line_between_two_projected_points_follows_in_one_move() {
        for locked in [false, true] {
            let (mut page, mut ids, a, b, line) = page();
            let ends = page.sketch(a).unwrap().geometry.element(line).unwrap();
            let ends = ends.shape.ends().unwrap();
            let s = &mut page.sketch_mut(b).unwrap().geometry;
            let (from, to) = (Point::new(0.0, 0.0), Point::new(10.0, 0.0));
            let own = s.add_line(&mut ids, from, to).unwrap();
            let own = s.element(own).unwrap().shape.ends().unwrap();
            // Two projections, one for each end.
            for i in 0..2 {
                let pr = page.project(&mut ids, b, a, Ref::Point(ends[i])).unwrap();
                let s = &mut page.sketch_mut(b).unwrap().geometry;
                let refs = vec![Ref::Point(s.projection_points(pr)[0]), Ref::Point(own[i])];
                s.add_constraint(&mut ids, ConstraintKind::Coincident, refs)
                    .unwrap();
            }
            page.sketch_mut(b).unwrap().locked = locked;
            let new = [Point::new(10.0, 0.0), Point::new(20.0, 0.0)];
            let s = &mut page.sketch_mut(a).unwrap().geometry;
            s.move_points(&[(ends[0], new[0]), (ends[1], new[1])])
                .unwrap();
            assert!(page.refresh_projections());
            assert!(!page.refresh_projections());
            let s = &page.sketch(b).unwrap().geometry;
            let expected = if locked { [from, to] } else { new };
            assert_eq!(own.map(|id| s.point(id).unwrap().pos), expected);
        }
    }

    /// Spec 030, FR-014: second review, findings 2 and 3. One end comes through a third sketch,
    /// and a different line cannot follow.
    #[test]
    fn a_line_follows_through_two_paths_and_beside_an_impossible_line() {
        let (mut page, mut ids, a, b, line) = page();
        let c = Sketch::new(&mut ids, "C");
        let cid = c.id;
        // The target is before its source in the tree.
        page.layers.insert(0, TreeNode::Sketch(c));
        let ends = page.sketch(a).unwrap().geometry.element(line).unwrap();
        let ends = ends.shape.ends().unwrap();
        let s = &mut page.sketch_mut(a).unwrap().geometry;
        let other = s.add_point(&mut ids, Point::new(30.0, 0.0)).unwrap();
        let mut project = |page: &mut Page, to, from, p| {
            let pr = page.project(&mut ids, to, from, Ref::Point(p)).unwrap();
            page.sketch(to).unwrap().geometry.projection_points(pr)[0]
        };
        let left = project(&mut page, cid, a, ends[0]);
        let middle = project(&mut page, b, a, ends[1]);
        let right = project(&mut page, cid, b, middle);
        let blocked = project(&mut page, cid, a, other);
        let s = &mut page.sketch_mut(cid).unwrap().geometry;
        let mut own = |x: f64| {
            let (from, to) = (Point::new(x, 0.0), Point::new(x + 10.0, 0.0));
            let e = s.add_line(&mut ids, from, to).unwrap();
            s.element(e).unwrap().shape.ends().unwrap()
        };
        let (first, second) = (own(0.0), own(30.0));
        for (a, b) in [(left, first[0]), (right, first[1]), (blocked, second[0])] {
            let refs = vec![Ref::Point(a), Ref::Point(b)];
            s.add_constraint(&mut ids, ConstraintKind::Coincident, refs)
                .unwrap();
        }
        let to = [10.0, 20.0, 40.0].map(|x| Point::new(x, 0.0));
        let s = &mut page.sketch_mut(a).unwrap().geometry;
        s.move_points(&[(ends[0], to[0]), (ends[1], to[1]), (other, to[2])])
            .unwrap();
        assert!(page.refresh_projections());
        assert!(!page.refresh_projections());
        let s = &page.sketch(cid).unwrap().geometry;
        let at = |id| s.point(id).unwrap().pos;
        assert_eq!(first.map(at), [to[0], to[1]]);
        assert_eq!(at(second[0]), Point::new(30.0, 0.0));
    }

    #[test]
    fn source_delete_marks_lost_and_keeps_the_rest() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.sketch_mut(b).unwrap().geometry;
        let el = s.elements[0].id;
        let c = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Distance(4.0),
            vec![Ref::Point(c), Ref::Element(el)],
        )
        .unwrap();
        page.sketch_mut(a)
            .unwrap()
            .geometry
            .delete_element(&mut sketchanova_sketch::Ids::default(), line)
            .unwrap();
        assert!(page.refresh_projections());
        let s = &page.sketch(b).unwrap().geometry;
        assert!(s.projections[0].lost);
        assert_eq!(s.constraints.len(), 1);
        assert_eq!(
            line_of(&page, b, pr),
            [Point::new(0.0, 0.0), Point::new(10.0, 0.0)]
        );
    }

    #[test]
    fn same_sketch_cycle_locked_and_unknown_sources_are_refused() {
        let (mut page, mut ids, a, b, line) = page();
        let before = page.clone();
        let e = Ref::Element(line);
        assert_eq!(
            page.project(&mut ids, a, a, e),
            Err(SketchError::SameSketch)
        );
        page.project(&mut ids, b, a, e).unwrap();
        let projected = page.sketch(b).unwrap().geometry.elements[0].id;
        let snapshot = page.clone();
        assert_eq!(
            page.project(&mut ids, a, b, Ref::Element(projected)),
            Err(SketchError::Cycle)
        );
        assert_eq!(page, snapshot);
        page.sketch_mut(a).unwrap().locked = true;
        assert_eq!(
            page.project(&mut ids, a, b, Ref::Element(projected)),
            Err(SketchError::LockedSketch)
        );
        let mut page = before;
        let p = page.sketch(a).unwrap().geometry.points[0].id;
        assert_eq!(
            page.project(&mut ids, b, a, Ref::Point(Id(999))),
            Err(SketchError::UnknownRef(Ref::Point(Id(999))))
        );
        // A point projection owns one point and no element.
        let pp = page.project(&mut ids, b, a, Ref::Point(p)).unwrap();
        let s = &page.sketch(b).unwrap().geometry;
        assert_eq!(s.projection_points(pp).len(), 1);
        assert!(s.elements.is_empty());
    }

    /// Each shape kind follows the positions and the values of its source (FR-018, FR-019).
    #[test]
    fn each_shape_kind_follows_its_source() {
        let (mut page, mut ids, a, b, _) = page();
        let s = &mut page.sketch_mut(a).unwrap().geometry;
        let [c, p1, p2] =
            [20.0, 25.0, 20.0].map(|x| s.add_point(&mut ids, Point::new(x, 1.0)).unwrap());
        let p2 = {
            s.move_point(p2, Point::new(20.0, 6.0)).unwrap();
            p2
        };
        let shapes = [
            Shape::Point { p: c },
            Shape::Circle {
                center: c,
                radius: 3.0,
            },
            Shape::Arc {
                center: c,
                start: p1,
                end: p2,
            },
            Shape::Polygon {
                center: c,
                radius: 4.0,
                sides: 6,
                rotation_deg: 0.0,
            },
        ];
        let sources: Vec<Id> = shapes
            .into_iter()
            .map(|sh| s.add_element(&mut ids, "e", sh).unwrap())
            .collect();
        let mut projections = Vec::new();
        for r in sources
            .iter()
            .map(|&e| Ref::Element(e))
            .chain([Ref::Point(p1)])
        {
            projections.push(page.project(&mut ids, b, a, r).unwrap());
        }
        // Move the shared centre and change all values.
        let s = &mut page.sketch_mut(a).unwrap().geometry;
        s.move_point(c, Point::new(-7.0, 2.0)).unwrap();
        s.move_point(p1, Point::new(9.0, 9.0)).unwrap();
        for (&e, sh) in sources.iter().zip([
            None,
            Some(Shape::Circle {
                center: c,
                radius: 5.0,
            }),
            None,
            Some(Shape::Polygon {
                center: c,
                radius: 8.0,
                sides: 5,
                rotation_deg: 30.0,
            }),
        ]) {
            if let Some(sh) = sh {
                s.set_shape(e, sh).unwrap();
            }
        }
        assert!(page.refresh_projections());
        let src = &page.sketch(a).unwrap().geometry;
        let dst = &page.sketch(b).unwrap().geometry;
        for (&e, &pr) in sources.iter().zip(&projections) {
            let copy = dst.elements.iter().find(|x| x.link == Some(pr)).unwrap();
            let original = src.element(e).unwrap();
            assert_eq!(
                dst.resolve(copy),
                src.resolve(original),
                "{}",
                copy.shape.kind()
            );
            assert!(!dst.projections.iter().any(|p| p.lost));
        }
        let point = dst.projection_points(projections[4]);
        assert_eq!(dst.point(point[0]).unwrap().pos, Point::new(9.0, 9.0));
    }

    #[test]
    fn remove_projection_removes_its_parts_and_not_the_source() {
        let (mut page, mut ids, a, b, line) = page();
        let source = page.sketch(a).unwrap().clone();
        let empty = page.sketch(b).unwrap().geometry.clone();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.sketch_mut(b).unwrap().geometry;
        let el = s.elements[0].id;
        s.add_constraint(&mut ids, ConstraintKind::Horizontal, vec![Ref::Element(el)])
            .unwrap();
        page.remove_projection(b, pr).unwrap();
        assert_eq!(page.sketch(b).unwrap().geometry, empty);
        assert_eq!(page.sketch(a).unwrap(), &source);
    }

    #[test]
    fn hidden_locked_source_still_updates() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let l = page.sketch_mut(a).unwrap();
        l.visible = false;
        l.locked = true;
        let p0 = l.geometry.points[0].id;
        l.geometry.move_point(p0, Point::new(-1.0, 0.0)).unwrap();
        assert!(page.refresh_projections());
        assert_eq!(line_of(&page, b, pr)[0], Point::new(-1.0, 0.0));
    }

    #[test]
    fn chained_projections_update_in_one_refresh() {
        let (mut page, mut ids, a, b, line) = page();
        let c = Sketch::new(&mut ids, "C");
        let cid = c.id;
        page.layers.push(TreeNode::Sketch(c));
        page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let mid = page.sketch(b).unwrap().geometry.elements[0].id;
        let pc = page.project(&mut ids, cid, b, Ref::Element(mid)).unwrap();
        let l = page.sketch_mut(a).unwrap();
        let p0 = l.geometry.points[0].id;
        l.geometry.move_point(p0, Point::new(2.0, 2.0)).unwrap();
        page.refresh_projections();
        assert_eq!(line_of(&page, cid, pc)[0], Point::new(2.0, 2.0));
    }

    #[test]
    fn the_snap_uses_the_visible_end_of_an_old_arc() {
        let mut project = crate::Project::new("t");
        let crate::Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let geometry = &mut page.sketch_mut(sketch).unwrap().geometry;
        let [center, start, end] = [(0.0, 0.0), (10.0, 0.0), (0.0, 20.0)]
            .map(|(x, y)| geometry.add_point(ids, Point::new(x, y)).unwrap());
        geometry
            .add_element(ids, "A", Shape::Arc { center, start, end })
            .unwrap();
        // The stored end is beside the circle, so the line gets its own point.
        let (at, own) = page
            .snap_end(Point::new(0.1, 10.1), 0.5, sketch, false)
            .unwrap();
        assert!(at.distance(Point::new(0.0, 10.0)) < 1e-9 && own.is_none());
        assert_eq!(
            page.snap_end(Point::new(0.0, 20.0), 0.5, sketch, false),
            None
        );
        assert_eq!(
            page.snap_end(Point::new(10.0, 0.0), 0.5, sketch, false),
            Some((Point::new(10.0, 0.0), Some(start)))
        );
    }

    #[test]
    fn a_projection_follows_a_joined_point() {
        let mut project = crate::Project::new("t");
        let crate::Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let a = page.sketches()[0].sketch.id;
        let sketch = crate::Sketch::new(ids, "B");
        let b = sketch.id;
        page.layers.push(TreeNode::Sketch(sketch));
        let geometry = &mut page.sketch_mut(a).unwrap().geometry;
        let one = geometry
            .add_line(ids, Point::new(0.0, 0.0), Point::new(10.0, 0.0))
            .unwrap();
        let two = geometry
            .add_line(ids, Point::new(12.0, 0.0), Point::new(20.0, 0.0))
            .unwrap();
        let gone = geometry.element(two).unwrap().shape.ends().unwrap()[0];
        page.project(ids, b, a, Ref::Point(gone)).unwrap();

        page.sketch_mut(a).unwrap().locked = true;
        assert_eq!(
            page.join(&mut sketchanova_sketch::Ids::default(), a, &[one, two]),
            Err(SketchError::LockedSketch)
        );
        page.sketch_mut(a).unwrap().locked = false;
        page.join(&mut sketchanova_sketch::Ids::default(), a, &[one, two])
            .unwrap();
        let s = &page.sketch(b).unwrap().geometry;
        assert!(!s.projections[0].lost);
        assert_eq!(s.points[0].pos, Point::new(10.0, 0.0));

        // An own end is used again. A projected end gives only its position.
        let near = Point::new(10.2, 0.1);
        let (at, end) = page.snap_end(near, 0.5, a, false).unwrap();
        assert_eq!(at, Point::new(10.0, 0.0));
        assert!(end.is_some());
        assert_eq!(page.snap_end(near, 0.1, a, false), None);
        page.project(ids, b, a, Ref::Element(one)).unwrap();
        assert_eq!(page.snap_end(near, 0.5, b, false), Some((at, None)));
        project.validate().unwrap();
    }
}

#[cfg(test)]
#[test]
fn review_4_projections_keep_contact() {
    use crate::{ConstraintCommand, Project, Sketch, TreeNode};
    use sketchanova_sketch::{Ref::Element as E, Shape};
    let mut project = Project::new("Test");
    let ids = &mut project.ids;
    let page = &mut project.pages[0];
    let source = page.sketches()[0].sketch.id;
    let sketch = Sketch::new(ids, "Target");
    let target = sketch.id;
    page.layers.push(TreeNode::Sketch(sketch));
    let g = &mut page.sketch_mut(source).unwrap().geometry;
    let l = g
        .add_line(ids, Point::default(), Point::new(20., 0.))
        .unwrap();
    let c = g.add_circle(ids, Point::new(50., 0.), 10.).unwrap();
    for id in [l, c] {
        page.project(ids, target, source, E(id)).unwrap();
    }
    let g = &mut page.sketch_mut(target).unwrap().geometry;
    let (pl, pc) = (g.elements[0].id, g.elements[1].id);
    let a = g.add_circle(ids, Point::new(10., 3.), 3.).unwrap();
    let b = g.add_circle(ids, Point::new(56., 0.), 4.).unwrap();
    let center = g.add_point(ids, Point::new(16., 3.)).unwrap();
    let start = g.add_point(ids, Point::new(19., 3.)).unwrap();
    let end = g.add_point(ids, Point::new(16., 6.)).unwrap();
    let arc = g
        .add_element(ids, "Arc", Shape::Arc { center, start, end })
        .unwrap();
    for (x, y) in [(pl, a), (pl, arc), (pc, b)] {
        page.constrain(ids, target, ConstraintCommand::Tangent, &[E(x), E(y)])
            .unwrap();
    }
    let g = &mut page.sketch_mut(source).unwrap().geometry;
    let [u, v] = g.element(l).unwrap().shape.ends().unwrap();
    g.move_points(&[(u, Point::new(0., 10.)), (v, Point::new(20., 10.))])
        .unwrap();
    g.set_shape(
        c,
        Shape::Circle {
            center: g.element(c).unwrap().shape.points()[0],
            radius: 3.,
        },
    )
    .unwrap();
    page.refresh_projections();
    let g = &page.sketch(target).unwrap().geometry;
    let pos = |id| {
        g.point(g.element(id).unwrap().shape.points()[0])
            .unwrap()
            .pos
    };
    assert!((pos(a).y - 13.).abs() < 1e-6);
    assert!(pos(arc).y > 10.);
    assert!(pos(b).distance(pos(pc)) <= 3. + 1e-6 || pos(b) == Point::new(56., 0.));
}

#[test]
fn second_projected_line_coincident_tangent_arc_update() {
    use crate::{ConstraintCommand, Project, Sketch, TreeNode};
    use sketchanova_sketch::{
        Ref::{Element as E, Point as P},
        Shape,
    };

    let mut p = Project::new("ProjJoint");
    let s1 = p.pages[0].sketches()[0].sketch.id;
    let second = Sketch::new(&mut p.ids, "Sketch 2");
    let s2 = second.id;
    p.pages[0].layers.push(TreeNode::Sketch(second));
    let l1 = p.pages[0]
        .sketch_mut(s1)
        .unwrap()
        .geometry
        .add_line(&mut p.ids, Point::new(0., 0.), Point::new(10., 0.))
        .unwrap();
    p.pages[0].project(&mut p.ids, s2, s1, E(l1)).unwrap();
    let (pl1, p_end) = {
        let g2 = &p.pages[0].sketch(s2).unwrap().geometry;
        let e = &g2.elements[0];
        (e.id, e.shape.ends().unwrap()[1])
    };
    let (arc, q, center) = {
        let g2 = &mut p.pages[0].sketch_mut(s2).unwrap().geometry;
        let center = g2.add_point(&mut p.ids, Point::new(10., 5.)).unwrap();
        let q = g2.add_point(&mut p.ids, Point::new(10., 0.)).unwrap();
        let end = g2.add_point(&mut p.ids, Point::new(15., 5.)).unwrap();
        let arc = g2
            .add_element(
                &mut p.ids,
                "Arc",
                Shape::Arc {
                    center,
                    start: q,
                    end,
                },
            )
            .unwrap();
        (arc, q, center)
    };
    p.pages[0]
        .constrain(
            &mut p.ids,
            s2,
            ConstraintCommand::Coincident,
            &[P(p_end), P(q)],
        )
        .unwrap();
    p.pages[0]
        .constrain(
            &mut p.ids,
            s2,
            ConstraintCommand::Tangent,
            &[E(pl1), E(arc)],
        )
        .unwrap();
    let [a1, b1] = p.pages[0]
        .sketch(s1)
        .unwrap()
        .geometry
        .element(l1)
        .unwrap()
        .shape
        .ends()
        .unwrap();
    p.pages[0]
        .sketch_mut(s1)
        .unwrap()
        .geometry
        .move_points(&[(a1, Point::new(0., 10.)), (b1, Point::new(10., 10.))])
        .unwrap();
    p.pages[0].refresh_projections();
    let g2 = &p.pages[0].sketch(s2).unwrap().geometry;
    let c_pos = g2.point(center).unwrap().pos;
    let q_pos = g2.point(q).unwrap().pos;
    assert_eq!(
        g2.active_constraints().len(),
        2,
        "Tangent failed to follow projected line with Coincident! center={c_pos:?}, q={q_pos:?}"
    );
    assert!(
        (c_pos.y - 15.).abs() < 1e-6,
        "Arc center flipped or did not move to y=15: {c_pos:?}"
    );
}

#[test]
fn second_projected_arc_coincident_tangent_arc_update() {
    use crate::{ConstraintCommand, Project, Sketch, TreeNode};
    use sketchanova_sketch::{
        Ref::{Element as E, Point as P},
        Shape,
    };

    let mut p = Project::new("ProjArcJoint");
    let s1 = p.pages[0].sketches()[0].sketch.id;
    let second = Sketch::new(&mut p.ids, "Sketch 2");
    let s2 = second.id;
    p.pages[0].layers.push(TreeNode::Sketch(second));
    let (a1, a1_pts) = {
        let g1 = &mut p.pages[0].sketch_mut(s1).unwrap().geometry;
        let c = g1.add_point(&mut p.ids, Point::new(0., 0.)).unwrap();
        let s = g1.add_point(&mut p.ids, Point::new(10., 0.)).unwrap();
        let e = g1.add_point(&mut p.ids, Point::new(0., 10.)).unwrap();
        let a = g1
            .add_element(
                &mut p.ids,
                "A1",
                Shape::Arc {
                    center: c,
                    start: s,
                    end: e,
                },
            )
            .unwrap();
        (a, [c, s, e])
    };
    p.pages[0].project(&mut p.ids, s2, s1, E(a1)).unwrap();
    let (pa1, pa_start) = {
        let g2 = &p.pages[0].sketch(s2).unwrap().geometry;
        let e = &g2.elements[0];
        (e.id, e.shape.ends().unwrap()[0])
    };
    let (a2, q, c2) = {
        let g2 = &mut p.pages[0].sketch_mut(s2).unwrap().geometry;
        let c2 = g2.add_point(&mut p.ids, Point::new(15., 0.)).unwrap();
        let q = g2.add_point(&mut p.ids, Point::new(10., 0.)).unwrap();
        let e2 = g2.add_point(&mut p.ids, Point::new(15., 5.)).unwrap();
        let a2 = g2
            .add_element(
                &mut p.ids,
                "A2",
                Shape::Arc {
                    center: c2,
                    start: q,
                    end: e2,
                },
            )
            .unwrap();
        (a2, q, c2)
    };
    p.pages[0]
        .constrain(
            &mut p.ids,
            s2,
            ConstraintCommand::Coincident,
            &[P(pa_start), P(q)],
        )
        .unwrap();
    p.pages[0]
        .constrain(&mut p.ids, s2, ConstraintCommand::Tangent, &[E(pa1), E(a2)])
        .unwrap();
    p.pages[0]
        .sketch_mut(s1)
        .unwrap()
        .geometry
        .move_points(&[
            (a1_pts[0], Point::new(12., 0.)),
            (a1_pts[1], Point::new(22., 0.)),
            (a1_pts[2], Point::new(12., 10.)),
        ])
        .unwrap();
    p.pages[0].refresh_projections();
    let g2 = &p.pages[0].sketch(s2).unwrap().geometry;
    let c2_pos = g2.point(c2).unwrap().pos;
    let q_pos = g2.point(q).unwrap().pos;
    assert!(q_pos.distance(Point::new(22., 0.)) < 1e-6);
    assert_eq!(
        g2.active_constraints().len(),
        2,
        "Arc+Arc Tangent failed to follow projected arc with Coincident! c2={c2_pos:?}"
    );
    assert!(
        (c2_pos.x - 27.).abs() < 1e-6,
        "c2 did not move to x=27: {c2_pos:?}"
    );
}
