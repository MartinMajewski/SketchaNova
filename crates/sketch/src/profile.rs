//! Profiles: elements that together describe an area (spec 019, FR-012 to FR-026). A profile
//! holds only element ids. The loops and the closed state follow from the common end points.
use crate::{Element, Entity, Geometry, Id, Ids, Index, SAME_MM, Shape, SketchError, Style};
use sketchanova_geom::Point;
use std::collections::{BTreeMap, BTreeSet};

const BRANCH: SketchError = SketchError::BadValue(
    "More than two edges meet at one point. Select all edges of one outline.",
);
const NO_ELEMENT: SketchError = SketchError::BadValue("Select one or more elements.");
const WRONG_TYPE: SketchError =
    SketchError::BadValue("A profile can have only lines, arcs, circles and polygons.");
pub(crate) const ONE_SHAPE: SketchError = SketchError::BadValue(
    "This shape is closed already. Select two or more elements for a composed profile.",
);
const NOT_A_PROFILE: SketchError = SketchError::BadValue("Select one profile.");

/// An element in a loop or in an open chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub element: Id,
    /// The chain goes from the end of the element to its start.
    pub reversed: bool,
}

/// The chains of a profile. The loop with the largest bounds is first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loops {
    pub closed: Vec<Vec<Edge>>,
    pub open: Vec<Vec<Edge>>,
}

impl Loops {
    pub fn is_closed(&self) -> bool {
        self.open.is_empty() && !self.closed.is_empty()
    }

    /// The elements in the sequence of the outline: loops first, then the open chains.
    pub fn sequence(&self) -> impl Iterator<Item = Id> {
        let edges = self.closed.iter().chain(&self.open).flatten();
        edges.map(|e| e.element)
    }
}

/// The question needs the names. The target gap needs the old profile of each new row.
#[derive(Default)]
pub struct ProfileChanges {
    pub dissolved: Vec<String>,
    pub places: BTreeMap<Id, Id>,
}

/// A closed shape that replaces its composed profiles. See [`Geometry::releases`].
struct Release {
    profiles: Vec<Id>,
    shape: Element,
    place: Option<Id>,
}

/// One item of the drawing sequence, back to front (research R5).
#[derive(Clone, Copy, Debug)]
pub struct Drawn<'a> {
    /// A profile gives only its fill. Its elements follow as own items.
    pub element: &'a Element,
    /// The states with the profiles of the element. The sketch is not included.
    pub visible: bool,
    pub locked: bool,
}

impl Element {
    /// True for a composed profile (spec 031).
    pub const fn is_composed(&self) -> bool {
        matches!(self.shape, Shape::Profile { .. })
    }

    /// True if the element can have a fill value (spec 031, FR-003 to FR-005).
    pub const fn can_fill(&self) -> bool {
        self.link.is_none() && (self.is_composed() || self.shape.is_closed())
    }

    /// True for a natural profile: its shape is closed. Construction geometry and a projection are
    /// no profile (spec 031, FR-005).
    pub const fn is_natural(&self) -> bool {
        self.shape.is_closed() && !self.style.construction && self.link.is_none()
    }

    /// The elements of a profile. Empty for all other elements.
    pub fn members(&self) -> &[Id] {
        match &self.shape {
            Shape::Profile { elements } => elements,
            _ => &[],
        }
    }
}

/// True if the even-odd interior of a closed outline is not empty. It looks at two scan lines
/// between each two adjacent heights (research R2). It uses the exact lines and arcs, because the
/// points of a display outline can lie on a chord of a flat arc.
fn has_area(outline: &[Entity]) -> bool {
    let mut heights = Vec::new();
    for entity in outline {
        match *entity {
            Entity::Line { a, b } => heights.extend([a.y, b.y]),
            Entity::Arc { center, radius, .. } => {
                heights.extend([center.y - radius, center.y + radius]);
                heights.extend(entity.polyline(1).iter().map(|p| p.y));
            }
            // A circle and a polygon always have an area.
            _ => return true,
        }
    }
    heights.sort_by(f64::total_cmp);
    // A lower band comes from the rounding of equal heights.
    heights.windows(2).filter(|w| w[1] - w[0] > 1e-9).any(|w| {
        [0.37, 0.61].iter().any(|f| {
            let y = w[0] + (w[1] - w[0]) * f;
            let mut x: Vec<f64> = outline.iter().flat_map(|e| exact_crossings(e, y)).collect();
            x.sort_by(f64::total_cmp);
            let (pairs, rest) = x.as_chunks::<2>();
            rest.is_empty() && pairs.iter().any(|[a, b]| b - a > 1e-9)
        })
    })
}

/// The x positions where a line or an arc crosses the height `y`.
fn exact_crossings(entity: &Entity, y: f64) -> Vec<f64> {
    match *entity {
        Entity::Line { a, b } if (a.y > y) != (b.y > y) => {
            vec![a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x)]
        }
        Entity::Arc {
            center,
            radius,
            start_deg,
            sweep_deg,
        } if (y - center.y).abs() < radius => {
            let right = ((y - center.y) / radius).asin().to_degrees();
            [right, 180.0 - right]
                .into_iter()
                .filter(|t| (t - start_deg).rem_euclid(360.0) < sweep_deg)
                .map(|t| center.x + radius * t.to_radians().cos())
                .collect()
        }
        _ => Vec::new(),
    }
}

/// The sorted x positions where the outlines cross the height `y`.
fn crossings(rings: &[Vec<Point>], y: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for ring in rings {
        for (i, a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            if (a.y > y) != (b.y > y) {
                out.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
            }
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

/// True if `p` is inside the even-odd area of `rings`.
pub fn contains(rings: &[Vec<Point>], p: Point) -> bool {
    let left = crossings(rings, p.y).iter().filter(|&&x| x < p.x).count();
    left % 2 == 1
}

/// See [`Geometry::check_members`]. `find` gives the element with an id.
pub(crate) fn check_members<'a>(
    find: impl Fn(Id) -> Option<&'a Element>,
    members: &[Id],
) -> Result<(), SketchError> {
    if members.is_empty() {
        return Err(SketchError::BadValue(
            "A profile needs one or more elements.",
        ));
    }
    if let &[one] = members
        && find(one).is_some_and(|e| e.shape.is_closed())
    {
        return Err(ONE_SHAPE);
    }
    let mut seen = BTreeSet::new();
    let mut uses: BTreeMap<Id, usize> = BTreeMap::new();
    for &id in members {
        let e = find(id).ok_or(SketchError::NotFound(id))?;
        if !seen.insert(id) {
            return Err(SketchError::BadValue(
                "An element can be in a profile only one time.",
            ));
        }
        if e.link.is_some() {
            return Err(SketchError::ReadOnly(id));
        }
        if matches!(e.shape, Shape::Point { .. } | Shape::Profile { .. }) {
            return Err(WRONG_TYPE);
        }
        for p in e.shape.ends().into_iter().flatten() {
            let count = uses.entry(p).or_default();
            *count += 1;
            if *count > 2 {
                return Err(BRANCH);
            }
        }
    }
    Ok(())
}

impl crate::Index<'_> {
    /// Checks the complete profile, which can also contain other loops.
    pub fn can_close_profile(&self, profile: Id, missing: &[Id]) -> bool {
        let Some(p) = self.element(profile).filter(|e| e.is_composed()) else {
            return false;
        };
        if missing.is_empty() || self.loops(p.members()).is_closed() {
            return false;
        }
        let mut all = p.members().to_vec();
        all.extend(missing);
        self.check_members(&all).is_ok() && self.loops(&all).is_closed()
    }
}

impl Geometry {
    /// The elements that have geometry of their own: all but the profiles.
    pub fn shapes(&self) -> impl Iterator<Item = &Element> {
        self.elements.iter().filter(|e| !e.is_composed())
    }

    /// The profiles that have `element`, back to front.
    pub fn profiles_of(&self, element: Id) -> impl Iterator<Item = &Element> {
        self.elements
            .iter()
            .filter(move |e| e.members().contains(&element))
    }

    /// The ids of all elements that are in a profile.
    fn all_members(&self) -> BTreeSet<Id> {
        self.elements
            .iter()
            .flat_map(|e| e.members().iter().copied())
            .collect()
    }

    /// The direct rows of the sketch, back to front: profiles, and own elements in no profile.
    pub fn rows(&self) -> Vec<Id> {
        let members = self.all_members();
        self.elements
            .iter()
            .filter(|e| e.link.is_none() && !members.contains(&e.id))
            .map(|e| e.id)
            .collect()
    }

    /// True if the element or one of its profiles is locked.
    pub fn is_locked(&self, e: &Element) -> bool {
        e.locked || self.profiles_of(e.id).any(|p| p.locked)
    }

    /// The drawing sequence, back to front. A profile gives its fill and then its elements. A
    /// shared element comes one time, with its front visible profile (FR-031, FR-032).
    pub fn drawing(&self) -> Vec<Drawn<'_>> {
        // For each member: the index of its profile in the list, and the states.
        let mut home: BTreeMap<Id, (usize, bool, bool)> = BTreeMap::new();
        for (i, p) in self.elements.iter().enumerate() {
            for &m in p.members() {
                let (at, visible, locked) = home.entry(m).or_insert((i, p.visible, p.locked));
                if p.visible || !*visible {
                    *at = i;
                }
                *visible |= p.visible;
                *locked |= p.locked;
            }
        }
        let mut inside: BTreeMap<usize, Vec<Drawn<'_>>> = BTreeMap::new();
        let mut out = Vec::with_capacity(self.elements.len());
        for element in &self.elements {
            if let Some(&(at, visible, locked)) = home.get(&element.id) {
                inside.entry(at).or_default().push(Drawn {
                    element,
                    visible: visible && element.visible,
                    locked: locked || element.locked,
                });
            }
        }
        for (i, element) in self.elements.iter().enumerate() {
            if home.contains_key(&element.id) {
                continue;
            }
            out.push(Drawn {
                element,
                visible: element.visible,
                locked: element.locked,
            });
            out.extend(inside.remove(&i).into_iter().flatten());
        }
        out
    }

    /// The rules for the elements of a profile (data-model.md, `Shape.Profile`).
    pub fn check_members(&self, members: &[Id]) -> Result<(), SketchError> {
        check_members(|id| self.element(id), members)
    }

    /// These elements, found in one pass. A search for each one is slow in a large profile.
    fn found(&self, members: &[Id]) -> BTreeMap<Id, &Element> {
        let ids: BTreeSet<Id> = members.iter().copied().collect();
        let all = self.elements.iter().filter(|e| ids.contains(&e.id));
        all.map(|e| (e.id, e)).collect()
    }

    /// The chains of these elements. The result has no meaning if `check_members` refuses them.
    pub fn loops(&self, members: &[Id]) -> Loops {
        let found = self.found(members);
        self.loops_in(|id| found.get(&id).copied(), members)
    }

    /// `find` gives the element with an id.
    pub(crate) fn loops_in<'a>(
        &self,
        find: impl Fn(Id) -> Option<&'a Element>,
        members: &[Id],
    ) -> Loops {
        let mut at: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        let mut ends: BTreeMap<Id, [Id; 2]> = BTreeMap::new();
        let mut out = Loops::default();
        for &id in members {
            let Some(e) = find(id) else { continue };
            match e.shape.ends() {
                Some(pair) => {
                    ends.insert(id, pair);
                    for p in pair {
                        at.entry(p).or_default().push(id);
                    }
                }
                None => out.closed.push(vec![Edge {
                    element: id,
                    reversed: false,
                }]),
            }
        }
        // Start at a free end, so that an open chain is complete. Then only loops stay.
        let free = |id: &Id| ends[id].iter().any(|p| at[p].len() == 1);
        let first: Vec<Id> = members
            .iter()
            .filter(|id| ends.contains_key(id) && free(id))
            .chain(members.iter().filter(|id| ends.contains_key(id)))
            .copied()
            .collect();
        let mut used = BTreeSet::new();
        for id in first {
            if used.contains(&id) {
                continue;
            }
            let [a, b] = ends[&id];
            // A free start goes first. If only the end is free, the first edge is reversed.
            let reversed = at[&a].len() > 1 && at[&b].len() == 1;
            let (start, mut tip) = if reversed { (b, a) } else { (a, b) };
            let mut chain = vec![Edge {
                element: id,
                reversed,
            }];
            used.insert(id);
            while let Some(&next) = at[&tip].iter().find(|n| !used.contains(n)) {
                used.insert(next);
                let [a, b] = ends[&next];
                chain.push(Edge {
                    element: next,
                    reversed: b == tip,
                });
                tip = if b == tip { a } else { b };
            }
            let outline: Vec<Entity> = chain
                .iter()
                .filter_map(|e| self.resolve(find(e.element)?))
                .collect();
            let closed = tip == start && has_area(&outline);
            if closed {
                out.closed.push(chain);
            } else {
                out.open.push(chain);
            }
        }
        if out.closed.len() > 1 {
            let size = |chain: &Vec<Edge>| {
                let bounds = chain
                    .iter()
                    .filter_map(|e| self.resolve(find(e.element)?)?.bounds())
                    .reduce(sketchanova_geom::Rect::union);
                bounds.map_or(0.0, |b| (b.max.x - b.min.x) * (b.max.y - b.min.y))
            };
            out.closed.sort_by(|a, b| size(b).total_cmp(&size(a)));
        }
        out
    }

    /// The outline of a loop as points, `segments` per full turn. The last point does not repeat
    /// the first one.
    fn ring(&self, chain: &[Edge], segments: u32) -> Vec<Point> {
        let ids: Vec<Id> = chain.iter().map(|e| e.element).collect();
        let found = self.found(&ids);
        let mut out = Vec::new();
        for edge in chain {
            let Some(entity) = found.get(&edge.element).and_then(|e| self.resolve(e)) else {
                continue;
            };
            let mut points = match entity {
                Entity::Circle { center, radius } => Entity::Arc {
                    center,
                    radius,
                    start_deg: 0.0,
                    sweep_deg: 360.0,
                }
                .polyline(segments),
                other => other.polyline(segments),
            };
            if edge.reversed {
                points.reverse();
            }
            points.pop();
            out.extend(points);
        }
        out
    }

    /// The closed loops of a natural or a closed composed profile. `None` for all other elements.
    pub fn area(&self, e: &Element) -> Option<Loops> {
        let loops = if e.is_natural() {
            self.loops(&[e.id])
        } else {
            self.loops(e.members())
        };
        loops.is_closed().then_some(loops)
    }

    /// The outlines of [`Geometry::area`] as points.
    pub fn rings(&self, profile: &Element, segments: u32) -> Option<Vec<Vec<Point>>> {
        self.area(profile).map(|loops| {
            loops
                .closed
                .iter()
                .map(|c| self.ring(c, segments))
                .collect()
        })
    }

    /// The positions of the open ends of a profile. A chain without an area has none.
    pub fn open_ends(&self, profile: &Element) -> Vec<Point> {
        let end = |edge: &Edge, last: bool| {
            let [a, b] = self.element(edge.element)?.shape.ends()?;
            Some(if edge.reversed == last { a } else { b })
        };
        self.loops(profile.members())
            .open
            .iter()
            .filter_map(|c| Some([end(c.first()?, false)?, end(c.last()?, true)?]))
            .filter(|[a, b]| a != b)
            .flatten()
            .filter_map(|id| self.point(id).map(|p| p.pos))
            .collect()
    }

    /// The elements that a profile from the one selected `element` gets: its chain through common
    /// ends and through ends at the same position. Only elements with the same construction state.
    fn trace(&self, element: &Element) -> Result<Vec<Id>, SketchError> {
        let mut found = vec![element.id];
        let Some(ends) = element.shape.ends() else {
            return Ok(found);
        };
        let candidates: Vec<(Id, [(Id, Point); 2])> = self
            .elements
            .iter()
            .filter(|e| e.link.is_none())
            .filter(|e| e.style.construction == element.style.construction)
            .filter_map(|e| {
                let [a, b] = e.shape.ends()?;
                Some((e.id, [(a, self.point(a)?.pos), (b, self.point(b)?.pos)]))
            })
            .collect();
        let mut open: Vec<(Id, Point)> = ends
            .iter()
            .filter_map(|&p| Some((p, self.point(p)?.pos)))
            .collect();
        while let Some((id, at)) = open.pop() {
            // Connected ends have priority: two of them are complete, also in a very thin outline.
            let shared = |ends: &[(Id, Point); 2]| ends.iter().any(|p| p.0 == id);
            let connected = candidates.iter().filter(|(_, ends)| shared(ends)).count() >= 2;
            let here = |p: &(Id, Point)| p.0 == id || (!connected && p.1.distance(at) <= SAME_MM);
            let meet: Vec<_> = candidates
                .iter()
                .filter(|(_, ends)| ends.iter().any(here))
                .collect();
            if meet.len() > 2 {
                return Err(BRANCH);
            }
            for (next, ends) in meet {
                if !found.contains(next) {
                    found.push(*next);
                    open.extend(ends.iter().filter(|p| !here(p)));
                }
            }
        }
        Ok(found)
    }

    /// Makes a profile without a fill from `elements`. One line or arc gives its full chain
    /// (FR-019). Returns the profile and the joined points, as [`Geometry::join`].
    pub fn create_profile(
        &mut self,
        ids: &mut Ids,
        elements: &[Id],
    ) -> Result<(Id, Vec<(Id, Id)>), SketchError> {
        let members = match elements {
            [one] => self.trace(self.element(*one).ok_or(SketchError::NotFound(*one))?)?,
            _ => elements.to_vec(),
        };
        self.check_types(&members)?;
        if let [one] = members[..]
            && !self.element(one).is_some_and(|e| e.shape.is_closed())
        {
            return Err(SketchError::BadValue(
                "This element is not connected. Select two or more elements for a profile.",
            ));
        }
        let mut next = self.clone();
        let merged = next.connect(self, &members)?;
        next.index().check_members(&members)?;
        let set: BTreeSet<Id> = members.iter().copied().collect();
        let same = |e: &Element| e.members().iter().copied().collect::<BTreeSet<_>>() == set;
        if self.elements.iter().any(|e| e.is_composed() && same(e)) {
            return Err(SketchError::BadValue(
                "These elements are a profile already.",
            ));
        }
        let mut new_ids = ids.clone();
        let new = next.insert_profiles(&mut new_ids, vec![members])?;
        let id = *new.first().ok_or(NO_ELEMENT)?;
        *self = next;
        *ids = new_ids;
        Ok((id, merged))
    }

    /// Inserts one profile without a fill for each of `lists`. No element is in two lists, and
    /// each list agrees with [`Geometry::check_members`].
    fn insert_profiles(
        &mut self,
        ids: &mut Ids,
        lists: Vec<Vec<Id>>,
    ) -> Result<Vec<Id>, SketchError> {
        let free = ids.next.checked_add(lists.len() as u64);
        free.ok_or(SketchError::BadValue(
            "The project has no space for new IDs.",
        ))?;
        let each = lists.iter().enumerate();
        let list_of: BTreeMap<Id, usize> = each
            .flat_map(|(i, m)| m.iter().map(move |&m| (m, i)))
            .collect();
        // Directly in front of the front element, or of the profile that draws it.
        let members_of_all = self.all_members();
        let (mut row, mut fronts) = (None, BTreeMap::new());
        for item in self.drawing() {
            if !members_of_all.contains(&item.element.id) {
                row = Some(item.element.id);
            }
            if let Some(&i) = list_of.get(&item.element.id) {
                fronts.insert(i, row);
            }
        }
        let mut new: BTreeMap<Option<Id>, Vec<Element>> = BTreeMap::new();
        let mut new_ids = Vec::new();
        let mut number = self.next_number("Profile");
        for (i, elements) in lists.into_iter().enumerate() {
            let id = ids.fresh();
            new_ids.push(id);
            let front = fronts.get(&i).copied().flatten();
            new.entry(front).or_default().push(Element {
                id,
                name: self.take_name("Profile", &mut number),
                shape: Shape::Profile { elements },
                style: Style::default(),
                visible: true,
                locked: false,
                link: None,
                fill: None,
            });
        }
        for e in std::mem::take(&mut self.elements) {
            let profiles = new.remove(&Some(e.id)).unwrap_or_default();
            self.elements.push(e);
            // The last new profile is directly in front of the element.
            self.elements.extend(profiles.into_iter().rev());
        }
        self.elements.extend(new.into_values().flatten());
        Ok(new_ids)
    }

    /// True if two different ends of `elements` are at the same position.
    fn has_near_ends(&self, elements: &[Id], index: &Index) -> bool {
        let found = elements.iter().filter_map(|&id| index.element(id));
        let ends: BTreeSet<Id> = found.filter_map(|e| e.shape.ends()).flatten().collect();
        let at = ends.into_iter().filter_map(|id| self.point(id));
        let mut at: Vec<Point> = at.map(|p| p.pos).collect();
        at.sort_by(|a, b| a.x.total_cmp(&b.x));
        at.iter().enumerate().any(|(i, a)| {
            let next = at.iter().skip(i + 1);
            next.take_while(|b| b.x - a.x <= SAME_MM)
                .any(|b| a.distance(*b) <= SAME_MM)
        })
    }

    /// The connected outlines of `elements` that are closed and have no branch, each one time.
    fn closed_outlines(&self, elements: &[Id]) -> Vec<BTreeSet<Id>> {
        let index = self.index();
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for &first in elements {
            let (mut members, mut branch) = (BTreeSet::new(), false);
            let mut open = vec![first];
            while let Some(id) = open.pop() {
                let element = index.element(id).filter(|e| e.link.is_none());
                let Some(ends) = element.and_then(|e| e.shape.ends()) else {
                    continue;
                };
                if !seen.insert(id) {
                    continue;
                }
                members.insert(id);
                for p in ends {
                    let edge = |e: &&Element| {
                        e.link.is_none() && e.shape.ends().is_some_and(|ends| ends.contains(&p))
                    };
                    let meet: Vec<Id> = index.users(p).filter(edge).map(|e| e.id).collect();
                    branch |= meet.len() > 2;
                    open.extend(meet);
                }
            }
            let list: Vec<Id> = members.iter().copied().collect();
            if !branch && index.loops(&list).is_closed() {
                out.push(members);
            }
        }
        out
    }

    /// Finds the front open profile that the outline can close, also if it has other loops.
    fn open_profile(
        &self,
        outline: &BTreeSet<Id>,
        index: &crate::Index<'_>,
    ) -> Option<(Id, Vec<Id>)> {
        let candidates: BTreeSet<_> = outline
            .iter()
            .flat_map(|&id| index.profiles_of(id))
            .map(|p| p.id)
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let mut profiles = self
            .elements
            .iter()
            .rev()
            .filter(|p| candidates.contains(&p.id));
        profiles.find_map(|p| {
            let members = p.members().iter().copied().collect();
            let missing: Vec<_> = outline.difference(&members).copied().collect();
            index
                .can_close_profile(p.id, &missing)
                .then_some((p.id, missing))
        })
    }

    /// Returns the open profiles and the elements that can close them.
    /// If automatic creation is on, makes profiles for the other new outlines (FR-041).
    pub fn auto_profiles(
        &mut self,
        ids: &mut Ids,
        before: &Geometry,
        changed: &[Id],
        auto: bool,
    ) -> Vec<(Id, Vec<Id>)> {
        let mut questions = Vec::new();
        if !auto && !self.elements.iter().any(Element::is_composed) {
            return questions;
        }
        let old: BTreeSet<_> = before.closed_outlines(changed).into_iter().collect();
        let index = self.index();
        let set = |e: &Element| e.members().iter().copied().collect::<BTreeSet<_>>();
        let profiles = self.elements.iter().filter(|e| e.is_composed());
        let same: BTreeSet<_> = profiles.map(set).collect();
        let (mut simple, mut near) = (Vec::new(), Vec::new());
        for outline in self.closed_outlines(changed) {
            let locked = |&id: &Id| index.element(id).is_none_or(|e| index.is_locked(e));
            if old.contains(&outline) || outline.iter().any(locked) {
                continue;
            }
            if let Some((profile, missing)) = self.open_profile(&outline, &index) {
                if index
                    .element(profile)
                    .is_some_and(|p| !p.members().iter().any(locked))
                {
                    questions.push((profile, missing));
                }
                continue;
            }
            if !auto || same.contains(&outline) {
                continue;
            }
            let members: Vec<Id> = outline.into_iter().collect();
            // shortcut: an outline with two free ends at one position needs its own join. Collect
            // these joins when a sketch has more than 1 000 such outlines.
            match self.has_near_ends(&members, &index) {
                true => near.push(members),
                false => simple.push(members),
            }
        }
        // Without IDs, or if a join is not possible, the outlines stay as they are.
        if !simple.is_empty() {
            let _ = self.insert_profiles(ids, simple);
        }
        for members in near {
            let _ = self.create_profile(ids, &members);
        }
        questions
    }

    /// Refuses points, profiles and projected or locked elements.
    fn check_types(&self, members: &[Id]) -> Result<(), SketchError> {
        let wrong = |e: &&Element| matches!(e.shape, Shape::Point { .. } | Shape::Profile { .. });
        match self.editable(members)?.iter().any(wrong) {
            true => Err(WRONG_TYPE),
            false => Ok(()),
        }
    }

    /// Adds `elements` to a profile and joins their ends at the same position (FR-022).
    pub fn add_to_profile(
        &mut self,
        profile: Id,
        elements: &[Id],
    ) -> Result<Vec<(Id, Id)>, SketchError> {
        let mut members = self.members_for_edit(profile)?;
        if elements.is_empty() {
            return Err(NO_ELEMENT);
        }
        self.check_types(elements)?;
        members.extend(elements);
        let mut next = self.clone();
        let merged = next.connect(self, &members)?;
        next.index().check_members(&members)?;
        next.set_members(profile, members);
        *self = next;
        Ok(merged)
    }

    /// The rows in a composed profile, back to front. The loops have their own sequence.
    pub fn profile_rows(&self, profile: Id) -> Result<Vec<Id>, SketchError> {
        let p = self
            .element(profile)
            .filter(|p| p.is_composed())
            .ok_or(NOT_A_PROFILE)?;
        let members: BTreeSet<_> = p.members().iter().copied().collect();
        Ok(self
            .elements
            .iter()
            .filter(|e| members.contains(&e.id))
            .map(|e| e.id)
            .collect())
    }

    /// Take elements out of profiles in one step. Return the names for the question
    /// before the change (spec 032). Deletion has a different rule.
    pub fn take_from_profiles(
        &mut self,
        parts: &BTreeMap<Id, Vec<Id>>,
    ) -> Result<ProfileChanges, SketchError> {
        let mut next = self.clone();
        let mut dissolved = Vec::new();
        for (&profile, elements) in parts {
            let mut members = self.members_for_edit(profile)?;
            if elements.is_empty() {
                return Err(NO_ELEMENT);
            }
            self.editable(elements)?;
            if let Some(&id) = elements.iter().find(|e| !members.contains(e)) {
                return Err(SketchError::NotFound(id));
            }
            members.retain(|m| !elements.contains(m));
            next.set_members(profile, members);
        }
        let mut places = next.release_last_shapes()?;

        // A shared element stays with its other profile. If both go away, use
        // the position of the front profile that shows the element.
        let mut gone = BTreeSet::new();
        for e in &next.elements {
            if parts.contains_key(&e.id) && next.area(e).is_none() {
                gone.insert(e.id);
                dissolved.push(e.name.clone());
            }
        }
        if !gone.is_empty() {
            let stay: BTreeSet<_> = next
                .elements
                .iter()
                .filter(|p| !gone.contains(&p.id))
                .flat_map(|p| p.members().iter().copied())
                .collect();
            let mut shown = BTreeSet::new();
            // Include the elements that the command took out of the profile.
            for p in self.elements.iter().filter(|p| gone.contains(&p.id)) {
                for &id in p.members().iter().filter(|id| !stay.contains(id)) {
                    if p.visible || !shown.contains(&id) {
                        places.insert(id, p.id);
                    }
                    if p.visible {
                        shown.insert(id);
                    }
                }
            }
            let mut released = BTreeMap::<Id, Vec<Element>>::new();
            let mut rows = Vec::new();
            for e in next.elements {
                if let Some(&profile) = places.get(&e.id).filter(|p| gone.contains(p)) {
                    released.entry(profile).or_default().push(e);
                } else {
                    rows.push(e);
                }
            }
            next.elements = Vec::new();
            for e in rows {
                if gone.contains(&e.id) {
                    next.elements
                        .extend(released.remove(&e.id).unwrap_or_default());
                } else {
                    next.elements.push(e);
                }
            }
        }
        *self = next;
        Ok(ProfileChanges { dissolved, places })
    }

    pub fn remove_from_profile(
        &mut self,
        profile: Id,
        elements: &[Id],
    ) -> Result<Vec<String>, SketchError> {
        self.take_from_profiles(&[(profile, elements.to_vec())].into())
            .map(|change| change.dissolved)
    }

    /// The shapes that replace their composed profile if the elements `gone` go away (spec 031,
    /// FR-010): the profiles, the shape after the change, and the profile that gives its position.
    /// `None`: a different profile gives the position. The error tells why it is not possible.
    fn releases(&self, gone: &BTreeSet<Id>) -> Result<Vec<Release>, SketchError> {
        let (mut last, mut stay) = (BTreeMap::new(), BTreeSet::new());
        let mut protected = BTreeSet::new();
        for p in self.elements.iter().filter(|e| !gone.contains(&e.id)) {
            let rest: Vec<Id> = p
                .members()
                .iter()
                .copied()
                .filter(|m| !gone.contains(m))
                .collect();
            if p.locked {
                protected.extend(rest.iter().copied());
            }
            match rest[..] {
                [one] if self.element(one).is_some_and(|e| e.shape.is_closed()) => {
                    last.entry(one).or_insert_with(Vec::new).push(p);
                }
                _ => stay.extend(rest),
            }
        }
        let mut out = Vec::new();
        for (id, profiles) in last {
            let Some(e) = self.element(id) else { continue };
            let shared = stay.contains(&id);
            let shown = profiles.iter().any(|p| p.visible);
            // The front one that shows, or the front one if all are hidden.
            let front = |fill: bool| {
                let mut found = profiles.iter().rev();
                found.find(|p| p.visible == shown && (!fill || p.fill.is_some()))
            };
            let mut shape = e.clone();
            // A hidden fill must not become visible through a different profile.
            if shape.fill.is_none() && (shown || !shared) {
                shape.fill = front(true).and_then(|p| p.fill);
            }
            if shape.fill != e.fill && (e.locked || protected.contains(&id)) {
                return Err(SketchError::Refused(format!(
                    "The element \"{}\" is locked, so it cannot get the fill of the profile.",
                    e.name
                )));
            }
            if !shared {
                shape.visible &= shown;
            }
            out.push(Release {
                profiles: profiles.iter().map(|p| p.id).collect(),
                shape,
                place: front(false).filter(|_| !shared).map(|p| p.id),
            });
        }
        Ok(out)
    }

    /// Tells why the elements `gone` cannot go away, if a last shape cannot get its fill.
    pub fn check_last_shapes(&self, gone: &BTreeSet<Id>) -> Result<(), SketchError> {
        self.releases(gone).map(|_| ())
    }

    /// A composed profile with only one closed shape goes away. See [`Geometry::releases`].
    pub(crate) fn release_last_shapes(&mut self) -> Result<BTreeMap<Id, Id>, SketchError> {
        let mut places = BTreeMap::new();
        for Release {
            profiles,
            shape,
            place,
        } in self.releases(&BTreeSet::new())?
        {
            let id = shape.id;
            match place {
                Some(place) => {
                    places.insert(id, place);
                    self.elements.retain(|e| e.id != id);
                    if let Some(p) = self.element_mut(place) {
                        *p = shape;
                    }
                }
                None => {
                    if let Some(e) = self.element_mut(id) {
                        *e = shape;
                    }
                }
            }
            self.elements.retain(|e| !profiles.contains(&e.id));
        }
        Ok(places)
    }

    /// Changes the style of all elements of a profile (FR-044). A locked element refuses it.
    pub fn set_profile_style(
        &mut self,
        profile: Id,
        change: impl Fn(&mut Style),
    ) -> Result<(), SketchError> {
        let members = self.members_for_edit(profile)?;
        self.editable(&members)?;
        for e in &mut self.elements {
            if members.contains(&e.id) {
                change(&mut e.style);
            }
        }
        Ok(())
    }

    fn members_for_edit(&self, profile: Id) -> Result<Vec<Id>, SketchError> {
        self.editable(&[profile])?
            .first()
            .filter(|e| e.is_composed())
            .map(|e| e.members().to_vec())
            .ok_or(NOT_A_PROFILE)
    }

    fn set_members(&mut self, profile: Id, members: Vec<Id>) {
        if let Some(Shape::Profile { elements }) = self.element_mut(profile).map(|e| &mut e.shape) {
            *elements = members;
        }
    }

    /// Removes an element that goes away from its profiles (FR-024).
    pub(crate) fn drop_members(&mut self, ids: &BTreeSet<Id>) {
        for e in &mut self.elements {
            if let Shape::Profile { elements } = &mut e.shape {
                elements.retain(|m| !ids.contains(m));
            }
        }
        self.elements
            .retain(|e| !e.is_composed() || !e.members().is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ConstraintKind, Ref};

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    fn lines(s: &mut Geometry, ids: &mut Ids, q: &[(f64, f64)]) -> Vec<Id> {
        let n = q.len();
        (0..n)
            .map(|i| {
                let (a, b) = (q[i], q[(i + 1) % n]);
                s.add_line(ids, p(a.0, a.1), p(b.0, b.1)).unwrap()
            })
            .collect()
    }

    fn square(s: &mut Geometry, ids: &mut Ids, at: (f64, f64), size: f64) -> Vec<Id> {
        let (x, y) = at;
        let q = [(x, y), (x + size, y), (x + size, y + size), (x, y + size)];
        lines(s, ids, &q)
    }

    fn circle(s: &mut Geometry, ids: &mut Ids, x: f64, y: f64, radius: f64) -> Id {
        let center = s.add_point(ids, p(x, y)).unwrap();
        s.add_element(ids, "C", Shape::Circle { center, radius })
            .unwrap()
    }

    fn get(s: &Geometry, id: Id) -> &Element {
        s.element(id).unwrap()
    }

    #[test]
    fn one_edge_gives_the_full_outline_and_moves_nothing() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let positions: Vec<_> = edges.iter().map(|&e| s.resolve(get(&s, e))).collect();
        let (profile, merged) = s.create_profile(&mut ids, &edges[2..3]).unwrap();
        assert_eq!((merged.len(), s.points.len()), (4, 4));
        assert_eq!(get(&s, profile).members().len(), 4);
        assert!(s.loops(get(&s, profile).members()).is_closed());
        let after: Vec<_> = edges.iter().map(|&e| s.resolve(get(&s, e))).collect();
        assert_eq!(positions, after);
        assert!(s.constraints.is_empty());
        // The same elements again.
        let before = s.clone();
        assert!(s.create_profile(&mut ids, &edges).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn a_branch_needs_a_full_selection_and_an_edge_can_be_shared() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let left = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let right = lines(
            &mut s,
            &mut ids,
            &[(10.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0)],
        );
        // The fourth line lies on the right edge of the left square.
        s.delete_element(&mut crate::Ids::default(), right[3])
            .unwrap();
        let before = s.clone();
        assert_eq!(s.create_profile(&mut ids, &left[..1]), Err(BRANCH));
        assert_eq!(s, before);
        let (a, _) = s.create_profile(&mut ids, &left).unwrap();
        let second = [right[0], right[1], right[2], left[1]];
        let (b, _) = s.create_profile(&mut ids, &second).unwrap();
        for id in [a, b] {
            assert!(s.loops(get(&s, id).members()).is_closed());
        }
        assert_eq!(s.profiles_of(left[1]).count(), 2);
        // The shared edge comes one time, with the front profile.
        let order: Vec<Id> = s.drawing().iter().map(|d| d.element.id).collect();
        assert_eq!(order.iter().filter(|&&i| i == left[1]).count(), 1);
        let at = |id| order.iter().position(|&i| i == id).unwrap();
        assert!(at(left[1]) > at(b) && at(b) > at(a));
        // A hidden front profile gives the edge to the other one, and a lock counts for both.
        s.element_mut(b).unwrap().visible = false;
        s.element_mut(b).unwrap().locked = true;
        let drawing = s.drawing();
        let shared = drawing.iter().find(|d| d.element.id == left[1]).unwrap();
        assert!(shared.visible && shared.locked);
        assert!(s.is_locked(get(&s, left[1])) && !s.is_locked(get(&s, left[0])));
        // Only four rows: two profiles.
        assert_eq!(s.rows(), [a, b]);
        assert!(s.separate(&mut ids, &[left[1]]).is_err(), "locked");
    }

    #[test]
    fn a_circle_inside_is_a_hole() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let hole = circle(&mut s, &mut ids, 5.0, 5.0, 2.0);
        let mut all = vec![hole];
        all.extend(square(&mut s, &mut ids, (0.0, 0.0), 10.0));
        let (profile, _) = s.create_profile(&mut ids, &all).unwrap();
        let rings = s.rings(get(&s, profile), 96).unwrap();
        let mut rows = s.profile_rows(profile).unwrap();
        s.elements.reverse();
        rows.reverse();
        assert_eq!(s.profile_rows(profile).unwrap(), rows);
        assert_eq!(s.rings(get(&s, profile), 96).unwrap(), rings);
        // The outer loop is first, also if the circle was selected first.
        assert_eq!((rings[0].len(), rings[1].len()), (4, 96));
        assert!(contains(&rings, p(1.0, 1.0)));
        assert!(!contains(&rings, p(5.0, 5.0)) && !contains(&rings, p(11.0, 5.0)));
    }

    #[test]
    fn removal_dissolves_an_open_profile_and_add_can_close_one() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        let front = circle(&mut s, &mut ids, 15., 15., 1.);
        let names = s
            .take_from_profiles(&[(profile, vec![edges[1]])].into())
            .unwrap();
        assert_eq!(names.dissolved.len(), 1);
        assert!(s.element(profile).is_none());
        assert_eq!(s.rows(), [edges[0], edges[1], edges[2], edges[3], front]);
        let (profile, _) = s
            .create_profile(&mut ids, &[edges[0], edges[2], edges[3]])
            .unwrap();
        assert!(s.rings(get(&s, profile), 96).is_none());
        let mut ends = s.open_ends(get(&s, profile));
        ends.sort_by(|a, b| a.y.total_cmp(&b.y));
        assert_eq!(ends, [p(10.0, 0.0), p(10.0, 10.0)]);
        assert!(s.remove_from_profile(profile, &edges[1..2]).is_err());
        s.add_to_profile(profile, &edges[1..2]).unwrap();
        assert!(s.rings(get(&s, profile), 96).is_some());
        assert!(s.add_to_profile(profile, &edges[1..2]).is_err());
        s.element_mut(profile).unwrap().locked = true;
        assert!(s.remove_from_profile(profile, &edges[..1]).is_err());
        s.element_mut(profile).unwrap().locked = false;
        // Without the last element, the profile goes away.
        let names = s.take_from_profiles(&[(profile, edges)].into()).unwrap();
        assert_eq!(names.dissolved.len(), 1);
        assert_eq!((s.element(profile), s.elements.len()), (None, 5));
    }

    #[test]
    fn remove_from_profile_puts_all_released_rows_at_the_profile_position() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0., 0.), 10.);
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        let circle = circle(&mut s, &mut ids, 15., 15., 1.);
        s.reorder_element(profile, 2).unwrap();
        assert_eq!(s.rows(), [circle, profile]);
        for removed in [&edges[1..2], &edges[..]] {
            let mut copy = s.clone();
            assert_eq!(copy.remove_from_profile(profile, removed).unwrap().len(), 1);
            assert_eq!(
                copy.rows(),
                [circle, edges[0], edges[1], edges[2], edges[3]]
            );
        }
    }

    #[test]
    fn delete_keeps_the_other_parts() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        s.delete_element(&mut crate::Ids::default(), edges[0])
            .unwrap();
        assert_eq!(get(&s, profile).members(), &edges[1..]);
        s.delete_element(&mut crate::Ids::default(), profile)
            .unwrap();
        assert_eq!((s.elements.len(), s.points.len()), (3, 4));
        let ring = [2.0, 1.0].map(|r| circle(&mut s, &mut ids, 0.0, 0.0, r));
        let (profile, _) = s.create_profile(&mut ids, &ring).unwrap();
        s.delete_elements(&mut crate::Ids::default(), &ring.into())
            .unwrap();
        assert_eq!(s.element(profile), None);
    }

    #[test]
    fn only_an_outline_with_an_area_is_closed() {
        let closed = |make: &dyn Fn(&mut Geometry, &mut Ids) -> Vec<Id>| {
            let (mut s, mut ids) = (Geometry::default(), Ids::default());
            let all = make(&mut s, &mut ids);
            let (profile, _) = s.create_profile(&mut ids, &all).unwrap();
            s.rings(get(&s, profile), 96).is_some()
        };
        let bow_tie = [(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)];
        assert!(closed(&|s, ids| lines(s, ids, &bow_tie)));
        // A folded line.
        let folded = [(0.0, 0.0), (10.0, 5.0), (4.0, 2.0)];
        assert!(!closed(&|s, ids| lines(s, ids, &folded)));
        // Two arcs with the same ends: equal arcs have no area, an arc and its chord have one.
        let arc = |s: &mut Geometry, ids: &mut Ids, chord: bool| {
            let [c, a, b] = [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)]
                .map(|(x, y)| s.add_point(ids, p(x, y)).unwrap());
            let shape = Shape::Arc {
                center: c,
                start: a,
                end: b,
            };
            let first = s.add_element(ids, "A", shape.clone()).unwrap();
            let second = if chord { Shape::Line { a, b } } else { shape };
            vec![first, s.add_element(ids, "B", second).unwrap()]
        };
        assert!(closed(&|s, ids| arc(s, ids, true)));
        assert!(!closed(&|s, ids| arc(s, ids, false)));
    }

    #[test]
    fn a_profile_accepts_only_its_element_types() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        let q = s.add_point(&mut ids, p(50.0, 50.0)).unwrap();
        let point = s.add_element(&mut ids, "P", Shape::Point { p: q }).unwrap();
        let before = s.clone();
        for wrong in [
            vec![],
            vec![point],
            vec![profile],
            vec![edges[0], edges[0]],
            vec![Id(999)],
        ] {
            let shape = Shape::Profile { elements: wrong };
            assert!(s.add_element(&mut ids, "X", shape).is_err());
        }
        assert!(s.create_profile(&mut ids, &[point]).is_err());
        let fixed = s.add_constraint(&mut ids, ConstraintKind::Fixed, vec![Ref::Element(profile)]);
        assert!(fixed.is_err());
        assert!(
            s.set_shape(edges[0], get(&s, profile).shape.clone())
                .is_err()
        );
        assert_eq!(s, before);
    }

    #[test]
    fn a_join_cannot_make_a_branch_in_a_profile() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let mut edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        edges.extend(square(&mut s, &mut ids, (12.0, 0.0), 10.0));
        s.create_profile(&mut ids, &edges).unwrap();
        let before = s.clone();
        // The nearest ends of these edges are corners of the two squares.
        assert_eq!(
            s.join(&mut crate::Ids::default(), &[edges[1], edges[7]]),
            Err(BRANCH)
        );
        assert_eq!(s, before);
    }

    #[test]
    fn a_copy_has_the_same_drawing_sequence() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let disc = circle(&mut s, &mut ids, 0.0, 0.0, 5.0);
        let hole = circle(&mut s, &mut ids, 0.0, 0.0, 2.0);
        s.element_mut(hole).unwrap().fill = Some([4, 5, 6, 255]);
        let (profile, _) = s.create_profile(&mut ids, &[disc, hole]).unwrap();
        s.element_mut(profile).unwrap().name = "Disc".into();
        s.element_mut(profile).unwrap().fill = Some([1, 2, 3, 255]);
        let front = s.add_line(&mut ids, p(-9.0, 0.0), p(9.0, 0.0)).unwrap();
        let copy = s.extract(&[front, profile]);
        assert_eq!(copy.elements.len(), 4);
        let made = s.insert(&mut ids, &copy).unwrap();
        // Only the rows come back: the circles are in the profile.
        assert_eq!(made.len(), 2);
        let kinds: Vec<_> = s.drawing().iter().map(|d| d.element.shape.kind()).collect();
        assert_eq!(kinds[4..], ["Profile", "Circle", "Circle", "Line"]);
        let fills = s
            .drawing()
            .iter()
            .filter(|d| d.element.fill.is_some())
            .count();
        assert_eq!(
            fills, 4,
            "the copy has the fill of the profile and of the hole"
        );
        let new = made.iter().find(|&&i| get(&s, i).is_composed()).unwrap();
        assert_ne!(get(&s, *new).members(), [disc, hole]);
        assert_eq!(get(&s, *new).name, "Disc");
        // Only elements: the profile stays behind.
        assert_eq!(s.extract(&[disc]).elements.len(), 1);
        // A damaged copy changes nothing.
        let mut damaged = copy.clone();
        damaged.elements[0].id = damaged.elements[2].id;
        let (before, next) = (s.clone(), ids.next);
        assert!(s.insert(&mut ids, &damaged).is_err());
        // An element with the id of a point.
        let mut damaged = copy.clone();
        damaged.elements[2].id = damaged.points[0].id;
        assert!(s.insert(&mut ids, &damaged).is_err());
        assert_eq!((s, ids.next), (before, next));
    }

    #[test]
    fn a_new_profile_keeps_the_place_of_its_front_element() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let back = s.add_line(&mut ids, p(0.0, 90.0), p(9.0, 90.0)).unwrap();
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let (first, _) = s.create_profile(&mut ids, &edges).unwrap();
        s.reorder_element(first, 0).unwrap();
        assert_eq!(s.rows(), [first, back]);
        // The elements stay behind the line, although their place in the list is in front.
        let (second, _) = s.create_profile(&mut ids, &edges[..2]).unwrap();
        assert_eq!(s.rows(), [first, second, back]);
    }

    #[test]
    fn a_very_thin_connected_outline_is_traced() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let q = [(0.0, 0.0), (10.0, 0.0), (10.0, 0.0008), (0.0, 0.0008)]
            .map(|(x, y)| s.add_point(&mut ids, p(x, y)).unwrap());
        let edges: Vec<Id> = (0..4)
            .map(|i| {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                s.add_element(&mut ids, "L", Shape::Line { a, b }).unwrap()
            })
            .collect();
        let (profile, _) = s.create_profile(&mut ids, &edges[..1]).unwrap();
        assert_eq!(get(&s, profile).members().len(), 4);
    }

    #[test]
    fn locks_and_wrong_shapes_are_refused_without_a_change() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        let extra = s.add_line(&mut ids, p(50.0, 0.0), p(60.0, 0.0)).unwrap();
        let (corner, own) = (
            get(&s, edges[0]).shape.ends().unwrap()[0],
            get(&s, edges[2]).shape.ends().unwrap()[0],
        );
        assert!(s.add_to_profile(profile, &[]).is_err());
        assert!(s.remove_from_profile(profile, &[]).is_err());
        // A third edge at one corner of the profile.
        let before = s.clone();
        let far = get(&s, extra).shape.ends().unwrap()[0];
        let branch = Shape::Line { a: far, b: corner };
        assert!(s.set_shape(extra, branch.clone()).is_ok(), "not a member");
        s.clone_from(&before);
        s.add_to_profile(profile, &[extra]).unwrap();
        let with_extra = s.clone();
        assert_eq!(s.set_shape(extra, branch), Err(BRANCH));
        assert_eq!(s, with_extra);
        s.element_mut(edges[0]).unwrap().locked = true;
        assert!(s.remove_from_profile(profile, &edges[..1]).is_err());
        s.element_mut(profile).unwrap().locked = true;
        assert!(
            s.delete_element(&mut crate::Ids::default(), profile)
                .is_err()
        );
        assert_ne!(corner, own);
    }

    #[test]
    fn a_chain_without_an_area_has_no_open_end() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let folded = lines(&mut s, &mut ids, &[(0.0, 0.0), (10.0, 5.0), (4.0, 2.0)]);
        let (profile, _) = s.create_profile(&mut ids, &folded).unwrap();
        assert!(s.rings(get(&s, profile), 96).is_none());
        assert!(s.open_ends(get(&s, profile)).is_empty());
    }

    #[test]
    fn a_style_change_reaches_all_elements_and_only_one_setting() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let other = s.add_line(&mut ids, p(50.0, 0.0), p(60.0, 0.0)).unwrap();
        s.element_mut(edges[0]).unwrap().style.stroke = [1, 2, 3, 255];
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        s.set_profile_style(profile, |style| style.stroke_mm = 2.0)
            .unwrap();
        assert!(edges.iter().all(|&e| get(&s, e).style.stroke_mm == 2.0));
        assert_eq!(get(&s, edges[0]).style.stroke, [1, 2, 3, 255]);
        assert_eq!(get(&s, other).style, Style::default());
        s.element_mut(edges[1]).unwrap().locked = true;
        let before = s.clone();
        assert!(
            s.set_profile_style(profile, |s| s.construction = true)
                .is_err()
        );
        assert!(
            s.set_profile_style(other, |s| s.construction = true)
                .is_err()
        );
        assert_eq!(s, before);
    }

    #[test]
    fn only_a_newly_closed_outline_becomes_a_profile() {
        let empty = Geometry::default();
        let count = |s: &Geometry| s.elements.iter().filter(|e| e.is_composed()).count();
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        // Equal positions without a connection do not close an outline.
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        s.auto_profiles(&mut ids, &empty, &edges, true);
        assert_eq!(count(&s), 0);

        // Join closes two outlines in one edit: two profiles, and no third one for more edges.
        let mut all = edges.clone();
        all.extend(square(&mut s, &mut ids, (50.0, 0.0), 10.0));
        let before = s.clone();
        s.join(&mut crate::Ids::default(), &all).unwrap();
        let joined = s.clone();
        s.auto_profiles(&mut ids, &before, &all, true);
        assert_eq!(count(&s), 2);
        let new: Vec<_> = s.elements.iter().filter(|e| e.is_composed()).collect();
        assert!(
            new.iter()
                .all(|e| { e.members().len() == 4 && e.fill.is_none() })
        );

        // An outline that was closed before the edit does not change.
        let mut same = joined.clone();
        same.auto_profiles(&mut ids, &joined, &all, true);
        assert_eq!(same, joined);

        // A diagonal makes a branch.
        let mut branch = joined.clone();
        let ends = |s: &Geometry, e| s.element(e).unwrap().shape.ends().unwrap();
        let (a, b) = (ends(&branch, all[0])[0], ends(&branch, all[2])[0]);
        let diagonal = branch
            .add_element(&mut ids, "D", Shape::Line { a, b })
            .unwrap();
        branch.auto_profiles(&mut ids, &empty, &[diagonal], true);
        assert_eq!(count(&branch), 0);

        // A locked edge cannot get a profile.
        let mut locked = joined.clone();
        locked.element_mut(all[1]).unwrap().locked = true;
        let copy = locked.clone();
        locked.auto_profiles(&mut ids, &empty, &all[..1], true);
        assert_eq!(locked, copy);
    }

    #[test]
    fn a_flat_arc_and_two_chords_have_an_area() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let on = |deg: f64| {
            p(
                100.0 * deg.to_radians().cos(),
                100.0 * deg.to_radians().sin(),
            )
        };
        let c = s.add_point(&mut ids, p(0.0, 0.0)).unwrap();
        let [a, m, b] = [0.0, 3.0, 6.0].map(|t| s.add_point(&mut ids, on(t)).unwrap());
        let shapes = [
            Shape::Arc {
                center: c,
                start: a,
                end: b,
            },
            Shape::Line { a: b, b: m },
            Shape::Line { a: m, b: a },
        ];
        let edges = shapes.map(|shape| s.add_element(&mut ids, "E", shape).unwrap());
        assert!(s.loops(&edges).is_closed());
        s.auto_profiles(&mut ids, &Geometry::default(), &edges[2..], true);
        assert_eq!(s.rows().len(), 1);
    }

    #[test]
    fn only_the_front_open_profile_gets_a_question() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut g, &mut ids, (0., 0.), 20.);
        let (back, _) = g.create_profile(&mut ids, &edges[..2]).unwrap();
        let (front, _) = g.create_profile(&mut ids, &edges[2..]).unwrap();
        let before = g.clone();
        g.join(&mut crate::Ids::default(), &edges).unwrap();
        let joined = g.clone();
        assert_eq!(
            g.auto_profiles(&mut ids, &before, &edges, true),
            [(front, edges[..2].to_vec())]
        );
        assert_eq!(g, joined);
        g.add_to_profile(front, &edges[..2]).unwrap();
        assert_eq!(get(&g, back), get(&joined, back));
        assert!(g.loops(get(&g, front).members()).is_closed());
    }

    #[test]
    fn a_closed_inner_loop_stays_in_the_open_profile() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut g, &mut ids, (0., 0.), 20.);
        let hole = circle(&mut g, &mut ids, 10., 10., 2.);
        let (profile, _) = g
            .create_profile(&mut ids, &[edges[0], edges[1], hole])
            .unwrap();
        let before = g.clone();
        g.join(&mut crate::Ids::default(), &edges).unwrap();
        for id in [profile, edges[1], hole] {
            let mut locked = g.clone();
            locked.element_mut(id).unwrap().locked = true;
            let original = locked.clone();
            assert!(
                locked
                    .auto_profiles(&mut ids, &before, &edges, true)
                    .is_empty()
            );
            assert_eq!(locked, original);
        }
        let questions = g.auto_profiles(&mut ids, &before, &edges, true);
        assert_eq!(questions, [(profile, edges[2..].to_vec())]);
        g.add_to_profile(profile, &questions[0].1).unwrap();
        let loops = g.loops(get(&g, profile).members());
        assert!(loops.is_closed());
        assert_eq!(loops.closed.len(), 2);
    }

    #[test]
    fn automatic_and_manual_profiles_share_one_sequence() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let a = square(&mut g, &mut ids, (0., 0.), 10.);
        let b = square(&mut g, &mut ids, (20., 0.), 10.);
        g.join(&mut crate::Ids::default(), &a).unwrap();
        g.join(&mut crate::Ids::default(), &b).unwrap();
        g.auto_profiles(&mut ids, &Geometry::default(), &[a[0], b[0]], true);
        let mut names: Vec<_> = g
            .elements
            .iter()
            .filter(|e| e.is_composed())
            .map(|e| e.name.as_str())
            .collect();
        names.sort();
        assert_eq!(names, ["Profile 1", "Profile 2"]);
        let c = square(&mut g, &mut ids, (40., 0.), 10.);
        let (id, _) = g.create_profile(&mut ids, &c).unwrap();
        assert_eq!(g.element(id).unwrap().name, "Profile 3");
    }

    #[test]
    fn the_automatic_creation_counts_construction_edges() {
        let empty = Geometry::default();
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        s.join(&mut crate::Ids::default(), &edges).unwrap();
        s.element_mut(edges[0]).unwrap().style.construction = true;
        let mut mixed = s.clone();
        mixed.auto_profiles(&mut ids, &empty, &edges[1..2], true);
        assert_eq!(mixed.rows().len(), 1, "one outline without a branch");
        // A construction line at one corner is a third edge.
        let corner = get(&s, edges[1]).shape.ends().unwrap()[0];
        let far = s.add_point(&mut ids, p(30.0, 30.0)).unwrap();
        let shape = Shape::Line { a: corner, b: far };
        let extra = s.add_element(&mut ids, "X", shape).unwrap();
        s.element_mut(extra).unwrap().style.construction = true;
        s.auto_profiles(&mut ids, &empty, &edges[1..2], true);
        assert_eq!(s.rows().len(), 5);
    }

    #[test]
    fn create_profile_moves_no_end_farther_than_the_tolerance() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let line = s
            .add_line(&mut ids, p(100.0009, 0.0), p(150.0, 0.0))
            .unwrap();
        let t = 1.0_f64.to_radians();
        let [c, a, b, far] = [
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0 * t.cos(), 100.0 * t.sin()),
            (0.0, -50.0),
        ]
        .map(|(x, y)| s.add_point(&mut ids, p(x, y)).unwrap());
        let arc = Shape::Arc {
            center: c,
            start: a,
            end: b,
        };
        let arc = s.add_element(&mut ids, "A", arc).unwrap();
        // This line ends at the centre of the arc.
        let other = s
            .add_element(&mut ids, "O", Shape::Line { a: c, b: far })
            .unwrap();
        let before = s.clone();
        assert!(s.create_profile(&mut ids, &[line, arc, other]).is_err());
        assert_eq!(s, before);
        assert!(s.create_profile(&mut ids, &[arc, line, other]).is_ok());
    }

    fn polygon(s: &mut Geometry, ids: &mut Ids, at: (f64, f64), radius: f64) -> Id {
        let center = s.add_point(ids, p(at.0, at.1)).unwrap();
        let shape = Shape::Polygon {
            center,
            radius,
            sides: 6,
            rotation_deg: 0.0,
        };
        s.add_element(ids, "P", shape).unwrap()
    }

    /// Spec 031, FR-001, FR-002 and FR-005.
    #[test]
    fn the_shape_gives_the_type() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let edges = square(&mut s, &mut ids, (0.0, 0.0), 10.0);
        let disc = circle(&mut s, &mut ids, 5.0, 5.0, 2.0);
        let hexagon = polygon(&mut s, &mut ids, (30.0, 5.0), 2.0);
        let (profile, _) = s.create_profile(&mut ids, &edges).unwrap();
        let types = |s: &Geometry| {
            [edges[0], disc, hexagon, profile].map(|id| {
                let e = s.element(id).unwrap();
                (e.is_natural(), e.is_composed(), s.area(e).is_some())
            })
        };
        let natural = (true, false, true);
        let open = (false, false, false);
        assert_eq!(types(&s), [open, natural, natural, (false, true, true)]);
        s.element_mut(disc).unwrap().style.construction = true;
        assert_eq!(types(&s)[1], open);
        assert_eq!(s.create_profile(&mut ids, &[hexagon]), Err(ONE_SHAPE));
    }

    /// Spec 031, FR-006, FR-007 and SC-003: the same rule for each type of element.
    #[test]
    fn a_ring_has_a_hole_from_each_type_of_shape() {
        for kind in 0..4 {
            let (mut s, mut ids) = (Geometry::default(), Ids::default());
            let mut members = match kind {
                0 => vec![circle(&mut s, &mut ids, 5.0, 5.0, 9.0)],
                1 => vec![polygon(&mut s, &mut ids, (5.0, 5.0), 9.0)],
                _ => square(&mut s, &mut ids, (0.0, 0.0), 10.0),
            };
            members.push(if kind == 0 || kind == 2 {
                circle(&mut s, &mut ids, 5.0, 5.0, 2.0)
            } else {
                polygon(&mut s, &mut ids, (5.0, 5.0), 2.0)
            });
            let (ring, _) = s.create_profile(&mut ids, &members).unwrap();
            let rings = s.rings(s.element(ring).unwrap(), 96).unwrap();
            assert_eq!(rings.len(), 2);
            assert!(contains(&rings, p(5.0, 8.5)) && !contains(&rings, p(5.0, 5.0)));
        }
    }

    /// Spec 031, FR-010.
    #[test]
    fn the_last_closed_shape_replaces_its_composed_profile() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let outer = circle(&mut s, &mut ids, 0.0, 0.0, 9.0);
        let hole = circle(&mut s, &mut ids, 0.0, 0.0, 2.0);
        let behind = circle(&mut s, &mut ids, 0.0, 0.0, 1.0);
        let (ring, _) = s.create_profile(&mut ids, &[outer, hole]).unwrap();
        s.element_mut(ring).unwrap().fill = Some([1, 2, 3, 4]);
        // The ring goes to the front, and the outer circle takes this position.
        let end = s.rows().len();
        s.reorder_element(ring, end).unwrap();
        let base = s;

        for by_command in [true, false] {
            let remove = |s: &mut Geometry| match by_command {
                true => s.remove_from_profile(ring, &[hole]).map(|_| ()),
                false => s.delete_element(&mut crate::Ids::default(), hole),
            };
            let mut s = base.clone();
            remove(&mut s).unwrap();
            assert!(s.element(ring).is_none());
            assert_eq!(s.element(outer).unwrap().fill, Some([1, 2, 3, 4]));
            assert_eq!(s.rows().last(), Some(&outer));
            assert!(s.rows().contains(&behind));

            // Its own fill stays, and a hidden ring gives a hidden circle.
            let mut s = base.clone();
            s.element_mut(outer).unwrap().fill = Some([9, 9, 9, 9]);
            s.element_mut(ring).unwrap().visible = false;
            remove(&mut s).unwrap();
            let e = s.element(outer).unwrap();
            assert_eq!((e.fill, e.visible), (Some([9, 9, 9, 9]), false));

            // A locked circle cannot get the fill, and nothing changes.
            let mut s = base.clone();
            s.element_mut(outer).unwrap().locked = true;
            let before = s.clone();
            assert!(remove(&mut s).is_err());
            assert_eq!(s, before);

            // In a second profile, the circle keeps its position. A hidden fill does not show.
            for shown in [true, false] {
                let mut s = base.clone();
                let (other, _) = s
                    .create_profile(&mut ids.clone(), &[outer, behind])
                    .unwrap();
                s.element_mut(ring).unwrap().visible = shown;
                remove(&mut s).unwrap();
                assert!(s.element(ring).is_none() && s.element(other).is_some());
                let e = s.element(outer).unwrap();
                assert_eq!((e.fill.is_some(), e.visible), (shown, true));
            }
        }
    }

    /// Spec 031, FR-010: two profiles lose their other elements in one step. The front one that
    /// shows gives its fill and its position.
    #[test]
    fn the_front_visible_profile_gives_its_fill_to_the_last_shape() {
        for (first, second, fill, visible) in [
            (true, true, 2, true),
            (true, false, 1, true),
            (false, true, 2, true),
            (false, false, 2, false),
        ] {
            let (mut s, mut ids) = (Geometry::default(), Ids::default());
            let [c, h1, h2] = [9.0, 3.0, 2.0].map(|r| circle(&mut s, &mut ids, 0.0, 0.0, r));
            for (hole, shown, colour) in [(h1, first, 1), (h2, second, 2)] {
                let (p, _) = s.create_profile(&mut ids, &[c, hole]).unwrap();
                let p = s.element_mut(p).unwrap();
                (p.fill, p.visible) = (Some([colour; 4]), shown);
            }
            s.delete_elements(&mut crate::Ids::default(), &[h1, h2].into())
                .unwrap();
            assert_eq!(s.elements.len(), 1);
            let e = s.element(c).unwrap();
            assert_eq!((e.fill, e.visible), (Some([fill; 4]), visible));
        }
    }

    /// Spec 031, FR-004 and FR-006.
    #[test]
    fn one_line_is_no_profile_and_a_paste_with_a_filled_line_is_refused() {
        let (mut s, mut ids) = (Geometry::default(), Ids::default());
        let line = s.add_line(&mut ids, p(0.0, 0.0), p(5.0, 0.0)).unwrap();
        assert!(s.create_profile(&mut ids, &[line]).is_err());
        let mut copy = s.extract(&[line]);
        copy.elements[0].fill = Some([1, 2, 3, 4]);
        let before = (s.clone(), ids.clone());
        assert!(s.insert(&mut ids, &copy).is_err());
        assert_eq!((s, ids), before);
    }
}
