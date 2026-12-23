//! Projections between the sketches of one page (data-model.md `Projection`, research D6).
use crate::{Ids, LayerNode, Page};
use sketchanova_geom::Point;
use sketchanova_sketch::{Id, Ref, Shape, Sketch, SketchError};

/// The positions and the shape that a projection of `source` copies, or `None` if the source
/// is gone (research D16).
fn source_geometry(sketch: &Sketch, source: Ref) -> Option<(Vec<Point>, Option<Shape>)> {
    match source {
        Ref::Point(id) => Some((vec![sketch.point(id)?.pos], None)),
        Ref::Element(id) => {
            let shape = &sketch.element(id)?.shape;
            // A profile has no geometry of its own (spec 019).
            if matches!(shape, Shape::Profile { .. }) {
                return None;
            }
            let at = shape
                .points()
                .iter()
                .map(|&p| sketch.point(p).map(|p| p.pos))
                .collect::<Option<Vec<_>>>()?;
            Some((at, Some(shape.clone())))
        }
    }
}

type Geometry = Option<(Vec<Point>, Option<Shape>)>;

/// Changes the source of each projection of a removed point: `merged` has the removed points of
/// the layer `source` with their replacements.
pub(crate) fn retarget(nodes: &mut [LayerNode], source: Id, merged: &[(Id, Id)]) {
    for node in nodes {
        match node {
            LayerNode::Layer(l) => {
                for p in l.sketch.projections.iter_mut() {
                    if p.source_layer == source
                        && let Some(&(_, keep)) = merged
                            .iter()
                            .find(|(gone, _)| p.source == Ref::Point(*gone))
                    {
                        p.source = Ref::Point(keep);
                    }
                }
            }
            LayerNode::Group(g) => retarget(&mut g.children, source, merged),
        }
    }
}

impl Page {
    /// Projects a point or an element of `source_layer` into the sketch of `target`
    /// (FR-018, FR-019).
    pub fn project(
        &mut self,
        ids: &mut Ids,
        target: Id,
        source_layer: Id,
        source: Ref,
    ) -> Result<Id, SketchError> {
        self.can_project_from(target, source_layer)?;
        let s = self
            .layer(source_layer)
            .ok_or(SketchError::NotFound(source_layer))?;
        let (at, shape) =
            source_geometry(&s.sketch, source).ok_or(SketchError::UnknownRef(source))?;
        let name = s.sketch.ref_name(source);
        let layer = self
            .layer_mut(target)
            .ok_or(SketchError::NotFound(target))?;
        layer
            .sketch
            .add_projection(ids, source_layer, source, &at, shape.as_ref(), name)
    }

    /// The checks of [`Page::project`] that do not depend on the source part: refuses the same
    /// layer (FR-025), a locked target, and a loop of projections (FR-024). Changes nothing.
    pub fn can_project_from(&self, target: Id, source_layer: Id) -> Result<(), SketchError> {
        if target == source_layer {
            return Err(SketchError::SameSketch);
        }
        let views = self.layers();
        let t = views
            .iter()
            .find(|v| v.layer.id == target)
            .ok_or(SketchError::NotFound(target))?;
        if t.locked {
            return Err(SketchError::LockedLayer);
        }
        if self.layer(source_layer).is_none() {
            return Err(SketchError::NotFound(source_layer));
        }
        if self.reaches(source_layer, target) {
            return Err(SketchError::Cycle);
        }
        Ok(())
    }

    /// True if `from` projects from `to`, directly or through other layers (depth-first).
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
            if let Some(l) = self.layer(id) {
                stack.extend(l.sketch.projections.iter().map(|p| p.source_layer));
            }
        }
        false
    }

    /// Removes a projection, its parts and the constraints that bind them. The source does not
    /// change.
    /// A locked target layer or a locked group above it refuses this.
    pub fn remove_projection(&mut self, target: Id, id: Id) -> Result<(), SketchError> {
        self.check_node(target)?;
        self.layer_mut(target)
            .ok_or(SketchError::NotFound(target))?
            .sketch
            .remove_projection(id)
    }

    /// Copies the source positions into all projections of the page, or marks them lost.
    /// The visible and locked states of the source do not matter. Returns true on a change.
    pub fn refresh_projections(&mut self) -> bool {
        let mut any = false;
        // A projection of a projection needs one pass per link; there are no loops (FR-024).
        for _ in 0..=self.layers().len() {
            let updates: Vec<(Id, Id, Geometry)> = self
                .layers()
                .iter()
                .flat_map(|v| {
                    v.layer.sketch.projections.iter().map(|p| {
                        let at = self
                            .layer(p.source_layer)
                            .and_then(|s| source_geometry(&s.sketch, p.source));
                        (v.layer.id, p.id, at)
                    })
                })
                .collect();
            let mut changed = false;
            for (layer, id, at) in updates {
                if let Some(l) = self.layer_mut(layer) {
                    let at = at.as_ref().map(|(p, s)| (p.as_slice(), s.as_ref()));
                    changed |= l.sketch.update_projection(id, at);
                }
            }
            if !changed {
                break;
            }
            any = true;
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Layer, LayerNode};
    use sketchanova_sketch::ConstraintKind;

    /// A page with layers A (a line) and B (empty), and the line id.
    fn page() -> (Page, Ids, Id, Id, Id) {
        let mut ids = Ids::default();
        let mut page = Page::new(&mut ids, "p");
        let mut a = Layer::new(&mut ids, "A");
        let p0 = a.sketch.add_point(&mut ids, Point::new(0.0, 0.0)).unwrap();
        let p1 = a.sketch.add_point(&mut ids, Point::new(10.0, 0.0)).unwrap();
        let line = a
            .sketch
            .add_element(&mut ids, "Edge", Shape::Line { a: p0, b: p1 })
            .unwrap();
        let b = Layer::new(&mut ids, "B");
        let (aid, bid) = (a.id, b.id);
        page.layers = vec![LayerNode::Layer(a), LayerNode::Layer(b)];
        (page, ids, aid, bid, line)
    }

    fn line_of(page: &Page, layer: Id, pr: Id) -> Vec<Point> {
        let s = &page.layer(layer).unwrap().sketch;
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
            .layer(a)
            .unwrap()
            .sketch
            .element(line)
            .unwrap()
            .shape
            .points()[0];
        page.layer_mut(a)
            .unwrap()
            .sketch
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
        let s = &mut page.layer_mut(b).unwrap().sketch;
        let pts = s.projection_points(pr);
        let el = s.elements[0].id;
        let before = s.clone();
        assert_eq!(
            s.move_point(pts[0], Point::new(1.0, 1.0)),
            Err(SketchError::ReadOnly(pts[0]))
        );
        assert_eq!(s.delete_element(el), Err(SketchError::ReadOnly(el)));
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

    #[test]
    fn source_delete_marks_lost_and_keeps_the_rest() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.layer_mut(b).unwrap().sketch;
        let el = s.elements[0].id;
        let c = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Distance(4.0),
            vec![Ref::Point(c), Ref::Element(el)],
        )
        .unwrap();
        page.layer_mut(a)
            .unwrap()
            .sketch
            .delete_element(line)
            .unwrap();
        assert!(page.refresh_projections());
        let s = &page.layer(b).unwrap().sketch;
        assert!(s.projections[0].lost);
        assert_eq!(s.constraints.len(), 1);
        assert_eq!(
            line_of(&page, b, pr),
            [Point::new(0.0, 0.0), Point::new(10.0, 0.0)]
        );
    }

    #[test]
    fn same_layer_cycle_locked_and_unknown_sources_are_refused() {
        let (mut page, mut ids, a, b, line) = page();
        let before = page.clone();
        let e = Ref::Element(line);
        assert_eq!(
            page.project(&mut ids, a, a, e),
            Err(SketchError::SameSketch)
        );
        page.project(&mut ids, b, a, e).unwrap();
        let projected = page.layer(b).unwrap().sketch.elements[0].id;
        let snapshot = page.clone();
        assert_eq!(
            page.project(&mut ids, a, b, Ref::Element(projected)),
            Err(SketchError::Cycle)
        );
        assert_eq!(page, snapshot);
        page.layer_mut(a).unwrap().locked = true;
        assert_eq!(
            page.project(&mut ids, a, b, Ref::Element(projected)),
            Err(SketchError::LockedLayer)
        );
        let mut page = before;
        let p = page.layer(a).unwrap().sketch.points[0].id;
        assert_eq!(
            page.project(&mut ids, b, a, Ref::Point(Id(999))),
            Err(SketchError::UnknownRef(Ref::Point(Id(999))))
        );
        // A point projection owns one point and no element.
        let pp = page.project(&mut ids, b, a, Ref::Point(p)).unwrap();
        let s = &page.layer(b).unwrap().sketch;
        assert_eq!(s.projection_points(pp).len(), 1);
        assert!(s.elements.is_empty());
    }

    /// Each shape kind follows the positions and the values of its source (FR-018, FR-019).
    #[test]
    fn each_shape_kind_follows_its_source() {
        let (mut page, mut ids, a, b, _) = page();
        let s = &mut page.layer_mut(a).unwrap().sketch;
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
        let s = &mut page.layer_mut(a).unwrap().sketch;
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
        let src = &page.layer(a).unwrap().sketch;
        let dst = &page.layer(b).unwrap().sketch;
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
        let source = page.layer(a).unwrap().clone();
        let empty = page.layer(b).unwrap().sketch.clone();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.layer_mut(b).unwrap().sketch;
        let el = s.elements[0].id;
        s.add_constraint(&mut ids, ConstraintKind::Horizontal, vec![Ref::Element(el)])
            .unwrap();
        page.remove_projection(b, pr).unwrap();
        assert_eq!(page.layer(b).unwrap().sketch, empty);
        assert_eq!(page.layer(a).unwrap(), &source);
    }

    #[test]
    fn hidden_locked_source_still_updates() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let l = page.layer_mut(a).unwrap();
        l.visible = false;
        l.locked = true;
        let p0 = l.sketch.points[0].id;
        l.sketch.move_point(p0, Point::new(-1.0, 0.0)).unwrap();
        assert!(page.refresh_projections());
        assert_eq!(line_of(&page, b, pr)[0], Point::new(-1.0, 0.0));
    }

    #[test]
    fn chained_projections_update_in_one_refresh() {
        let (mut page, mut ids, a, b, line) = page();
        let c = Layer::new(&mut ids, "C");
        let cid = c.id;
        page.layers.push(LayerNode::Layer(c));
        page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let mid = page.layer(b).unwrap().sketch.elements[0].id;
        let pc = page.project(&mut ids, cid, b, Ref::Element(mid)).unwrap();
        let l = page.layer_mut(a).unwrap();
        let p0 = l.sketch.points[0].id;
        l.sketch.move_point(p0, Point::new(2.0, 2.0)).unwrap();
        page.refresh_projections();
        assert_eq!(line_of(&page, cid, pc)[0], Point::new(2.0, 2.0));
    }

    #[test]
    fn the_snap_uses_the_visible_end_of_an_old_arc() {
        let mut project = crate::Project::new("t");
        let crate::Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let layer = page.layers()[0].layer.id;
        let sketch = &mut page.layer_mut(layer).unwrap().sketch;
        let [center, start, end] = [(0.0, 0.0), (10.0, 0.0), (0.0, 20.0)]
            .map(|(x, y)| sketch.add_point(ids, Point::new(x, y)).unwrap());
        sketch
            .add_element(ids, "A", Shape::Arc { center, start, end })
            .unwrap();
        // The stored end is beside the circle, so the line gets its own point.
        let (at, own) = page.snap_end(Point::new(0.1, 10.1), 0.5, layer).unwrap();
        assert!(at.distance(Point::new(0.0, 10.0)) < 1e-9 && own.is_none());
        assert_eq!(page.snap_end(Point::new(0.0, 20.0), 0.5, layer), None);
        assert_eq!(
            page.snap_end(Point::new(10.0, 0.0), 0.5, layer),
            Some((Point::new(10.0, 0.0), Some(start)))
        );
    }

    #[test]
    fn a_projection_follows_a_joined_point() {
        let mut project = crate::Project::new("t");
        let crate::Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let a = page.layers()[0].layer.id;
        let layer = crate::Layer::new(ids, "B");
        let b = layer.id;
        page.layers.push(LayerNode::Layer(layer));
        let sketch = &mut page.layer_mut(a).unwrap().sketch;
        let one = sketch
            .add_line(ids, Point::new(0.0, 0.0), Point::new(10.0, 0.0))
            .unwrap();
        let two = sketch
            .add_line(ids, Point::new(12.0, 0.0), Point::new(20.0, 0.0))
            .unwrap();
        let gone = sketch.element(two).unwrap().shape.ends().unwrap()[0];
        page.project(ids, b, a, Ref::Point(gone)).unwrap();

        page.layer_mut(a).unwrap().locked = true;
        assert_eq!(page.join(a, &[one, two]), Err(SketchError::LockedLayer));
        page.layer_mut(a).unwrap().locked = false;
        page.join(a, &[one, two]).unwrap();
        let s = &page.layer(b).unwrap().sketch;
        assert!(!s.projections[0].lost);
        assert_eq!(s.points[0].pos, Point::new(10.0, 0.0));

        // An own end is used again. A projected end gives only its position.
        let near = Point::new(10.2, 0.1);
        let (at, end) = page.snap_end(near, 0.5, a).unwrap();
        assert_eq!(at, Point::new(10.0, 0.0));
        assert!(end.is_some());
        assert_eq!(page.snap_end(near, 0.1, a), None);
        page.project(ids, b, a, Ref::Element(one)).unwrap();
        assert_eq!(page.snap_end(near, 0.5, b), Some((at, None)));
        project.validate().unwrap();
    }
}
