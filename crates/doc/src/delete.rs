//! The deletion of groups, layers and elements as one change (spec 021, FR-012 to FR-014), and
//! the lock check that the deletion and a new name have in common.
use crate::{ElementRef, Id, LayerNode, Page, SketchError};
use std::collections::{BTreeMap, BTreeSet};

fn locked(name: &str) -> SketchError {
    SketchError::Refused(format!("\"{name}\" is locked. Unlock it first."))
}

/// The names of the locked groups and layers on the path to `id`, from the outside. `None` if
/// the nodes do not hold `id`.
fn locks(nodes: &[LayerNode], id: Id) -> Option<Vec<&str>> {
    nodes.iter().find_map(|node| {
        let (own, name, lock, inside) = match node {
            LayerNode::Group(g) => (g.id, &g.name, g.locked, locks(&g.children, id)),
            LayerNode::Layer(l) => (l.id, &l.name, l.locked, None),
        };
        let mut names = inside.or_else(|| (own == id).then(Vec::new))?;
        if lock {
            names.insert(0, name);
        }
        Some(names)
    })
}

/// The name of the first locked part of a node: the node, a group or a layer in it, or a profile.
fn locked_part(node: &LayerNode) -> Option<&str> {
    match node {
        LayerNode::Group(g) if g.locked => Some(&g.name),
        LayerNode::Group(g) => g.children.iter().find_map(locked_part),
        LayerNode::Layer(l) if l.locked => Some(&l.name),
        LayerNode::Layer(l) => l
            .sketch
            .elements
            .iter()
            .find(|e| e.locked)
            .map(|e| e.name.as_str()),
    }
}

/// The id of a node and the children of a group.
fn parts(node: &LayerNode) -> (Id, &[LayerNode]) {
    match node {
        LayerNode::Group(g) => (g.id, &g.children),
        LayerNode::Layer(l) => (l.id, &[]),
    }
}

/// Removes the nodes `ids` from the tree. [`check_nodes`] comes first.
fn remove_nodes(nodes: &mut Vec<LayerNode>, ids: &BTreeSet<Id>) {
    nodes.retain(|node| !ids.contains(&parts(node).0));
    for node in nodes {
        if let LayerNode::Group(g) = node {
            remove_nodes(&mut g.children, ids);
        }
    }
}

/// Removes the nodes that the deletion of `ids` finds from `ids`, and gives the number of the
/// layers that stay. A locked node, a locked parent (`lock` is its name) or a locked part of a
/// node refuses the deletion.
fn check_nodes(
    nodes: &[LayerNode],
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
            LayerNode::Layer(_) => 1,
            LayerNode::Group(g) => {
                check_nodes(children, ids, lock.or(g.locked.then_some(&g.name)))?
            }
        };
    }
    Ok(left)
}

/// Removes the nodes inside a deleted group from the set. They go away with the group.
fn forget(nodes: &[LayerNode], ids: &mut BTreeSet<Id>) {
    for node in nodes {
        let (id, children) = parts(node);
        ids.remove(&id);
        forget(children, ids);
    }
}

impl Page {
    /// Refuses a group or a layer that is locked or in a locked group.
    pub fn check_node(&self, id: Id) -> Result<(), SketchError> {
        let locks = locks(&self.layers, id).ok_or(SketchError::NotFound(id))?;
        locks.first().map_or(Ok(()), |name| Err(locked(name)))
    }

    /// Refuses an element that is locked, in a locked profile or in a locked layer.
    pub fn check_element(&self, r: ElementRef) -> Result<(), SketchError> {
        self.check_node(r.layer)?;
        let (layer, e) = self.element(r).ok_or(SketchError::NotFound(r.element))?;
        let profile = || layer.sketch.profiles_of(e.id).find(|p| p.locked);
        match e.locked.then_some(e).or_else(profile) {
            Some(e) => Err(locked(&e.name)),
            None => Ok(()),
        }
    }

    /// The number of the direct children of a group.
    pub fn group_len(&self, id: Id) -> Option<usize> {
        fn find(nodes: &[LayerNode], id: Id) -> Option<usize> {
            nodes.iter().find_map(|node| match node {
                LayerNode::Group(g) if g.id == id => Some(g.children.len()),
                LayerNode::Group(g) => find(&g.children, id),
                LayerNode::Layer(_) => None,
            })
        }
        find(&self.layers, id)
    }

    /// The name of a group or a layer.
    pub fn node_name_mut(&mut self, id: Id) -> Option<&mut String> {
        fn find(nodes: &mut [LayerNode], id: Id) -> Option<&mut String> {
            nodes.iter_mut().find_map(|node| match node {
                LayerNode::Group(g) => {
                    if g.id == id {
                        Some(&mut g.name)
                    } else {
                        find(&mut g.children, id)
                    }
                }
                LayerNode::Layer(l) => (l.id == id).then_some(&mut l.name),
            })
        }
        find(&mut self.layers, id)
    }

    /// The elements to delete in each layer, or the reason why the deletion is not possible.
    fn deletion(
        &self,
        nodes: &BTreeSet<Id>,
        elements: &[ElementRef],
    ) -> Result<BTreeMap<Id, BTreeSet<Id>>, SketchError> {
        let mut by_layer: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
        for r in elements {
            by_layer.entry(r.layer).or_default().insert(r.element);
        }
        for (&layer, ids) in &mut by_layer {
            self.check_node(layer)?;
            let sketch = &self
                .layer(layer)
                .ok_or(SketchError::NotFound(layer))?
                .sketch;
            let mut missing = ids.clone();
            for e in &sketch.elements {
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
            let (gone, stay): (Vec<_>, Vec<_>) = sketch
                .elements
                .iter()
                .filter(|e| e.is_profile())
                .partition(|e| ids.contains(&e.id));
            let used: BTreeSet<Id> = stay.iter().flat_map(|p| p.members()).copied().collect();
            let members = gone.iter().flat_map(|p| p.members()).copied();
            ids.extend(members.filter(|m| !used.contains(m)));
            // A lock protects an element, and a profile protects its elements.
            for profile in &stay {
                if profile.locked && profile.members().iter().any(|m| ids.contains(m)) {
                    return Err(locked(&profile.name));
                }
            }
            for e in &sketch.elements {
                if e.locked && ids.contains(&e.id) {
                    return Err(locked(&e.name));
                }
            }
        }
        let mut missing = nodes.clone();
        let left = check_nodes(&self.layers, &mut missing, None)?;
        if let Some(&id) = missing.first() {
            return Err(SketchError::NotFound(id));
        }
        if left == 0 {
            return Err(SketchError::BadValue(
                "A page must have one or more layers.",
            ));
        }
        Ok(by_layer)
    }

    /// Tells why [`Page::without`] is not possible. It does not copy the page.
    pub fn check_delete(
        &self,
        nodes: &BTreeSet<Id>,
        elements: &[ElementRef],
    ) -> Result<(), SketchError> {
        self.deletion(nodes, elements).map(|_| ())
    }

    /// A copy of the page without the groups and layers `nodes` and without `elements`. A group
    /// goes away with its contents. A profile goes away with its elements, but an element that a
    /// different profile uses stays. The error tells why the deletion is not possible.
    pub fn without(
        &self,
        nodes: &BTreeSet<Id>,
        elements: &[ElementRef],
    ) -> Result<Page, SketchError> {
        let by_layer = self.deletion(nodes, elements)?;
        let mut page = self.clone();
        for (layer, ids) in by_layer {
            page.layer_mut(layer)
                .ok_or(SketchError::NotFound(layer))?
                .sketch
                .delete_elements(&ids)?;
        }
        remove_nodes(&mut page.layers, nodes);
        page.refresh_projections();
        Ok(page)
    }

    /// The `nodes` without those inside a different node of the set.
    pub fn outermost(&self, nodes: &BTreeSet<Id>) -> BTreeSet<Id> {
        fn collect(tree: &[LayerNode], nodes: &BTreeSet<Id>, out: &mut BTreeSet<Id>) {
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

    /// The number of the elements on the page without the profiles, and the lost projections.
    /// The difference between two pages gives the numbers for the warning (spec 021, FR-015).
    pub fn elements_and_lost(&self) -> (usize, BTreeSet<Id>) {
        let layers = self.layers();
        let sketches = || layers.iter().map(|v| &v.layer.sketch);
        let elements = sketches().flat_map(|s| &s.elements);
        let lost = sketches().flat_map(|s| &s.projections).filter(|p| p.lost);
        (
            elements.filter(|e| !e.is_profile()).count(),
            lost.map(|p| p.id).collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, Ids, Layer, Point, Project};
    use sketchanova_sketch::Ref;

    /// Layer A with a closed triangle in two profiles P and Q that share the edge "ab", and a
    /// free line. Layer B is in the group G and has a projection of the free line.
    fn page() -> (Project, Id, Id, Id) {
        let mut project = Project::new("Delete");
        let Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let a = page.layers()[0].layer.id;
        let sketch = &mut page.layer_mut(a).unwrap().sketch;
        let mut line = |ids: &mut Ids, name: &str, from: (f64, f64), to: (f64, f64)| {
            let at = |p: (f64, f64)| Point::new(p.0, p.1);
            let id = sketch.add_line(ids, at(from), at(to)).unwrap();
            sketch.element_mut(id).unwrap().name = name.into();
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
            let e = page.layer_mut(a).unwrap().sketch.element_mut(id).unwrap();
            e.name = name.into();
        }
        let b = Layer::new(ids, "B");
        let (b_id, group) = (b.id, ids.fresh());
        page.layers.push(LayerNode::Group(Group {
            id: group,
            name: "G".into(),
            visible: true,
            locked: false,
            children: vec![LayerNode::Layer(b)],
        }));
        page.project(ids, b_id, a, Ref::Element(free)).unwrap();
        project.validate().unwrap();
        (project, a, b_id, group)
    }

    fn find(page: &Page, layer: Id, name: &str) -> ElementRef {
        let sketch = &page.layer(layer).unwrap().sketch;
        let element = sketch.elements.iter().find(|e| e.name == name).unwrap().id;
        ElementRef { layer, element }
    }

    fn names(page: &Page, layer: Id) -> Vec<String> {
        let sketch = &page.layer(layer).unwrap().sketch;
        sketch.elements.iter().map(|e| e.name.clone()).collect()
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
            page.without(&none, &[find(page, a, "P")]).unwrap(),
        );
        assert_eq!(names(&after, a), ["ab", "bd", "da", "Q", "free"]);
        let both = [find(page, a, "P"), find(page, a, "Q")];
        let after = check(&project, page.without(&none, &both).unwrap());
        assert_eq!(names(&after, a), ["free"]);
        // The user selected the shared element: it leaves the other profile.
        let shared = [find(page, a, "P"), find(page, a, "ab")];
        let after = check(&project, page.without(&none, &shared).unwrap());
        assert_eq!(names(&after, a), ["bd", "da", "Q", "free"]);
        assert_eq!(page.elements_and_lost().0, 7);
        assert_eq!(after.elements_and_lost().0, 4);
    }

    fn counts(page: &Page) -> (usize, usize) {
        let (elements, lost) = page.elements_and_lost();
        (elements, lost.len())
    }

    #[test]
    fn a_deleted_source_makes_its_projections_lost() {
        let (project, a, b, group) = page();
        let page = &project.pages[0];
        let free = [find(page, a, "free")];
        let after = check(&project, page.without(&BTreeSet::new(), &free).unwrap());
        assert_eq!(counts(&after), (6, 1));
        let after = check(&project, page.without(&BTreeSet::from([a]), &[]).unwrap());
        assert_eq!(counts(&after), (1, 1));
        // A group and its child count one time, and the layer in the group goes away.
        assert_eq!(page.outermost(&[group, b].into()), [group].into());
        assert_eq!(page.outermost(&[a, b].into()), [a, b].into());
        let after = check(&project, page.without(&[group, b].into(), &[]).unwrap());
        assert_eq!(after.layers.len(), 1);
        assert_eq!(counts(&after), (6, 0));
    }

    #[test]
    fn a_refusal_gives_its_reason() {
        let (mut project, a, b, group) = page();
        let page = &mut project.pages[0];
        let why = |page: &Page, nodes: &[Id], elements: &[ElementRef]| {
            let nodes = nodes.iter().copied().collect();
            let why = page.without(&nodes, elements).unwrap_err();
            assert_eq!(page.check_delete(&nodes, elements), Err(why.clone()));
            why.to_string()
        };
        let last = "A page must have one or more layers.";
        assert_eq!(why(page, &[a, group], &[]), last);
        assert_eq!(why(page, &[a, b], &[]), last);
        let link = page.layer(b).unwrap().sketch.elements[0].id;
        let projected = ElementRef {
            layer: b,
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
            let sketch = &mut page.layer_mut(r.layer).unwrap().sketch;
            sketch.element_mut(r.element).unwrap().locked = on;
        };
        let p_locked = "\"P\" is locked. Unlock it first.";
        lock(page, p, true);
        assert_eq!(why(page, &[], &[p]), p_locked);
        assert_eq!(why(page, &[], &[ab]), p_locked);
        assert_eq!(page.check_element(ab).unwrap_err().to_string(), p_locked);
        assert_eq!(why(page, &[a], &[]), p_locked);
        assert!(page.without(&BTreeSet::new(), &[free]).is_ok());
        lock(page, p, false);
        page.layer_mut(a).unwrap().locked = true;
        assert_eq!(
            why(page, &[a], &[]),
            "\"Layer 1\" is locked. Unlock it first."
        );
        assert_eq!(
            why(page, &[], &[free]),
            "\"Layer 1\" is locked. Unlock it first."
        );
        page.layer_mut(a).unwrap().locked = false;
        assert_eq!(page.check_element(free), Ok(()));
        // A locked parent protects its layer, and a locked layer protects its group.
        let LayerNode::Group(g) = &mut page.layers[1] else {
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
        let projection = page.layer(b).unwrap().sketch.projections[0].id;
        let before = page.clone();
        assert!(page.remove_projection(b, projection).is_err());
        assert_eq!(*page, before);
        let LayerNode::Group(g) = &mut page.layers[1] else {
            panic!("The second node is the group")
        };
        g.locked = false;
        page.layer_mut(b).unwrap().locked = true;
        assert_eq!(
            why(page, &[group], &[]),
            "\"B\" is locked. Unlock it first."
        );
    }
}
