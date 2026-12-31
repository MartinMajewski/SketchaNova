//! The rules that a project must obey after it is read from a file (contracts/project-file.md,
//! "Rules checked after reading"; research D11). The file is hostile input (constitution IV).
use crate::{Page, Project, TreeNode};
use sketchanova_sketch::{Geometry, Id, Ref, SAME_MM, check_refs};
use std::collections::BTreeSet;

/// The number of groups inside each other that a project file can have. The file reader stops at
/// 128 levels of JSON: a group has 3 levels, and the other parts have 13.
pub const MAX_GROUP_DEPTH: usize = 38;

fn depth(nodes: &[TreeNode]) -> usize {
    let groups = nodes.iter().filter_map(|node| match node {
        TreeNode::Group(g) => Some(1 + depth(&g.children)),
        TreeNode::Sketch(_) => None,
    });
    groups.max().unwrap_or(0)
}

impl Project {
    /// Checks the eight rules. The text of the error gives the first rule that fails.
    pub fn validate(&self) -> Result<(), String> {
        // Rule 1: pages and sketches.
        if self.pages.is_empty() {
            return Err("Rule 1: the project has no page.".into());
        }
        // Rule 2: unique ids, and `ids.next` above all of them. The space above it is so large
        // that no edit can use all ids.
        if self.ids.next > u64::MAX - (1 << 32) {
            return Err("Rule 2: the next id is too large.".into());
        }
        let mut seen = BTreeSet::new();
        for page in &self.pages {
            if page.sketches().is_empty() {
                return Err(format!("Rule 1: the page \"{}\" has no sketch.", page.name));
            }
            if depth(&page.layers) > MAX_GROUP_DEPTH {
                return Err(format!(
                    "Rule 1: the page \"{}\" has more than {MAX_GROUP_DEPTH} groups inside each other.",
                    page.name
                ));
            }
            let mut ids = vec![page.id];
            node_ids(&page.layers, &mut ids);
            for v in page.sketches() {
                sketch_ids(&v.sketch.geometry, &mut ids);
            }
            for id in ids {
                if !seen.insert(id) {
                    return Err(format!("Rule 2: the id {} is used two times.", id.0));
                }
                if id.0 >= self.ids.next {
                    return Err(format!(
                        "Rule 2: the id {} is not less than the next id {}.",
                        id.0, self.ids.next
                    ));
                }
            }
        }
        for page in &self.pages {
            check_page(page)?;
        }
        Ok(())
    }
}

fn node_ids(nodes: &[TreeNode], out: &mut Vec<Id>) {
    for node in nodes {
        match node {
            TreeNode::Sketch(l) => out.push(l.id),
            TreeNode::Group(g) => {
                out.push(g.id);
                node_ids(&g.children, out);
            }
        }
    }
}

fn sketch_ids(s: &Geometry, out: &mut Vec<Id>) {
    out.extend(s.points.iter().map(|p| p.id));
    out.extend(s.elements.iter().map(|e| e.id));
    out.extend(s.constraints.iter().map(|c| c.id));
    out.extend(s.projections.iter().map(|p| p.id));
}

/// Rules 3 to 6 for one page.
fn check_page(page: &Page) -> Result<(), String> {
    let size_ok = |v: f64| v.is_finite() && v > 0.0;
    if !size_ok(page.width_mm) || !size_ok(page.height_mm) {
        return Err(format!(
            "Rule 5: the page \"{}\" has a width or a height that is not more than 0 mm.",
            page.name
        ));
    }
    for v in page.sketches() {
        let (sketch, s) = (v.sketch, &v.sketch.geometry);
        let at =
            |rule: u8, what: String| format!("Rule {rule}: sketch \"{}\": {what}", sketch.name);
        for p in &s.points {
            if !p.pos.x.is_finite() || !p.pos.y.is_finite() {
                return Err(at(5, format!("the point {} is not a number.", p.id.0)));
            }
        }
        let owner_ok =
            |link: Option<Id>| link.is_none_or(|l| s.projections.iter().any(|p| p.id == l));
        for p in &s.points {
            if !owner_ok(p.link) {
                return Err(at(3, format!("the point {} has no projection.", p.id.0)));
            }
        }
        for e in &s.elements {
            if !owner_ok(e.link) {
                return Err(at(
                    3,
                    format!("the element \"{}\" has no projection.", e.name),
                ));
            }
            if let Some(id) = e
                .shape
                .points()
                .into_iter()
                .find(|&id| s.point(id).is_none())
            {
                return Err(at(
                    3,
                    format!(
                        "the element \"{}\" uses the missing point {}.",
                        e.name, id.0
                    ),
                ));
            }
            // A projection moves or removes its points, so no other element can use them.
            let own = |id: &Id| s.point(*id).is_some_and(|p| p.link == e.link);
            if !e.shape.points().iter().all(own) {
                return Err(at(
                    3,
                    format!("the element \"{}\" uses a point of a projection.", e.name),
                ));
            }
            if e.is_composed() {
                if e.link.is_some() {
                    return Err(at(7, format!("the profile \"{}\" is projected.", e.name)));
                }
                s.check_members(e.members())
                    .map_err(|err| at(7, format!("the profile \"{}\": {err}", e.name)))?;
            }
            if e.fill.is_some() && !e.can_fill() {
                return Err(at(
                    7,
                    format!("the element \"{}\" cannot have a fill.", e.name),
                ));
            }
            if s.end_error(&e.shape) > SAME_MM || s.end_error(&e.shape).is_nan() {
                return Err(at(
                    8,
                    format!("the end of the arc \"{}\" is not on its circle.", e.name),
                ));
            }
            if !e.style.stroke_mm.is_finite() {
                return Err(at(
                    5,
                    format!("the line width of \"{}\" is not a number.", e.name),
                ));
            }
            e.shape
                .check_values()
                .map_err(|err| at(5, format!("the element \"{}\": {err}", e.name)))?;
        }
        for c in &s.constraints {
            c.kind
                .check_value()
                .map_err(|err| at(5, format!("the constraint {}: {err}", c.id.0)))?;
            check_refs(&c.kind, &c.refs, s)
                .map_err(|err| at(4, format!("the constraint {}: {err}", c.id.0)))?;
            if c.derived && !c.kind.is_dimension() {
                return Err(at(
                    4,
                    format!("the constraint {} cannot be derived.", c.id.0),
                ));
            }
            if let Some(place) = c.place {
                if !c.kind.accepts_place() {
                    return Err(at(
                        4,
                        format!("the constraint {} cannot have a position.", c.id.0),
                    ));
                }
                if !place.iter().all(|v| v.is_finite()) {
                    return Err(at(
                        5,
                        format!("the position of the constraint {} is not a number.", c.id.0),
                    ));
                }
            }
        }
        for p in &s.projections {
            if p.source_sketch == sketch.id {
                return Err(at(
                    6,
                    format!("the projection {} projects from its own sketch.", p.id.0),
                ));
            }
            if page.reaches(p.source_sketch, sketch.id) {
                return Err(at(6, format!("the projection {} makes a loop.", p.id.0)));
            }
            if p.lost {
                continue;
            }
            let found = page
                .sketch(p.source_sketch)
                .is_some_and(|src| match p.source {
                    Ref::Point(id) => src.geometry.point(id).is_some(),
                    Ref::Element(id) => src.geometry.element(id).is_some_and(|e| !e.is_composed()),
                });
            if !found {
                return Err(at(
                    3,
                    format!("the source of the projection {} is missing.", p.id.0),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, Sketch};
    use sketchanova_sketch::{ConstraintKind, Shape};

    fn sample() -> Project {
        Project::sample("t")
    }

    fn holes(p: &mut Project) -> &mut Geometry {
        let id = p.pages[0]
            .sketches()
            .iter()
            .find(|v| v.sketch.name == "Holes")
            .unwrap()
            .sketch
            .id;
        &mut p.pages[0].sketch_mut(id).unwrap().geometry
    }

    fn rule(p: &Project) -> String {
        p.validate().unwrap_err()[..6].to_owned()
    }

    #[test]
    fn samples_are_valid() {
        assert_eq!(sample().validate(), Ok(()));
        assert_eq!(Project::showcase("s").validate(), Ok(()));
    }

    #[test]
    fn rule_1_pages_and_sketches() {
        let mut p = sample();
        p.pages.clear();
        assert_eq!(rule(&p), "Rule 1");
        let mut p = sample();
        p.pages[0].layers = vec![TreeNode::Group(Group {
            id: Id(9_000),
            name: "Empty".into(),
            visible: true,
            locked: false,
            children: vec![],
        })];
        assert_eq!(rule(&p), "Rule 1");
    }

    #[test]
    fn rule_2_ids() {
        let mut p = sample();
        let id = p.pages[0].id;
        p.pages[1].id = id;
        assert_eq!(rule(&p), "Rule 2");
        let mut p = sample();
        p.ids.next = 1;
        assert_eq!(rule(&p), "Rule 2");
    }

    #[test]
    fn rule_3_references() {
        let mut p = sample();
        let s = holes(&mut p);
        let missing = Id(8_000);
        if let Shape::Circle { center, .. } = &mut s.elements[0].shape {
            *center = missing;
        }
        assert_eq!(rule(&p), "Rule 3");
        let mut p = sample();
        holes(&mut p).projections[0].source = Ref::Element(Id(8_000));
        assert_eq!(rule(&p), "Rule 3");
        // A lost projection may point to a missing source.
        holes(&mut p).projections[0].lost = true;
        assert_eq!(p.validate(), Ok(()));
    }

    #[test]
    fn rule_4_constraint_table() {
        let mut p = sample();
        let s = holes(&mut p);
        let c = s
            .constraints
            .iter_mut()
            .find(|c| matches!(c.kind, ConstraintKind::Radius(_)))
            .unwrap();
        c.kind = ConstraintKind::Parallel;
        assert_eq!(rule(&p), "Rule 4");
    }

    #[test]
    fn only_a_dimension_can_be_derived() {
        let mut p = sample();
        holes(&mut p)
            .constraints
            .iter_mut()
            .find(|c| !c.kind.is_dimension())
            .unwrap()
            .derived = true;
        assert_eq!(rule(&p), "Rule 4");
    }

    #[test]
    fn only_a_dimension_has_a_finite_position() {
        let mut p = sample();
        let c = holes(&mut p).constraints.iter_mut();
        let radius = |c: &&mut sketchanova_sketch::Constraint| c.kind.is_dimension();
        c.filter(radius).for_each(|c| c.place = Some([1., -2.]));
        assert_eq!(p.validate(), Ok(()));
        for (dimension, place, expected) in [
            (true, [f64::NAN, 0.], "Rule 5"),
            (true, [0., f64::INFINITY], "Rule 5"),
            (false, [1., 1.], "Rule 4"),
        ] {
            let mut p = sample();
            let mut list = holes(&mut p).constraints.iter_mut();
            let c = list.find(|c| c.kind.is_dimension() == dimension).unwrap();
            c.place = Some(place);
            assert_eq!(rule(&p), expected);
        }
    }

    #[test]
    fn rule_5_numbers() {
        let mut p = sample();
        holes(&mut p).points[0].pos.x = f64::NAN;
        assert_eq!(rule(&p), "Rule 5");
        let mut p = sample();
        if let Shape::Circle { radius, .. } = &mut holes(&mut p).elements[0].shape {
            *radius = 0.0;
        }
        assert_eq!(rule(&p), "Rule 5");
        let mut p = sample();
        p.pages[0].width_mm = 0.0;
        assert_eq!(rule(&p), "Rule 5");
    }

    #[test]
    fn rule_6_loops() {
        let mut p = sample();
        let s = holes(&mut p);
        let own = s.projections[0].clone();
        let sketch = p.pages[0]
            .sketches()
            .iter()
            .find(|v| v.sketch.name == "Holes")
            .unwrap()
            .sketch
            .id;
        holes(&mut p).projections[0].source_sketch = sketch;
        assert_eq!(rule(&p), "Rule 6");
        // Outline projects back from Holes: a loop.
        let mut p = sample();
        let id = p.ids.fresh();
        let outline: &mut Sketch = {
            let id = p.pages[0]
                .sketches()
                .iter()
                .find(|v| v.sketch.name == "Outline")
                .unwrap()
                .sketch
                .id;
            p.pages[0].sketch_mut(id).unwrap()
        };
        outline
            .geometry
            .projections
            .push(sketchanova_sketch::Projection {
                id,
                source_sketch: sketch,
                ..own
            });
        assert_eq!(rule(&p), "Rule 6");
    }
}
