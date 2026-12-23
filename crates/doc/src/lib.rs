//! L2: the document. A project holds pages. A page holds a layer tree. Each layer holds one
//! sketch (`specs/004-datamodel-and-file-operations/data-model.md`, L2).
mod delete;
mod projection;
mod sample;
mod showcase;
mod validate;

use serde::{Deserialize, Serialize};
use sketchanova_geom::{Point, Rect, Unit};
pub use sketchanova_sketch::{
    ControlKey, ControlPoint, Drawn, Element, Id, Ids, Rgba, SAME_MM, Shape, Sketch, SketchError,
    Style,
};
use std::collections::BTreeSet;

/// One element on a page: its layer and its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ElementRef {
    pub layer: Id,
    pub element: Id,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: Id,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    /// Exactly one sketch for each layer (spec FR-004).
    pub sketch: Sketch,
}

impl Layer {
    pub fn new(ids: &mut Ids, name: impl Into<String>) -> Self {
        Self {
            id: ids.fresh(),
            name: name.into(),
            visible: true,
            locked: false,
            sketch: Sketch::default(),
        }
    }
}

/// A group of nodes in the layer tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: Id,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub children: Vec<LayerNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LayerNode {
    Layer(Layer),
    Group(Group),
}

/// A layer with its effective states: a hidden or locked group hides or locks its children.
#[derive(Clone, Copy, Debug)]
pub struct LayerView<'a> {
    pub layer: &'a Layer,
    pub visible: bool,
    pub locked: bool,
}

fn collect<'a>(nodes: &'a [LayerNode], visible: bool, locked: bool, out: &mut Vec<LayerView<'a>>) {
    for node in nodes {
        match node {
            LayerNode::Layer(l) => out.push(LayerView {
                layer: l,
                visible: visible && l.visible,
                locked: locked || l.locked,
            }),
            LayerNode::Group(g) => {
                collect(&g.children, visible && g.visible, locked || g.locked, out)
            }
        }
    }
}

fn find_mut(nodes: &mut [LayerNode], id: Id) -> Option<&mut Layer> {
    nodes.iter_mut().find_map(|node| match node {
        LayerNode::Layer(l) if l.id == id => Some(l),
        LayerNode::Layer(_) => None,
        LayerNode::Group(g) => find_mut(&mut g.children, id),
    })
}

fn sibling_layers(
    nodes: &[LayerNode],
    requested: &BTreeSet<Id>,
    first: Id,
    path: &mut Vec<usize>,
) -> Option<Vec<usize>> {
    let mut indices = Vec::new();
    let mut has_first = false;
    for (index, node) in nodes.iter().enumerate() {
        if let LayerNode::Layer(layer) = node {
            has_first |= layer.id == first;
            if requested.contains(&layer.id) {
                indices.push(index);
            }
        }
    }
    if has_first {
        return (indices.len() == requested.len()).then_some(indices);
    }
    for (index, node) in nodes.iter().enumerate() {
        if let LayerNode::Group(group) = node {
            path.push(index);
            if let Some(indices) = sibling_layers(&group.children, requested, first, path) {
                return Some(indices);
            }
            path.pop();
        }
    }
    None
}

fn reveal(nodes: &mut [LayerNode], id: Id, locked: bool) -> Result<bool, SketchError> {
    for node in nodes {
        match node {
            LayerNode::Layer(layer) if layer.id == id => {
                if locked || layer.locked {
                    return Err(SketchError::LockedLayer);
                }
                layer.visible = true;
                return Ok(true);
            }
            LayerNode::Group(group) => {
                if reveal(&mut group.children, id, locked || group.locked)? {
                    group.visible = true;
                    return Ok(true);
                }
            }
            LayerNode::Layer(_) => {}
        }
    }
    Ok(false)
}

/// Removes the layer `id` from the tree. Returns false if it is not there.
fn remove_layer(nodes: &mut Vec<LayerNode>, id: Id) -> bool {
    let before = nodes.len();
    nodes.retain(|n| !matches!(n, LayerNode::Layer(l) if l.id == id));
    nodes.len() != before
        || nodes.iter_mut().any(|n| match n {
            LayerNode::Group(g) => remove_layer(&mut g.children, id),
            LayerNode::Layer(_) => false,
        })
}

struct MovePlan {
    source_parent: Option<Id>,
    source_index: usize,
}

enum NodeMatch<'a> {
    Layer,
    Group(&'a Group),
}

fn find_node_location(
    nodes: &[LayerNode],
    parent: Option<Id>,
    id: Id,
) -> Option<(Option<Id>, usize, NodeMatch<'_>)> {
    for (index, node) in nodes.iter().enumerate() {
        match node {
            LayerNode::Layer(layer) if layer.id == id => {
                return Some((parent, index, NodeMatch::Layer));
            }
            LayerNode::Group(group) if group.id == id => {
                return Some((parent, index, NodeMatch::Group(group)));
            }
            LayerNode::Group(group) => {
                if let Some(found) = find_node_location(&group.children, Some(group.id), id) {
                    return Some(found);
                }
            }
            LayerNode::Layer(_) => {}
        }
    }
    None
}

fn contains_group(nodes: &[LayerNode], id: Id) -> bool {
    nodes.iter().any(|node| match node {
        LayerNode::Group(group) => group.id == id || contains_group(&group.children, id),
        LayerNode::Layer(_) => false,
    })
}

fn siblings_mut(nodes: &mut Vec<LayerNode>, parent: Option<Id>) -> Option<&mut Vec<LayerNode>> {
    let Some(pid) = parent else {
        return Some(nodes);
    };
    for node in nodes {
        if let LayerNode::Group(group) = node {
            if group.id == pid {
                return Some(&mut group.children);
            }
            if let Some(found) = siblings_mut(&mut group.children, Some(pid)) {
                return Some(found);
            }
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: Id,
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    /// The layer tree, in drawing order. It holds one or more layers.
    pub layers: Vec<LayerNode>,
}

impl Page {
    /// An empty A4 landscape page with one layer.
    pub fn new(ids: &mut Ids, name: impl Into<String>) -> Self {
        Self {
            id: ids.fresh(),
            name: name.into(),
            width_mm: 297.0,
            height_mm: 210.0,
            layers: vec![LayerNode::Layer(Layer::new(ids, "Layer 1"))],
        }
    }

    /// All layers, depth-first in drawing order, with their effective states.
    pub fn layers(&self) -> Vec<LayerView<'_>> {
        let mut out = Vec::new();
        collect(&self.layers, true, false, &mut out);
        out
    }

    pub fn layer(&self, id: Id) -> Option<&Layer> {
        self.layers()
            .into_iter()
            .find(|v| v.layer.id == id)
            .map(|v| v.layer)
    }

    pub fn layer_mut(&mut self, id: Id) -> Option<&mut Layer> {
        find_mut(&mut self.layers, id)
    }

    fn group_selection(&self, layers: &[Id]) -> Option<(Vec<usize>, Vec<usize>)> {
        let requested: BTreeSet<_> = layers.iter().copied().collect();
        if requested.len() < 2 || requested.len() != layers.len() {
            return None;
        }
        let mut path = Vec::new();
        let indices = sibling_layers(&self.layers, &requested, layers[0], &mut path)?;
        Some((path, indices))
    }

    /// Check if the IDs identify two or more direct sibling layers.
    pub fn can_group_layers(&self, layers: &[Id]) -> bool {
        self.group_selection(layers).is_some()
    }

    fn validate_move_node(
        &self,
        id: Id,
        parent: Option<Id>,
        index: usize,
    ) -> Result<MovePlan, SketchError> {
        let Some((source_parent, source_index, source_node)) =
            find_node_location(&self.layers, None, id)
        else {
            return Err(SketchError::NotFound(id));
        };
        let target_len = match parent {
            None => self.layers.len(),
            Some(pid) => match find_node_location(&self.layers, None, pid) {
                Some((_, _, NodeMatch::Group(group))) => group.children.len(),
                Some((_, _, NodeMatch::Layer)) => {
                    return Err(SketchError::BadValue("A layer cannot hold child nodes."));
                }
                None => return Err(SketchError::NotFound(pid)),
            },
        };
        if let (NodeMatch::Group(source_group), Some(pid)) = (source_node, parent)
            && (pid == id || contains_group(&source_group.children, pid))
        {
            return Err(SketchError::BadValue(
                "A group cannot move into itself or its descendants.",
            ));
        }
        if index > target_len {
            return Err(SketchError::BadValue(
                "The target tree position is out of range.",
            ));
        }
        Ok(MovePlan {
            source_parent,
            source_index,
        })
    }

    /// Checks whether moving node `id` to `parent` at pre-removal gap `index` is valid.
    pub fn can_move_node(&self, id: Id, parent: Option<Id>, index: usize) -> bool {
        self.validate_move_node(id, parent, index).is_ok()
    }

    /// Moves a layer or group node to `parent` at pre-removal gap `index`.
    /// Consumes zero IDs and returns `Ok(false)` when the position does not change.
    pub fn move_node(
        &mut self,
        id: Id,
        parent: Option<Id>,
        index: usize,
    ) -> Result<bool, SketchError> {
        let plan = self.validate_move_node(id, parent, index)?;
        if plan.source_parent == parent {
            let dest = if index > plan.source_index {
                index - 1
            } else {
                index
            };
            if dest == plan.source_index {
                return Ok(false);
            }
            let Some(siblings) = siblings_mut(&mut self.layers, parent) else {
                return Err(SketchError::NotFound(id));
            };
            let node = siblings.remove(plan.source_index);
            siblings.insert(dest, node);
            return Ok(true);
        }
        let Some(source_siblings) = siblings_mut(&mut self.layers, plan.source_parent) else {
            return Err(SketchError::NotFound(id));
        };
        let node = source_siblings.remove(plan.source_index);
        let Some(target_siblings) = siblings_mut(&mut self.layers, parent) else {
            if let Some(original) = siblings_mut(&mut self.layers, plan.source_parent) {
                original.insert(plan.source_index, node);
            }
            return Err(SketchError::NotFound(parent.unwrap_or(id)));
        };
        target_siblings.insert(index, node);
        Ok(true)
    }

    /// Move sibling layers into a new group at the topmost selected position.
    pub fn group_layers(&mut self, layers: &[Id], ids: &mut Ids) -> Result<Id, SketchError> {
        let invalid = SketchError::BadValue("Select two or more layers with the same parent.");
        let (path, indices) = self.group_selection(layers).ok_or(invalid.clone())?;
        let top = *indices.last().ok_or(invalid.clone())?;
        let mut siblings = &mut self.layers;
        for index in path {
            let Some(LayerNode::Group(group)) = siblings.get_mut(index) else {
                return Err(invalid);
            };
            siblings = &mut group.children;
        }
        let names: BTreeSet<_> = siblings
            .iter()
            .map(|node| match node {
                LayerNode::Layer(layer) => layer.name.as_str(),
                LayerNode::Group(group) => group.name.as_str(),
            })
            .collect();
        let name = (1..=siblings.len() + 1)
            .map(|number| format!("Group {number}"))
            .find(|name| !names.contains(name.as_str()))
            .ok_or(SketchError::BadValue("No group name is available."))?;
        let next = ids
            .next
            .checked_add(1)
            .ok_or(SketchError::BadValue("No project ID is available."))?;
        let id = Id(ids.next);
        let mut children = Vec::with_capacity(indices.len());
        let mut remaining = Vec::with_capacity(siblings.len() - indices.len() + 1);
        let position = top + 1 - indices.len();
        let mut selected = indices.into_iter().peekable();
        for (index, node) in std::mem::take(siblings).into_iter().enumerate() {
            if selected.next_if_eq(&index).is_some() {
                children.push(node);
            } else {
                remaining.push(node);
            }
        }
        remaining.insert(
            position,
            LayerNode::Group(Group {
                id,
                name,
                visible: true,
                locked: false,
                children,
            }),
        );
        *siblings = remaining;
        ids.next = next;
        Ok(id)
    }

    /// Shows the layer and its parent groups if the full path permits edits.
    pub fn reveal_layer(&mut self, id: Id) -> Result<(), SketchError> {
        if reveal(&mut self.layers, id, false)? {
            Ok(())
        } else {
            Err(SketchError::NotFound(id))
        }
    }

    /// Deletes a layer and its sketch. Projections from it in other layers become lost.
    /// The last layer of a page cannot be deleted.
    pub fn delete_layer(&mut self, id: Id) -> Result<(), SketchError> {
        if self.layer(id).is_none() {
            return Err(SketchError::NotFound(id));
        }
        if self.layers().len() == 1 {
            return Err(SketchError::BadValue(
                "A page must have one or more layers.",
            ));
        }
        remove_layer(&mut self.layers, id);
        self.refresh_projections();
        Ok(())
    }

    /// True if the user can drag the control point `key` of `r`: the layer is visible and not
    /// locked, and the sketch accepts the drag (`Sketch::can_drag`).
    pub fn control_editable(&self, r: ElementRef, key: ControlKey) -> bool {
        self.layers()
            .iter()
            .find(|v| v.layer.id == r.layer)
            .is_some_and(|v| v.visible && !v.locked && v.layer.sketch.can_drag(r.element, key))
    }

    /// Drags the control point `key` of `r` to `to`. A locked layer or group refuses it. On an
    /// error the page stays unchanged. Projections in other layers follow at once (FR-017).
    pub fn drag_control(
        &mut self,
        r: ElementRef,
        key: ControlKey,
        to: Point,
    ) -> Result<(), SketchError> {
        let view = self
            .layers()
            .into_iter()
            .find(|v| v.layer.id == r.layer)
            .ok_or(SketchError::NotFound(r.layer))?;
        if view.locked {
            return Err(SketchError::LockedLayer);
        }
        let layer = self
            .layer_mut(r.layer)
            .ok_or(SketchError::NotFound(r.layer))?;
        layer.sketch.drag_control(r.element, key, to)?;
        self.refresh_projections();
        Ok(())
    }

    /// The sketch of the layer `id`, if the layer and its groups are not locked.
    fn open_sketch(&mut self, id: Id) -> Result<&mut Sketch, SketchError> {
        if self.layers().iter().any(|v| v.layer.id == id && v.locked) {
            return Err(SketchError::LockedLayer);
        }
        self.layer_mut(id)
            .map(|l| &mut l.sketch)
            .ok_or(SketchError::NotFound(id))
    }

    /// Connects the ends of `elements` ([`Sketch::join`]). A projection of a removed point
    /// continues with the point that replaces it.
    pub fn join(&mut self, layer: Id, elements: &[Id]) -> Result<(), SketchError> {
        let merged = self.open_sketch(layer)?.join(elements)?;
        projection::retarget(&mut self.layers, layer, &merged);
        self.refresh_projections();
        Ok(())
    }

    /// Makes a profile from `elements` ([`Sketch::create_profile`]).
    pub fn create_profile(
        &mut self,
        ids: &mut Ids,
        layer: Id,
        elements: &[Id],
    ) -> Result<Id, SketchError> {
        let (id, merged) = self.open_sketch(layer)?.create_profile(ids, elements)?;
        projection::retarget(&mut self.layers, layer, &merged);
        self.refresh_projections();
        Ok(id)
    }

    /// Makes a profile for each outline that an edit of `changed` closed
    /// ([`Sketch::auto_profiles`]). `before` is the sketch before the edit.
    pub fn auto_profiles(&mut self, ids: &mut Ids, layer: Id, before: &Sketch, changed: &[Id]) {
        if let Ok(sketch) = self.open_sketch(layer) {
            sketch.auto_profiles(ids, before, changed);
        }
    }

    /// Adds `elements` to a profile ([`Sketch::add_to_profile`]).
    pub fn add_to_profile(
        &mut self,
        layer: Id,
        profile: Id,
        elements: &[Id],
    ) -> Result<(), SketchError> {
        let sketch = self.open_sketch(layer)?;
        let merged = sketch.add_to_profile(profile, elements)?;
        projection::retarget(&mut self.layers, layer, &merged);
        self.refresh_projections();
        Ok(())
    }

    /// Removes `elements` from a profile ([`Sketch::remove_from_profile`]).
    pub fn remove_from_profile(
        &mut self,
        layer: Id,
        profile: Id,
        elements: &[Id],
    ) -> Result<(), SketchError> {
        self.open_sketch(layer)?
            .remove_from_profile(profile, elements)
    }

    /// Removes a profile and keeps its elements (FR-023).
    pub fn dissolve_profile(&mut self, layer: Id, profile: Id) -> Result<(), SketchError> {
        let sketch = self.open_sketch(layer)?;
        let e = sketch.element(profile).filter(|e| e.is_profile());
        match e {
            Some(_) => sketch.delete_element(profile),
            None => Err(SketchError::NotFound(profile)),
        }
    }

    /// The front profile of the layer `active` with a visible fill at `p` (FR-042).
    pub fn pick_fill(&self, p: Point, active: Id) -> Option<ElementRef> {
        let view = self
            .layers()
            .into_iter()
            .find(|v| v.layer.id == active && v.visible && !v.locked)?;
        let sketch = &view.layer.sketch;
        let hit = sketch.drawing().into_iter().rev().find(|item| {
            let fill = matches!(item.element.shape, Shape::Profile { fill: Some(_), .. });
            fill && item.visible
                && !item.locked
                && sketch
                    .rings(item.element, 96)
                    .is_some_and(|rings| sketchanova_sketch::contains(&rings, p))
        })?;
        Some(ElementRef {
            layer: active,
            element: hit.element.id,
        })
    }

    /// Gives `elements` their own end points ([`Sketch::separate`]).
    pub fn separate(
        &mut self,
        ids: &mut Ids,
        layer: Id,
        elements: &[Id],
    ) -> Result<(), SketchError> {
        self.open_sketch(layer)?.separate(ids, elements)
    }

    /// The end of a visible line or arc of the layer `active` nearest to `p` (spec 019, FR-002).
    /// An end of projected geometry gives only its position. At an equal distance, an end that
    /// the sketch owns wins.
    pub fn snap_end(&self, p: Point, tolerance_mm: f64, active: Id) -> Option<(Point, Option<Id>)> {
        let view = self
            .layers()
            .into_iter()
            .find(|v| v.layer.id == active && v.visible)?;
        let sketch = &view.layer.sketch;
        sketch
            .drawing()
            .into_iter()
            .filter(|item| item.visible)
            .filter_map(|item| Some((item.element, item.element.shape.ends()?)))
            .flat_map(|(e, ends)| {
                // The control points are the visible ends.
                let shown = sketch.control_points(e.id).into_iter();
                shown.filter_map(move |c| match c.key {
                    ControlKey::Point(id) if ends.contains(&id) => {
                        Some((c.pos, id, e.link.is_none()))
                    }
                    _ => None,
                })
            })
            .map(|(at, id, own)| {
                let stored = sketch
                    .point(id)
                    .is_some_and(|p| p.pos.distance(at) <= SAME_MM);
                (at, (own && stored).then_some(id))
            })
            .map(|(at, id)| (at.distance(p), id.is_none(), at, id))
            .filter(|(d, ..)| *d <= tolerance_mm)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(.., at, id)| (at, id))
    }

    pub fn element(&self, r: ElementRef) -> Option<(&Layer, &Element)> {
        let layer = self.layer(r.layer)?;
        Some((layer, layer.sketch.element(r.element)?))
    }

    /// The nearest element within `tolerance_mm` and the layer that holds it. Only visible
    /// layers and elements count; later (top) elements win ties.
    fn nearest<'a>(
        &'a self,
        p: Point,
        tolerance_mm: f64,
        layer_ok: impl Fn(&LayerView<'a>) -> bool,
        element_ok: impl Fn(&Drawn) -> bool,
    ) -> Option<(&'a Layer, Id)> {
        let mut best: Option<(f64, &Layer, Id)> = None;
        for v in self
            .layers()
            .into_iter()
            .filter(|v| v.visible && layer_ok(v))
        {
            let sketch = &v.layer.sketch;
            for item in sketch.drawing() {
                let e = item.element;
                if !item.visible || !element_ok(&item) {
                    continue;
                }
                let Some(d) = sketch.resolve(e).map(|g| g.distance(p)) else {
                    continue;
                };
                if d <= tolerance_mm && best.is_none_or(|(bd, ..)| d <= bd) {
                    best = Some((d, v.layer, e.id));
                }
            }
        }
        best.map(|(_, l, e)| (l, e))
    }

    /// The unlocked element of the active layer nearest to `p`, projected elements included.
    /// Other layers are visual reference only (FR-064, FR-067).
    pub fn pick(&self, p: Point, tolerance_mm: f64, active: Id) -> Option<ElementRef> {
        self.nearest(
            p,
            tolerance_mm,
            |v| v.layer.id == active && !v.locked,
            |item| !item.locked,
        )
        .map(|(l, element)| ElementRef {
            layer: l.id,
            element,
        })
    }

    /// The id and the name of a different layer with geometry near `p`, for the tooltip of a
    /// reference layer (FR-065).
    pub fn hit(&self, p: Point, tolerance_mm: f64, active: Id) -> Option<(Id, String)> {
        self.nearest(p, tolerance_mm, |v| v.layer.id != active, |_| true)
            .map(|(l, _)| (l.id, l.name.clone()))
    }

    /// Bounds of the page sheet and everything visible on it.
    pub fn extent(&self) -> Rect {
        let sheet = Rect {
            min: Point::new(0.0, 0.0),
            max: Point::new(self.width_mm, self.height_mm),
        };
        self.layers()
            .into_iter()
            .filter(|v| v.visible)
            .flat_map(|v| {
                let s = &v.layer.sketch;
                // A fill shows also if the lines of its elements are hidden.
                let filled = |e: &Element| {
                    let fill = matches!(e.shape, Shape::Profile { fill: Some(_), .. });
                    fill && s.loops(e.members()).is_closed()
                };
                s.drawing()
                    .into_iter()
                    .filter(|item| item.visible)
                    .flat_map(|item| {
                        let members = item.element.members().iter();
                        let area = members.filter(|_| filled(item.element));
                        area.filter_map(|&m| s.element(m)).chain([item.element])
                    })
                    .filter_map(|e| s.resolve(e)?.bounds())
                    .collect::<Vec<_>>()
            })
            .fold(sheet, Rect::union)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub unit: Unit,
    /// The id source. `next` is larger than all ids of the project.
    pub ids: Ids,
    /// One or more pages.
    pub pages: Vec<Page>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        let mut ids = Ids::default();
        let page = Page::new(&mut ids, "Page 1");
        Self {
            name: name.into(),
            unit: Unit::Mm,
            ids,
            pages: vec![page],
        }
    }

    /// Adds an empty page at the end and returns its index.
    pub fn add_page(&mut self) -> usize {
        let page = Page::new(&mut self.ids, format!("Page {}", self.pages.len() + 1));
        self.pages.push(page);
        self.pages.len() - 1
    }

    /// Deletes the page at `index` with its layers and sketches. Refuses the last page (FR-041).
    pub fn delete_page(&mut self, index: usize) -> Result<(), SketchError> {
        if self.pages.len() < 2 {
            return Err(SketchError::BadValue(
                "A project must have one or more pages.",
            ));
        }
        if index >= self.pages.len() {
            return Err(SketchError::BadValue("The page does not exist."));
        }
        self.pages.remove(index);
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn only_direct_sibling_layers_are_eligible() {
        let mut project = Project::new("Test");
        let foreign = project.add_page();
        let other_page = project.pages[foreign].layers()[0].layer.id;
        let page = &mut project.pages[0];
        let root = page.layers()[0].layer.id;
        let second = Layer::new(&mut project.ids, "Root 2");
        let second_id = second.id;
        page.layers.push(LayerNode::Layer(second));
        let a = Layer::new(&mut project.ids, "A");
        let b = Layer::new(&mut project.ids, "B");
        let c = Layer::new(&mut project.ids, "C");
        let (a_id, b_id, c_id) = (a.id, b.id, c.id);
        let first_group = project.ids.fresh();
        for (id, children) in [
            (first_group, vec![LayerNode::Layer(a), LayerNode::Layer(b)]),
            (project.ids.fresh(), vec![LayerNode::Layer(c)]),
        ] {
            page.layers.push(LayerNode::Group(Group {
                id,
                name: "Branch".into(),
                visible: true,
                locked: false,
                children,
            }));
        }
        assert!(page.can_group_layers(&[second_id, root]));
        assert!(page.can_group_layers(&[a_id, b_id]));
        for invalid in [
            vec![],
            vec![root],
            vec![root, root],
            vec![root, Id(u64::MAX)],
            vec![root, first_group],
            vec![root, other_page],
            vec![a_id, c_id],
            vec![root, a_id],
        ] {
            assert!(!page.can_group_layers(&invalid), "{invalid:?}");
        }
    }

    #[test]
    fn group_layers_uses_sibling_order_and_first_free_name() {
        for adjacent in [false, true] {
            let mut project = Project::new("Test");
            let page = &mut project.pages[0];
            let layers: Vec<_> = ["D", "C", "B", "Group 1"]
                .map(|name| Layer::new(&mut project.ids, name))
                .into();
            let occupied = LayerNode::Group(Group {
                id: project.ids.fresh(),
                name: "Group 3".into(),
                visible: true,
                locked: false,
                children: vec![page.layers.remove(0)],
            });
            page.layers = std::iter::once(occupied.clone())
                .chain(layers.iter().cloned().map(LayerNode::Layer))
                .collect();
            let lower = if adjacent { 2 } else { 1 };
            let next = project.ids.next;
            let group_id = page
                .group_layers(&[layers[3].id, layers[lower].id], &mut project.ids)
                .unwrap();
            assert_eq!(group_id, Id(next));
            assert_eq!(project.ids.next, next + 1);
            let mut expected = vec![occupied];
            expected.extend(
                layers[..3]
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| *index != lower)
                    .map(|(_, layer)| LayerNode::Layer(layer.clone())),
            );
            expected.push(LayerNode::Group(Group {
                id: group_id,
                name: "Group 2".into(),
                visible: true,
                locked: false,
                children: vec![
                    LayerNode::Layer(layers[lower].clone()),
                    LayerNode::Layer(layers[3].clone()),
                ],
            }));
            assert_eq!(page.layers, expected);
            assert_eq!(page.layers().len(), 5);
            project.validate().unwrap();
        }
    }

    #[test]
    fn invalid_group_commands_preserve_the_project() {
        let mut project = Project::sample("Test");
        let other_page = project.add_page();
        let other = project.pages[other_page].layers()[0].layer.id;
        let ids: Vec<_> = project.pages[0]
            .layers()
            .iter()
            .map(|v| v.layer.id)
            .collect();
        let refuse = |layers: &[Id], exhausted| {
            let mut trial = project.clone();
            if exhausted {
                trial.ids.next = u64::MAX;
            }
            let before = trial.clone();
            assert!(trial.pages[0].group_layers(layers, &mut trial.ids).is_err());
            assert_eq!(trial, before);
        };
        refuse(&[ids[0]], false);
        refuse(&[ids[0], ids[0]], false);
        refuse(&[ids[0], other], false);
        refuse(&[ids[0], Id(u64::MAX)], false);
        refuse(&ids[..2], true);
        let group = project.pages[0]
            .group_layers(&ids[..2], &mut project.ids)
            .unwrap();
        let before = project.clone();
        assert!(
            project.pages[0]
                .group_layers(&[group, ids[2]], &mut project.ids)
                .is_err()
        );
        assert_eq!(project, before);
    }

    #[test]
    fn nested_group_retains_complete_layers_and_inherited_states() {
        use sketchanova_sketch::{ConstraintKind, Ref};

        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let outside = page.layers()[0].layer.id;
        let mut source = Layer::new(&mut project.ids, "Source");
        let target = Layer::new(&mut project.ids, "Target");
        let line = source
            .sketch
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
            )
            .unwrap();
        source
            .sketch
            .add_constraint(
                &mut project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(line)],
            )
            .unwrap();
        source.visible = false;
        let (a, b) = (source.id, target.id);
        page.layers
            .extend([LayerNode::Layer(source), LayerNode::Layer(target)]);
        page.project(&mut project.ids, b, a, Ref::Element(line))
            .unwrap();
        page.layer_mut(b).unwrap().locked = true;
        let target = page.layer(b).unwrap().clone();
        let source = page.layer(a).unwrap().clone();
        let outer = page.group_layers(&[a, b], &mut project.ids).unwrap();
        let LayerNode::Group(parent) = &mut page.layers[1] else {
            panic!("Missing parent")
        };
        parent.visible = false;
        parent.locked = true;
        let before = project.clone();
        let page = &mut project.pages[0];
        assert!(page.group_layers(&[a, outside], &mut project.ids).is_err());
        assert_eq!(project, before);

        let page = &mut project.pages[0];
        let inner = page.group_layers(&[b, a], &mut project.ids).unwrap();
        let LayerNode::Group(parent) = &page.layers[1] else {
            panic!("Missing parent")
        };
        assert_eq!(parent.id, outer);
        assert_eq!(
            parent.children,
            vec![LayerNode::Group(Group {
                id: inner,
                name: "Group 1".into(),
                visible: true,
                locked: false,
                children: vec![LayerNode::Layer(source), LayerNode::Layer(target)],
            })]
        );
        for view in page.layers().into_iter().filter(|v| v.layer.id != outside) {
            assert!(!view.visible && view.locked);
        }
        project.validate().unwrap();
    }

    #[test]
    fn reveal_changes_only_the_unlocked_target_path() {
        let mut ids = Ids::default();
        let mut page = Page::new(&mut ids, "Test");
        let mut layer = Layer::new(&mut ids, "Target");
        layer.visible = false;
        let target = layer.id;
        let mut sibling = Layer::new(&mut ids, "Sibling");
        sibling.visible = false;
        page.layers.push(LayerNode::Group(Group {
            id: ids.fresh(),
            name: "Outer".into(),
            visible: false,
            locked: true,
            children: vec![LayerNode::Group(Group {
                id: ids.fresh(),
                name: "Inner".into(),
                visible: false,
                locked: false,
                children: vec![LayerNode::Layer(layer), LayerNode::Layer(sibling.clone())],
            })],
        }));
        let before = page.clone();
        assert_eq!(page.reveal_layer(target), Err(SketchError::LockedLayer));
        assert_eq!(page.reveal_layer(Id(0)), Err(SketchError::NotFound(Id(0))));
        assert_eq!(page, before);
        let LayerNode::Group(outer) = &mut page.layers[1] else {
            panic!()
        };
        outer.locked = false;
        page.reveal_layer(target).unwrap();
        assert!(
            page.layers()
                .into_iter()
                .find(|v| v.layer.id == target)
                .unwrap()
                .visible
        );
        assert_eq!(page.layer(sibling.id), Some(&sibling));
        assert_eq!(page.layers[0], before.layers[0]);
    }

    #[test]
    fn new_line_changes_only_the_target_sketch() {
        let mut project = Project::sample("Test");
        let before = project.clone();
        let target = project.pages[0].layers()[1].layer.id;
        let id = project.pages[0]
            .layer_mut(target)
            .unwrap()
            .sketch
            .add_line(&mut project.ids, Point::default(), Point::new(10.0, 5.0))
            .unwrap();
        project.validate().unwrap();
        assert_eq!(project.ids.next, before.ids.next + 3);
        assert_eq!(
            project.pages[0].pick(Point::new(5.0, 2.5), 0.01, target),
            Some(ElementRef {
                layer: target,
                element: id
            })
        );
        assert_eq!(project.pages[1..], before.pages[1..]);
        let original = before.pages[0].layers();
        let updated = project.pages[0].layers();
        for (old, new) in original.into_iter().zip(updated) {
            if old.layer.id != target {
                assert_eq!(old.layer, new.layer);
            }
        }
    }

    use super::*;

    #[test]
    fn delete_page_keeps_one_or_more_pages() {
        let mut p = Project::sample("t");
        let second = p.pages[1].id;
        p.delete_page(0).unwrap();
        assert_eq!(p.pages.len(), 1);
        assert_eq!(p.pages[0].id, second);
        let before = p.clone();
        assert!(p.delete_page(0).is_err());
        assert_eq!(p, before);
        let mut p = Project::sample("t");
        let before = p.clone();
        assert!(p.delete_page(5).is_err());
        assert_eq!(p, before);
    }

    #[test]
    fn extent_covers_sheet() {
        let mut ids = Ids::default();
        let page = Page::new(&mut ids, "p");
        assert_eq!(page.extent().width(), 297.0);
    }

    #[test]
    fn group_states_reach_children() {
        let mut ids = Ids::default();
        let inner = Layer::new(&mut ids, "inner");
        let mut page = Page::new(&mut ids, "p");
        page.layers.push(LayerNode::Group(Group {
            id: ids.fresh(),
            name: "g".into(),
            visible: false,
            locked: true,
            children: vec![LayerNode::Layer(inner.clone())],
        }));
        let views = page.layers();
        assert_eq!(views.len(), 2);
        assert!(views[0].visible && !views[0].locked);
        assert!(!views[1].visible && views[1].locked);
        assert!(page.layer_mut(inner.id).is_some());
    }

    /// All constraint refs and all element points exist in their sketch. Each projection has
    /// its parts, and its source exists with the shape kind of the copy, or it is lost. Each projected part has its projection.
    fn refs_are_valid(p: &Project) -> bool {
        use sketchanova_sketch::Ref;
        p.pages.iter().all(|page| {
            page.layers().iter().all(|v| {
                let s = &v.layer.sketch;
                let source_exists = |l: Id, r: Ref| {
                    page.layer(l).is_some_and(|l| match r {
                        Ref::Point(id) => l.sketch.point(id).is_some(),
                        Ref::Element(id) => l.sketch.element(id).is_some(),
                    })
                };
                let has_projection = |link: Option<Id>| {
                    link.is_none_or(|id| s.projections.iter().any(|pr| pr.id == id))
                };
                s.constraints
                    .iter()
                    .all(|c| sketchanova_sketch::check_refs(&c.kind, &c.refs, s).is_ok())
                    && s.elements
                        .iter()
                        .all(|e| e.shape.points().iter().all(|&id| s.point(id).is_some()))
                    && s.projections.iter().all(|pr| {
                        let copy = s.elements.iter().find(|e| e.link == Some(pr.id));
                        let source_kind =
                            page.layer(pr.source_layer).and_then(|l| match pr.source {
                                Ref::Element(id) => {
                                    l.sketch.element(id).map(|e| Some(e.shape.kind()))
                                }
                                Ref::Point(id) => l.sketch.point(id).map(|_| None),
                            });
                        !s.projection_points(pr.id).is_empty()
                            && (pr.lost
                                || (source_exists(pr.source_layer, pr.source)
                                    && source_kind == Some(copy.map(|e| e.shape.kind()))))
                    })
                    && s.points.iter().all(|q| has_projection(q.link))
                    && s.elements.iter().all(|e| has_projection(e.link))
            })
        })
    }

    #[test]
    fn delete_layer_marks_projections_from_it_lost() {
        let mut p = Project::sample("t");
        let page = &mut p.pages[0];
        let outline = page.layers()[0].layer.id;
        page.delete_layer(outline).unwrap();
        let views = page.layers();
        let holes = &views
            .iter()
            .find(|v| v.layer.name == "Holes")
            .unwrap()
            .layer;
        assert!(holes.sketch.projections.iter().all(|pr| pr.lost));
        assert!(!holes.sketch.projections.is_empty());
        let mut one = Page::new(&mut p.ids, "one");
        let only = one.layers()[0].layer.id;
        assert!(one.delete_layer(only).is_err());
        assert_eq!(
            one.delete_layer(Id(u64::MAX)),
            Err(SketchError::NotFound(Id(u64::MAX)))
        );
    }

    /// SC-002 and SC-003: 1 000 random operations on the layers of the plate page.
    #[test]
    fn random_operations_keep_refs_valid_and_refusals_change_nothing() {
        use sketchanova_sketch::{ConstraintKind as K, Ref, Shape};
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut rnd = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let ghost = Id(u64::MAX);
        let mut p = Project::sample("t");
        let (mut accepted, mut refused, mut made, mut lost) = (0, 0, 0, 0);
        for _ in 0..1000 {
            let before = p.clone();
            let Project { ids, pages, .. } = &mut p;
            let page = &mut pages[0];
            let lids: Vec<Id> = page.layers().iter().map(|v| v.layer.id).collect();
            let (lid, other) = (lids[rnd(lids.len())], lids[rnd(lids.len())]);
            // One id in ten is a ghost, so that some operations are refused.
            let point = |s: &Sketch, r: &mut dyn FnMut(usize) -> usize| {
                if s.points.is_empty() || r(10) == 0 {
                    ghost
                } else {
                    s.points[r(s.points.len())].id
                }
            };
            let element = |s: &Sketch, r: &mut dyn FnMut(usize) -> usize| {
                if s.elements.is_empty() || r(10) == 0 {
                    ghost
                } else {
                    s.elements[r(s.elements.len())].id
                }
            };
            let value = |r: &mut dyn FnMut(usize) -> usize| match r(8) {
                0 => f64::NAN,
                1 => -5.0,
                n => n as f64 * 10.0,
            };
            let op = rnd(10);
            let ok = if op >= 6 {
                match op {
                    6 => {
                        let src = &page.layer(other).unwrap().sketch;
                        let source = if rnd(2) == 0 {
                            Ref::Point(point(src, &mut rnd))
                        } else {
                            Ref::Element(element(src, &mut rnd))
                        };
                        page.project(ids, lid, other, source).is_ok()
                    }
                    7 => {
                        let s = &page.layer(lid).unwrap().sketch;
                        let id = match s.projections.len() {
                            0 => ghost,
                            n => s.projections[rnd(n)].id,
                        };
                        page.remove_projection(lid, id).is_ok()
                    }
                    8 => {
                        let n = format!("L{}", ids.next);
                        page.layers.push(LayerNode::Layer(Layer::new(ids, n)));
                        true
                    }
                    _ => page.delete_layer(lid).is_ok(),
                }
            } else {
                let s = &mut page.layer_mut(lid).unwrap().sketch;
                match op {
                    0 => s
                        .add_point(ids, Point::new(value(&mut rnd), value(&mut rnd)))
                        .is_ok(),
                    1 => {
                        let (a, b) = (point(s, &mut rnd), point(s, &mut rnd));
                        s.add_element(ids, "l", Shape::Line { a, b }).is_ok()
                    }
                    2 => {
                        let center = point(s, &mut rnd);
                        let radius = value(&mut rnd);
                        s.add_element(ids, "c", Shape::Circle { center, radius })
                            .is_ok()
                    }
                    3 => {
                        let kinds = [
                            K::Fixed,
                            K::Coincident,
                            K::Horizontal,
                            K::Parallel,
                            K::Tangent,
                            K::Equal,
                            K::Symmetric,
                            K::Distance(value(&mut rnd)),
                            K::Radius(value(&mut rnd)),
                            K::Angle(value(&mut rnd)),
                        ];
                        let kind = kinds[rnd(kinds.len())].clone();
                        let refs = (0..1 + rnd(3))
                            .map(|_| {
                                if rnd(2) == 0 {
                                    Ref::Point(point(s, &mut rnd))
                                } else {
                                    Ref::Element(element(s, &mut rnd))
                                }
                            })
                            .collect();
                        s.add_constraint(ids, kind, refs).is_ok()
                    }
                    4 => {
                        let id = point(s, &mut rnd);
                        s.move_point(id, Point::new(value(&mut rnd), 1.0)).is_ok()
                    }
                    _ => s.delete_element(element(s, &mut rnd)).is_ok(),
                }
            };
            if ok {
                // The UI refreshes at the end of each frame (T027).
                p.pages[0].refresh_projections();
                accepted += 1;
                made += usize::from(op == 6);
                lost += p.pages[0]
                    .layers()
                    .iter()
                    .flat_map(|v| &v.layer.sketch.projections)
                    .filter(|pr| pr.lost)
                    .count();
            } else {
                refused += 1;
                assert_eq!(p, before, "a refused operation changed the project");
            }
            assert!(refs_are_valid(&p));
        }
        assert!(accepted > 100 && refused > 100, "{accepted} / {refused}");
        assert!(made > 10 && lost > 0, "{made} projections, {lost} lost");
    }

    #[test]
    fn move_node_reorders_siblings_at_root_and_inside_groups() {
        let mut project = Project::new("Reorder");
        let page = &mut project.pages[0];
        let l1 = page.layers()[0].layer.id;
        let l2 = Layer::new(&mut project.ids, "Layer 2");
        let l3 = Layer::new(&mut project.ids, "Layer 3");
        let g1_child_a = Layer::new(&mut project.ids, "Child A");
        let g1_child_b = Layer::new(&mut project.ids, "Child B");
        let (l2_id, l3_id) = (l2.id, l3.id);
        let (ca_id, cb_id) = (g1_child_a.id, g1_child_b.id);
        let g1_id = project.ids.fresh();
        page.layers.extend([
            LayerNode::Layer(l2),
            LayerNode::Layer(l3),
            LayerNode::Group(Group {
                id: g1_id,
                name: "Group 1".into(),
                visible: true,
                locked: false,
                children: vec![LayerNode::Layer(g1_child_a), LayerNode::Layer(g1_child_b)],
            }),
        ]);
        let next_before = project.ids.next;

        // Move l1 from back (0) to front (4) at root.
        assert!(page.can_move_node(l1, None, 4));
        assert_eq!(page.move_node(l1, None, 4), Ok(true));
        let root_ids = |p: &Page| {
            p.layers
                .iter()
                .map(|n| match n {
                    LayerNode::Layer(l) => l.id,
                    LayerNode::Group(g) => g.id,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(root_ids(page), vec![l2_id, l3_id, g1_id, l1]);

        // Move g1 from index 2 to index 0 at root.
        assert_eq!(page.move_node(g1_id, None, 0), Ok(true));
        assert_eq!(root_ids(page), vec![g1_id, l2_id, l3_id, l1]);

        // Reorder siblings inside Group 1.
        assert!(page.can_move_node(cb_id, Some(g1_id), 0));
        assert_eq!(page.move_node(cb_id, Some(g1_id), 0), Ok(true));
        let LayerNode::Group(g1) = &page.layers[0] else {
            panic!("Missing group")
        };
        let child_ids: Vec<Id> = g1
            .children
            .iter()
            .map(|n| match n {
                LayerNode::Layer(l) => l.id,
                LayerNode::Group(g) => g.id,
            })
            .collect();
        assert_eq!(child_ids, vec![cb_id, ca_id]);
        assert_eq!(project.ids.next, next_before);
        project.validate().unwrap();
    }

    #[test]
    fn move_node_moves_nested_group_subtree_to_root_and_sibling_group() {
        let mut project = Project::new("Subtree");
        let page = &mut project.pages[0];
        let leaf = Layer::new(&mut project.ids, "Leaf");
        let leaf_id = leaf.id;
        let inner_id = project.ids.fresh();
        let outer_a_id = project.ids.fresh();
        let outer_b_id = project.ids.fresh();
        let inner = Group {
            id: inner_id,
            name: "Inner".into(),
            visible: false,
            locked: true,
            children: vec![LayerNode::Layer(leaf)],
        };
        page.layers.extend([
            LayerNode::Group(Group {
                id: outer_a_id,
                name: "Outer A".into(),
                visible: true,
                locked: false,
                children: vec![LayerNode::Group(inner.clone())],
            }),
            LayerNode::Group(Group {
                id: outer_b_id,
                name: "Outer B".into(),
                visible: true,
                locked: false,
                children: Vec::new(),
            }),
        ]);
        let next_before = project.ids.next;

        // Extract Inner to the page root; Outer A stays as an empty group.
        assert!(page.can_move_node(inner_id, None, 3));
        assert_eq!(page.move_node(inner_id, None, 3), Ok(true));
        assert_eq!(page.layers.len(), 4);
        assert_eq!(page.layers[3], LayerNode::Group(inner.clone()));
        let LayerNode::Group(outer_a) = &page.layers[1] else {
            panic!("Missing Outer A")
        };
        assert!(outer_a.children.is_empty());

        // Move Inner into its former sibling Outer B.
        assert!(page.can_move_node(inner_id, Some(outer_b_id), 0));
        assert_eq!(page.move_node(inner_id, Some(outer_b_id), 0), Ok(true));
        assert_eq!(page.layers.len(), 3);
        let LayerNode::Group(outer_b) = &page.layers[2] else {
            panic!("Missing Outer B")
        };
        assert_eq!(outer_b.children, vec![LayerNode::Group(inner)]);
        assert!(page.layer(leaf_id).is_some());
        assert_eq!(project.ids.next, next_before);
        project.validate().unwrap();
    }

    #[test]
    fn move_node_moves_layer_across_groups_and_preserves_sketch_and_projections() {
        use sketchanova_sketch::{ConstraintKind, Ref};

        let mut project = Project::new("Layer Move");
        let page = &mut project.pages[0];
        let source_id = page.layers()[0].layer.id;
        let line_id = page
            .layer_mut(source_id)
            .unwrap()
            .sketch
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(20.0, 0.0),
            )
            .unwrap();
        page.layer_mut(source_id)
            .unwrap()
            .sketch
            .add_constraint(
                &mut project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(line_id)],
            )
            .unwrap();
        let mut target = Layer::new(&mut project.ids, "Target");
        target.visible = false;
        let target_id = target.id;
        let group_id = project.ids.fresh();
        page.layers.extend([
            LayerNode::Layer(target),
            LayerNode::Group(Group {
                id: group_id,
                name: "Container".into(),
                visible: true,
                locked: false,
                children: Vec::new(),
            }),
        ]);
        page.project(
            &mut project.ids,
            target_id,
            source_id,
            Ref::Element(line_id),
        )
        .unwrap();
        page.layer_mut(target_id).unwrap().locked = true;
        let target_snapshot = page.layer(target_id).unwrap().clone();
        let next_before = project.ids.next;

        // Move target layer into the group, then back to root index 0.
        assert_eq!(page.move_node(target_id, Some(group_id), 0), Ok(true));
        assert_eq!(page.layer(target_id), Some(&target_snapshot));
        page.refresh_projections();
        assert!(
            page.layer(target_id)
                .unwrap()
                .sketch
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );

        assert_eq!(page.move_node(target_id, None, 0), Ok(true));
        assert_eq!(page.layer(target_id), Some(&target_snapshot));
        page.refresh_projections();
        assert!(
            page.layer(target_id)
                .unwrap()
                .sketch
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );
        assert_eq!(project.ids.next, next_before);
        project.validate().unwrap();
    }

    #[test]
    fn move_node_rejects_cycles_invalid_parents_and_noops_without_mutation() {
        let mut project = Project::new("Rejects");
        let page = &mut project.pages[0];
        let root_layer = page.layers()[0].layer.id;
        let inner_layer = Layer::new(&mut project.ids, "Inner Layer");
        let inner_layer_id = inner_layer.id;
        let child_group = project.ids.fresh();
        let parent_group = project.ids.fresh();
        page.layers.push(LayerNode::Group(Group {
            id: parent_group,
            name: "Parent".into(),
            visible: true,
            locked: false,
            children: vec![LayerNode::Group(Group {
                id: child_group,
                name: "Child".into(),
                visible: true,
                locked: false,
                children: vec![LayerNode::Layer(inner_layer)],
            })],
        }));
        let before = project.clone();
        let page = &mut project.pages[0];

        // Self and descendant cycle rejections.
        assert!(!page.can_move_node(parent_group, Some(parent_group), 0));
        assert_eq!(
            page.move_node(parent_group, Some(parent_group), 0),
            Err(SketchError::BadValue(
                "A group cannot move into itself or its descendants."
            ))
        );
        assert!(!page.can_move_node(parent_group, Some(child_group), 0));
        assert_eq!(
            page.move_node(parent_group, Some(child_group), 0),
            Err(SketchError::BadValue(
                "A group cannot move into itself or its descendants."
            ))
        );

        // Layer cannot act as a parent.
        assert!(!page.can_move_node(parent_group, Some(root_layer), 0));
        assert_eq!(
            page.move_node(parent_group, Some(root_layer), 0),
            Err(SketchError::BadValue("A layer cannot hold child nodes."))
        );
        assert!(!page.can_move_node(root_layer, Some(inner_layer_id), 0));
        assert_eq!(
            page.move_node(root_layer, Some(inner_layer_id), 0),
            Err(SketchError::BadValue("A layer cannot hold child nodes."))
        );

        // Unknown IDs and out-of-range indices.
        let ghost = Id(u64::MAX);
        assert!(!page.can_move_node(ghost, None, 0));
        assert_eq!(
            page.move_node(ghost, None, 0),
            Err(SketchError::NotFound(ghost))
        );
        assert!(!page.can_move_node(root_layer, Some(ghost), 0));
        assert_eq!(
            page.move_node(root_layer, Some(ghost), 0),
            Err(SketchError::NotFound(ghost))
        );
        assert!(!page.can_move_node(root_layer, None, 3));
        assert_eq!(
            page.move_node(root_layer, None, 3),
            Err(SketchError::BadValue(
                "The target tree position is out of range."
            ))
        );

        // No-op moves are valid but return Ok(false) with zero mutation.
        assert!(page.can_move_node(root_layer, None, 0));
        assert_eq!(page.move_node(root_layer, None, 0), Ok(false));
        assert!(page.can_move_node(root_layer, None, 1));
        assert_eq!(page.move_node(root_layer, None, 1), Ok(false));
        assert!(page.can_move_node(parent_group, None, 1));
        assert_eq!(page.move_node(parent_group, None, 1), Ok(false));
        assert!(page.can_move_node(parent_group, None, 2));
        assert_eq!(page.move_node(parent_group, None, 2), Ok(false));

        assert_eq!(project, before);
    }

    #[test]
    fn move_node_updates_inherited_group_states_and_keeps_multilevel_projections() {
        use sketchanova_sketch::Ref;

        let mut project = Project::new("Multilevel");
        let page = &mut project.pages[0];
        let source_id = page.layers()[0].layer.id;
        let line_id = page
            .layer_mut(source_id)
            .unwrap()
            .sketch
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(15.0, 0.0),
            )
            .unwrap();
        let target = Layer::new(&mut project.ids, "Target");
        let target_id = target.id;
        let hidden_locked_group = project.ids.fresh();
        let inner_open_group = project.ids.fresh();
        page.layers.extend([
            LayerNode::Layer(target),
            LayerNode::Group(Group {
                id: hidden_locked_group,
                name: "Hidden Locked".into(),
                visible: false,
                locked: true,
                children: vec![LayerNode::Group(Group {
                    id: inner_open_group,
                    name: "Inner Open".into(),
                    visible: true,
                    locked: false,
                    children: Vec::new(),
                })],
            }),
        ]);
        page.project(
            &mut project.ids,
            target_id,
            source_id,
            Ref::Element(line_id),
        )
        .unwrap();

        let effective = |p: &Page, id: Id| {
            let v = p.layers().into_iter().find(|v| v.layer.id == id).unwrap();
            (v.visible, v.locked)
        };
        assert_eq!(effective(page, target_id), (true, false));

        // Move Target two levels deep into the hidden and locked branch.
        assert_eq!(
            page.move_node(target_id, Some(inner_open_group), 0),
            Ok(true)
        );
        assert_eq!(effective(page, target_id), (false, true));
        // Own flags stay unchanged while effective states follow the ancestor group.
        assert!(page.layer(target_id).unwrap().visible);
        assert!(!page.layer(target_id).unwrap().locked);
        page.refresh_projections();
        assert!(
            page.layer(target_id)
                .unwrap()
                .sketch
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );
        project.validate().unwrap();

        // Extract Target back to the page root: effective states return to visible and unlocked.
        let page = &mut project.pages[0];
        assert_eq!(page.move_node(target_id, None, 2), Ok(true));
        assert_eq!(effective(page, target_id), (true, false));
        page.refresh_projections();
        assert!(
            page.layer(target_id)
                .unwrap()
                .sketch
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );
        project.validate().unwrap();
    }

    /// The element of the sample page with this name, and its first control key.
    fn named(page: &Page, name: &str) -> (ElementRef, ControlKey) {
        let v = page
            .layers()
            .into_iter()
            .find(|v| v.layer.sketch.elements.iter().any(|e| e.name == name))
            .unwrap();
        let e = v
            .layer
            .sketch
            .elements
            .iter()
            .find(|e| e.name == name)
            .unwrap();
        let r = ElementRef {
            layer: v.layer.id,
            element: e.id,
        };
        (r, v.layer.sketch.control_points(e.id)[0].key)
    }

    #[test]
    fn page_drag_control_refuses_locked_layer_and_group() {
        let project = Project::sample("Test");
        let (r, key) = named(&project.pages[0], "Left edge");
        let to = Point::new(1.0, 1.0);

        let mut page = project.pages[0].clone();
        assert!(page.control_editable(r, key));
        page.layer_mut(r.layer).unwrap().locked = true;
        let before = page.clone();
        assert!(!page.control_editable(r, key));
        assert_eq!(page.drag_control(r, key, to), Err(SketchError::LockedLayer));
        assert_eq!(page, before);

        // A locked group locks its children, also when the layer itself is unlocked.
        let mut page = project.pages[0].clone();
        let nodes = std::mem::take(&mut page.layers);
        page.layers = vec![LayerNode::Group(Group {
            id: Id(9000),
            name: "Locked".into(),
            visible: true,
            locked: true,
            children: nodes,
        })];
        let before = page.clone();
        assert!(!page.control_editable(r, key));
        assert_eq!(page.drag_control(r, key, to), Err(SketchError::LockedLayer));
        assert_eq!(page, before);

        let unknown = ElementRef {
            layer: Id(9001),
            element: r.element,
        };
        assert!(!page.control_editable(unknown, key));
        assert_eq!(
            page.drag_control(unknown, key, to),
            Err(SketchError::NotFound(Id(9001)))
        );
    }

    #[test]
    fn page_drag_control_refreshes_projections() {
        let mut page = Project::sample("Test").pages[0].clone();
        let (r, key) = named(&page, "Left edge");
        let to = Point::new(60.0, 70.0);
        // The sample projects the left edge into a different layer.
        let projected = |page: &Page| {
            page.layers()
                .into_iter()
                .filter(|v| v.layer.id != r.layer)
                .flat_map(|v| {
                    v.layer
                        .sketch
                        .elements
                        .iter()
                        .filter(|e| e.link.is_some())
                        .map(|e| v.layer.sketch.control_points(e.id)[0].pos)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(projected(&page).len(), 1);
        assert_ne!(projected(&page)[0], to);
        page.drag_control(r, key, to).unwrap();
        assert_eq!(projected(&page), [to]);
    }

    /// Spec 019: a visible fill counts also if the lines of its elements are hidden.
    #[test]
    fn the_extent_has_the_visible_fills() {
        let mut p = Project::new("t");
        let Project { pages, ids, .. } = &mut p;
        let page = &mut pages[0];
        let layer = page.layers()[0].layer.id;
        let sketch = &mut page.layer_mut(layer).unwrap().sketch;
        let center = sketch.add_point(ids, Point::new(500.0, 500.0)).unwrap();
        let shape = Shape::Circle {
            center,
            radius: 50.0,
        };
        let circle = sketch.add_element(ids, "C", shape).unwrap();
        sketch.element_mut(circle).unwrap().visible = false;
        let profile = page.create_profile(ids, layer, &[circle]).unwrap();
        assert!(page.extent().max.x < 500.0);
        let sketch = &mut page.layer_mut(layer).unwrap().sketch;
        if let Shape::Profile { fill, .. } = &mut sketch.element_mut(profile).unwrap().shape {
            *fill = Some([1, 2, 3, 255]);
        }
        assert_eq!(page.extent().max.x, 550.0);
        // A click in the fill selects the profile. A lock or a hole stops it.
        let inside = Point::new(510.0, 500.0);
        let r = ElementRef {
            layer,
            element: profile,
        };
        assert_eq!(page.pick_fill(inside, layer), Some(r));
        assert_eq!(page.pick_fill(Point::new(560.0, 500.0), layer), None);
        let sketch = &mut page.layer_mut(layer).unwrap().sketch;
        sketch.element_mut(profile).unwrap().locked = true;
        assert_eq!(page.pick_fill(inside, layer), None);
    }
}
