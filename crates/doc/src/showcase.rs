//! The structure sample: one project with each part of the model (pages, nested groups, hidden
//! and locked groups and sketches, all shape kinds, all constraint kinds, point, element, chained
//! and lost projections). It is for manual checks and tests of the UI.
use crate::sample::{CONSTRUCTION, find, points};
use crate::{Group, Page, Project, Sketch, TreeNode};
use sketchanova_geom::{Point, Unit};
use sketchanova_sketch::{ConstraintKind as K, Geometry, Id, Ids, Ref, Shape, SketchError};

type R<T> = Result<T, SketchError>;

fn line(s: &mut Geometry, ids: &mut Ids, name: &str, a: Id, b: Id) -> R<Id> {
    s.add_element(ids, name, Shape::Line { a, b })
}

fn circle(s: &mut Geometry, ids: &mut Ids, name: &str, center: Id, radius: f64) -> R<Id> {
    s.add_element(ids, name, Shape::Circle { center, radius })
}

fn constrain(s: &mut Geometry, ids: &mut Ids, list: Vec<(K, Vec<Ref>)>) -> R<()> {
    for (kind, refs) in list {
        s.add_constraint(ids, kind, refs)?;
    }
    Ok(())
}

fn group(ids: &mut Ids, name: &str, children: Vec<TreeNode>) -> TreeNode {
    TreeNode::Group(Group {
        id: ids.fresh(),
        name: name.into(),
        visible: true,
        locked: false,
        children,
    })
}

/// A closed outline: two lines, a lug arc that is tangent to both, and a fixed left edge.
fn base(ids: &mut Ids) -> R<Sketch> {
    let mut l = Sketch::new(ids, "Base");
    let [a, b, c, d, m, s0, s1] = points(
        &mut l,
        ids,
        [
            (30.0, 30.0),
            (180.0, 30.0),
            (180.0, 120.0),
            (30.0, 120.0),
            (180.0, 75.0),
            (30.0, 140.0),
            (80.0, 140.0),
        ],
    )?;
    let s = &mut l.geometry;
    let bottom = line(s, ids, "Bottom", a, b)?;
    let lug = s.add_element(
        ids,
        "Lug",
        Shape::Arc {
            center: m,
            start: b,
            end: c,
        },
    )?;
    let top = line(s, ids, "Top", c, d)?;
    let left = line(s, ids, "Left", d, a)?;
    line(s, ids, "Scrap", s0, s1)?;
    let e = Ref::Element;
    constrain(
        s,
        ids,
        vec![
            (K::Horizontal, vec![e(bottom)]),
            (K::Horizontal, vec![e(top)]),
            (K::Vertical, vec![e(left)]),
            (K::Parallel, vec![e(top), e(bottom)]),
            (K::Perpendicular, vec![e(left), e(bottom)]),
            (K::Tangent, vec![e(bottom), e(lug)]),
            (K::Tangent, vec![e(top), e(lug)]),
            (K::Distance(150.0), vec![Ref::Point(a), Ref::Point(b)]),
            (K::Radius(45.0), vec![e(lug)]),
            (K::Fixed, vec![e(left)]),
        ],
    )?;
    Ok(l)
}

fn holes(ids: &mut Ids) -> R<Sketch> {
    let mut l = Sketch::new(ids, "Holes");
    let c = points(&mut l, ids, [(60.0, 60.0), (150.0, 60.0), (60.0, 90.0)])?;
    let s = &mut l.geometry;
    let h: Vec<Id> = ["Hole 1", "Hole 2", "Hole 3"]
        .iter()
        .zip(c)
        .map(|(n, c)| circle(s, ids, n, c, 6.0))
        .collect::<R<_>>()?;
    let e = Ref::Element;
    constrain(
        s,
        ids,
        vec![
            (K::Radius(6.0), vec![e(h[0])]),
            (K::Equal, vec![e(h[0]), e(h[1])]),
            (K::Equal, vec![e(h[0]), e(h[2])]),
        ],
    )?;
    Ok(l)
}

/// A slot of two lines and two arcs, tangent at all four joints.
fn slots(ids: &mut Ids) -> R<Sketch> {
    let mut l = Sketch::new(ids, "Slots");
    let [c1, c2, p1, p2, p3, p4] = points(
        &mut l,
        ids,
        [
            (100.0, 95.0),
            (130.0, 95.0),
            (100.0, 100.0),
            (130.0, 100.0),
            (130.0, 90.0),
            (100.0, 90.0),
        ],
    )?;
    let s = &mut l.geometry;
    let top = line(s, ids, "Slot top", p1, p2)?;
    let bottom = line(s, ids, "Slot bottom", p3, p4)?;
    let arc = |s: &mut Geometry, ids: &mut Ids, name, center, start, end| {
        s.add_element(ids, name, Shape::Arc { center, start, end })
    };
    let right = arc(s, ids, "Slot right", c2, p3, p2)?;
    let left = arc(s, ids, "Slot left", c1, p1, p4)?;
    let e = Ref::Element;
    constrain(
        s,
        ids,
        vec![
            (K::Horizontal, vec![e(top)]),
            (K::Tangent, vec![e(top), e(right)]),
            (K::Tangent, vec![e(bottom), e(right)]),
            (K::Tangent, vec![e(top), e(left)]),
            (K::Tangent, vec![e(bottom), e(left)]),
            (K::Equal, vec![e(left), e(right)]),
        ],
    )?;
    Ok(l)
}

/// Construction centre lines with a datum point and two symmetric marks.
fn centre_lines(ids: &mut Ids) -> R<Sketch> {
    let mut l = Sketch::new(ids, "Centre lines");
    let [a, b, c, d, datum, m1, m2] = points(
        &mut l,
        ids,
        [
            (20.0, 75.0),
            (240.0, 75.0),
            (105.0, 20.0),
            (105.0, 130.0),
            (105.0, 75.0),
            (90.0, 75.0),
            (120.0, 75.0),
        ],
    )?;
    let s = &mut l.geometry;
    let x = line(s, ids, "Axis X", a, b)?;
    let y = line(s, ids, "Axis Y", c, d)?;
    for id in [x, y] {
        if let Some(e) = s.element_mut(id) {
            e.style.construction = true;
            e.style.stroke = CONSTRUCTION;
            e.style.stroke_mm = 0.2;
        }
    }
    s.add_element(ids, "Datum", Shape::Point { p: datum })?;
    s.add_element(ids, "Mark left", Shape::Point { p: m1 })?;
    s.add_element(ids, "Mark right", Shape::Point { p: m2 })?;
    constrain(
        s,
        ids,
        vec![
            (K::Coincident, vec![Ref::Point(datum), Ref::Element(x)]),
            (
                K::Symmetric,
                vec![Ref::Point(m1), Ref::Point(m2), Ref::Element(y)],
            ),
        ],
    )?;
    Ok(l)
}

/// A filled hexagon, an angle between two lines, a hidden and a locked element.
fn engraving(ids: &mut Ids) -> R<Sketch> {
    let mut l = Sketch::new(ids, "Engraving");
    let [c, o, p, q, h] = points(
        &mut l,
        ids,
        [
            (240.0, 170.0),
            (200.0, 150.0),
            (220.0, 150.0),
            (215.0, 165.0),
            (260.0, 120.0),
        ],
    )?;
    let s = &mut l.geometry;
    let hex = s.add_element(
        ids,
        "Badge",
        Shape::Polygon {
            center: c,
            radius: 20.0,
            sides: 6,
            rotation_deg: 30.0,
        },
    )?;
    let l1 = line(s, ids, "Ray 1", o, p)?;
    let l2 = line(s, ids, "Ray 2", o, q)?;
    let hidden = circle(s, ids, "Hidden ring", h, 8.0)?;
    if let Some(e) = s.element_mut(hex) {
        e.style.stroke = [35, 110, 173, 255];
    }
    let (badge, _) = s.create_profile(ids, &[hex])?;
    if let Some(e) = s.element_mut(badge) {
        e.name = "Badge".into();
        if let Shape::Profile { fill, .. } = &mut e.shape {
            *fill = Some([35, 110, 173, 80]);
        }
    }
    if let Some(e) = s.element_mut(hidden) {
        e.visible = false;
    }
    if let Some(e) = s.element_mut(l2) {
        e.locked = true;
    }
    s.add_constraint(
        ids,
        K::Angle(45.0),
        vec![Ref::Element(l1), Ref::Element(l2)],
    )?;
    Ok(l)
}

fn bracket(ids: &mut Ids) -> R<Page> {
    let (base, holes, slots, centre, engraving) = (
        base(ids)?,
        holes(ids)?,
        slots(ids)?,
        centre_lines(ids)?,
        engraving(ids)?,
    );
    let (bid, hid, sid, eid) = (base.id, holes.id, slots.id, engraving.id);
    let (bottom, scrap, hole1) = (
        find(&base, "Bottom")?,
        find(&base, "Scrap")?,
        find(&holes, "Hole 1")?,
    );
    let slot_centre = slots.geometry.points[0].id;
    let hole_centre = holes.geometry.points[0].id;
    let details = group(ids, "Details", vec![TreeNode::Sketch(slots)]);
    let features = group(ids, "Features", vec![TreeNode::Sketch(holes), details]);
    let mut reference = group(ids, "Reference", vec![TreeNode::Sketch(centre)]);
    if let TreeNode::Group(g) = &mut reference {
        g.visible = false;
        g.locked = true;
    }
    let mut page = Page {
        id: ids.fresh(),
        name: "Bracket".into(),
        width_mm: 297.0,
        height_mm: 210.0,
        layers: vec![
            TreeNode::Sketch(base),
            features,
            reference,
            TreeNode::Sketch(engraving),
        ],
    };
    // Holes ← Base (a line), Slots ← Holes (a circle, so a chain), Engraving ← Base (lost).
    let p_bottom = page.project(ids, hid, bid, Ref::Element(bottom))?;
    let p_hole = page.project(ids, sid, hid, Ref::Element(hole1))?;
    page.project(ids, eid, bid, Ref::Element(scrap))?;
    let lookup = |page: &Page, sketch: Id, pr: Id| -> R<(Id, Id)> {
        let s = &page
            .sketch(sketch)
            .ok_or(SketchError::NotFound(sketch))?
            .geometry;
        let e = s
            .elements
            .iter()
            .find(|e| e.link == Some(pr))
            .ok_or(SketchError::NotFound(pr))?;
        Ok((e.id, s.projection_points(pr)[0]))
    };
    let (edge, _) = lookup(&page, hid, p_bottom)?;
    let (_, ring_centre) = lookup(&page, sid, p_hole)?;
    if let Some(l) = page.sketch_mut(hid) {
        l.geometry.add_constraint(
            ids,
            K::Distance(30.0),
            vec![Ref::Point(hole_centre), Ref::Element(edge)],
        )?;
    }
    if let Some(l) = page.sketch_mut(sid) {
        l.geometry.add_constraint(
            ids,
            K::Distance(52.2),
            vec![Ref::Point(slot_centre), Ref::Point(ring_centre)],
        )?;
    }
    if let Some(l) = page.sketch_mut(bid) {
        l.geometry.delete_element(scrap)?;
    }
    page.refresh_projections();
    if let Some(l) = page.sketch_mut(eid) {
        l.locked = true;
    }
    Ok(page)
}

/// Six tangent petals in a ring, marks on the ring, and a point projection.
fn pattern(ids: &mut Ids) -> R<Page> {
    let mut mark = Sketch::new(ids, "Mark");
    let [c, spark] = points(&mut mark, ids, [(100.0, 100.0), (160.0, 100.0)])?;
    let s = &mut mark.geometry;
    let ring = circle(s, ids, "Ring", c, 60.0)?;
    let mut petals = Vec::new();
    for k in 0..6 {
        let t = f64::from(k) * 60.0_f64.to_radians();
        let pc = s.add_point(
            ids,
            Point::new(100.0 + 40.0 * t.cos(), 100.0 + 40.0 * t.sin()),
        )?;
        petals.push(circle(s, ids, &format!("Petal {}", k + 1), pc, 20.0)?);
    }
    s.add_element(ids, "Spark", Shape::Point { p: spark })?;
    let e = Ref::Element;
    let mut list = vec![
        (K::Radius(60.0), vec![e(ring)]),
        (K::Coincident, vec![Ref::Point(spark), e(ring)]),
    ];
    for k in 0..6 {
        list.push((K::Tangent, vec![e(petals[k]), e(petals[(k + 1) % 6])]));
    }
    for &p in &petals[1..] {
        list.push((K::Equal, vec![e(petals[0]), e(p)]));
    }
    constrain(s, ids, list)?;
    let mut accents = Sketch::new(ids, "Accents");
    let [dot] = points(&mut accents, ids, [(100.0, 100.0)])?;
    circle(&mut accents.geometry, ids, "Hub", dot, 8.0)?;
    let (mid, aid) = (mark.id, accents.id);
    let mut page = Page {
        id: ids.fresh(),
        name: "Pattern".into(),
        width_mm: 200.0,
        height_mm: 200.0,
        layers: vec![TreeNode::Sketch(mark), TreeNode::Sketch(accents)],
    };
    let pr = page.project(ids, aid, mid, Ref::Point(c))?;
    if let Some(l) = page.sketch_mut(aid) {
        let projected = l.geometry.projection_points(pr)[0];
        l.geometry.add_constraint(
            ids,
            K::Coincident,
            vec![Ref::Point(dot), Ref::Point(projected)],
        )?;
    }
    Ok(page)
}

impl Project {
    /// The structure sample. If it cannot be built, an empty project replaces it.
    pub fn showcase(name: impl Into<String>) -> Self {
        let name = name.into();
        Self::try_showcase(name.clone()).unwrap_or_else(|_| Project::new(name))
    }

    fn try_showcase(name: String) -> R<Self> {
        let mut ids = Ids::default();
        let pages = vec![
            bracket(&mut ids)?,
            pattern(&mut ids)?,
            Page::new(&mut ids, "Empty"),
        ];
        Ok(Self {
            name,
            unit: Unit::Mm,
            ids,
            pages,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_sketches(p: &Project) -> Vec<&Geometry> {
        p.pages
            .iter()
            .flat_map(|pg| pg.sketches().into_iter().map(|v| &v.sketch.geometry))
            .collect()
    }

    #[test]
    fn showcase_holds_each_part_of_the_model() {
        let p = Project::try_showcase("t".into()).unwrap();
        assert_eq!(p.pages.len(), 3);
        let sketches = all_sketches(&p);
        let mut shapes: Vec<&str> = sketches
            .iter()
            .flat_map(|s| s.elements.iter().map(|e| e.shape.kind()))
            .collect();
        shapes.sort_unstable();
        shapes.dedup();
        assert_eq!(
            shapes,
            ["Arc", "Circle", "Line", "Point", "Polygon", "Profile"]
        );
        let mut kinds: Vec<&str> = sketches
            .iter()
            .flat_map(|s| s.constraints.iter().map(|c| c.kind.name()))
            .collect();
        kinds.sort_unstable();
        kinds.dedup();
        assert_eq!(kinds.len(), 12, "{kinds:?}");
        let projections: Vec<_> = sketches.iter().flat_map(|s| &s.projections).collect();
        assert!(projections.iter().any(|pr| pr.lost));
        assert!(
            projections
                .iter()
                .any(|pr| matches!(pr.source, Ref::Point(_)))
        );
        // A chain: some source sketch projects itself.
        assert!(projections.iter().any(|pr| {
            p.pages[0]
                .sketch(pr.source_sketch)
                .is_some_and(|l| !l.geometry.projections.is_empty())
        }));
        // Nested groups, a hidden and locked group, a locked sketch, hidden and locked elements.
        let views = p.pages[0].sketches();
        let slots = views.iter().find(|v| v.sketch.name == "Slots").unwrap();
        assert!(slots.visible && !slots.locked);
        let centre = views
            .iter()
            .find(|v| v.sketch.name == "Centre lines")
            .unwrap();
        assert!(!centre.visible && centre.locked && centre.sketch.visible);
        assert!(views.iter().any(|v| v.sketch.locked));
        let elements: Vec<_> = sketches.iter().flat_map(|s| &s.elements).collect();
        assert!(elements.iter().any(|e| !e.visible));
        assert!(elements.iter().any(|e| e.locked));
        assert!(
            elements
                .iter()
                .any(|e| matches!(e.shape, Shape::Profile { fill: Some(_), .. }))
        );
        assert!(elements.iter().any(|e| e.style.construction));
        assert!(matches!(&p.pages[0].layers[1], TreeNode::Group(g)
            if g.children.iter().any(|n| matches!(n, TreeNode::Group(_)))));
    }
}
