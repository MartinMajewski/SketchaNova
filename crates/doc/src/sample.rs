//! Sample content: a mounting plate and a symmetric logo (data-model.md, "Sample content").
use crate::{Page, Project, Sketch, TreeNode};
use sketchanova_geom::{Point, Unit};
use sketchanova_sketch::{ConstraintKind as K, Id, Ids, Ref, Shape, SketchError};

pub(crate) const CONSTRUCTION: [u8; 4] = [214, 132, 32, 255];

/// Adds points and returns their ids.
pub(crate) fn points<const N: usize>(
    sketch: &mut Sketch,
    ids: &mut Ids,
    at: [(f64, f64); N],
) -> Result<[Id; N], SketchError> {
    let mut out = [Id(0); N];
    for (o, (x, y)) in out.iter_mut().zip(at) {
        *o = sketch.geometry.add_point(ids, Point::new(x, y))?;
    }
    Ok(out)
}

pub(crate) fn find(sketch: &Sketch, name: &str) -> Result<Id, SketchError> {
    sketch
        .geometry
        .elements
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.id)
        .ok_or(SketchError::NotFound(Id(0)))
}

fn outline(ids: &mut Ids) -> Result<Sketch, SketchError> {
    let mut l = Sketch::new(ids, "Outline");
    let [a, b, c, d, e, fc] = points(
        &mut l,
        ids,
        [
            (48.5, 45.0),
            (248.5, 45.0),
            (248.5, 145.0),
            (228.5, 165.0),
            (48.5, 165.0),
            (228.5, 145.0),
        ],
    )?;
    let s = &mut l.geometry;
    let bottom = s.add_element(ids, "Bottom edge", Shape::Line { a, b })?;
    let right = s.add_element(ids, "Right edge", Shape::Line { a: b, b: c })?;
    let fillet = s.add_element(
        ids,
        "Corner fillet",
        Shape::Arc {
            center: fc,
            start: c,
            end: d,
        },
    )?;
    let top = s.add_element(ids, "Top edge", Shape::Line { a: d, b: e })?;
    let left = s.add_element(ids, "Left edge", Shape::Line { a: e, b: a })?;
    let el = Ref::Element;
    for (kind, refs) in [
        (K::Horizontal, vec![el(bottom)]),
        (K::Distance(200.0), vec![Ref::Point(a), Ref::Point(b)]),
        (K::Vertical, vec![el(right)]),
        (K::Perpendicular, vec![el(right), el(bottom)]),
        (K::Tangent, vec![el(right), el(fillet)]),
        (K::Tangent, vec![el(top), el(fillet)]),
        (K::Radius(20.0), vec![el(fillet)]),
        (K::Horizontal, vec![el(top)]),
        (K::Parallel, vec![el(top), el(bottom)]),
        (K::Vertical, vec![el(left)]),
        (K::Fixed, vec![el(left)]),
    ] {
        s.add_constraint(ids, kind, refs)?;
    }
    Ok(l)
}

fn holes(ids: &mut Ids) -> Result<Sketch, SketchError> {
    let mut l = Sketch::new(ids, "Holes");
    let centres = points(
        &mut l,
        ids,
        [(63.5, 60.0), (233.5, 60.0), (63.5, 150.0), (148.5, 105.0)],
    )?;
    let s = &mut l.geometry;
    let mut h = [Id(0); 4];
    for (i, (name, radius)) in [
        ("Hole A", 4.0),
        ("Hole B", 4.0),
        ("Hole C", 4.0),
        ("Center bore", 22.0),
    ]
    .into_iter()
    .enumerate()
    {
        h[i] = s.add_element(
            ids,
            name,
            Shape::Circle {
                center: centres[i],
                radius,
            },
        )?;
    }
    let el = Ref::Element;
    for (kind, refs) in [
        (K::Radius(4.0), vec![el(h[0])]),
        (K::Equal, vec![el(h[0]), el(h[1])]),
        (K::Equal, vec![el(h[0]), el(h[2])]),
        (K::Radius(22.0), vec![el(h[3])]),
    ] {
        s.add_constraint(ids, kind, refs)?;
    }
    Ok(l)
}

fn construction(ids: &mut Ids) -> Result<Sketch, SketchError> {
    let mut l = Sketch::new(ids, "Construction");
    l.locked = true;
    let [a, b, c, d] = points(
        &mut l,
        ids,
        [(38.5, 105.0), (258.5, 105.0), (148.5, 35.0), (148.5, 175.0)],
    )?;
    for (name, a, b) in [("Center line X", a, b), ("Center line Y", c, d)] {
        let id = l.geometry.add_element(ids, name, Shape::Line { a, b })?;
        if let Some(e) = l.geometry.element_mut(id) {
            e.style.construction = true;
            e.style.stroke = CONSTRUCTION;
            e.style.stroke_mm = 0.2;
        }
    }
    Ok(l)
}

fn mark(ids: &mut Ids) -> Result<Sketch, SketchError> {
    let mut l = Sketch::new(ids, "Mark");
    let s = &mut l.geometry;
    let (cx, cy) = (105.0, 105.0);
    let mut petals = Vec::new();
    for k in 0..6 {
        let t = f64::from(k) * 60.0_f64.to_radians();
        let centre = s.add_point(ids, Point::new(cx + 30.0 * t.cos(), cy + 30.0 * t.sin()))?;
        petals.push(s.add_element(
            ids,
            format!("Petal {}", k + 1),
            Shape::Circle {
                center: centre,
                radius: 30.0,
            },
        )?);
    }
    let c = s.add_point(ids, Point::new(cx, cy))?;
    let hexagon = s.add_element(
        ids,
        "Hexagon",
        Shape::Polygon {
            center: c,
            radius: 70.0,
            sides: 6,
            rotation_deg: 30.0,
        },
    )?;
    let ring = s.add_element(
        ids,
        "Ring",
        Shape::Circle {
            center: c,
            radius: 80.0,
        },
    )?;
    if let Some(e) = s.element_mut(hexagon) {
        e.style.stroke = [35, 110, 173, 255];
    }
    if let Some(e) = s.element_mut(ring) {
        e.style.stroke_mm = 1.0;
    }
    for &p in &petals[1..] {
        s.add_constraint(
            ids,
            K::Equal,
            vec![Ref::Element(petals[0]), Ref::Element(p)],
        )?;
    }
    s.add_constraint(ids, K::Radius(80.0), vec![Ref::Element(ring)])?;
    Ok(l)
}

impl Project {
    /// The sample project. If the sample cannot be built, an empty project replaces it.
    pub fn sample(name: impl Into<String>) -> Self {
        let name = name.into();
        Self::try_sample(name.clone()).unwrap_or_else(|_| Project::new(name))
    }

    fn try_sample(name: String) -> Result<Self, SketchError> {
        let mut ids = Ids::default();
        let outline = outline(&mut ids)?;
        let holes = holes(&mut ids)?;
        let (outline_id, holes_id) = (outline.id, holes.id);
        let left = find(&outline, "Left edge")?;
        let hole_a = match holes.geometry.element(find(&holes, "Hole A")?) {
            Some(e) => e.shape.points()[0],
            None => return Err(SketchError::NotFound(Id(0))),
        };
        let mut plate = Page {
            id: ids.fresh(),
            name: "Mounting plate".into(),
            width_mm: 297.0,
            height_mm: 210.0,
            layers: vec![
                TreeNode::Sketch(outline),
                TreeNode::Sketch(holes),
                TreeNode::Sketch(construction(&mut ids)?),
            ],
        };
        let pr = plate.project(&mut ids, holes_id, outline_id, Ref::Element(left))?;
        if let Some(h) = plate.sketch_mut(holes_id) {
            let edge = h
                .geometry
                .elements
                .iter()
                .find(|e| e.link == Some(pr))
                .map(|e| e.id)
                .ok_or(SketchError::NotFound(pr))?;
            h.geometry.add_constraint(
                &mut ids,
                K::Distance(15.0),
                vec![Ref::Point(hole_a), Ref::Element(edge)],
            )?;
        }
        let logo = Page {
            id: ids.fresh(),
            name: "Logo".into(),
            width_mm: 210.0,
            height_mm: 210.0,
            layers: vec![TreeNode::Sketch(mark(&mut ids)?)],
        };
        Ok(Self {
            name,
            unit: Unit::Mm,
            ids,
            pages: vec![plate, logo],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ElementRef;

    fn by_name(page: &Page, name: &str) -> ElementRef {
        page.sketches()
            .iter()
            .find_map(|v| {
                v.sketch
                    .geometry
                    .elements
                    .iter()
                    .find(|e| e.name == name)
                    .map(|e| ElementRef {
                        sketch: v.sketch.id,
                        element: e.id,
                    })
            })
            .unwrap()
    }

    #[test]
    fn sample_builds() {
        assert!(Project::try_sample("t".into()).is_ok());
    }

    fn sketch(page: &Page, name: &str) -> Id {
        page.sketches()
            .iter()
            .find(|v| v.sketch.name == name)
            .unwrap()
            .sketch
            .id
    }

    #[test]
    fn pick_finds_only_the_active_sketch() {
        let mut page = Project::sample("t").pages.remove(0);
        let (outline, holes, construction) = (
            sketch(&page, "Outline"),
            sketch(&page, "Holes"),
            sketch(&page, "Construction"),
        );
        let left = Point::new(48.5, 100.0);
        let top = Point::new(100.0, 165.0);
        assert_eq!(
            page.pick(left, 1.0, outline),
            Some(by_name(&page, "Left edge"))
        );
        // The projected Left edge in Holes is picked, the Top edge of Outline is not.
        let projected = page.pick(left, 1.0, holes).unwrap();
        assert_eq!(projected.sketch, holes);
        assert!(page.element(projected).unwrap().1.link.is_some());
        assert_eq!(page.pick(top, 1.0, holes), None);
        assert_eq!(page.hit(top, 1.0, holes), Some((outline, "Outline".into())));
        assert_eq!(page.hit(top, 1.0, outline), None);
        // An inactive sketch gives its element (spec 026), but not if it is locked.
        let edge = page.pick(top, 1.0, outline);
        assert!(edge.is_some());
        assert_eq!(page.pick_inactive(top, 1.0, holes), edge);
        assert_eq!(page.pick_inactive(top, 1.0, outline), None);
        page.sketch_mut(outline).unwrap().locked = true;
        assert_eq!(page.pick_inactive(top, 1.0, holes), None);
        page.sketch_mut(outline).unwrap().locked = false;
        // A locked or hidden active sketch picks nothing.
        assert_eq!(page.pick(Point::new(148.5, 80.0), 1.0, construction), None);
        let bore = by_name(&page, "Center bore");
        assert_eq!(page.pick(Point::new(126.5, 105.0), 1.0, holes), Some(bore));
        page.sketch_mut(holes).unwrap().visible = false;
        assert_eq!(page.pick(Point::new(126.5, 105.0), 1.0, holes), None);
    }

    #[test]
    fn extent_is_the_sheet_for_the_samples() {
        let p = Project::sample("t");
        assert_eq!(p.pages[0].extent().width(), 297.0);
        assert_eq!(p.pages[1].extent().width(), 210.0);
    }

    #[test]
    fn plate_outline_is_closed() {
        let p = Project::sample("t");
        let outline = &p.pages[0].sketches()[0].sketch.geometry;
        assert_eq!(outline.elements.len(), 5);
        for e in &outline.elements {
            for pt in e.shape.points() {
                if matches!(e.shape, Shape::Arc { center, .. } if center == pt) {
                    continue;
                }
                let (users, _) = outline.users(Ref::Point(pt));
                assert_eq!(users.len(), 2, "corner of {} is not shared", e.name);
            }
        }
    }

    #[test]
    fn mounting_plate_fillet_drag_keeps_edges_joined() {
        let project = Project::sample("Test");
        let mut page = project.pages[0].clone();
        let (fillet, right, top) = (
            by_name(&page, "Corner fillet"),
            by_name(&page, "Right edge"),
            by_name(&page, "Top edge"),
        );
        let start = page
            .sketch(fillet.sketch)
            .unwrap()
            .geometry
            .control_points(fillet.element)[1];
        let to = Point::new(start.pos.x + 2.0, start.pos.y);
        page.drag_control(fillet, start.key, to).unwrap();
        let s = &page.sketch(fillet.sketch).unwrap().geometry;
        assert_eq!(s.control_points(right.element)[1].pos, to);
        // The top edge starts at the true end of the arc.
        assert!(
            s.control_points(top.element)[0]
                .pos
                .distance(s.control_points(fillet.element)[2].pos)
                < 1e-9
        );
        let mut moved = project.clone();
        moved.pages[0] = page;
        moved.validate().unwrap();
    }

    #[test]
    fn mounting_plate_right_edge_drag_keeps_the_fillet_joined() {
        let mut page = Project::sample("Test").pages[0].clone();
        let (right, fillet, top) = (
            by_name(&page, "Right edge"),
            by_name(&page, "Corner fillet"),
            by_name(&page, "Top edge"),
        );
        let key = page
            .sketch(right.sketch)
            .unwrap()
            .geometry
            .control_points(right.element)[1]
            .key;
        page.drag_control(right, key, Point::new(235.0, 130.0))
            .unwrap();
        let s = &page.sketch(right.sketch).unwrap().geometry;
        let arc_end = s.control_points(fillet.element)[2].pos;
        assert!(s.control_points(top.element)[0].pos.distance(arc_end) < 1e-9);
    }

    #[test]
    fn mounting_plate_top_edge_drag_keeps_the_fillet_joined() {
        let mut page = Project::sample("Test").pages[0].clone();
        let (right, fillet, top) = (
            by_name(&page, "Right edge"),
            by_name(&page, "Corner fillet"),
            by_name(&page, "Top edge"),
        );
        // The start of the top edge is the end of the fillet.
        let key = page
            .sketch(top.sketch)
            .unwrap()
            .geometry
            .control_points(top.element)[0]
            .key;
        page.drag_control(top, key, Point::new(222.0, 170.0))
            .unwrap();
        let s = &page.sketch(top.sketch).unwrap().geometry;
        let arc = s.control_points(fillet.element);
        assert!(s.control_points(top.element)[0].pos.distance(arc[2].pos) < 1e-9);
        assert!(s.control_points(right.element)[1].pos.distance(arc[1].pos) < 1e-9);
        let mut moved = Project::sample("Test");
        moved.pages[0] = page;
        moved.validate().unwrap();
    }
}
