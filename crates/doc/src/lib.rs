//! L2: the document. A project holds pages. A page holds a layer tree. Each sketch holds one
//! sketch (`specs/004-datamodel-and-file-operations/data-model.md`, L2).
mod delete;
mod move_elements;
pub use move_elements::{MoveRequest, MoveTarget, Moved, SHARED_PROFILE};
mod projection;
mod sample;
mod showcase;
mod validate;

pub use validate::MAX_GROUP_DEPTH;

use serde::{Deserialize, Serialize};
use sketchanova_geom::{Point, Rect, Unit};
pub use sketchanova_sketch::{
    ConstraintCommand, ConstraintKind, ConstraintState, ControlKey, ControlPoint, Drawn, Element,
    Geometry, Id, Ids, Index, PolygonCircle, Rgba, SAME_MM, Shape, SketchError, Style,
};
use std::collections::BTreeSet;

/// One element on a page: its sketch and its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ElementRef {
    pub sketch: Id,
    pub element: Id,
}

// All parts of a file are strict: a part with an unknown name must not get lost with the next
// save (spec 023, R3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sketch {
    pub id: Id,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub geometry: Geometry,
}

impl Sketch {
    pub fn new(ids: &mut Ids, name: impl Into<String>) -> Self {
        Self {
            id: ids.fresh(),
            name: name.into(),
            visible: true,
            locked: false,
            geometry: Geometry::default(),
        }
    }
}

/// A group of nodes in the layer tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub id: Id,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub children: Vec<TreeNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TreeNode {
    Sketch(Sketch),
    Group(Group),
}

/// A sketch with its effective states: a hidden or locked group hides or locks its children.
#[derive(Clone, Copy, Debug)]
pub struct SketchView<'a> {
    pub sketch: &'a Sketch,
    pub visible: bool,
    pub locked: bool,
}

impl SketchView<'_> {
    /// True if the user can drag the control point `key` of `element`: the sketch is visible and
    /// not locked, and the sketch accepts the drag. `index` is the index of this sketch.
    pub fn control_editable(&self, index: &Index, element: Id, key: ControlKey) -> bool {
        self.visible && !self.locked && index.can_drag(element, key)
    }
}

fn collect<'a>(nodes: &'a [TreeNode], visible: bool, locked: bool, out: &mut Vec<SketchView<'a>>) {
    for node in nodes {
        match node {
            TreeNode::Sketch(l) => out.push(SketchView {
                sketch: l,
                visible: visible && l.visible,
                locked: locked || l.locked,
            }),
            TreeNode::Group(g) => {
                collect(&g.children, visible && g.visible, locked || g.locked, out)
            }
        }
    }
}

fn find_mut(nodes: &mut [TreeNode], id: Id) -> Option<&mut Sketch> {
    nodes.iter_mut().find_map(|node| match node {
        TreeNode::Sketch(l) if l.id == id => Some(l),
        TreeNode::Sketch(_) => None,
        TreeNode::Group(g) => find_mut(&mut g.children, id),
    })
}

fn sibling_sketches(
    nodes: &[TreeNode],
    requested: &BTreeSet<Id>,
    first: Id,
    path: &mut Vec<usize>,
) -> Option<Vec<usize>> {
    let mut indices = Vec::new();
    let mut has_first = false;
    for (index, node) in nodes.iter().enumerate() {
        if let TreeNode::Sketch(sketch) = node {
            has_first |= sketch.id == first;
            if requested.contains(&sketch.id) {
                indices.push(index);
            }
        }
    }
    if has_first {
        return (indices.len() == requested.len()).then_some(indices);
    }
    for (index, node) in nodes.iter().enumerate() {
        if let TreeNode::Group(group) = node {
            path.push(index);
            if let Some(indices) = sibling_sketches(&group.children, requested, first, path) {
                return Some(indices);
            }
            path.pop();
        }
    }
    None
}

fn reveal(nodes: &mut [TreeNode], id: Id, locked: bool) -> Result<bool, SketchError> {
    for node in nodes {
        match node {
            TreeNode::Sketch(sketch) if sketch.id == id => {
                if locked || sketch.locked {
                    return Err(SketchError::LockedSketch);
                }
                sketch.visible = true;
                return Ok(true);
            }
            TreeNode::Group(group) => {
                if reveal(&mut group.children, id, locked || group.locked)? {
                    group.visible = true;
                    return Ok(true);
                }
            }
            TreeNode::Sketch(_) => {}
        }
    }
    Ok(false)
}

/// Removes the sketch `id` from the tree. Returns false if it is not there.
fn remove_sketch(nodes: &mut Vec<TreeNode>, id: Id) -> bool {
    let before = nodes.len();
    nodes.retain(|n| !matches!(n, TreeNode::Sketch(l) if l.id == id));
    nodes.len() != before
        || nodes.iter_mut().any(|n| match n {
            TreeNode::Group(g) => remove_sketch(&mut g.children, id),
            TreeNode::Sketch(_) => false,
        })
}

struct MovePlan {
    source_parent: Option<Id>,
    source_index: usize,
}

enum NodeMatch<'a> {
    Sketch,
    Group(&'a Group),
}

fn find_node_location(
    nodes: &[TreeNode],
    parent: Option<Id>,
    id: Id,
) -> Option<(Option<Id>, usize, NodeMatch<'_>)> {
    for (index, node) in nodes.iter().enumerate() {
        match node {
            TreeNode::Sketch(sketch) if sketch.id == id => {
                return Some((parent, index, NodeMatch::Sketch));
            }
            TreeNode::Group(group) if group.id == id => {
                return Some((parent, index, NodeMatch::Group(group)));
            }
            TreeNode::Group(group) => {
                if let Some(found) = find_node_location(&group.children, Some(group.id), id) {
                    return Some(found);
                }
            }
            TreeNode::Sketch(_) => {}
        }
    }
    None
}

fn contains_group(nodes: &[TreeNode], id: Id) -> bool {
    nodes.iter().any(|node| match node {
        TreeNode::Group(group) => group.id == id || contains_group(&group.children, id),
        TreeNode::Sketch(_) => false,
    })
}

fn siblings_mut(nodes: &mut Vec<TreeNode>, parent: Option<Id>) -> Option<&mut Vec<TreeNode>> {
    let Some(pid) = parent else {
        return Some(nodes);
    };
    for node in nodes {
        if let TreeNode::Group(group) = node {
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
#[serde(deny_unknown_fields)]
pub struct Page {
    pub id: Id,
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    /// The layer tree, in drawing order. It holds one or more sketches.
    pub layers: Vec<TreeNode>,
}

/// The first name "Group N" that no row of `siblings` has.
fn free_group_name(siblings: &[TreeNode]) -> Result<String, SketchError> {
    let names: BTreeSet<_> = siblings
        .iter()
        .map(|node| match node {
            TreeNode::Sketch(sketch) => sketch.name.as_str(),
            TreeNode::Group(group) => group.name.as_str(),
        })
        .collect();
    (1..=siblings.len() + 1)
        .map(|number| format!("Group {number}"))
        .find(|name| !names.contains(name.as_str()))
        .ok_or(SketchError::BadValue("No group name is available."))
}

impl Page {
    /// An empty A4 landscape page with one sketch.
    pub fn new(ids: &mut Ids, name: impl Into<String>) -> Self {
        Self {
            id: ids.fresh(),
            name: name.into(),
            width_mm: 297.0,
            height_mm: 210.0,
            layers: vec![TreeNode::Sketch(Sketch::new(ids, "Sketch 1"))],
        }
    }

    /// All sketches, depth-first in drawing order, with their effective states.
    pub fn sketches(&self) -> Vec<SketchView<'_>> {
        let mut out = Vec::new();
        collect(&self.layers, true, false, &mut out);
        out
    }

    pub fn sketch(&self, id: Id) -> Option<&Sketch> {
        self.sketches()
            .into_iter()
            .find(|v| v.sketch.id == id)
            .map(|v| v.sketch)
    }

    pub fn sketch_mut(&mut self, id: Id) -> Option<&mut Sketch> {
        find_mut(&mut self.layers, id)
    }

    fn group_selection(&self, sketches: &[Id]) -> Option<(Vec<usize>, Vec<usize>)> {
        let requested: BTreeSet<_> = sketches.iter().copied().collect();
        if requested.len() < 2 || requested.len() != sketches.len() {
            return None;
        }
        let mut path = Vec::new();
        let indices = sibling_sketches(&self.layers, &requested, sketches[0], &mut path)?;
        Some((path, indices))
    }

    /// Check if the IDs identify two or more direct sibling sketches.
    pub fn can_group_sketches(&self, sketches: &[Id]) -> bool {
        self.group_selection(sketches).is_some()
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
                Some((_, _, NodeMatch::Sketch)) => {
                    return Err(SketchError::BadValue("A sketch cannot hold child nodes."));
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

    /// Moves a sketch or group node to `parent` at pre-removal gap `index`.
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

    /// Move sibling sketches into a new group at the topmost selected position.
    pub fn group_sketches(&mut self, sketches: &[Id], ids: &mut Ids) -> Result<Id, SketchError> {
        let invalid = SketchError::BadValue("Select two or more sketches with the same parent.");
        let (path, indices) = self.group_selection(sketches).ok_or(invalid.clone())?;
        let top = *indices.last().ok_or(invalid.clone())?;
        let mut siblings = &mut self.layers;
        for index in path {
            let Some(TreeNode::Group(group)) = siblings.get_mut(index) else {
                return Err(invalid);
            };
            siblings = &mut group.children;
        }
        let name = free_group_name(siblings)?;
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
            TreeNode::Group(Group {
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

    /// Adds an empty group in front of the other rows (spec 025, FR-009b).
    pub fn add_group(&mut self, ids: &mut Ids) -> Result<Id, SketchError> {
        let name = free_group_name(&self.layers)?;
        ids.next
            .checked_add(1)
            .ok_or(SketchError::BadValue("No project ID is available."))?;
        let id = ids.fresh();
        self.layers.push(TreeNode::Group(Group {
            id,
            name,
            visible: true,
            locked: false,
            children: Vec::new(),
        }));
        Ok(id)
    }

    /// Shows the sketch and its parent groups if the full path permits edits.
    pub fn reveal_sketch(&mut self, id: Id) -> Result<(), SketchError> {
        if reveal(&mut self.layers, id, false)? {
            Ok(())
        } else {
            Err(SketchError::NotFound(id))
        }
    }

    /// Deletes a sketch with its geometry. Projections from it in other sketches become lost.
    /// The last sketch of a page cannot be deleted.
    pub fn delete_sketch(&mut self, id: Id) -> Result<(), SketchError> {
        if self.sketch(id).is_none() {
            return Err(SketchError::NotFound(id));
        }
        if self.sketches().len() == 1 {
            return Err(SketchError::BadValue(
                "A page must have one or more sketches.",
            ));
        }
        remove_sketch(&mut self.layers, id);
        self.refresh_projections();
        Ok(())
    }

    /// Drags the control point `key` of `r` to `to`. A locked sketch or group refuses it. On an
    /// error the page stays unchanged. Projections in other sketches follow at once (FR-017).
    pub fn drag_control(
        &mut self,
        r: ElementRef,
        key: ControlKey,
        to: Point,
    ) -> Result<(), SketchError> {
        let view = self
            .sketches()
            .into_iter()
            .find(|v| v.sketch.id == r.sketch)
            .ok_or(SketchError::NotFound(r.sketch))?;
        if view.locked {
            return Err(SketchError::LockedSketch);
        }
        let sketch = self
            .sketch_mut(r.sketch)
            .ok_or(SketchError::NotFound(r.sketch))?;
        sketch.geometry.drag_control(r.element, key, to)?;
        self.refresh_projections();
        Ok(())
    }

    /// The geometry of the sketch `id`, if the sketch and its groups are not locked.
    fn open_sketch(&mut self, id: Id) -> Result<&mut Geometry, SketchError> {
        if self
            .sketches()
            .iter()
            .any(|v| v.sketch.id == id && v.locked)
        {
            return Err(SketchError::LockedSketch);
        }
        self.sketch_mut(id)
            .map(|l| &mut l.geometry)
            .ok_or(SketchError::NotFound(id))
    }

    /// Apply one command to the visible sketch and update its projections.
    pub fn constrain(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        command: ConstraintCommand,
        refs: &[sketchanova_sketch::Ref],
    ) -> Result<Vec<Id>, SketchError> {
        let added = self.shown_sketch(sketch)?.constrain(ids, command, refs)?;
        self.refresh_projections();
        Ok(added)
    }

    /// As [`Page::open_sketch`], for a command that also needs a visible sketch.
    fn shown_sketch(&mut self, id: Id) -> Result<&mut Geometry, SketchError> {
        if self
            .sketches()
            .iter()
            .any(|v| v.sketch.id == id && !v.visible)
        {
            return Err(SketchError::BadValue("The sketch is hidden."));
        }
        self.open_sketch(id)
    }

    pub fn set_polygon_lock(
        &mut self,
        sketch: Id,
        id: Id,
        locked: bool,
    ) -> Result<(), SketchError> {
        self.shown_sketch(sketch)?.set_polygon_lock(id, locked)
    }

    pub fn set_polygon_diameter(
        &mut self,
        sketch: Id,
        id: Id,
        diameter: f64,
    ) -> Result<(), SketchError> {
        self.shown_sketch(sketch)?
            .set_polygon_diameter(id, diameter)?;
        self.refresh_projections();
        Ok(())
    }

    pub fn set_polygon_circle(
        &mut self,
        sketch: Id,
        id: Id,
        circle: PolygonCircle,
    ) -> Result<(), SketchError> {
        self.shown_sketch(sketch)?.set_polygon_circle(id, circle)?;
        self.refresh_projections();
        Ok(())
    }

    pub fn set_polygon_sides(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        id: Id,
        n: usize,
    ) -> Result<usize, SketchError> {
        let removed = self.shown_sketch(sketch)?.set_polygon_sides(ids, id, n)?;
        self.refresh_projections();
        Ok(removed)
    }

    /// Adds a dimension ([`Geometry::add_dimension`]) and updates the projections.
    pub fn add_dimension(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        kind: ConstraintKind,
        refs: Vec<sketchanova_sketch::Ref>,
        place: Option<[f64; 2]>,
    ) -> Result<Id, SketchError> {
        let geometry = self.shown_sketch(sketch)?;
        let id = geometry.add_dimension(ids, kind, refs, place)?;
        self.refresh_projections();
        Ok(id)
    }

    /// Changes the value of a dimension ([`Geometry::set_dimension`]) and updates the
    /// projections.
    pub fn set_dimension(&mut self, sketch: Id, id: Id, value: f64) -> Result<(), SketchError> {
        self.shown_sketch(sketch)?.set_dimension(id, value)?;
        self.refresh_projections();
        Ok(())
    }

    /// Moves only the dimension ([`Geometry::place_dimension`]).
    pub fn move_dimension(
        &mut self,
        sketch: Id,
        id: Id,
        place: [f64; 2],
    ) -> Result<(), SketchError> {
        self.shown_sketch(sketch)?.place_dimension(id, place)
    }

    /// Remove one rule without a change of position.
    pub fn delete_constraint(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        id: Id,
    ) -> Result<(), SketchError> {
        self.open_sketch(sketch)?.delete_constraint(ids, id)
    }

    /// Connects the ends of `elements` ([`Geometry::join`]). A projection of a removed point
    /// continues with the point that replaces it.
    pub fn join(&mut self, ids: &mut Ids, sketch: Id, elements: &[Id]) -> Result<(), SketchError> {
        let merged = self.open_sketch(sketch)?.join(ids, elements)?;
        projection::retarget(&mut self.layers, sketch, &merged);
        self.refresh_projections();
        Ok(())
    }

    /// Makes a profile from `elements` ([`Geometry::create_profile`]).
    pub fn create_profile(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        elements: &[Id],
    ) -> Result<Id, SketchError> {
        let (id, merged) = self.open_sketch(sketch)?.create_profile(ids, elements)?;
        projection::retarget(&mut self.layers, sketch, &merged);
        self.refresh_projections();
        Ok(id)
    }

    /// Returns the questions for open profiles and applies the setting for other outlines.
    pub fn auto_profiles(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        before: &Geometry,
        changed: &[Id],
        auto: bool,
    ) -> Vec<(Id, Vec<Id>)> {
        self.open_sketch(sketch)
            .map(|g| g.auto_profiles(ids, before, changed, auto))
            .unwrap_or_default()
    }

    /// Adds `elements` to a profile ([`Geometry::add_to_profile`]).
    pub fn add_to_profile(
        &mut self,
        sketch: Id,
        profile: Id,
        elements: &[Id],
    ) -> Result<(), SketchError> {
        let geometry = self.open_sketch(sketch)?;
        let merged = geometry.add_to_profile(profile, elements)?;
        projection::retarget(&mut self.layers, sketch, &merged);
        self.refresh_projections();
        Ok(())
    }

    /// Removes `elements` from a profile ([`Geometry::remove_from_profile`]).
    pub fn remove_from_profile(
        &mut self,
        sketch: Id,
        profile: Id,
        elements: &[Id],
    ) -> Result<Vec<String>, SketchError> {
        self.open_sketch(sketch)?
            .remove_from_profile(profile, elements)
    }

    /// Removes a profile and keeps its elements (FR-023).
    pub fn dissolve_profile(&mut self, sketch: Id, profile: Id) -> Result<(), SketchError> {
        self.open_sketch(sketch)?.dissolve_profile(profile)
    }

    /// The front natural or composed profile of the sketch `active` with a visible fill at `p` (FR-042).
    pub fn pick_fill(&self, p: Point, active: Id) -> Option<ElementRef> {
        let view = self
            .sketches()
            .into_iter()
            .find(|v| v.sketch.id == active && v.visible && !v.locked)?;
        let geometry = &view.sketch.geometry;
        let hit = geometry.drawing().into_iter().rev().find(|item| {
            item.element.fill.is_some()
                && item.visible
                && !item.locked
                && geometry
                    .rings(item.element, 96)
                    .is_some_and(|rings| sketchanova_sketch::contains(&rings, p))
        })?;
        Some(ElementRef {
            sketch: active,
            element: hit.element.id,
        })
    }

    /// Gives `elements` their own end points ([`Geometry::separate`]).
    pub fn separate(
        &mut self,
        ids: &mut Ids,
        sketch: Id,
        elements: &[Id],
    ) -> Result<(), SketchError> {
        self.open_sketch(sketch)?.separate(ids, elements)
    }

    /// The end of a visible line or arc of the sketch `active` nearest to `p` (spec 019, FR-002).
    /// An end of projected geometry gives only its position. At an equal distance, an end that
    /// the sketch owns wins. With `all`, each point of a visible element counts, for example a
    /// centre, and projected geometry gives its point (spec 030, FR-004).
    pub fn snap_end(
        &self,
        p: Point,
        tolerance_mm: f64,
        active: Id,
        all: bool,
    ) -> Option<(Point, Option<Id>)> {
        let view = self
            .sketches()
            .into_iter()
            .find(|v| v.sketch.id == active && v.visible)?;
        let geometry = &view.sketch.geometry;
        geometry
            .drawing()
            .into_iter()
            .filter(|item| item.visible)
            .filter_map(|item| {
                let shape = &item.element.shape;
                let ends = || Some(shape.ends()?.to_vec());
                Some((item.element, if all { shape.points() } else { ends()? }))
            })
            .flat_map(|(e, ends)| {
                // The control points are the visible ends.
                let shown = geometry.control_points(e.id).into_iter();
                shown.filter_map(move |c| match c.key {
                    ControlKey::Point(id) if ends.contains(&id) => {
                        Some((c.pos, id, e.link.is_none()))
                    }
                    _ => None,
                })
            })
            .map(|(at, id, own)| {
                let stored = geometry
                    .point(id)
                    .is_some_and(|p| p.pos.distance(at) <= SAME_MM);
                let usable = own && stored;
                let id = (usable || (all && stored)).then_some(id);
                (at.distance(p), !usable, at, id)
            })
            .filter(|(d, ..)| *d <= tolerance_mm)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(.., at, id)| (at, id))
    }

    pub fn element(&self, r: ElementRef) -> Option<(&Sketch, &Element)> {
        let sketch = self.sketch(r.sketch)?;
        Some((sketch, sketch.geometry.element(r.element)?))
    }

    /// The nearest element within `tolerance_mm` and the sketch that holds it. Only visible
    /// sketches and elements count; later (top) elements win ties.
    fn nearest<'a>(
        &'a self,
        p: Point,
        tolerance_mm: f64,
        sketch_ok: impl Fn(&SketchView<'a>) -> bool,
        element_ok: impl Fn(&Drawn) -> bool,
    ) -> Option<(&'a Sketch, Id)> {
        let mut best: Option<(f64, &Sketch, Id)> = None;
        for v in self
            .sketches()
            .into_iter()
            .filter(|v| v.visible && sketch_ok(v))
        {
            let geometry = &v.sketch.geometry;
            for item in geometry.drawing() {
                let e = item.element;
                if !item.visible || !element_ok(&item) {
                    continue;
                }
                let Some(d) = geometry.resolve(e).map(|g| g.distance(p)) else {
                    continue;
                };
                if d <= tolerance_mm && best.is_none_or(|(bd, ..)| d <= bd) {
                    best = Some((d, v.sketch, e.id));
                }
            }
        }
        best.map(|(_, l, e)| (l, e))
    }

    /// The unlocked element of the active sketch nearest to `p`, projected elements included.
    /// Other sketches are visual reference only (FR-064, FR-067).
    pub fn pick(&self, p: Point, tolerance_mm: f64, active: Id) -> Option<ElementRef> {
        self.nearest(
            p,
            tolerance_mm,
            |v| v.sketch.id == active && !v.locked,
            |item| !item.locked,
        )
        .map(|(l, element)| ElementRef {
            sketch: l.id,
            element,
        })
    }

    /// The unlocked element nearest to `p` in a sketch that is not `active` (spec 026, FR-001).
    pub fn pick_inactive(&self, p: Point, tolerance_mm: f64, active: Id) -> Option<ElementRef> {
        self.nearest(
            p,
            tolerance_mm,
            |v| v.sketch.id != active && !v.locked,
            |item| !item.locked,
        )
        .map(|(l, element)| ElementRef {
            sketch: l.id,
            element,
        })
    }

    /// The element nearest to `p` in all sketches, also if a lock applies to it (spec 028, FR-008).
    pub fn pick_any(&self, p: Point, tolerance_mm: f64) -> Option<ElementRef> {
        let (sketch, element) = self.nearest(p, tolerance_mm, |_| true, |_| true)?;
        Some(ElementRef {
            sketch: sketch.id,
            element,
        })
    }

    /// The id and the name of a different sketch with geometry near `p`, for the tooltip of a
    /// reference sketch (FR-065).
    pub fn hit(&self, p: Point, tolerance_mm: f64, active: Id) -> Option<(Id, String)> {
        self.nearest(p, tolerance_mm, |v| v.sketch.id != active, |_| true)
            .map(|(l, _)| (l.id, l.name.clone()))
    }

    /// Bounds of the page sheet and everything visible on it.
    pub fn extent(&self) -> Rect {
        let sheet = Rect {
            min: Point::new(0.0, 0.0),
            max: Point::new(self.width_mm, self.height_mm),
        };
        self.sketches()
            .into_iter()
            .filter(|v| v.visible)
            .flat_map(|v| {
                let s = &v.sketch.geometry;
                // A fill shows also if the lines of its elements are hidden.
                let filled = |e: &Element| e.fill.is_some() && s.area(e).is_some();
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
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub unit: Unit,
    /// The id source. `next` is larger than all ids of the project.
    pub ids: Ids,
    /// One or more pages.
    pub pages: Vec<Page>,
}

fn points_or_shapes_changed(g: &Geometry, old: &Geometry) -> bool {
    g.points != old.points
        || g.elements
            .iter()
            .map(|e| &e.shape)
            .ne(old.elements.iter().map(|e| &e.shape))
}

impl Project {
    /// Sort only sketches with a change to the rules, connections or projections.
    /// Keep all changes in the same history step.
    pub fn sort_dimensions(&mut self, before: &Self) -> Vec<(String, bool)> {
        fn changed(g: &Geometry, old: &Geometry) -> bool {
            g.constraints != old.constraints
                || g.projections != old.projections
                || g.elements.len() != old.elements.len()
                || g.elements.iter().zip(&old.elements).any(|(a, b)| {
                    a.id != b.id
                        || a.link != b.link
                        || (a.shape != b.shape
                            && (a.link.is_some() || a.shape.points() != b.shape.points()))
                })
                || g.points
                    .iter()
                    .filter(|p| p.link.is_some())
                    .ne(old.points.iter().filter(|p| p.link.is_some()))
                || (points_or_shapes_changed(g, old)
                    && g.active_constraints() != old.active_constraints())
        }
        let mut changes = Vec::new();
        let mut updates = Vec::new();
        for (index, page) in self.pages.iter().enumerate() {
            let previous = before.pages.iter().find(|p| p.id == page.id);
            for view in page.sketches() {
                let sketch = view.sketch;
                let g = &sketch.geometry;
                if !g.constraints.iter().any(|c| c.kind.is_dimension())
                    || previous
                        .and_then(|p| p.sketch(sketch.id))
                        .is_some_and(|s| !changed(g, &s.geometry))
                {
                    continue;
                }
                updates.push((index, sketch.id));
            }
        }
        for (index, id) in updates {
            if let Some(sketch) = self.pages[index].sketch_mut(id) {
                changes.extend(sketch.geometry.sort_dimensions());
            }
        }
        changes
    }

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

    /// Deletes the page at `index` with its sketches. Refuses the last page (FR-041).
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
    fn only_a_structural_change_sorts_dimensions() {
        use sketchanova_sketch::Ref;
        let mut project = Project::new("Pin");
        let page = &mut project.pages[0];
        let id = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(id).unwrap().geometry;
        g.add_line(&mut project.ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        let refs = g.points.iter().map(|p| Ref::Point(p.id)).collect();
        g.add_constraint(&mut project.ids, ConstraintKind::Distance(4.), refs)
            .unwrap();
        let before = project.clone();
        let g = &mut project.pages[0].sketch_mut(id).unwrap().geometry;
        let refs = g.constraints[0].refs.clone();
        g.constrain(&mut project.ids, ConstraintCommand::Pin, &refs)
            .unwrap();
        let mut renamed = project.clone();
        renamed.name = "Other".into();
        assert!(renamed.sort_dimensions(&project).is_empty());
        assert_eq!(renamed.pages, project.pages);
        let changes = project.sort_dimensions(&before);
        assert_eq!(changes.len(), 1);
        assert!(changes[0].0.starts_with("Distance"));
        assert!(changes[0].1);
    }

    #[test]
    fn a_new_group_is_empty_and_has_a_free_name() {
        let mut project = Project::sample("Groups");
        let Project { pages, ids, .. } = &mut project;
        let first = pages[0].add_group(ids).unwrap();
        let second = pages[0].add_group(ids).unwrap();
        for (id, name) in [(first, "Group 1"), (second, "Group 2")] {
            assert_eq!(pages[0].node_name_mut(id).unwrap(), name);
        }
        let sketch = pages[0].sketches()[0].sketch.id;
        assert_eq!(pages[0].move_node(sketch, Some(first), 0), Ok(true));
        let layers = pages[0].layers.clone();
        let mut full = Ids { next: u64::MAX };
        assert!(pages[0].add_group(&mut full).is_err());
        assert_eq!((&pages[0].layers, full.next), (&layers, u64::MAX));
        assert!(project.validate().is_ok());
    }

    #[test]
    fn only_direct_sibling_sketches_are_eligible() {
        let mut project = Project::new("Test");
        let foreign = project.add_page();
        let other_page = project.pages[foreign].sketches()[0].sketch.id;
        let page = &mut project.pages[0];
        let root = page.sketches()[0].sketch.id;
        let second = Sketch::new(&mut project.ids, "Root 2");
        let second_id = second.id;
        page.layers.push(TreeNode::Sketch(second));
        let a = Sketch::new(&mut project.ids, "A");
        let b = Sketch::new(&mut project.ids, "B");
        let c = Sketch::new(&mut project.ids, "C");
        let (a_id, b_id, c_id) = (a.id, b.id, c.id);
        let first_group = project.ids.fresh();
        for (id, children) in [
            (first_group, vec![TreeNode::Sketch(a), TreeNode::Sketch(b)]),
            (project.ids.fresh(), vec![TreeNode::Sketch(c)]),
        ] {
            page.layers.push(TreeNode::Group(Group {
                id,
                name: "Branch".into(),
                visible: true,
                locked: false,
                children,
            }));
        }
        assert!(page.can_group_sketches(&[second_id, root]));
        assert!(page.can_group_sketches(&[a_id, b_id]));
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
            assert!(!page.can_group_sketches(&invalid), "{invalid:?}");
        }
    }

    #[test]
    fn group_sketches_uses_sibling_order_and_first_free_name() {
        for adjacent in [false, true] {
            let mut project = Project::new("Test");
            let page = &mut project.pages[0];
            let sketches: Vec<_> = ["D", "C", "B", "Group 1"]
                .map(|name| Sketch::new(&mut project.ids, name))
                .into();
            let occupied = TreeNode::Group(Group {
                id: project.ids.fresh(),
                name: "Group 3".into(),
                visible: true,
                locked: false,
                children: vec![page.layers.remove(0)],
            });
            page.layers = std::iter::once(occupied.clone())
                .chain(sketches.iter().cloned().map(TreeNode::Sketch))
                .collect();
            let lower = if adjacent { 2 } else { 1 };
            let next = project.ids.next;
            let group_id = page
                .group_sketches(&[sketches[3].id, sketches[lower].id], &mut project.ids)
                .unwrap();
            assert_eq!(group_id, Id(next));
            assert_eq!(project.ids.next, next + 1);
            let mut expected = vec![occupied];
            expected.extend(
                sketches[..3]
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| *index != lower)
                    .map(|(_, sketch)| TreeNode::Sketch(sketch.clone())),
            );
            expected.push(TreeNode::Group(Group {
                id: group_id,
                name: "Group 2".into(),
                visible: true,
                locked: false,
                children: vec![
                    TreeNode::Sketch(sketches[lower].clone()),
                    TreeNode::Sketch(sketches[3].clone()),
                ],
            }));
            assert_eq!(page.layers, expected);
            assert_eq!(page.sketches().len(), 5);
            project.validate().unwrap();
        }
    }

    #[test]
    fn invalid_group_commands_preserve_the_project() {
        let mut project = Project::sample("Test");
        let other_page = project.add_page();
        let other = project.pages[other_page].sketches()[0].sketch.id;
        let ids: Vec<_> = project.pages[0]
            .sketches()
            .iter()
            .map(|v| v.sketch.id)
            .collect();
        let refuse = |sketches: &[Id], exhausted| {
            let mut trial = project.clone();
            if exhausted {
                trial.ids.next = u64::MAX;
            }
            let before = trial.clone();
            assert!(
                trial.pages[0]
                    .group_sketches(sketches, &mut trial.ids)
                    .is_err()
            );
            assert_eq!(trial, before);
        };
        refuse(&[ids[0]], false);
        refuse(&[ids[0], ids[0]], false);
        refuse(&[ids[0], other], false);
        refuse(&[ids[0], Id(u64::MAX)], false);
        refuse(&ids[..2], true);
        let group = project.pages[0]
            .group_sketches(&ids[..2], &mut project.ids)
            .unwrap();
        let before = project.clone();
        assert!(
            project.pages[0]
                .group_sketches(&[group, ids[2]], &mut project.ids)
                .is_err()
        );
        assert_eq!(project, before);
    }

    #[test]
    fn nested_group_retains_complete_sketches_and_inherited_states() {
        use sketchanova_sketch::{ConstraintKind, Ref};

        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let outside = page.sketches()[0].sketch.id;
        let mut source = Sketch::new(&mut project.ids, "Source");
        let target = Sketch::new(&mut project.ids, "Target");
        let line = source
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
            )
            .unwrap();
        source
            .geometry
            .add_constraint(
                &mut project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(line)],
            )
            .unwrap();
        source.visible = false;
        let (a, b) = (source.id, target.id);
        page.layers
            .extend([TreeNode::Sketch(source), TreeNode::Sketch(target)]);
        page.project(&mut project.ids, b, a, Ref::Element(line))
            .unwrap();
        page.sketch_mut(b).unwrap().locked = true;
        let target = page.sketch(b).unwrap().clone();
        let source = page.sketch(a).unwrap().clone();
        let outer = page.group_sketches(&[a, b], &mut project.ids).unwrap();
        let TreeNode::Group(parent) = &mut page.layers[1] else {
            panic!("Missing parent")
        };
        parent.visible = false;
        parent.locked = true;
        let before = project.clone();
        let page = &mut project.pages[0];
        assert!(
            page.group_sketches(&[a, outside], &mut project.ids)
                .is_err()
        );
        assert_eq!(project, before);

        let page = &mut project.pages[0];
        let inner = page.group_sketches(&[b, a], &mut project.ids).unwrap();
        let TreeNode::Group(parent) = &page.layers[1] else {
            panic!("Missing parent")
        };
        assert_eq!(parent.id, outer);
        assert_eq!(
            parent.children,
            vec![TreeNode::Group(Group {
                id: inner,
                name: "Group 1".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Sketch(source), TreeNode::Sketch(target)],
            })]
        );
        for view in page
            .sketches()
            .into_iter()
            .filter(|v| v.sketch.id != outside)
        {
            assert!(!view.visible && view.locked);
        }
        project.validate().unwrap();
    }

    #[test]
    fn reveal_changes_only_the_unlocked_target_path() {
        let mut ids = Ids::default();
        let mut page = Page::new(&mut ids, "Test");
        let mut sketch = Sketch::new(&mut ids, "Target");
        sketch.visible = false;
        let target = sketch.id;
        let mut sibling = Sketch::new(&mut ids, "Sibling");
        sibling.visible = false;
        page.layers.push(TreeNode::Group(Group {
            id: ids.fresh(),
            name: "Outer".into(),
            visible: false,
            locked: true,
            children: vec![TreeNode::Group(Group {
                id: ids.fresh(),
                name: "Inner".into(),
                visible: false,
                locked: false,
                children: vec![TreeNode::Sketch(sketch), TreeNode::Sketch(sibling.clone())],
            })],
        }));
        let before = page.clone();
        assert_eq!(page.reveal_sketch(target), Err(SketchError::LockedSketch));
        assert_eq!(page.reveal_sketch(Id(0)), Err(SketchError::NotFound(Id(0))));
        assert_eq!(page, before);
        let TreeNode::Group(outer) = &mut page.layers[1] else {
            panic!()
        };
        outer.locked = false;
        page.reveal_sketch(target).unwrap();
        assert!(
            page.sketches()
                .into_iter()
                .find(|v| v.sketch.id == target)
                .unwrap()
                .visible
        );
        assert_eq!(page.sketch(sibling.id), Some(&sibling));
        assert_eq!(page.layers[0], before.layers[0]);
    }

    #[test]
    fn new_line_changes_only_the_target_sketch() {
        let mut project = Project::sample("Test");
        let before = project.clone();
        let target = project.pages[0].sketches()[1].sketch.id;
        let id = project.pages[0]
            .sketch_mut(target)
            .unwrap()
            .geometry
            .add_line(&mut project.ids, Point::default(), Point::new(10.0, 5.0))
            .unwrap();
        project.validate().unwrap();
        assert_eq!(project.ids.next, before.ids.next + 3);
        assert_eq!(
            project.pages[0].pick(Point::new(5.0, 2.5), 0.01, target),
            Some(ElementRef {
                sketch: target,
                element: id
            })
        );
        assert_eq!(project.pages[1..], before.pages[1..]);
        let original = before.pages[0].sketches();
        let updated = project.pages[0].sketches();
        for (old, new) in original.into_iter().zip(updated) {
            if old.sketch.id != target {
                assert_eq!(old.sketch, new.sketch);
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
        let inner = Sketch::new(&mut ids, "inner");
        let mut page = Page::new(&mut ids, "p");
        page.layers.push(TreeNode::Group(Group {
            id: ids.fresh(),
            name: "g".into(),
            visible: false,
            locked: true,
            children: vec![TreeNode::Sketch(inner.clone())],
        }));
        let views = page.sketches();
        assert_eq!(views.len(), 2);
        assert!(views[0].visible && !views[0].locked);
        assert!(!views[1].visible && views[1].locked);
        assert!(page.sketch_mut(inner.id).is_some());
    }

    /// All constraint refs and all element points exist in their sketch. Each projection has
    /// its parts, and its source exists with the shape kind of the copy, or it is lost. Each projected part has its projection.
    fn refs_are_valid(p: &Project) -> bool {
        use sketchanova_sketch::Ref;
        p.pages.iter().all(|page| {
            page.sketches().iter().all(|v| {
                let s = &v.sketch.geometry;
                let source_exists = |l: Id, r: Ref| {
                    page.sketch(l).is_some_and(|l| match r {
                        Ref::Point(id) => l.geometry.point(id).is_some(),
                        Ref::Element(id) => l.geometry.element(id).is_some(),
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
                            page.sketch(pr.source_sketch).and_then(|l| match pr.source {
                                Ref::Element(id) => {
                                    l.geometry.element(id).map(|e| Some(e.shape.kind()))
                                }
                                Ref::Point(id) => l.geometry.point(id).map(|_| None),
                            });
                        !s.projection_points(pr.id).is_empty()
                            && (pr.lost
                                || (source_exists(pr.source_sketch, pr.source)
                                    && source_kind == Some(copy.map(|e| e.shape.kind()))))
                    })
                    && s.points.iter().all(|q| has_projection(q.link))
                    && s.elements.iter().all(|e| has_projection(e.link))
            })
        })
    }

    #[test]
    fn delete_sketch_marks_projections_from_it_lost() {
        let mut p = Project::sample("t");
        let page = &mut p.pages[0];
        let outline = page.sketches()[0].sketch.id;
        page.delete_sketch(outline).unwrap();
        let views = page.sketches();
        let holes = &views
            .iter()
            .find(|v| v.sketch.name == "Holes")
            .unwrap()
            .sketch;
        assert!(holes.geometry.projections.iter().all(|pr| pr.lost));
        assert!(!holes.geometry.projections.is_empty());
        let mut one = Page::new(&mut p.ids, "one");
        let only = one.sketches()[0].sketch.id;
        assert!(one.delete_sketch(only).is_err());
        assert_eq!(
            one.delete_sketch(Id(u64::MAX)),
            Err(SketchError::NotFound(Id(u64::MAX)))
        );
    }

    /// SC-002 and SC-003: 1 000 random operations on the sketches of the plate page.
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
            let lids: Vec<Id> = page.sketches().iter().map(|v| v.sketch.id).collect();
            let (lid, other) = (lids[rnd(lids.len())], lids[rnd(lids.len())]);
            // One id in ten is a ghost, so that some operations are refused.
            let point = |s: &Geometry, r: &mut dyn FnMut(usize) -> usize| {
                if s.points.is_empty() || r(10) == 0 {
                    ghost
                } else {
                    s.points[r(s.points.len())].id
                }
            };
            let element = |s: &Geometry, r: &mut dyn FnMut(usize) -> usize| {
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
                        let src = &page.sketch(other).unwrap().geometry;
                        let source = if rnd(2) == 0 {
                            Ref::Point(point(src, &mut rnd))
                        } else {
                            Ref::Element(element(src, &mut rnd))
                        };
                        page.project(ids, lid, other, source).is_ok()
                    }
                    7 => {
                        let s = &page.sketch(lid).unwrap().geometry;
                        let id = match s.projections.len() {
                            0 => ghost,
                            n => s.projections[rnd(n)].id,
                        };
                        page.remove_projection(lid, id).is_ok()
                    }
                    8 => {
                        let n = format!("L{}", ids.next);
                        page.layers.push(TreeNode::Sketch(Sketch::new(ids, n)));
                        true
                    }
                    _ => page.delete_sketch(lid).is_ok(),
                }
            } else {
                let s = &mut page.sketch_mut(lid).unwrap().geometry;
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
                    _ => s
                        .delete_element(
                            &mut sketchanova_sketch::Ids::default(),
                            element(s, &mut rnd),
                        )
                        .is_ok(),
                }
            };
            if ok {
                // The UI refreshes at the end of each frame (T027).
                p.pages[0].refresh_projections();
                accepted += 1;
                made += usize::from(op == 6);
                lost += p.pages[0]
                    .sketches()
                    .iter()
                    .flat_map(|v| &v.sketch.geometry.projections)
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
        let l1 = page.sketches()[0].sketch.id;
        let l2 = Sketch::new(&mut project.ids, "Sketch 2");
        let l3 = Sketch::new(&mut project.ids, "Sketch 3");
        let g1_child_a = Sketch::new(&mut project.ids, "Child A");
        let g1_child_b = Sketch::new(&mut project.ids, "Child B");
        let (l2_id, l3_id) = (l2.id, l3.id);
        let (ca_id, cb_id) = (g1_child_a.id, g1_child_b.id);
        let g1_id = project.ids.fresh();
        page.layers.extend([
            TreeNode::Sketch(l2),
            TreeNode::Sketch(l3),
            TreeNode::Group(Group {
                id: g1_id,
                name: "Group 1".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Sketch(g1_child_a), TreeNode::Sketch(g1_child_b)],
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
                    TreeNode::Sketch(l) => l.id,
                    TreeNode::Group(g) => g.id,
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
        let TreeNode::Group(g1) = &page.layers[0] else {
            panic!("Missing group")
        };
        let child_ids: Vec<Id> = g1
            .children
            .iter()
            .map(|n| match n {
                TreeNode::Sketch(l) => l.id,
                TreeNode::Group(g) => g.id,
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
        let leaf = Sketch::new(&mut project.ids, "Leaf");
        let leaf_id = leaf.id;
        let inner_id = project.ids.fresh();
        let outer_a_id = project.ids.fresh();
        let outer_b_id = project.ids.fresh();
        let inner = Group {
            id: inner_id,
            name: "Inner".into(),
            visible: false,
            locked: true,
            children: vec![TreeNode::Sketch(leaf)],
        };
        page.layers.extend([
            TreeNode::Group(Group {
                id: outer_a_id,
                name: "Outer A".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Group(inner.clone())],
            }),
            TreeNode::Group(Group {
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
        assert_eq!(page.layers[3], TreeNode::Group(inner.clone()));
        let TreeNode::Group(outer_a) = &page.layers[1] else {
            panic!("Missing Outer A")
        };
        assert!(outer_a.children.is_empty());

        // Move Inner into its former sibling Outer B.
        assert!(page.can_move_node(inner_id, Some(outer_b_id), 0));
        assert_eq!(page.move_node(inner_id, Some(outer_b_id), 0), Ok(true));
        assert_eq!(page.layers.len(), 3);
        let TreeNode::Group(outer_b) = &page.layers[2] else {
            panic!("Missing Outer B")
        };
        assert_eq!(outer_b.children, vec![TreeNode::Group(inner)]);
        assert!(page.sketch(leaf_id).is_some());
        assert_eq!(project.ids.next, next_before);
        project.validate().unwrap();
    }

    #[test]
    fn move_node_moves_sketch_across_groups_and_preserves_sketch_and_projections() {
        use sketchanova_sketch::{ConstraintKind, Ref};

        let mut project = Project::new("Sketch Move");
        let page = &mut project.pages[0];
        let source_id = page.sketches()[0].sketch.id;
        let line_id = page
            .sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(20.0, 0.0),
            )
            .unwrap();
        page.sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_constraint(
                &mut project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(line_id)],
            )
            .unwrap();
        let mut target = Sketch::new(&mut project.ids, "Target");
        target.visible = false;
        let target_id = target.id;
        let group_id = project.ids.fresh();
        page.layers.extend([
            TreeNode::Sketch(target),
            TreeNode::Group(Group {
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
        page.sketch_mut(target_id).unwrap().locked = true;
        let target_snapshot = page.sketch(target_id).unwrap().clone();
        let next_before = project.ids.next;

        // Move target sketch into the group, then back to root index 0.
        assert_eq!(page.move_node(target_id, Some(group_id), 0), Ok(true));
        assert_eq!(page.sketch(target_id), Some(&target_snapshot));
        page.refresh_projections();
        assert!(
            page.sketch(target_id)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );

        assert_eq!(page.move_node(target_id, None, 0), Ok(true));
        assert_eq!(page.sketch(target_id), Some(&target_snapshot));
        page.refresh_projections();
        assert!(
            page.sketch(target_id)
                .unwrap()
                .geometry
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
        let root_sketch = page.sketches()[0].sketch.id;
        let inner_sketch = Sketch::new(&mut project.ids, "Inner Sketch");
        let inner_sketch_id = inner_sketch.id;
        let child_group = project.ids.fresh();
        let parent_group = project.ids.fresh();
        page.layers.push(TreeNode::Group(Group {
            id: parent_group,
            name: "Parent".into(),
            visible: true,
            locked: false,
            children: vec![TreeNode::Group(Group {
                id: child_group,
                name: "Child".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Sketch(inner_sketch)],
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
        assert!(!page.can_move_node(parent_group, Some(root_sketch), 0));
        assert_eq!(
            page.move_node(parent_group, Some(root_sketch), 0),
            Err(SketchError::BadValue("A sketch cannot hold child nodes."))
        );
        assert!(!page.can_move_node(root_sketch, Some(inner_sketch_id), 0));
        assert_eq!(
            page.move_node(root_sketch, Some(inner_sketch_id), 0),
            Err(SketchError::BadValue("A sketch cannot hold child nodes."))
        );

        // Unknown IDs and out-of-range indices.
        let ghost = Id(u64::MAX);
        assert!(!page.can_move_node(ghost, None, 0));
        assert_eq!(
            page.move_node(ghost, None, 0),
            Err(SketchError::NotFound(ghost))
        );
        assert!(!page.can_move_node(root_sketch, Some(ghost), 0));
        assert_eq!(
            page.move_node(root_sketch, Some(ghost), 0),
            Err(SketchError::NotFound(ghost))
        );
        assert!(!page.can_move_node(root_sketch, None, 3));
        assert_eq!(
            page.move_node(root_sketch, None, 3),
            Err(SketchError::BadValue(
                "The target tree position is out of range."
            ))
        );

        // No-op moves are valid but return Ok(false) with zero mutation.
        assert!(page.can_move_node(root_sketch, None, 0));
        assert_eq!(page.move_node(root_sketch, None, 0), Ok(false));
        assert!(page.can_move_node(root_sketch, None, 1));
        assert_eq!(page.move_node(root_sketch, None, 1), Ok(false));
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
        let source_id = page.sketches()[0].sketch.id;
        let line_id = page
            .sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(15.0, 0.0),
            )
            .unwrap();
        let target = Sketch::new(&mut project.ids, "Target");
        let target_id = target.id;
        let hidden_locked_group = project.ids.fresh();
        let inner_open_group = project.ids.fresh();
        page.layers.extend([
            TreeNode::Sketch(target),
            TreeNode::Group(Group {
                id: hidden_locked_group,
                name: "Hidden Locked".into(),
                visible: false,
                locked: true,
                children: vec![TreeNode::Group(Group {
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
            let v = p
                .sketches()
                .into_iter()
                .find(|v| v.sketch.id == id)
                .unwrap();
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
        assert!(page.sketch(target_id).unwrap().visible);
        assert!(!page.sketch(target_id).unwrap().locked);
        page.refresh_projections();
        assert!(
            page.sketch(target_id)
                .unwrap()
                .geometry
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
            page.sketch(target_id)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );
        project.validate().unwrap();
    }

    /// The element of the sample page with this name, and its first control key.
    fn named(page: &Page, name: &str) -> (ElementRef, ControlKey) {
        let v = page
            .sketches()
            .into_iter()
            .find(|v| v.sketch.geometry.elements.iter().any(|e| e.name == name))
            .unwrap();
        let e = v
            .sketch
            .geometry
            .elements
            .iter()
            .find(|e| e.name == name)
            .unwrap();
        let r = ElementRef {
            sketch: v.sketch.id,
            element: e.id,
        };
        (r, v.sketch.geometry.control_points(e.id)[0].key)
    }

    fn editable(page: &Page, r: ElementRef, key: ControlKey) -> bool {
        let views = page.sketches();
        let view = views.iter().find(|v| v.sketch.id == r.sketch);
        view.is_some_and(|v| v.control_editable(&v.sketch.geometry.index(), r.element, key))
    }

    #[test]
    fn dimension_commands_obey_the_page_states_and_update_projections() {
        use sketchanova_sketch::Ref;
        let mut project = Project::new("Test");
        let target = Sketch::new(&mut project.ids, "Target");
        let target_id = target.id;
        let page = &mut project.pages[0];
        let ids = &mut project.ids;
        let sketch = page.sketches()[0].sketch.id;
        page.layers.push(TreeNode::Sketch(target));
        let line = page
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .add_line(ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        page.project(ids, target_id, sketch, Ref::Element(line))
            .unwrap();
        let geometry = &page.sketch(sketch).unwrap().geometry;
        let refs = geometry.dimension_of(&[Ref::Element(line)]).unwrap().refs;
        let end = |page: &Page| page.sketch(target_id).unwrap().geometry.points[1].pos;

        let kind = ConstraintKind::Distance(6.);
        let id = page
            .add_dimension(ids, sketch, kind.clone(), refs.clone(), None)
            .unwrap();
        assert!(end(page).distance(Point::new(6., 0.)) < 1e-6);
        page.set_dimension(sketch, id, 9.).unwrap();
        assert!(end(page).distance(Point::new(9., 0.)) < 1e-6);
        page.move_dimension(sketch, id, [1., 2.]).unwrap();
        let geometry = &page.sketch(sketch).unwrap().geometry;
        assert_eq!(geometry.constraint(id).unwrap().place, Some([1., 2.]));

        for hidden in [false, true] {
            let mut copy = page.clone();
            let state = copy.sketch_mut(sketch).unwrap();
            state.visible = !hidden;
            state.locked = !hidden;
            let before = copy.clone();
            let why = if hidden {
                SketchError::BadValue("The sketch is hidden.")
            } else {
                SketchError::LockedSketch
            };
            let add = copy.add_dimension(ids, sketch, kind.clone(), refs.clone(), None);
            assert_eq!(add, Err(why.clone()));
            assert_eq!(copy.set_dimension(sketch, id, 3.), Err(why.clone()));
            assert_eq!(copy.move_dimension(sketch, id, [0., 0.]), Err(why));
            assert_eq!(copy, before);
        }
        project.validate().unwrap();
    }

    #[test]
    fn polygon_changes_and_row_deletion() {
        let mut project = Project::new("Polygon");
        let page = &mut project.pages[0];
        let ids = &mut project.ids;
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let profile = g
            .add_polygon(
                ids,
                Point::default(),
                Point::new(10., 0.),
                5,
                PolygonCircle::Outer,
            )
            .unwrap();
        let id = g.constraints[0].id;
        page.set_polygon_lock(sketch, id, true).unwrap();
        page.set_polygon_diameter(sketch, id, 30.).unwrap();
        page.set_polygon_circle(sketch, id, PolygonCircle::Inner)
            .unwrap();
        assert_eq!(page.set_polygon_sides(ids, sketch, id, 8).unwrap(), 0);
        let before = ids.next;
        let after = page
            .without(
                ids,
                &BTreeSet::new(),
                &[ElementRef {
                    sketch,
                    element: profile,
                }],
            )
            .unwrap();
        assert_eq!(ids.next, before);
        assert_eq!(after.sketch(sketch).unwrap().geometry, Geometry::default());
        page.sketch_mut(sketch).unwrap().locked = true;
        assert!(page.set_polygon_sides(ids, sketch, id, 9).is_err());
        assert_eq!(ids.next, before);
        project.validate().unwrap();
    }

    #[test]
    fn constraint_commands_obey_the_page_locks() {
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let ids = &mut project.ids;
        let sketch = page.sketches()[0].sketch.id;
        let line = page
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .add_line(ids, Point::default(), Point::new(4., 1.))
            .unwrap();
        let refs = [sketchanova_sketch::Ref::Element(line)];
        let command = ConstraintCommand::HorizontalVertical;
        let id = page.constrain(ids, sketch, command, &refs).unwrap()[0];
        for group in [false, true] {
            let mut copy = page.clone();
            if group {
                let children = std::mem::take(&mut copy.layers);
                copy.layers = vec![TreeNode::Group(Group {
                    id: Id(9000),
                    name: "Group".into(),
                    visible: true,
                    locked: true,
                    children,
                })];
            } else {
                copy.sketch_mut(sketch).unwrap().locked = true;
            }
            let before = copy.clone();
            assert_eq!(
                copy.constrain(ids, sketch, command, &refs),
                Err(SketchError::LockedSketch)
            );
            assert_eq!(
                copy.delete_constraint(&mut sketchanova_sketch::Ids::default(), sketch, id),
                Err(SketchError::LockedSketch)
            );
            assert_eq!(before, copy);
        }
        let points = page.sketch(sketch).unwrap().geometry.points.clone();
        page.delete_constraint(&mut sketchanova_sketch::Ids::default(), sketch, id)
            .unwrap();
        assert_eq!(page.sketch(sketch).unwrap().geometry.points, points);
        page.sketch_mut(sketch).unwrap().visible = false;
        assert!(page.constrain(ids, sketch, command, &refs).is_err());
    }

    #[test]
    fn page_drag_control_refuses_locked_sketch_and_group() {
        let project = Project::sample("Test");
        let (r, key) = named(&project.pages[0], "Left edge");
        let to = Point::new(1.0, 1.0);

        let mut page = project.pages[0].clone();
        assert!(editable(&page, r, key));
        page.sketch_mut(r.sketch).unwrap().locked = true;
        let before = page.clone();
        assert!(!editable(&page, r, key));
        assert_eq!(
            page.drag_control(r, key, to),
            Err(SketchError::LockedSketch)
        );
        assert_eq!(page, before);

        // A locked group locks its children, also when the sketch itself is unlocked.
        let mut page = project.pages[0].clone();
        let nodes = std::mem::take(&mut page.layers);
        page.layers = vec![TreeNode::Group(Group {
            id: Id(9000),
            name: "Locked".into(),
            visible: true,
            locked: true,
            children: nodes,
        })];
        let before = page.clone();
        assert!(!editable(&page, r, key));
        assert_eq!(
            page.drag_control(r, key, to),
            Err(SketchError::LockedSketch)
        );
        assert_eq!(page, before);

        let unknown = ElementRef {
            sketch: Id(9001),
            element: r.element,
        };
        assert!(!editable(&page, unknown, key));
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
        // The sample projects the left edge into a different sketch.
        let projected = |page: &Page| {
            page.sketches()
                .into_iter()
                .filter(|v| v.sketch.id != r.sketch)
                .flat_map(|v| {
                    v.sketch
                        .geometry
                        .elements
                        .iter()
                        .filter(|e| e.link.is_some())
                        .map(|e| v.sketch.geometry.control_points(e.id)[0].pos)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(projected(&page).len(), 1);
        assert_ne!(projected(&page)[0], to);
        page.drag_control(r, key, to).unwrap();
        assert_eq!(projected(&page), [to]);
    }

    /// Spec 019: a visible fill counts also if the lines of its elements are hidden. Spec 031: the
    /// circle in the composed profile keeps its own state.
    #[test]
    fn the_extent_has_the_visible_fills() {
        let mut p = Project::new("t");
        let Project { pages, ids, .. } = &mut p;
        let page = &mut pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let geometry = &mut page.sketch_mut(sketch).unwrap().geometry;
        let center = geometry.add_point(ids, Point::new(500.0, 500.0)).unwrap();
        let shape = Shape::Circle {
            center,
            radius: 50.0,
        };
        let circle = geometry.add_element(ids, "C", shape).unwrap();
        let center = geometry.add_point(ids, Point::new(500.0, 470.0)).unwrap();
        let shape = Shape::Circle {
            center,
            radius: 5.0,
        };
        let hole = geometry.add_element(ids, "H", shape).unwrap();
        for e in [circle, hole] {
            geometry.element_mut(e).unwrap().visible = false;
        }
        assert!(page.create_profile(ids, sketch, &[circle]).is_err());
        let profile = page.create_profile(ids, sketch, &[circle, hole]).unwrap();
        assert!(page.extent().max.x < 500.0);
        let geometry = &mut page.sketch_mut(sketch).unwrap().geometry;
        geometry.element_mut(profile).unwrap().fill = Some([1, 2, 3, 255]);
        assert_eq!(page.extent().max.x, 550.0);
        // A click in the fill selects the profile. A lock or a hole stops it.
        let inside = Point::new(510.0, 500.0);
        let r = ElementRef {
            sketch,
            element: profile,
        };
        assert_eq!(page.pick_fill(inside, sketch), Some(r));
        assert_eq!(page.pick_fill(Point::new(560.0, 500.0), sketch), None);
        // The hole has its own fill, and a click in it selects the hole.
        let in_hole = Point::new(500.0, 470.0);
        assert_eq!(page.pick_fill(in_hole, sketch), None);
        let geometry = &mut page.sketch_mut(sketch).unwrap().geometry;
        let e = geometry.element_mut(hole).unwrap();
        (e.visible, e.fill) = (true, Some([1, 2, 3, 255]));
        let picked = |page: &Page| page.pick_fill(in_hole, sketch).map(|r| r.element);
        assert_eq!(picked(page), Some(hole));
        let geometry = &mut page.sketch_mut(sketch).unwrap().geometry;
        geometry.element_mut(hole).unwrap().style.construction = true;
        assert_eq!(picked(page), None, "construction geometry shows no fill");
        let geometry = &mut page.sketch_mut(sketch).unwrap().geometry;
        geometry.element_mut(profile).unwrap().locked = true;
        assert_eq!(page.pick_fill(inside, sketch), None);
    }

    #[test]
    fn review_sort_dimensions_detects_newly_satisfied_constraint_after_drag() {
        use sketchanova_sketch::{ConstraintCommand as C, ConstraintKind as K, Ref, Shape};
        let mut project = Project::new("Drag");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let p = g.add_point(&mut project.ids, Point::new(0., 0.)).unwrap();
        let r = g.add_point(&mut project.ids, Point::new(10., 0.)).unwrap();
        let q = g.add_point(&mut project.ids, Point::new(20., 0.)).unwrap();
        g.add_element(&mut project.ids, "P", Shape::Point { p })
            .unwrap();
        let line = g
            .add_element(&mut project.ids, "L", Shape::Line { a: r, b: q })
            .unwrap();
        g.constrain(&mut project.ids, C::Pin, &[Ref::Point(p), Ref::Point(r)])
            .unwrap();
        let dist = g
            .add_dimension(
                &mut project.ids,
                K::Distance(10.),
                vec![Ref::Point(r), Ref::Point(q)],
                None,
            )
            .unwrap();
        // Add an initially NotSatisfied Coincident(p, q)
        let coinc = g
            .add_constraint(
                &mut project.ids,
                K::Coincident,
                vec![Ref::Point(p), Ref::Point(q)],
            )
            .unwrap();
        assert_eq!(
            g.constraint_state(g.constraint(coinc).unwrap()),
            sketchanova_sketch::ConstraintState::NotSatisfied
        );
        let before = project.clone();
        // Drag q around r (radius 10) to (0, 0), satisfying Coincident(p, q)!
        project.pages[0]
            .drag_control(
                ElementRef {
                    sketch,
                    element: line,
                },
                ControlKey::Point(q),
                Point::new(0., 0.),
            )
            .unwrap();
        let g = &project.pages[0].sketch(sketch).unwrap().geometry;
        assert_eq!(
            g.constraint_state(g.constraint(coinc).unwrap()),
            sketchanova_sketch::ConstraintState::Satisfied
        );
        let changes = project.sort_dimensions(&before);
        let derived = project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry
            .constraint(dist)
            .unwrap()
            .derived;
        assert_eq!(changes.len(), 1);
        assert!(derived);
    }

    #[test]
    fn r2_only_points_and_shapes_require_an_active_rule_comparison() {
        let mut project = Project::new("Test");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let id = g
            .add_circle(&mut project.ids, Point::default(), 5.)
            .unwrap();
        let old = g.clone();
        let e = g.element_mut(id).unwrap();
        e.name = "Ring".into();
        e.visible = false;
        e.locked = true;
        e.style.construction = true;
        assert!(!points_or_shapes_changed(g, &old));
        if let sketchanova_sketch::Shape::Circle { radius, .. } =
            &mut g.element_mut(id).unwrap().shape
        {
            *radius = 7.;
        }
        assert!(points_or_shapes_changed(g, &old));
        let mut moved = old.clone();
        moved.points[0].pos.x = 1.;
        assert!(points_or_shapes_changed(&moved, &old));
    }
}
