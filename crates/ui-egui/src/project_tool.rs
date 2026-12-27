//! The state of the Project tool (spec 004, User Story 8; spec 024). No egui here, so the rules
//! have unit tests.
use crate::layers::{Item, Pick, holds, range_start};
use sketchanova_doc::{Element, ElementRef, Ids, Page, SketchError, TreeNode};
use sketchanova_geom::Point;
use sketchanova_sketch::{Id, Ref, Shape};
use std::collections::{BTreeMap, BTreeSet};

/// A point or an element with its source sketch.
pub type Part = (Id, Ref);

const TARGET: &str = "This is the target of the projection.";
const LOOP: &str = "This sketch projects from the target.";
const DONE: &str = "Already projected into this sketch.";
const EMPTY: &str = "No geometry to project.";

/// The state of a row of the layer tree while the tool is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowState {
    /// No part of the row can be projected, with the reason (FR-018).
    Refused(&'static str),
    /// This number of its candidates is in the choice.
    Part { chosen: usize, of: usize },
}

impl RowState {
    pub fn is_all(self) -> bool {
        matches!(self, RowState::Part { chosen, of } if chosen == of)
    }

    fn of(chosen: usize, of: usize) -> Self {
        if of == 0 {
            RowState::Refused(EMPTY)
        } else {
            RowState::Part { chosen, of }
        }
    }
}

/// The start of a Shift range.
#[derive(Clone, Debug, PartialEq)]
struct Anchor {
    row: Item,
    /// The command key removed the row (spec 021, FR-003).
    gap: bool,
    /// The choice without the range.
    base: BTreeSet<Part>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectTool {
    pub target_page: Id,
    pub target_sketch: Id,
    /// The choice: the parts that the user selected for the projection.
    pub picked: BTreeSet<Part>,
    /// The row under the pointer. The canvas highlights its candidates (FR-022).
    pub in_tree: Option<Item>,
    /// The candidate under the pointer on the canvas. The tree opens to it (FR-021).
    pub reveal: Option<Hit>,
    /// A click selected `reveal`, so the tree stays as it is.
    pub kept: bool,
    anchor: Option<Anchor>,
}

/// The candidates of a page, for a fast answer for many rows.
struct Candidates<'a> {
    page: &'a Page,
    /// The elements of all sources that are not projected yet, without the profiles.
    free: BTreeMap<Id, Id>,
    /// The elements of each profile of a source.
    profiles: BTreeMap<Id, &'a [Id]>,
}

/// The sketches in a tree, also in groups.
fn sketches_in(nodes: &[TreeNode], out: &mut Vec<Id>) {
    for node in nodes {
        match node {
            TreeNode::Sketch(s) => out.push(s.id),
            TreeNode::Group(g) => sketches_in(&g.children, out),
        }
    }
}

fn group(nodes: &[TreeNode], id: Id) -> Option<&[TreeNode]> {
    nodes.iter().find_map(|node| match node {
        TreeNode::Group(g) if g.id == id => Some(&g.children[..]),
        TreeNode::Group(g) => group(&g.children, id),
        TreeNode::Sketch(_) => None,
    })
}

impl Candidates<'_> {
    /// The candidates that a row means (FR-006).
    fn of(&self, item: Item) -> Vec<Part> {
        let element = |id: &Id| Some((*self.free.get(id)?, Ref::Element(*id)));
        match item {
            Item::Element { r, .. } => match self.profiles.get(&r.element) {
                Some(members) => members.iter().filter_map(element).collect(),
                None => element(&r.element).into_iter().collect(),
            },
            Item::Node(id) => {
                let mut sketches = Vec::new();
                match group(&self.page.layers, id) {
                    Some(children) => sketches_in(children, &mut sketches),
                    None => sketches.push(id),
                }
                let elements = sketches
                    .iter()
                    .filter_map(|id| self.page.sketch(*id))
                    .flat_map(|s| s.geometry.shapes());
                elements.filter_map(|e| element(&e.id)).collect()
            }
        }
    }

    /// True if the row below `order[i]` is a child of it.
    fn is_open(&self, order: &[Item], i: usize) -> bool {
        match (order[i], order.get(i + 1)) {
            (Item::Element { r, .. }, Some(Item::Element { profile, .. })) => {
                *profile == Some(r.element)
            }
            (Item::Node(id), Some(Item::Element { r, .. })) => r.sketch == id,
            (Item::Node(id), Some(Item::Node(next))) => {
                group(&self.page.layers, id).is_some_and(|children| {
                    children.iter().any(|node| match node {
                        TreeNode::Sketch(s) => s.id == *next,
                        TreeNode::Group(g) => g.id == *next,
                    })
                })
            }
            _ => false,
        }
    }
}

impl ProjectTool {
    /// Starts the tool for the active sketch of `page`. Refuses a locked sketch (FR-069), and a
    /// page without a different sketch.
    pub fn start(page: &Page, target_sketch: Id) -> Result<Self, SketchError> {
        let sketches = page.sketches();
        let view = sketches
            .iter()
            .find(|v| v.sketch.id == target_sketch)
            .ok_or(SketchError::NotFound(target_sketch))?;
        if view.locked {
            return Err(SketchError::LockedSketch);
        }
        if sketches.len() < 2 {
            return Err(SketchError::BadValue(
                "The page has no other sketch to project from.",
            ));
        }
        Ok(Self {
            target_page: page.id,
            target_sketch,
            picked: BTreeSet::new(),
            in_tree: None,
            reveal: None,
            kept: false,
            anchor: None,
        })
    }

    /// Why the target cannot project from `sketch`, if it cannot.
    fn refused(&self, page: &Page, sketch: Id) -> Option<&'static str> {
        match page.can_project_from(self.target_sketch, sketch) {
            Ok(()) => None,
            Err(SketchError::SameSketch) => Some(TARGET),
            Err(_) => Some(LOOP),
        }
    }

    /// True if the target can project from `sketch`.
    pub fn is_source(&self, page: &Page, sketch: Id) -> bool {
        self.refused(page, sketch).is_none()
    }

    /// The parts that the target has already.
    fn done(&self, page: &Page) -> BTreeSet<Part> {
        let target = page.sketch(self.target_sketch);
        let projections = target.into_iter().flat_map(|t| &t.geometry.projections);
        projections.map(|p| (p.source_sketch, p.source)).collect()
    }

    fn candidates<'a>(&self, page: &'a Page) -> Candidates<'a> {
        let done = self.done(page);
        let (mut free, mut profiles) = (BTreeMap::new(), BTreeMap::new());
        for v in page.sketches() {
            let id = v.sketch.id;
            if self.refused(page, id).is_some() {
                continue;
            }
            for e in &v.sketch.geometry.elements {
                if e.is_composed() {
                    profiles.insert(e.id, e.members());
                } else if !done.contains(&(id, Ref::Element(e.id))) {
                    free.insert(e.id, id);
                }
            }
        }
        Candidates {
            page,
            free,
            profiles,
        }
    }

    /// Applies a click in the layer tree (FR-005 to FR-009). `order` has the visible rows from
    /// the top to the bottom. A click on a refused row changes nothing.
    pub fn click(&mut self, page: &Page, item: Item, how: Pick, order: &[Item]) {
        let candidates = self.candidates(page);
        let parts = candidates.of(item);
        if parts.is_empty() {
            return;
        }
        if how == Pick::Range
            && let Some(a) = self.anchor.take()
            && let Some(to) = order.iter().position(|&row| row == item)
        {
            let chosen = |row| {
                let parts = candidates.of(row);
                !parts.is_empty() && parts.iter().all(|p| a.base.contains(p))
            };
            if let Some(from) = range_start(a.row, a.gap, order, to, chosen) {
                self.picked.clone_from(&a.base);
                for i in from.min(to)..=from.max(to) {
                    // The children of an open parent have own rows. The user clicked the two
                    // ends, so they count in full. After a gap, the range starts beside the click.
                    if order[i] == a.row || i == to || !candidates.is_open(order, i) {
                        self.picked.extend(candidates.of(order[i]));
                    }
                }
                self.drop_inner_points(page);
                self.anchor = Some(a);
                return;
            }
        }
        let add = how == Pick::Toggle;
        let gap = add && parts.iter().all(|p| self.picked.contains(p));
        if gap {
            for part in &parts {
                self.picked.remove(part);
            }
        } else {
            if !add {
                self.picked.clear();
            }
            self.picked.extend(parts);
            self.drop_inner_points(page);
        }
        self.anchor = Some(Anchor {
            row: item,
            gap,
            // A plain click starts a new choice, so its range has no other parts.
            base: if add {
                self.picked.clone()
            } else {
                BTreeSet::new()
            },
        });
    }

    /// Adds or removes one part, for a click on the canvas (FR-012, FR-013).
    /// It is also the start of a later Shift range if there is no start, or if it makes a gap.
    pub fn toggle(&mut self, page: &Page, part: Part) {
        let (sketch, r) = part;
        let row = match r {
            Ref::Element(element) => page.sketch(sketch).map(|s| Item::Element {
                r: ElementRef { sketch, element },
                profile: s.geometry.profiles_of(element).next().map(|p| p.id),
            }),
            // A point has no row.
            Ref::Point(_) => None,
        };
        let gap = self.picked.remove(&part);
        if !gap {
            self.picked.insert(part);
            self.drop_inner_points(page);
        }
        match (&mut self.anchor, row) {
            _ if self.picked.is_empty() => self.anchor = None,
            (Some(a), _) if !gap => {
                a.base.insert(part);
            }
            (_, Some(row)) => {
                let base = if gap {
                    self.picked.clone()
                } else {
                    BTreeSet::new()
                };
                self.anchor = Some(Anchor { row, gap, base });
            }
            (Some(a), None) => {
                a.base.remove(&part);
            }
            (None, None) => {}
        }
    }

    pub fn clear(&mut self) {
        self.picked.clear();
        self.anchor = None;
    }

    /// The row of the last click in the tree, if its candidates are the full choice.
    pub fn only(&self, rows: &BTreeMap<Id, RowState>) -> Option<Item> {
        let a = self.anchor.as_ref().filter(|a| !a.gap)?;
        let (Item::Node(id)
        | Item::Element {
            r: ElementRef { element: id, .. },
            ..
        }) = a.row;
        let of = self.picked.len();
        (rows.get(&id) == Some(&RowState::Part { chosen: of, of })).then_some(a.row)
    }

    /// The points of the elements that are projected or in the choice. The projection of an
    /// element contains its points, so they are not candidates.
    fn inner_points(&self, page: &Page, done: &BTreeSet<Part>) -> BTreeSet<Id> {
        let mut out = BTreeSet::new();
        for v in page.sketches() {
            for e in v.sketch.geometry.shapes() {
                let part = (v.sketch.id, Ref::Element(e.id));
                if self.picked.contains(&part) || done.contains(&part) {
                    out.extend(e.shape.points());
                }
            }
        }
        out
    }

    fn drop_inner_points(&mut self, page: &Page) {
        let inner = self.inner_points(page, &BTreeSet::new());
        self.picked
            .retain(|(_, r)| !matches!(r, Ref::Point(p) if inner.contains(p)));
    }

    /// The state of each group, sketch, profile and element of the page.
    pub fn rows(&self, page: &Page) -> BTreeMap<Id, RowState> {
        let mut out = BTreeMap::new();
        self.tree_rows(page, &self.done(page), &page.layers, &mut out);
        out
    }

    /// Adds the rows of `nodes`. The result is the number of chosen and of all candidates.
    fn tree_rows(
        &self,
        page: &Page,
        done: &BTreeSet<Part>,
        nodes: &[TreeNode],
        out: &mut BTreeMap<Id, RowState>,
    ) -> (usize, usize) {
        let mut sum = (0, 0);
        for node in nodes {
            let count = match node {
                TreeNode::Group(g) => {
                    let count = self.tree_rows(page, done, &g.children, out);
                    out.insert(g.id, RowState::of(count.0, count.1));
                    count
                }
                TreeNode::Sketch(s) => {
                    let refused = self.refused(page, s.id);
                    let state = |e: &Element| match refused {
                        Some(why) => RowState::Refused(why),
                        None if done.contains(&(s.id, Ref::Element(e.id))) => {
                            RowState::Refused(DONE)
                        }
                        None => {
                            let chosen = self.picked.contains(&(s.id, Ref::Element(e.id)));
                            RowState::of(usize::from(chosen), 1)
                        }
                    };
                    let add = |count: (usize, usize), state| match state {
                        RowState::Part { chosen, of } => (count.0 + chosen, count.1 + of),
                        RowState::Refused(_) => count,
                    };
                    let mut count = (0, 0);
                    for e in s.geometry.shapes() {
                        let state = state(e);
                        count = add(count, state);
                        out.insert(e.id, state);
                    }
                    for p in s.geometry.elements.iter().filter(|e| e.is_composed()) {
                        let members = p.members().iter().filter_map(|m| out.get(m));
                        let (chosen, of) = members.fold((0, 0), |c, state| add(c, *state));
                        let state = refused.map_or(RowState::of(chosen, of), RowState::Refused);
                        out.insert(p.id, state);
                    }
                    let state = refused.map_or(RowState::of(count.0, count.1), RowState::Refused);
                    out.insert(s.id, state);
                    count
                }
            };
            sum = (sum.0 + count.0, sum.1 + count.1);
        }
        sum
    }

    /// The number of chosen parts of each source, in the sequence of the tree.
    pub fn counts<'a>(&self, page: &'a Page) -> Vec<(&'a str, usize)> {
        let mut counts: BTreeMap<Id, usize> = BTreeMap::new();
        for (sketch, _) in &self.picked {
            *counts.entry(*sketch).or_default() += 1;
        }
        let views = page.sketches().into_iter().rev();
        let count = |v: sketchanova_doc::SketchView<'a>| {
            let count = counts.get(&v.sketch.id)?;
            Some((v.sketch.name.as_str(), *count))
        };
        views.filter_map(count).collect()
    }

    /// The elements of all sources that the canvas shows, back to front, with their state: chosen,
    /// or projected already. A hidden element shows only while it is in the choice, or while the
    /// pointer is on its row.
    pub fn shown<'a>(&self, page: &'a Page) -> Vec<Shown<'a>> {
        let done = self.done(page);
        let pointed = self.in_tree.map(|row| self.candidates(page).of(row));
        let pointed: BTreeSet<Part> = pointed.into_iter().flatten().collect();
        let inner = self.inner_points(page, &done);
        let mut out = Vec::new();
        for v in page.sketches() {
            if self.refused(page, v.sketch.id).is_some() {
                continue;
            }
            for item in v.sketch.geometry.drawing() {
                let e = item.element;
                let part = (v.sketch.id, Ref::Element(e.id));
                let chosen = self.picked.contains(&part);
                let pointed = pointed.contains(&part);
                if !e.is_composed() && (chosen || pointed || (v.visible && item.visible)) {
                    out.push(Shown {
                        sketch: v.sketch,
                        element: e,
                        chosen,
                        pointed,
                        points: e
                            .shape
                            .points()
                            .into_iter()
                            .filter(|&p| {
                                let part = (v.sketch.id, Ref::Point(p));
                                !inner.contains(&p) && !done.contains(&part)
                            })
                            .collect(),
                        done: done.contains(&part),
                    });
                }
            }
        }
        out
    }

    /// The candidate under `p`: a point within `tol` wins over a curve, and on an equal distance
    /// the front element wins (FR-012, FR-013). `shown` comes from [`Self::shown`].
    pub fn candidate_at(shown: &[Shown], p: Point, tol: f64) -> Option<Hit> {
        /// Two curves with this part of the tolerance between them look the same.
        const SAME: f64 = 0.1;
        let mut points: Option<(f64, Hit)> = None;
        let mut curves: Option<(f64, Hit)> = None;
        let nearer = |best: &mut Option<(f64, Hit)>, d: f64, part: Hit| {
            if d <= tol && best.is_none_or(|(b, _)| d < b - tol * SAME) {
                *best = Some((d, part));
            }
        };
        for s in shown.iter().rev() {
            let geometry = &s.sketch.geometry;
            let element = (s.sketch.id, Ref::Element(s.element.id));
            let hit = |part| Hit {
                part,
                element: s.element.id,
            };
            // The tree shows a point element as a row, so the canvas selects the element.
            if let Shape::Point { .. } = s.element.shape {
                let own = s.element.shape.points();
                for at in own.into_iter().filter_map(|id| geometry.point(id)) {
                    if !s.done {
                        nearer(&mut points, at.pos.distance(p), hit(element));
                    }
                }
                continue;
            }
            for &id in &s.points {
                if let Some(at) = geometry.point(id) {
                    let part = hit((s.sketch.id, Ref::Point(id)));
                    nearer(&mut points, at.pos.distance(p), part);
                }
            }
            if !s.done
                && let Some(entity) = geometry.resolve(s.element)
            {
                nearer(&mut curves, entity.distance(p), hit(element));
            }
        }
        points.or(curves).map(|(_, part)| part)
    }

    /// Makes one projection for each part of the choice, all or none (FR-003). A point of a
    /// chosen element is a part of that projection, so it is skipped.
    pub fn finish(&self, page: &mut Page, ids: &mut Ids) -> Result<Vec<Id>, SketchError> {
        let done = self.done(page);
        let mut inner = BTreeSet::new();
        for (sketch, r) in &self.picked {
            if let (Ref::Element(id), Some(s)) = (r, page.sketch(*sketch))
                && let Some(e) = s.geometry.element(*id)
            {
                inner.extend(e.shape.points());
            }
        }
        let (mut new_page, mut new_ids) = (page.clone(), ids.clone());
        let mut made = Vec::new();
        for part in &self.picked {
            let (sketch, source) = *part;
            if done.contains(part) || matches!(source, Ref::Point(p) if inner.contains(&p)) {
                continue;
            }
            made.push(new_page.project(&mut new_ids, self.target_sketch, sketch, source)?);
        }
        *page = new_page;
        *ids = new_ids;
        Ok(made)
    }
}

/// The candidate at a position on the canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub part: Part,
    /// The element of the part, or the element that has the point.
    pub element: Id,
}

/// The parents of the row of a candidate (FR-021).
#[derive(Default)]
pub struct Parents {
    pub groups: Vec<Id>,
    /// The sketch and the profiles.
    pub sketches: Vec<Id>,
}

impl Parents {
    /// Opens the rows of the parents. They stay open.
    pub fn open(self, closed_groups: &mut BTreeSet<Id>, expanded: &mut BTreeSet<Id>) {
        closed_groups.retain(|id| !self.groups.contains(id));
        expanded.extend(self.sketches);
    }
}

pub fn parents(page: &Page, sketch: Id, element: Id) -> Parents {
    let mut out = Parents::default();
    let mut nodes = &page.layers[..];
    while let Some(g) = nodes.iter().find_map(|node| match node {
        TreeNode::Group(g) if holds(&g.children, sketch) => Some(g),
        _ => None,
    }) {
        out.groups.push(g.id);
        nodes = &g.children;
    }
    out.sketches.push(sketch);
    if let Some(s) = page.sketch(sketch) {
        out.sketches
            .extend(s.geometry.profiles_of(element).map(|p| p.id));
    }
    out
}

/// An element of a source on the canvas.
pub struct Shown<'a> {
    pub sketch: &'a sketchanova_doc::Sketch,
    pub element: &'a Element,
    pub chosen: bool,
    /// The pointer is on its row in the tree.
    pub pointed: bool,
    /// Its points that are candidates or in the choice.
    pub points: Vec<Id>,
    /// The target has a projection of it, so it is not a candidate.
    pub done: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Project;

    fn sketch(page: &Page, name: &str) -> Id {
        let views = page.sketches();
        views
            .iter()
            .find(|v| v.sketch.name == name)
            .unwrap()
            .sketch
            .id
    }

    fn part(page: &Page, sketch: Id, name: &str) -> Part {
        let geometry = &page.sketch(sketch).unwrap().geometry;
        let e = geometry.elements.iter().find(|e| e.name == name).unwrap();
        (sketch, Ref::Element(e.id))
    }

    fn row((sketch, r): Part) -> Item {
        let Ref::Element(element) = r else {
            unreachable!()
        };
        Item::Element {
            r: ElementRef { sketch, element },
            profile: None,
        }
    }

    /// The plate page and the tool on Holes. Outline and Construction are sources.
    fn setup() -> (Project, ProjectTool, [Id; 3]) {
        let p = Project::sample("t");
        let ids = ["Outline", "Holes", "Construction"].map(|name| sketch(&p.pages[0], name));
        let tool = ProjectTool::start(&p.pages[0], ids[1]).unwrap();
        (p, tool, ids)
    }

    #[test]
    fn start_refuses_a_locked_target_and_a_page_with_one_sketch() {
        let (p, _, [_, _, construction]) = setup();
        let start = ProjectTool::start(&p.pages[0], construction);
        assert_eq!(start, Err(SketchError::LockedSketch));
        let one = Project::new("One");
        let page = &one.pages[0];
        let error = ProjectTool::start(page, page.sketches()[0].sketch.id).unwrap_err();
        assert!(error.to_string().contains("no other sketch"));
    }

    #[test]
    fn rows_give_the_reason_and_the_number_of_chosen_parts() {
        let (p, mut tool, [outline, holes, construction]) = setup();
        let page = &p.pages[0];
        let (left, top) = (
            part(page, outline, "Left edge"),
            part(page, outline, "Top edge"),
        );
        let id = |part: Part| match part.1 {
            Ref::Element(id) | Ref::Point(id) => id,
        };
        let rows = tool.rows(page);
        assert_eq!(rows[&holes], RowState::Refused(TARGET));
        assert_eq!(rows[&id(left)], RowState::Refused(DONE));
        // 5 elements without the projected Left edge.
        assert_eq!(rows[&outline], RowState::Part { chosen: 0, of: 4 });
        tool.click(page, row(top), Pick::Only, &[]);
        let rows = tool.rows(page);
        assert!(rows[&id(top)].is_all() && !rows[&outline].is_all());
        assert_eq!(rows[&outline], RowState::Part { chosen: 1, of: 4 });
        assert_eq!(tool.counts(page), [("Outline", 1)]);
        // Holes projects from Outline, so Outline cannot project from Holes.
        let mut tool = ProjectTool::start(page, outline).unwrap();
        assert_eq!(tool.rows(page)[&holes], RowState::Refused(LOOP));
        tool.click(page, Item::Node(holes), Pick::Only, &[]);
        assert!(tool.picked.is_empty());
        tool.click(page, Item::Node(construction), Pick::Only, &[]);
        assert_eq!(tool.picked.len(), 2);
    }

    #[test]
    fn clicks_replace_add_and_remove() {
        let (mut p, mut tool, [outline, holes, construction]) = setup();
        let Project { pages, ids, .. } = &mut p;
        let page = &mut pages[0];
        let group = page.group_sketches(&[outline, holes], ids).unwrap();
        let (left, top) = (
            part(page, outline, "Left edge"),
            part(page, outline, "Top edge"),
        );
        // A group means all candidates of its sources, also with the target in it.
        tool.click(page, Item::Node(group), Pick::Only, &[]);
        assert_eq!(tool.picked.len(), 4);
        assert!(!tool.picked.contains(&left));
        tool.click(page, row(top), Pick::Toggle, &[]);
        assert_eq!(tool.picked.len(), 3);
        // Not all candidates are in the choice, so the click adds the others.
        tool.click(page, Item::Node(outline), Pick::Toggle, &[]);
        assert_eq!(tool.picked.len(), 4);
        tool.click(page, Item::Node(construction), Pick::Toggle, &[]);
        assert_eq!(tool.picked.len(), 6);
        tool.click(page, Item::Node(outline), Pick::Toggle, &[]);
        assert_eq!(tool.picked.len(), 2);
        // A refused row changes nothing.
        let before = tool.picked.clone();
        for how in [Pick::Only, Pick::Toggle, Pick::Range] {
            tool.click(page, row(left), how, &[row(left)]);
            tool.click(page, Item::Node(holes), how, &[Item::Node(holes)]);
        }
        assert_eq!(tool.picked, before);
        tool.click(page, row(top), Pick::Only, &[]);
        assert_eq!(tool.picked, BTreeSet::from([top]));
    }

    #[test]
    fn a_profile_means_its_elements() {
        let (mut p, _, [outline, _, construction]) = setup();
        let Project { pages, ids, .. } = &mut p;
        let page = &mut pages[0];
        let (_, Ref::Element(edge)) = part(page, outline, "Top edge") else {
            unreachable!()
        };
        let element = page.create_profile(ids, outline, &[edge]).unwrap();
        page.sketch_mut(construction).unwrap().locked = false;
        let mut tool = ProjectTool::start(page, construction).unwrap();
        let profile = row((outline, Ref::Element(element)));
        tool.click(page, profile, Pick::Only, &[]);
        assert_eq!(tool.picked.len(), 5);
        assert!(!tool.picked.contains(&(outline, Ref::Element(element))));
        assert!(tool.rows(page)[&element].is_all());
    }

    #[test]
    fn a_range_goes_across_sketches_and_keeps_the_gaps() {
        let (p, mut tool, [outline, holes, construction]) = setup();
        let page = &p.pages[0];
        let line = |name| part(page, construction, name);
        let (x, y) = (line("Center line X"), line("Center line Y"));
        let edges = ["Top edge", "Corner fillet", "Right edge", "Bottom edge"]
            .map(|name| part(page, outline, name));
        // Construction is open, Holes is closed, and Outline is open.
        let mut order = vec![Item::Node(construction), row(y), row(x)];
        order.extend([Item::Node(holes), Item::Node(outline)]);
        order.extend(edges.map(row));
        tool.click(page, row(x), Pick::Only, &order);
        tool.click(page, row(edges[1]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([x, edges[0], edges[1]]));
        // A new range from the same start replaces the old one.
        tool.click(page, row(edges[0]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([x, edges[0]]));
        tool.click(page, row(y), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([x, y]));
        // A part from the canvas stays, and the range can become smaller.
        tool.toggle(page, edges[3]);
        tool.click(page, row(x), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([x, edges[3]]));
        // The command key makes a gap. The next range does not fill it.
        tool.click(page, Item::Node(outline), Pick::Only, &order);
        tool.click(page, row(edges[1]), Pick::Toggle, &order);
        tool.click(page, row(edges[3]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([edges[0], edges[2], edges[3]]));
        // A closed parent in the range, and a parent at its end, count in full.
        let closed = [
            Item::Node(construction),
            Item::Node(holes),
            Item::Node(outline),
        ];
        tool.click(page, Item::Node(construction), Pick::Only, &closed);
        tool.click(page, Item::Node(outline), Pick::Range, &closed);
        assert_eq!(tool.picked.len(), 6);
    }

    /// Findings F-02, F-04 and F-05 of the review.
    #[test]
    fn a_range_starts_correctly_after_a_gap_clear_and_the_canvas() {
        let (p, mut tool, [outline, _, construction]) = setup();
        let page = &p.pages[0];
        let line = |name| part(page, construction, name);
        let (x, y) = (line("Center line X"), line("Center line Y"));
        let edges = ["Top edge", "Corner fillet", "Right edge", "Bottom edge"]
            .map(|name| part(page, outline, name));
        let mut order = vec![
            Item::Node(construction),
            row(y),
            row(x),
            Item::Node(outline),
        ];
        order.extend(edges.map(row));
        // The gap is above the open Outline. The range has only the visible rows.
        tool.click(page, row(y), Pick::Only, &order);
        tool.click(page, row(x), Pick::Range, &order);
        tool.click(page, row(x), Pick::Toggle, &order);
        tool.click(page, row(edges[0]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([y, edges[0]]));
        // Clear also removes the start of the range.
        tool.clear();
        tool.click(page, row(edges[3]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([edges[3]]));
        // The first element from the canvas is the start of a range.
        tool.clear();
        tool.toggle(page, edges[0]);
        tool.click(page, row(edges[2]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([edges[0], edges[1], edges[2]]));
        // An element that the canvas removed stays a gap.
        tool.toggle(page, edges[1]);
        tool.click(page, row(edges[3]), Pick::Range, &order);
        assert_eq!(tool.picked, BTreeSet::from([edges[0], edges[2], edges[3]]));
    }

    /// Findings F-01, F-07 and P-01 of the review.
    #[test]
    fn a_point_of_a_chosen_or_projected_element_is_not_a_candidate() {
        let (p, mut tool, [outline, holes, _]) = setup();
        let at = |tool: &ProjectTool, page: &Page| {
            // The right end of the Bottom edge.
            let geometry = &page.sketch(outline).unwrap().geometry;
            let Ref::Element(id) = part(page, outline, "Bottom edge").1 else {
                unreachable!()
            };
            let ends = geometry.element(id).unwrap().shape.points();
            let pos = ends.iter().map(|&p| geometry.point(p).unwrap().pos);
            let right = pos.max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
            ProjectTool::candidate_at(&tool.shown(page), right, 0.5).map(|h| h.part)
        };
        let page = &p.pages[0];
        let point = at(&tool, page).unwrap();
        assert!(matches!(point.1, Ref::Point(_)));
        // The element replaces its point, so the check mark removes everything.
        tool.toggle(page, point);
        tool.click(page, Item::Node(outline), Pick::Toggle, &[]);
        assert_eq!(tool.counts(page), [("Outline", 4)]);
        assert!(!matches!(at(&tool, page), Some((_, Ref::Point(_)))));
        tool.click(page, Item::Node(outline), Pick::Toggle, &[]);
        assert!(tool.picked.is_empty());

        // A projected point, and the points of a projected element.
        let bottom = part(page, outline, "Bottom edge");
        for source in [point, bottom] {
            let mut p = p.clone();
            let mut tool = tool.clone();
            tool.toggle(&p.pages[0], source);
            tool.finish(&mut p.pages[0], &mut p.ids).unwrap();
            let tool = ProjectTool::start(&p.pages[0], holes).unwrap();
            assert_ne!(at(&tool, &p.pages[0]), Some(point));
        }
        p.validate().unwrap();
    }

    #[test]
    fn the_canvas_finds_the_candidates_of_all_visible_sources() {
        let (mut p, mut tool, [outline, _, construction]) = setup();
        let at = |tool: &ProjectTool, page: &Page, x, y| {
            ProjectTool::candidate_at(&tool.shown(page), Point::new(x, y), 2.0).map(|h| h.part)
        };
        let page = &p.pages[0];
        let bottom = part(page, outline, "Bottom edge");
        let axis = part(page, construction, "Center line Y");
        // The bottom-left corner (48.5, 45) is also a point of the projected Left edge.
        assert_eq!(at(&tool, page, 49.0, 45.5), Some(bottom));
        assert_eq!(at(&tool, page, 100.0, 45.5), Some(bottom));
        assert_eq!(at(&tool, page, 148.5, 80.0), Some(axis));
        assert_eq!(at(&tool, page, 100.0, 80.0), None);
        // The projected Left edge is not a candidate.
        assert_eq!(at(&tool, page, 48.5, 80.0), None);
        // Where two curves cross, the front one wins.
        assert_eq!(at(&tool, page, 148.5, 45.0), Some(axis));
        // A hidden sketch shows only its chosen elements.
        p.pages[0].sketch_mut(construction).unwrap().visible = false;
        let page = &p.pages[0];
        assert_eq!(at(&tool, page, 148.5, 80.0), None);
        tool.click(page, row(axis), Pick::Only, &[]);
        assert_eq!(at(&tool, page, 148.5, 80.0), Some(axis));
    }

    #[test]
    fn finish_makes_all_or_nothing_and_skips_inner_points() {
        let (mut p, mut tool, [outline, holes, construction]) = setup();
        let page = &p.pages[0];
        let fillet = part(page, outline, "Corner fillet");
        let axis = part(page, construction, "Center line X");
        let Ref::Element(id) = fillet.1 else {
            unreachable!()
        };
        let geometry = &page.sketch(outline).unwrap().geometry;
        let inner = geometry.element(id).unwrap().shape.points()[1];
        for part in [fillet, axis, (outline, Ref::Point(inner))] {
            tool.toggle(page, part);
        }
        let before = page.sketch(holes).unwrap().geometry.projections.len();
        let made = tool.finish(&mut p.pages[0], &mut p.ids).unwrap();
        assert_eq!(made.len(), 2);
        let projections = &p.pages[0].sketch(holes).unwrap().geometry.projections;
        assert_eq!(projections.len(), before + 2);
        let sources: BTreeSet<Id> = projections.iter().map(|p| p.source_sketch).collect();
        assert_eq!(sources, BTreeSet::from([outline, construction]));
        p.validate().unwrap();
        // A part that does not exist makes the full finish fail with no change.
        let snapshot = p.clone();
        let top = part(&p.pages[0], outline, "Top edge");
        tool.picked = BTreeSet::from([top, (outline, Ref::Element(Id(u64::MAX)))]);
        assert!(tool.finish(&mut p.pages[0], &mut p.ids).is_err());
        assert_eq!(p, snapshot);
    }
}
