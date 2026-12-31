//! The deletion of groups, sketches and elements as one change (spec 021, FR-012 to FR-014), and
//! the lock check that the deletion and a new name have in common.
use crate::{ElementRef, Id, Page, SketchError, TreeNode};
use std::collections::{BTreeMap, BTreeSet};

fn locked(name: &str) -> SketchError {
    SketchError::Refused(format!("\"{name}\" is locked. Unlock it first."))
}

/// The names of the locked groups and sketches on the path to `id`, from the outside. `None` if
/// the nodes do not hold `id`.
fn locks(nodes: &[TreeNode], id: Id) -> Option<Vec<&str>> {
    nodes.iter().find_map(|node| {
        let (own, name, lock, inside) = match node {
            TreeNode::Group(g) => (g.id, &g.name, g.locked, locks(&g.children, id)),
            TreeNode::Sketch(l) => (l.id, &l.name, l.locked, None),
        };
        let mut names = inside.or_else(|| (own == id).then(Vec::new))?;
        if lock {
            names.insert(0, name);
        }
        Some(names)
    })
}

/// The name of the first locked part of a node: the node, a group or a sketch in it, or a profile.
fn locked_part(node: &TreeNode) -> Option<&str> {
    match node {
        TreeNode::Group(g) if g.locked => Some(&g.name),
        TreeNode::Group(g) => g.children.iter().find_map(locked_part),
        TreeNode::Sketch(l) if l.locked => Some(&l.name),
        TreeNode::Sketch(l) => l
            .geometry
            .elements
            .iter()
            .find(|e| e.locked)
            .map(|e| e.name.as_str()),
    }
}

/// The id of a node and the children of a group.
fn parts(node: &TreeNode) -> (Id, &[TreeNode]) {
    match node {
        TreeNode::Group(g) => (g.id, &g.children),
        TreeNode::Sketch(l) => (l.id, &[]),
    }
}

/// Removes the nodes `ids` from the tree. [`check_nodes`] comes first.
fn remove_nodes(nodes: &mut Vec<TreeNode>, ids: &BTreeSet<Id>) {
    nodes.retain(|node| !ids.contains(&parts(node).0));
    for node in nodes {
        if let TreeNode::Group(g) = node {
            remove_nodes(&mut g.children, ids);
        }
    }
}

/// Removes the nodes that the deletion of `ids` finds from `ids`, and gives the number of the
/// sketches that stay. A locked node, a locked parent (`lock` is its name) or a locked part of a
/// node refuses the deletion.
fn check_nodes(
    nodes: &[TreeNode],
    ids: &mut BTreeSet<Id>,
    lock: Option<&str>,
) -> Result<usize, SketchError> {
    let mut left = 0;
    for node in nodes {
        let (id, children) = parts(node);
        if ids.remove(&id) {
            if let Some(name) = lock.or_else(|| locked_part(node)) {
                return Err(locked(name));
            }
            forget(children, ids);
            continue;
        }
        left += match node {
            TreeNode::Sketch(_) => 1,
            TreeNode::Group(g) => check_nodes(children, ids, lock.or(g.locked.then_some(&g.name)))?,
        };
    }
    Ok(left)
}

/// Removes the nodes inside a deleted group from the set. They go away with the group.
fn forget(nodes: &[TreeNode], ids: &mut BTreeSet<Id>) {
    for node in nodes {
        let (id, children) = parts(node);
        ids.remove(&id);
        forget(children, ids);
    }
}

impl Page {
    /// Refuses a group or a sketch that is locked or in a locked group.
    pub fn check_node(&self, id: Id) -> Result<(), SketchError> {
        let locks = locks(&self.layers, id).ok_or(SketchError::NotFound(id))?;
        locks.first().map_or(Ok(()), |name| Err(locked(name)))
    }

    /// Refuses an element that is locked, in a locked profile or in a locked sketch.
    pub fn check_element(&self, r: ElementRef) -> Result<(), SketchError> {
        self.check_node(r.sketch)?;
        let (sketch, e) = self.element(r).ok_or(SketchError::NotFound(r.element))?;
        let profile = || sketch.geometry.profiles_of(e.id).find(|p| p.locked);
        match e.locked.then_some(e).or_else(profile) {
            Some(e) => Err(locked(&e.name)),
            None => Ok(()),
        }
    }

    /// The number of the direct children of a group.
    pub fn group_len(&self, id: Id) -> Option<usize> {
        fn find(nodes: &[TreeNode], id: Id) -> Option<usize> {
            nodes.iter().find_map(|node| match node {
                TreeNode::Group(g) if g.id == id => Some(g.children.len()),
                TreeNode::Group(g) => find(&g.children, id),
                TreeNode::Sketch(_) => None,
            })
        }
        find(&self.layers, id)
    }

    /// The name of a group or a sketch.
    pub fn node_name_mut(&mut self, id: Id) -> Option<&mut String> {
        fn find(nodes: &mut [TreeNode], id: Id) -> Option<&mut String> {
            nodes.iter_mut().find_map(|node| match node {
                TreeNode::Group(g) => {
                    if g.id == id {
                        Some(&mut g.name)
                    } else {
                        find(&mut g.children, id)
                    }
                }
                TreeNode::Sketch(l) => (l.id == id).then_some(&mut l.name),
            })
        }
        find(&mut self.layers, id)
    }

    /// The elements to delete in each sketch, or the reason why the deletion is not possible.
    fn deletion(
        &self,
        nodes: &BTreeSet<Id>,
        elements: &[ElementRef],
    ) -> Result<BTreeMap<Id, BTreeSet<Id>>, SketchError> {
        let mut by_sketch: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
        for r in elements {
            by_sketch.entry(r.sketch).or_default().insert(r.element);
        }
        for (&sketch, ids) in &mut by_sketch {
            self.check_node(sketch)?;
            let geometry = &self
                .sketch(sketch)
                .ok_or(SketchError::NotFound(sketch))?
                .geometry;
            let mut missing = ids.clone();
            for e in &geometry.elements {
                if missing.remove(&e.id) && e.link.is_some() {
                    return Err(SketchError::BadValue(
                        "Use Remove Projection for projected geometry.",
                    ));
                }
            }
            if let Some(&id) = missing.first() {
                return Err(SketchError::NotFound(id));
            }
            // The members of the deleted profiles that no other profile uses.
            let (gone, stay): (Vec<_>, Vec<_>) = geometry
                .elements
                .iter()
                .filter(|e| e.is_composed())
                .partition(|e| ids.contains(&e.id));
            let used: BTreeSet<Id> = stay.iter().flat_map(|p| p.members()).copied().collect();
            let members = gone.iter().flat_map(|p| p.members()).copied();
            ids.extend(members.filter(|m| !used.contains(m)));
            geometry.include_polygon_circles(ids);
            // A lock protects an element, and a profile protects its elements.
            for profile in &stay {
                if profile.locked && profile.members().iter().any(|m| ids.contains(m)) {
                    return Err(locked(&profile.name));
                }
            }
            for e in &geometry.elements {
                if e.locked && ids.contains(&e.id) {
                    return Err(locked(&e.name));
                }
            }
            geometry.check_last_shapes(ids)?;
        }
        let mut missing = nodes.clone();
        let left = check_nodes(&self.layers, &mut missing, None)?;
        if let Some(&id) = missing.first() {
            return Err(SketchError::NotFound(id));
        }
        if left == 0 {
            return Err(SketchError::BadValue(
                "A page must have one or more sketches.",
            ));
        }
        Ok(by_sketch)
    }

    /// Tells why [`Page::without`] is not possible. It does not copy the page.
    pub fn check_delete(
        &self,
        nodes: &BTreeSet<Id>,
        elements: &[ElementRef],
    ) -> Result<(), SketchError> {
        self.deletion(nodes, elements).map(|_| ())
    }

    /// A copy of the page without the groups and sketches `nodes` and without `elements`. A group
    /// goes away with its contents. A profile goes away with its elements, but an element that a
    /// different profile uses stays. The error tells why the deletion is not possible.
    pub fn without(
        &self,
        allocator: &mut crate::Ids,
        nodes: &BTreeSet<Id>,
        elements: &[ElementRef],
    ) -> Result<Page, SketchError> {
        let mut next = allocator.clone();
        let by_sketch = self.deletion(nodes, elements)?;
        let mut page = self.clone();
        for (sketch, ids) in by_sketch {
            page.sketch_mut(sketch)
                .ok_or(SketchError::NotFound(sketch))?
                .geometry
                .delete_elements(&mut next, &ids)?;
        }
        remove_nodes(&mut page.layers, nodes);
        page.refresh_projections();
        *allocator = next;
        Ok(page)
    }

    /// The `nodes` without those inside a different node of the set.
    pub fn outermost(&self, nodes: &BTreeSet<Id>) -> BTreeSet<Id> {
        fn collect(tree: &[TreeNode], nodes: &BTreeSet<Id>, out: &mut BTreeSet<Id>) {
            for node in tree {
                let (id, children) = parts(node);
                if nodes.contains(&id) {
                    out.insert(id);
                } else {
                    collect(children, nodes, out);
                }
            }
        }
        let mut out = BTreeSet::new();
        collect(&self.layers, nodes, &mut out);
        out
    }

    /// The projections that lost their source.
    pub fn lost_projections(&self) -> BTreeSet<Id> {
        let sketches = self.sketches();
        let all = sketches.iter().flat_map(|v| &v.sketch.geometry.projections);
        all.filter(|p| p.lost).map(|p| p.id).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, Ids, Point, Project, Sketch};
    use sketchanova_sketch::Ref;

    /// Layer A with a closed triangle in two profiles P and Q that share the edge "ab", and a
    /// free line. Layer B is in the group G and has a projection of the free line.
    fn page() -> (Project, Id, Id, Id) {
        let mut project = Project::new("Delete");
        let Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let a = page.sketches()[0].sketch.id;
        let geometry = &mut page.sketch_mut(a).unwrap().geometry;
        let mut line = |ids: &mut Ids, name: &str, from: (f64, f64), to: (f64, f64)| {
            let at = |p: (f64, f64)| Point::new(p.0, p.1);
            let id = geometry.add_line(ids, at(from), at(to)).unwrap();
            geometry.element_mut(id).unwrap().name = name.into();
            id
        };
        let ab = line(ids, "ab", (0., 0.), (10., 0.));
        let bc = line(ids, "bc", (10., 0.), (5., 8.));
        let ca = line(ids, "ca", (5., 8.), (0., 0.));
        let bd = line(ids, "bd", (10., 0.), (5., -8.));
        let da = line(ids, "da", (5., -8.), (0., 0.));
        let free = line(ids, "free", (20., 0.), (30., 0.));
        for (name, members) in [("P", vec![ab, bc, ca]), ("Q", vec![ab, bd, da])] {
            let id = page.create_profile(ids, a, &members).unwrap();
            let e = page
                .sketch_mut(a)
                .unwrap()
                .geometry
                .element_mut(id)
                .unwrap();
            e.name = name.into();
        }
        let b = Sketch::new(ids, "B");
        let (b_id, group) = (b.id, ids.fresh());
        page.layers.push(TreeNode::Group(Group {
            id: group,
            name: "G".into(),
            visible: true,
            locked: false,
            children: vec![TreeNode::Sketch(b)],
        }));
        page.project(ids, b_id, a, Ref::Element(free)).unwrap();
        project.validate().unwrap();
        (project, a, b_id, group)
    }

    fn find(page: &Page, sketch: Id, name: &str) -> ElementRef {
        let geometry = &page.sketch(sketch).unwrap().geometry;
        let element = geometry
            .elements
            .iter()
            .find(|e| e.name == name)
            .unwrap()
            .id;
        ElementRef { sketch, element }
    }

    fn names(page: &Page, sketch: Id) -> Vec<String> {
        let geometry = &page.sketch(sketch).unwrap().geometry;
        geometry.elements.iter().map(|e| e.name.clone()).collect()
    }

    fn check(project: &Project, page: Page) -> Page {
        let mut project = project.clone();
        project.pages[0] = page;
        project.validate().unwrap();
        project.pages.remove(0)
    }

    #[test]
    fn a_profile_goes_with_its_elements_but_a_shared_element_stays() {
        let (project, a, ..) = page();
        let page = &project.pages[0];
        let none = BTreeSet::new();
        let after = check(
            &project,
            page.without(
                &mut sketchanova_sketch::Ids::default(),
                &none,
                &[find(page, a, "P")],
            )
            .unwrap(),
        );
        assert_eq!(names(&after, a), ["ab", "bd", "da", "Q", "free"]);
        let both = [find(page, a, "P"), find(page, a, "Q")];
        let after = check(
            &project,
            page.without(&mut sketchanova_sketch::Ids::default(), &none, &both)
                .unwrap(),
        );
        assert_eq!(names(&after, a), ["free"]);
        // The user selected the shared element: it leaves the other profile.
        let shared = [find(page, a, "P"), find(page, a, "ab")];
        let after = check(
            &project,
            page.without(&mut sketchanova_sketch::Ids::default(), &none, &shared)
                .unwrap(),
        );
        assert_eq!(names(&after, a), ["bd", "da", "Q", "free"]);
        assert_eq!(counts(page).0, 7);
        assert_eq!(counts(&after).0, 4);
    }

    fn counts(page: &Page) -> (usize, usize) {
        let sketches = page.sketches();
        let elements = sketches.iter().flat_map(|v| &v.sketch.geometry.elements);
        (
            elements.filter(|e| !e.is_composed()).count(),
            page.lost_projections().len(),
        )
    }

    #[test]
    fn a_deleted_source_makes_its_projections_lost() {
        let (project, a, b, group) = page();
        let page = &project.pages[0];
        let free = [find(page, a, "free")];
        let after = check(
            &project,
            page.without(
                &mut sketchanova_sketch::Ids::default(),
                &BTreeSet::new(),
                &free,
            )
            .unwrap(),
        );
        assert_eq!(counts(&after), (6, 1));
        let after = check(
            &project,
            page.without(
                &mut sketchanova_sketch::Ids::default(),
                &BTreeSet::from([a]),
                &[],
            )
            .unwrap(),
        );
        assert_eq!(counts(&after), (1, 1));
        // A group and its child count one time, and the sketch in the group goes away.
        assert_eq!(page.outermost(&[group, b].into()), [group].into());
        assert_eq!(page.outermost(&[a, b].into()), [a, b].into());
        let after = check(
            &project,
            page.without(
                &mut sketchanova_sketch::Ids::default(),
                &[group, b].into(),
                &[],
            )
            .unwrap(),
        );
        assert_eq!(after.layers.len(), 1);
        assert_eq!(counts(&after), (6, 0));
    }

    #[test]
    fn a_refusal_gives_its_reason() {
        let (mut project, a, b, group) = page();
        let page = &mut project.pages[0];
        let why = |page: &Page, nodes: &[Id], elements: &[ElementRef]| {
            let nodes = nodes.iter().copied().collect();
            let why = page
                .without(&mut sketchanova_sketch::Ids::default(), &nodes, elements)
                .unwrap_err();
            assert_eq!(page.check_delete(&nodes, elements), Err(why.clone()));
            why.to_string()
        };
        let last = "A page must have one or more sketches.";
        assert_eq!(why(page, &[a, group], &[]), last);
        assert_eq!(why(page, &[a, b], &[]), last);
        let link = page.sketch(b).unwrap().geometry.elements[0].id;
        let projected = ElementRef {
            sketch: b,
            element: link,
        };
        let use_remove = "Use Remove Projection for projected geometry.";
        assert_eq!(why(page, &[], &[projected]), use_remove);
        assert!(why(page, &[Id(9_999)], &[]).contains("does not exist"));

        let (p, ab, free) = (
            find(page, a, "P"),
            find(page, a, "ab"),
            find(page, a, "free"),
        );
        let lock = |page: &mut Page, r: ElementRef, on| {
            let geometry = &mut page.sketch_mut(r.sketch).unwrap().geometry;
            geometry.element_mut(r.element).unwrap().locked = on;
        };
        let p_locked = "\"P\" is locked. Unlock it first.";
        lock(page, p, true);
        assert_eq!(why(page, &[], &[p]), p_locked);
        assert_eq!(why(page, &[], &[ab]), p_locked);
        assert_eq!(page.check_element(ab).unwrap_err().to_string(), p_locked);
        assert_eq!(why(page, &[a], &[]), p_locked);
        assert!(
            page.without(
                &mut sketchanova_sketch::Ids::default(),
                &BTreeSet::new(),
                &[free]
            )
            .is_ok()
        );
        lock(page, p, false);
        page.sketch_mut(a).unwrap().locked = true;
        assert_eq!(
            why(page, &[a], &[]),
            "\"Sketch 1\" is locked. Unlock it first."
        );
        assert_eq!(
            why(page, &[], &[free]),
            "\"Sketch 1\" is locked. Unlock it first."
        );
        page.sketch_mut(a).unwrap().locked = false;
        assert_eq!(page.check_element(free), Ok(()));
        // A locked parent protects its sketch, and a locked sketch protects its group.
        let TreeNode::Group(g) = &mut page.layers[1] else {
            panic!("The second node is the group")
        };
        g.locked = true;
        assert_eq!(why(page, &[b], &[]), "\"G\" is locked. Unlock it first.");
        assert_eq!(
            why(page, &[], &[projected]),
            "\"G\" is locked. Unlock it first."
        );
        assert_eq!(
            page.check_node(b).unwrap_err().to_string(),
            "\"G\" is locked. Unlock it first."
        );
        assert_eq!(page.check_node(a), Ok(()));
        // The lock also protects a projection.
        let projection = page.sketch(b).unwrap().geometry.projections[0].id;
        let before = page.clone();
        assert!(page.remove_projection(b, projection).is_err());
        assert_eq!(*page, before);
        let TreeNode::Group(g) = &mut page.layers[1] else {
            panic!("The second node is the group")
        };
        g.locked = false;
        page.sketch_mut(b).unwrap().locked = true;
        assert_eq!(
            why(page, &[group], &[]),
            "\"B\" is locked. Unlock it first."
        );
    }

    /// Spec 031, FR-010: the check and the deletion agree about a locked last shape.
    #[test]
    fn the_check_knows_that_a_locked_circle_cannot_get_the_fill() {
        let mut project = crate::Project::new("t");
        let crate::Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let at = sketchanova_geom::Point::default();
        let [outer, hole] = [9.0, 2.0].map(|r| g.add_circle(ids, at, r).unwrap());
        let (ring, _) = g.create_profile(ids, &[outer, hole]).unwrap();
        g.element_mut(ring).unwrap().fill = Some([1, 2, 3, 4]);
        for locked in [false, true] {
            let g = &mut page.sketch_mut(sketch).unwrap().geometry;
            g.element_mut(outer).unwrap().locked = locked;
            let element = [ElementRef {
                sketch,
                element: hole,
            }];
            let check = page.check_delete(&BTreeSet::new(), &element);
            let result = page.without(
                &mut sketchanova_sketch::Ids::default(),
                &BTreeSet::new(),
                &element,
            );
            assert_eq!((check.is_err(), result.is_err()), (locked, locked));
        }
    }
}
