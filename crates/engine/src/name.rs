//! The name of a step from the difference between two copies (spec 022, contract edit-menu.md).
//! A command gives its own name. All other changes, for example a click on an eye, use this.
use sketchanova_doc::{Id, Project, TreeNode};
use sketchanova_sketch::{Element, Shape, Style};
use std::collections::BTreeMap;

/// A group, a sketch or an element, without its geometry.
#[derive(PartialEq)]
struct Item<'a> {
    parent: Id,
    /// The position among all items, in drawing order.
    order: usize,
    name: &'a str,
    visible: bool,
    locked: bool,
    element: Option<&'a Element>,
}

impl Item<'_> {
    fn style(&self) -> Option<&Style> {
        self.element.map(|e| &e.style)
    }

    fn is_profile(&self) -> bool {
        self.element.is_some_and(Element::is_profile)
    }

    fn fill(&self) -> Option<sketchanova_doc::Rgba> {
        match self.element?.shape {
            Shape::Profile { fill, .. } => fill,
            _ => None,
        }
    }
}

type Items<'a> = BTreeMap<Id, Item<'a>>;

fn collect<'a>(nodes: &'a [TreeNode], parent: Id, out: &mut Items<'a>) {
    for node in nodes {
        let order = out.len();
        let mut add = |id, name, visible, locked| {
            let element = None;
            out.insert(
                id,
                Item {
                    parent,
                    order,
                    name,
                    visible,
                    locked,
                    element,
                },
            );
        };
        match node {
            TreeNode::Group(g) => {
                add(g.id, &g.name, g.visible, g.locked);
                collect(&g.children, g.id, out);
            }
            TreeNode::Sketch(l) => {
                add(l.id, &l.name, l.visible, l.locked);
                for e in &l.geometry.elements {
                    let item = Item {
                        parent: l.id,
                        order: out.len(),
                        name: &e.name,
                        visible: e.visible,
                        locked: e.locked,
                        element: Some(e),
                    };
                    out.insert(e.id, item);
                }
            }
        }
    }
}

fn items(project: &Project) -> Items<'_> {
    let mut out = Items::new();
    for page in &project.pages {
        collect(&page.layers, page.id, &mut out);
    }
    out
}

/// The first rule that applies gives the name.
pub fn change_name(before: &Project, after: &Project) -> &'static str {
    match after.pages.len().cmp(&before.pages.len()) {
        std::cmp::Ordering::Greater => return "Add Page",
        std::cmp::Ordering::Less => return "Delete Page",
        std::cmp::Ordering::Equal => {}
    }
    if before.unit != after.unit {
        return "Change Unit";
    }
    let pages = || before.pages.iter().zip(&after.pages);
    if pages().any(|(a, b)| (a.width_mm, a.height_mm) != (b.width_mm, b.height_mm)) {
        return "Change Page Size";
    }
    let (old, new) = (items(before), items(after));
    let added = || new.iter().filter(|(id, _)| !old.contains_key(id));
    let removed = || old.iter().filter(|(id, _)| !new.contains_key(id));
    // A fill in the properties panel makes the profile of a circle or a polygon.
    let only_profiles = added().chain(removed()).all(|(_, i)| i.is_profile());
    if removed().next().is_some() {
        return if only_profiles {
            "Change Style"
        } else {
            "Delete"
        };
    }
    if added().next().is_some() {
        return if only_profiles {
            "Change Style"
        } else if added().any(|(_, i)| i.element.is_none()) {
            "Add Sketch"
        } else {
            "Add"
        };
    }
    let pairs = || old.values().zip(new.values());
    if pairs().any(|(a, b)| (a.parent, a.order) != (b.parent, b.order)) {
        "Move"
    } else if before.name != after.name
        || pages().any(|(a, b)| a.name != b.name)
        || pairs().any(|(a, b)| a.name != b.name)
    {
        "Rename"
    } else if let Some((_, b)) = pairs().find(|(a, b)| a.visible != b.visible) {
        if b.visible { "Show" } else { "Hide" }
    } else if let Some((_, b)) = pairs().find(|(a, b)| a.locked != b.locked) {
        if b.locked { "Lock" } else { "Unlock" }
    } else if pairs().any(|(a, b)| a.style() != b.style() || a.fill() != b.fill()) {
        "Change Style"
    } else {
        // Only positions, sizes, constraints and projections are left. The interface can change
        // only positions and sizes in this way.
        "Change Geometry"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Sketch;
    use sketchanova_geom::Unit;

    #[test]
    fn each_difference_has_its_name() {
        type Change = fn(&mut Project);
        fn sketch(p: &mut Project) -> &mut Sketch {
            let id = p.pages[0].sketches()[0].sketch.id;
            p.pages[0].sketch_mut(id).unwrap()
        }
        let changes: [(&str, Change); 20] = [
            ("Add Page", |p| assert_eq!(p.add_page(), 2)),
            ("Delete Page", |p| p.delete_page(1).unwrap()),
            ("Change Unit", |p| p.unit = Unit::In),
            ("Change Page Size", |p| p.pages[1].width_mm += 1.0),
            ("Add Sketch", |p| {
                let sketch = Sketch::new(&mut p.ids, "New");
                p.pages[0].layers.push(TreeNode::Sketch(sketch));
            }),
            ("Delete", |p| drop(p.pages[0].layers.pop())),
            ("Delete", |p| drop(sketch(p).geometry.elements.pop())),
            ("Add", |p| {
                let mut e = sketch(p).geometry.elements[0].clone();
                e.id = p.ids.fresh();
                sketch(p).geometry.elements.push(e);
            }),
            ("Move", |p| p.pages[0].layers.swap(0, 1)),
            ("Move", |p| sketch(p).geometry.elements.swap(0, 1)),
            ("Rename", |p| p.pages[0].name.push('x')),
            ("Rename", |p| sketch(p).name.push('x')),
            ("Rename", |p| sketch(p).geometry.elements[0].name.push('x')),
            ("Hide", |p| sketch(p).visible = false),
            ("Hide", |p| sketch(p).geometry.elements[0].visible = false),
            ("Lock", |p| sketch(p).locked = true),
            ("Change Style", |p| {
                sketch(p).geometry.elements[0].style.stroke_mm += 1.0;
            }),
            ("Change Style", |p| {
                let mut e = sketch(p).geometry.elements[0].clone();
                (e.id, e.shape) = (
                    p.ids.fresh(),
                    Shape::Profile {
                        elements: vec![],
                        fill: None,
                    },
                );
                sketch(p).geometry.elements.push(e);
            }),
            ("Change Geometry", |p| {
                sketch(p).geometry.points[0].pos.x += 1.0;
            }),
            // Two differences: the first rule wins.
            ("Rename", |p| {
                sketch(p).name.push('x');
                sketch(p).visible = false;
            }),
        ];
        let mut before = Project::sample("Test");
        if before.pages.len() < 2 {
            before.add_page();
        }
        for (i, (name, change)) in changes.into_iter().enumerate() {
            let mut after = before.clone();
            change(&mut after);
            assert_eq!(change_name(&before, &after), name, "change {i}");
        }
        let mut hidden = before.clone();
        sketch(&mut hidden).visible = false;
        assert_eq!(change_name(&hidden, &before), "Show");
        sketch(&mut hidden).visible = true;
        sketch(&mut hidden).locked = true;
        assert_eq!(change_name(&hidden, &before), "Unlock");
    }
}
