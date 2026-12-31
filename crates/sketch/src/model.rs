//! The sketch model: ids, shared points, elements, constraints and projections
//! (`specs/004-datamodel-and-file-operations/data-model.md`, L1).
use crate::connect::SAME_LINE;
use crate::{Constraint, ConstraintKind, Entity, LineEnd, SketchError, check_refs};
use serde::{Deserialize, Serialize};
use sketchanova_geom::Point;
use std::collections::{BTreeMap, BTreeSet};

/// The identity of a part. Unique in one project, and it does not change (spec FR-004).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub u64);

/// The id source of a project. Ids never repeat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ids {
    pub next: u64,
}

impl Default for Ids {
    fn default() -> Self {
        Self { next: 1 }
    }
}

impl Ids {
    pub fn fresh(&mut self) -> Id {
        let id = Id(self.next);
        self.next += 1;
        id
    }
}

/// Colours are unmultiplied sRGBA so the model needs no UI crate.
pub type Rgba = [u8; 4];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub stroke_mm: f32,
    pub stroke: Rgba,
    /// Construction geometry helps constrain but is not exported.
    pub construction: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            stroke_mm: 0.35,
            stroke: [30, 34, 40, 255],
            construction: false,
        }
    }
}

/// A position that elements and constraints of one sketch share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPoint {
    pub id: Id,
    pub pos: Point,
    /// `Some(projection id)`: projected, read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Id>,
}

/// The geometry of an element, by point references.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Shape {
    Point {
        p: Id,
    },
    Line {
        a: Id,
        b: Id,
    },
    Circle {
        center: Id,
        radius: f64,
    },
    /// Counter-clockwise from `start` to `end`. The radius is |start − centre|; `end` gives only
    /// the end angle (research D4).
    Arc {
        center: Id,
        start: Id,
        end: Id,
    },
    /// Regular polygon inscribed in a circle. Its corners are not shared points.
    Polygon {
        center: Id,
        radius: f64,
        sides: u32,
        rotation_deg: f64,
    },
    /// A composed profile: an area from other elements. They stay independent; the loops follow
    /// from their common ends (spec 019).
    Profile {
        elements: Vec<Id>,
    },
}

impl Shape {
    /// The points that the shape refers to.
    pub fn points(&self) -> Vec<Id> {
        match *self {
            Shape::Point { p } => vec![p],
            Shape::Line { a, b } => vec![a, b],
            Shape::Circle { center, .. } | Shape::Polygon { center, .. } => vec![center],
            Shape::Arc { center, start, end } => vec![center, start, end],
            Shape::Profile { .. } => Vec::new(),
        }
    }

    /// A copy with other points, in [`Shape::points`] order. `None` if the count is wrong.
    pub fn with_points(&self, ids: &[Id]) -> Option<Shape> {
        let mut s = self.clone();
        match (&mut s, ids) {
            (Shape::Point { p }, &[q]) => *p = q,
            (Shape::Line { a, b }, &[x, y]) => (*a, *b) = (x, y),
            (Shape::Circle { center, .. } | Shape::Polygon { center, .. }, &[c]) => *center = c,
            (Shape::Arc { center, start, end }, &[c, x, y]) => (*center, *start, *end) = (c, x, y),
            (Shape::Profile { .. }, &[]) => {}
            _ => return None,
        }
        Some(s)
    }

    /// True if the shape has an area without other elements (spec 031, FR-002).
    pub const fn is_closed(&self) -> bool {
        matches!(self, Shape::Circle { .. } | Shape::Polygon { .. })
    }

    /// The value rules: radius > 0, sides >= 3, finite rotation (data-model.md, `Shape`).
    pub fn check_values(&self) -> Result<(), SketchError> {
        match *self {
            Shape::Circle { radius, .. } | Shape::Polygon { radius, .. }
                if !radius.is_finite() || radius <= 0.0 =>
            {
                Err(SketchError::BadValue(
                    "A radius must be a number of more than 0 mm.",
                ))
            }
            Shape::Polygon { sides, .. } if sides < 3 => Err(SketchError::BadValue(
                "A polygon must have 3 or more sides.",
            )),
            Shape::Polygon { rotation_deg, .. } if !rotation_deg.is_finite() => {
                Err(SketchError::BadValue("A rotation must be a number."))
            }
            _ => Ok(()),
        }
    }

    pub const fn kind(&self) -> &'static str {
        match self {
            Shape::Point { .. } => "Point",
            Shape::Line { .. } => "Line",
            Shape::Circle { .. } => "Circle",
            Shape::Arc { .. } => "Arc",
            Shape::Polygon { .. } => "Polygon",
            Shape::Profile { .. } => "Profile",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    pub id: Id,
    pub name: String,
    pub shape: Shape,
    pub style: Style,
    pub visible: bool,
    pub locked: bool,
    /// `Some(projection id)`: projected, read-only, not selectable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Id>,
    /// The fill of an area. Only closed shapes and composed profiles have one (spec 031).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Rgba>,
}

/// A reference from a constraint or a projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ref {
    Point(Id),
    Element(Id),
}

/// Read-only geometry in this sketch that copies a point or a line of a different sketch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    pub id: Id,
    pub source_sketch: Id,
    pub source: Ref,
    /// The source is gone. The geometry keeps its last position.
    pub lost: bool,
}

/// The geometry of one sketch. All lists are in drawing order.
/// shortcut: linear search by id for elements, add an id index when a page holds more than 100 000 elements.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    pub points: Vec<SketchPoint>,
    pub elements: Vec<Element>,
    pub constraints: Vec<Constraint>,
    pub projections: Vec<Projection>,
}

fn finite(p: Point) -> Result<(), SketchError> {
    if p.x.is_finite() && p.y.is_finite() {
        Ok(())
    } else {
        Err(SketchError::BadValue("A position must be a number."))
    }
}

/// Calculates the centre and the direction of the arc from `start` through `third` to `end`.
/// Returns `true` for a counter-clockwise arc and `None` if `third` is within [`crate::SAME_MM`]
/// of the line through `start` and `end`.
pub fn arc_through(start: Point, end: Point, third: Point) -> Option<(Point, bool)> {
    finite(start).ok()?;
    finite(end).ok()?;
    finite(third).ok()?;
    let chord = start.distance(end);
    if chord <= crate::SAME_MM
        || start.distance(third) <= crate::SAME_MM
        || end.distance(third) <= crate::SAME_MM
    {
        return None;
    }
    let (ux, uy) = (end.x - start.x, end.y - start.y);
    let (vx, vy) = (third.x - start.x, third.y - start.y);
    let cross = ux * vy - uy * vx;
    if cross.abs() / chord <= crate::SAME_MM {
        return None;
    }
    let (zx, zy) = (third.x - end.x, third.y - end.y);
    let k = (vx * zx + vy * zy) / (2.0 * cross);
    let center = Point::new(
        (start.x + end.x) / 2.0 - uy * k,
        (start.y + end.y) / 2.0 + ux * k,
    );
    finite(center).ok()?;
    let radius = center.distance(start);
    if (radius - center.distance(end)).abs() > crate::SAME_MM
        || (radius - center.distance(third)).abs() > crate::SAME_MM
    {
        return None;
    }
    let counter_clockwise = cross < 0.0;
    let (s, e) = if counter_clockwise {
        (start, end)
    } else {
        (end, start)
    };
    let angle = |q: Point| (q.y - center.y).atan2(q.x - center.x).to_degrees();
    let sweep = (angle(e) - angle(s)).rem_euclid(360.0);
    (1e-9..360.0)
        .contains(&sweep)
        .then_some((center, counter_clockwise))
}

impl Geometry {
    /// Points are added with increasing ids, so the binary search finds them. The linear search
    /// is for a file with a different sequence.
    pub fn point(&self, id: Id) -> Option<&SketchPoint> {
        match self.points.binary_search_by_key(&id, |p| p.id) {
            Ok(i) => self.points.get(i),
            Err(_) => self.points.iter().find(|p| p.id == id),
        }
    }

    /// As [`Geometry::point`]. Change the position only with [`Geometry::move_points`].
    pub(crate) fn point_mut(&mut self, id: Id) -> Option<&mut SketchPoint> {
        let at = match self.points.binary_search_by_key(&id, |p| p.id) {
            Ok(i) => i,
            Err(_) => self.points.iter().position(|p| p.id == id)?,
        };
        self.points.get_mut(at)
    }

    pub fn element(&self, id: Id) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }

    /// For name, style and states. Change the shape only with [`Geometry::set_shape`].
    pub fn element_mut(&mut self, id: Id) -> Option<&mut Element> {
        self.elements.iter_mut().find(|e| e.id == id)
    }

    pub fn constraint(&self, id: Id) -> Option<&Constraint> {
        self.constraints.iter().find(|c| c.id == id)
    }

    /// The element with the positions of its points (research D3). A profile has no geometry of
    /// its own.
    pub fn resolve(&self, e: &Element) -> Option<Entity> {
        let p = |id| self.point(id).map(|p| p.pos);
        Some(match e.shape {
            Shape::Point { p: id } => Entity::Point(p(id)?),
            Shape::Line { a, b } => Entity::Line { a: p(a)?, b: p(b)? },
            Shape::Circle { center, radius } => Entity::Circle {
                center: p(center)?,
                radius,
            },
            Shape::Arc { center, start, end } => {
                let (c, s, t) = (p(center)?, p(start)?, p(end)?);
                let angle = |q: Point| (q.y - c.y).atan2(q.x - c.x).to_degrees();
                let start_deg = angle(s);
                let mut sweep_deg = (angle(t) - start_deg).rem_euclid(360.0);
                if sweep_deg < 1e-9 {
                    sweep_deg = 360.0;
                }
                Entity::Arc {
                    center: c,
                    radius: c.distance(s),
                    start_deg,
                    sweep_deg,
                }
            }
            Shape::Polygon {
                center,
                radius,
                sides,
                rotation_deg,
            } => Entity::Polygon {
                center: p(center)?,
                radius,
                sides,
                rotation_deg,
            },
            Shape::Profile { .. } => return None,
        })
    }

    /// The shape rules (data-model.md, `Shape`).
    pub(crate) fn check_shape(&self, shape: &Shape) -> Result<(), SketchError> {
        if let Shape::Profile { elements, .. } = shape {
            return self.check_members(elements);
        }
        let points = shape.points();
        for (i, &id) in points.iter().enumerate() {
            match self.point(id) {
                None => return Err(SketchError::UnknownRef(Ref::Point(id))),
                // Constraints bind projected points; elements do not own them (FR-021).
                Some(p) if p.link.is_some() => return Err(SketchError::ReadOnly(id)),
                Some(_) => {}
            }
            if points[..i].contains(&id) {
                return Err(SketchError::BadValue(
                    "An element cannot use the same point two times.",
                ));
            }
        }
        shape.check_values()
    }

    /// Adds a free point. An element or a constraint can then use it.
    pub fn add_point(&mut self, ids: &mut Ids, pos: Point) -> Result<Id, SketchError> {
        finite(pos)?;
        let id = ids.fresh();
        self.points.push(SketchPoint {
            id,
            pos,
            link: None,
        });
        Ok(id)
    }

    pub(crate) fn line_position(&self, end: LineEnd) -> Result<Point, SketchError> {
        let p = match end {
            LineEnd::New(p) => p,
            LineEnd::Shared(id) => self.point(id).ok_or(SketchError::NotFound(id))?.pos,
        };
        finite(p)?;
        Ok(p)
    }

    /// Adds a line as one change. An end is a new point or a point of the sketch.
    pub fn add_line(
        &mut self,
        ids: &mut Ids,
        a: impl Into<LineEnd>,
        b: impl Into<LineEnd>,
    ) -> Result<Id, SketchError> {
        let ends = [a.into(), b.into()];
        if self.line_position(ends[0])? == self.line_position(ends[1])? {
            return Err(SketchError::BadValue(
                "The line needs two different points.",
            ));
        }
        if let [LineEnd::Shared(a), LineEnd::Shared(b)] = ends
            && self.line_between(a, b).is_some()
        {
            return Err(SAME_LINE);
        }
        ids.next.checked_add(3).ok_or(SketchError::BadValue(
            "The project has no space for three new IDs.",
        ))?;

        let (mut next, old_points) = (ids.clone(), self.points.len());
        let mut end = |end| match end {
            LineEnd::New(p) => self.add_point(&mut next, p),
            LineEnd::Shared(id) => Ok(id),
        };
        let line = end(ends[0])
            .and_then(|a| Ok((a, end(ends[1])?)))
            .and_then(|(a, b)| {
                self.add_element(&mut next, self.next_name("Line"), Shape::Line { a, b })
            });
        match line {
            Ok(_) => *ids = next,
            Err(_) => self.points.truncate(old_points),
        }
        line
    }

    /// Adds four lines, their axis constraints and one composed profile as one change.
    pub fn add_rectangle(
        &mut self,
        ids: &mut Ids,
        a: impl Into<LineEnd>,
        c: impl Into<LineEnd>,
    ) -> Result<Id, SketchError> {
        use ConstraintKind::{Horizontal, Vertical};
        use LineEnd::{New, Shared};
        let (a, c) = (a.into(), c.into());
        let (p, q) = (self.line_position(a)?, self.line_position(c)?);
        if (p.x - q.x).abs() <= crate::SAME_MM || (p.y - q.y).abs() <= crate::SAME_MM {
            return Err(SketchError::BadValue(
                "The width and height must each exceed 0.001 mm.",
            ));
        }
        // Four points, four lines, four constraints and one profile.
        ids.next.checked_add(13).ok_or(SketchError::BadValue(
            "The project has no space for a rectangle.",
        ))?;
        let (mut new_ids, mut next) = (ids.clone(), self.clone());
        let mut side = |start, end, kind| {
            let id = next.add_line(&mut new_ids, start, end)?;
            next.add_constraint(&mut new_ids, kind, vec![Ref::Element(id)])?;
            let ends = next
                .element(id)
                .and_then(|e| e.shape.ends())
                .ok_or(SketchError::NotFound(id))?;
            Ok::<_, SketchError>((id, ends.map(Shared)))
        };
        let (ab, [first, b]) = side(a, New(Point::new(q.x, p.y)), Horizontal)?;
        let (bc, [_, third]) = side(b, c, Vertical)?;
        let (cd, [_, d]) = side(third, New(Point::new(p.x, q.y)), Horizontal)?;
        let (da, _) = side(d, first, Vertical)?;
        let (profile, _) = next.create_profile(&mut new_ids, &[ab, bc, cd, da])?;
        next.element_mut(profile)
            .ok_or(SketchError::NotFound(profile))?
            .name = next.next_name("Rectangle");
        (*ids, *self) = (new_ids, next);
        Ok(profile)
    }

    /// Adds a circle with its own centre point. A shared `center` gives the position, and a
    /// Coincident constraint connects the two points (spec 030, FR-012).
    pub fn add_circle(
        &mut self,
        ids: &mut Ids,
        center: impl Into<LineEnd>,
        radius: f64,
    ) -> Result<Id, SketchError> {
        let (at, on) = match center.into() {
            LineEnd::New(p) => (p, None),
            LineEnd::Shared(id) => {
                let point = self.point(id).ok_or(SketchError::NotFound(id))?;
                (point.pos, Some(id))
            }
        };
        ids.next.checked_add(3).ok_or(SketchError::BadValue(
            "The project has no space for three new IDs.",
        ))?;
        let (mut new_ids, mut next) = (ids.clone(), self.clone());
        let center = next.add_point(&mut new_ids, at)?;
        let circle = next.add_element(
            &mut new_ids,
            next.next_name("Circle"),
            Shape::Circle { center, radius },
        )?;
        if let Some(on) = on {
            let refs = vec![Ref::Point(center), Ref::Point(on)];
            next.add_constraint(&mut new_ids, ConstraintKind::Coincident, refs)?;
        }
        (*ids, *self) = (new_ids, next);
        Ok(circle)
    }

    /// Adds a counter-clockwise arc with its own centre point. A shared `center` gives the
    /// position and a Coincident constraint. A shared `start` or `end` uses the point again.
    pub fn add_arc(
        &mut self,
        ids: &mut Ids,
        center: impl Into<LineEnd>,
        start: impl Into<LineEnd>,
        end: impl Into<LineEnd>,
    ) -> Result<Id, SketchError> {
        let (center, start, end) = (center.into(), start.into(), end.into());
        let (c_pos, on) = match center {
            LineEnd::New(p) => {
                finite(p)?;
                (p, None)
            }
            LineEnd::Shared(id) => {
                let point = self.point(id).ok_or(SketchError::NotFound(id))?;
                finite(point.pos)?;
                (point.pos, Some(id))
            }
        };
        let s_pos = self.line_position(start)?;
        let e_pos = self.line_position(end)?;
        if c_pos.distance(s_pos) <= crate::SAME_MM
            || c_pos.distance(e_pos) <= crate::SAME_MM
            || s_pos.distance(e_pos) <= crate::SAME_MM
        {
            return Err(SketchError::BadValue(
                "An arc needs a centre and two different end points.",
            ));
        }
        // Up to three new points, one arc and one constraint.
        ids.next.checked_add(5).ok_or(SketchError::BadValue(
            "The project has no space for an arc.",
        ))?;
        let (mut new_ids, mut next) = (ids.clone(), self.clone());
        let center_id = next.add_point(&mut new_ids, c_pos)?;
        let mut end_point = |end| match end {
            LineEnd::New(p) => next.add_point(&mut new_ids, p),
            LineEnd::Shared(id) => Ok(id),
        };
        let start_id = end_point(start)?;
        let end_id = end_point(end)?;
        let shape = Shape::Arc {
            center: center_id,
            start: start_id,
            end: end_id,
        };
        next.check_arc(&shape)?;
        let arc = next.add_element(&mut new_ids, next.next_name("Arc"), shape)?;
        if !matches!(
            next.element(arc).and_then(|e| next.resolve(e)),
            Some(Entity::Arc { sweep_deg, .. }) if sweep_deg < 360.0
        ) {
            return Err(SketchError::BadValue(
                "The angle of an arc must be less than 360 degrees.",
            ));
        }
        if let Some(on) = on {
            let refs = vec![Ref::Point(center_id), Ref::Point(on)];
            next.add_constraint(&mut new_ids, ConstraintKind::Coincident, refs)?;
        }
        (*ids, *self) = (new_ids, next);
        Ok(arc)
    }

    pub fn numbered_name(name: &str) -> Option<(&str, u64)> {
        let (base, digits) = name.rsplit_once(' ')?;
        if digits.starts_with('0') || !digits.bytes().all(|d| d.is_ascii_digit()) {
            return None;
        }
        Some((base, digits.parse().ok()?))
    }

    pub(crate) fn next_number(&self, base: &str) -> u128 {
        let last = self
            .elements
            .iter()
            .filter_map(|e| Self::numbered_name(&e.name))
            .filter_map(|(name, n)| (name == base).then_some(n))
            .max()
            .unwrap_or_default();
        u128::from(last) + 1
    }

    pub(crate) fn take_name(&self, base: &str, number: &mut u128) -> String {
        loop {
            let name = format!("{base} {number}");
            let in_range = *number <= u128::from(u64::MAX);
            *number += 1;
            // An oversized suffix does not set the maximum, but its name can exist.
            if in_range || !self.elements.iter().any(|e| e.name == name) {
                return name;
            }
        }
    }

    pub fn next_name(&self, base: &str) -> String {
        self.take_name(base, &mut self.next_number(base))
    }

    pub fn add_element(
        &mut self,
        ids: &mut Ids,
        name: impl Into<String>,
        shape: Shape,
    ) -> Result<Id, SketchError> {
        self.check_shape(&shape)?;
        let id = ids.fresh();
        self.elements.push(Element {
            id,
            name: name.into(),
            shape,
            style: Style::default(),
            visible: true,
            locked: false,
            link: None,
            fill: None,
        });
        Ok(id)
    }

    pub fn add_constraint(
        &mut self,
        ids: &mut Ids,
        kind: ConstraintKind,
        refs: Vec<Ref>,
    ) -> Result<Id, SketchError> {
        kind.check_value()?;
        check_refs(&kind, &refs, self)?;
        let id = ids.fresh();
        self.constraints.push(Constraint {
            derived: false,
            id,
            kind,
            refs,
            place: None,
        });
        Ok(id)
    }

    /// Moves a shared point: all elements that use it change, and connected arcs follow
    /// ([`Geometry::move_points`]). Active constraints apply.
    pub fn move_point(&mut self, id: Id, pos: Point) -> Result<(), SketchError> {
        self.move_points(&[(id, pos)])
    }

    /// Changes the shape of an element (radius, sides, rotation, or other points), with the shape
    /// rules. Projected elements are refused.
    pub fn set_shape(&mut self, id: Id, shape: Shape) -> Result<(), SketchError> {
        self.check_shape(&shape)?;
        if self.constraints.iter().any(|c| {
            matches!(c.kind, ConstraintKind::Polygon { .. }) && c.refs.contains(&Ref::Element(id))
        }) && self
            .element(id)
            .is_some_and(|e| e.shape.points() != shape.points())
        {
            return Err(SketchError::BadValue(
                "Use Separate to change a polygon connection.",
            ));
        }
        let e = self.element_mut(id).ok_or(SketchError::NotFound(id))?;
        if e.link.is_some() {
            return Err(SketchError::ReadOnly(id));
        }
        if e.shape.kind() != shape.kind() {
            return Err(SketchError::BadValue(
                "The type of an element cannot change.",
            ));
        }
        if let (
            Shape::Circle {
                center: old,
                radius: before,
            },
            Shape::Circle { center, radius },
        ) = (&e.shape, &shape)
            && old == center
            && before != radius
        {
            let rules = crate::solver::active(self);
            let sized = self.constraints.iter().find(|c| {
                rules.contains(&c.id)
                    && c.refs.contains(&Ref::Element(id))
                    && matches!(c.kind, ConstraintKind::Radius(v) if (v - radius).abs() > 1e-6)
            });
            if let Some(c) = sized {
                return Err(SketchError::Refused(format!(
                    "The dimension {} controls this radius.",
                    crate::solver::names(self, &BTreeSet::from([c.id])).join(", ")
                )));
            }
            if self
                .constraints
                .iter()
                .any(|c| rules.contains(&c.id) && c.refs.contains(&Ref::Element(id)))
            {
                let value = [(crate::solver::Var::Radius(id), *radius)];
                return crate::solver::settle(self, &rules, &[], &value, &[Ref::Point(*center)])
                    .or_else(|_| crate::solver::settle(self, &rules, &[], &value, &[]));
            }
        }
        let e = self.element_mut(id).ok_or(SketchError::NotFound(id))?;
        let old = std::mem::replace(&mut e.shape, shape.clone());
        // The new ends must agree with the arc and with each profile of the element.
        let profiles = self
            .profiles_of(id)
            .map(|p| self.check_members(p.members()));
        let result: Result<(), _> = profiles.chain([self.check_arc(&shape)]).collect();
        if result.is_err()
            && let Some(e) = self.element_mut(id)
        {
            e.shape = old;
        }
        result
    }

    /// Deletes an element. A profile goes away alone; its elements stay. Else also deletes the
    /// constraints that refer to it, then those of its points that
    /// nothing else uses, with their constraints (spec FR-009, FR-016).
    pub fn delete_element(&mut self, next: &mut Ids, id: Id) -> Result<(), SketchError> {
        self.delete_elements(next, &BTreeSet::from([id]))
    }

    /// As [`Geometry::delete_element`] for many elements. On an error, the sketch stays the same.
    pub fn delete_elements(
        &mut self,
        allocator: &mut Ids,
        ids: &BTreeSet<Id>,
    ) -> Result<(), SketchError> {
        let mut next = self.clone();
        let mut gone = ids.clone();
        self.include_polygon_circles(&mut gone);
        next.delete_in(&gone)?;
        next.release_last_shapes()?;
        let mut new_ids = allocator.clone();
        next.release_parts(&mut new_ids, self, &gone)?;
        *allocator = new_ids;
        *self = next;
        Ok(())
    }

    pub fn dissolve_profile(&mut self, id: Id) -> Result<(), SketchError> {
        if !self.element(id).is_some_and(|e| e.is_composed()) {
            return Err(SketchError::NotFound(id));
        }
        self.delete_in(&BTreeSet::from([id]))
    }

    fn delete_in(&mut self, ids: &BTreeSet<Id>) -> Result<(), SketchError> {
        let mut candidates = BTreeSet::new();
        let mut missing = ids.clone();
        for e in self.elements.iter().filter(|e| ids.contains(&e.id)) {
            missing.remove(&e.id);
            if e.link.is_some() {
                return Err(SketchError::ReadOnly(e.id));
            }
            if e.is_composed() && e.locked {
                return Err(SketchError::BadValue("The profile is locked."));
            }
            candidates.extend(e.shape.points());
        }
        if let Some(&id) = missing.first() {
            return Err(SketchError::NotFound(id));
        }
        self.elements.retain(|e| !ids.contains(&e.id));
        self.drop_members(ids);
        for e in &self.elements {
            for p in e.shape.points() {
                candidates.remove(&p);
            }
        }
        self.points.retain(|p| !candidates.contains(&p.id));
        self.constraints.retain(|c| {
            !c.refs.iter().any(|r| match r {
                Ref::Element(e) => ids.contains(e),
                Ref::Point(p) => candidates.contains(p),
            })
        });
        Ok(())
    }

    /// Moves one row ([`Geometry::rows`]) to the pre-removal gap `index` among the rows. Projected
    /// elements and elements of a profile stay at their indices. Returns `Ok(false)` if the order does not change.
    pub fn reorder_element(&mut self, id: Id, index: usize) -> Result<bool, SketchError> {
        let Some(element) = self.element(id) else {
            return Err(SketchError::NotFound(id));
        };
        if element.link.is_some() {
            return Err(SketchError::ReadOnly(id));
        }
        let rows: BTreeSet<Id> = self.rows().into_iter().collect();
        let listed_slots: Vec<usize> = self
            .elements
            .iter()
            .enumerate()
            .filter_map(|(slot, item)| rows.contains(&item.id).then_some(slot))
            .collect();
        if index > listed_slots.len() {
            return Err(SketchError::BadValue(
                "The target element position is out of range.",
            ));
        }
        let Some(from) = listed_slots
            .iter()
            .position(|&slot| self.elements[slot].id == id)
        else {
            return Err(SketchError::NotFound(id));
        };
        let dest = if index > from { index - 1 } else { index };
        if dest == from {
            return Ok(false);
        }
        if dest > from {
            for pos in from..dest {
                self.elements.swap(listed_slots[pos], listed_slots[pos + 1]);
            }
        } else {
            for pos in (dest..from).rev() {
                self.elements.swap(listed_slots[pos], listed_slots[pos + 1]);
            }
        }
        Ok(true)
    }

    /// Adds a projection with its read-only parts: one point for each position in `at`, and
    /// for an element source a copy of `shape` named `name` that uses these points
    /// (data-model.md, `Projection`; research D16). The page checks the source and the cycle rules.
    pub fn add_projection(
        &mut self,
        ids: &mut Ids,
        source_sketch: Id,
        source: Ref,
        at: &[Point],
        shape: Option<&Shape>,
        name: impl Into<String>,
    ) -> Result<Id, SketchError> {
        let wrong = SketchError::BadValue("The projected geometry does not agree with its source.");
        let count = shape.map_or(1, |s| s.points().len());
        if at.len() != count {
            return Err(wrong);
        }
        for &p in at {
            finite(p)?;
        }
        let id = ids.fresh();
        let points: Vec<Id> = at
            .iter()
            .map(|&pos| {
                let pid = ids.fresh();
                self.points.push(SketchPoint {
                    id: pid,
                    pos,
                    link: Some(id),
                });
                pid
            })
            .collect();
        if let Some(shape) = shape {
            let shape = shape.with_points(&points).ok_or(wrong)?;
            self.elements.push(Element {
                id: ids.fresh(),
                name: name.into(),
                shape,
                style: Style::default(),
                visible: true,
                locked: false,
                link: Some(id),
                fill: None,
            });
        }
        self.projections.push(Projection {
            id,
            source_sketch,
            source,
            lost: false,
        });
        Ok(id)
    }

    /// The owned points of a projection, in source order ([`Shape::points`] of its element).
    pub fn projection_points(&self, id: Id) -> Vec<Id> {
        match self.elements.iter().find(|e| e.link == Some(id)) {
            Some(e) => e.shape.points(),
            _ => self
                .points
                .iter()
                .filter(|p| p.link == Some(id))
                .map(|p| p.id)
                .collect(),
        }
    }

    /// Copies the source positions and shape values (radius, sides, rotation) into a
    /// projection. `None`, or a source that no longer agrees with the copy, marks it lost.
    /// Returns true if a position, a value or the lost state changed. `moved` gets the points with
    /// a new position, for [`Geometry::follow_projected`].
    pub fn update_projection(
        &mut self,
        id: Id,
        at: Option<(&[Point], Option<&Shape>)>,
        moved: &mut Vec<(Id, Point)>,
    ) -> bool {
        let owned = self.projection_points(id);
        let shape = match at {
            Some((pos, src)) if pos.len() == owned.len() => match src {
                None => Some(None),
                Some(src) => src.with_points(&owned).map(Some),
            },
            _ => None,
        };
        let lost = shape.is_none();
        let Some(pr) = self.projections.iter_mut().find(|p| p.id == id) else {
            return false;
        };
        let mut changed = pr.lost != lost;
        pr.lost = lost;
        if let Some(Some(shape)) = shape
            && let Some(e) = self.elements.iter_mut().find(|e| e.link == Some(id))
            && e.shape != shape
        {
            e.shape = shape;
            changed = true;
            // A radius change can move a follower without a centre change.
            if let Some(&p) = owned.first()
                && let Some(point) = self.point(p)
            {
                moved.push((p, point.pos));
            }
        }
        let positions = if lost {
            &[][..]
        } else {
            at.map_or(&[][..], |(p, _)| p)
        };
        for (pid, &pos) in owned.iter().zip(positions) {
            if let Some(p) = self.points.iter_mut().find(|p| p.id == *pid)
                && p.pos != pos
            {
                p.pos = pos;
                changed = true;
                moved.push((*pid, pos));
            }
        }
        changed
    }

    /// Removes a projection, its parts, and the constraints that bind them (US3 scenario 7).
    pub fn remove_projection(&mut self, id: Id) -> Result<(), SketchError> {
        if !self.projections.iter().any(|p| p.id == id) {
            return Err(SketchError::NotFound(id));
        }
        let gone: Vec<Ref> = self
            .points
            .iter()
            .filter(|p| p.link == Some(id))
            .map(|p| Ref::Point(p.id))
            .chain(
                self.elements
                    .iter()
                    .filter(|e| e.link == Some(id))
                    .map(|e| Ref::Element(e.id)),
            )
            .collect();
        self.projections.retain(|p| p.id != id);
        self.points.retain(|p| p.link != Some(id));
        self.elements.retain(|e| e.link != Some(id));
        self.constraints
            .retain(|c| !c.refs.iter().any(|r| gone.contains(r)));
        Ok(())
    }

    pub fn delete_constraint(&mut self, allocator: &mut Ids, id: Id) -> Result<(), SketchError> {
        if self
            .constraint(id)
            .is_some_and(|c| self.constraint_locked(c))
        {
            return Err(SketchError::BadValue(
                "A locked element uses this constraint.",
            ));
        }
        if self
            .constraint(id)
            .is_some_and(|c| matches!(c.kind, ConstraintKind::Polygon { .. }))
        {
            return self.release_polygon(allocator, id);
        }
        let before = self.constraints.len();
        self.constraints.retain(|c| c.id != id);
        if self.constraints.len() == before {
            return Err(SketchError::NotFound(id));
        }
        Ok(())
    }

    /// The elements and the constraints that refer directly to `r` (spec FR-017).
    pub fn users(&self, r: Ref) -> (Vec<Id>, Vec<Id>) {
        let elements = match r {
            Ref::Point(p) => self
                .elements
                .iter()
                .filter(|e| e.shape.points().contains(&p))
                .map(|e| e.id)
                .collect(),
            Ref::Element(_) => Vec::new(),
        };
        let constraints = self
            .constraints
            .iter()
            .filter(|c| c.refs.contains(&r))
            .map(|c| c.id)
            .collect();
        (elements, constraints)
    }

    /// Each element that uses a reference, once in draw order.
    pub fn elements_of_constraint(&self, c: &Constraint) -> Vec<&Element> {
        self.drawing()
            .into_iter()
            .map(|item| item.element)
            .filter(|e| {
                c.refs.iter().any(|r| match *r {
                    Ref::Element(id) => e.id == id,
                    Ref::Point(id) => e.shape.points().contains(&id),
                })
            })
            .collect()
    }

    /// The constraints of an element: those that refer to it or to one of its points.
    pub fn constraints_of(&self, id: Id) -> Vec<&Constraint> {
        let points = self
            .element(id)
            .map(|e| e.shape.points())
            .unwrap_or_default();
        self.constraints
            .iter()
            .filter(|c| {
                c.refs.iter().any(|r| match *r {
                    Ref::Element(e) => e == id,
                    Ref::Point(p) => points.contains(&p),
                })
            })
            .collect()
    }

    /// A name for a reference, for the user: the element name, or "<element> start" for a point.
    pub fn ref_name(&self, r: Ref) -> String {
        match r {
            Ref::Element(id) => self
                .element(id)
                .filter(|e| !e.name.trim().is_empty())
                .map_or_else(|| format!("#{}", id.0), |e| e.name.clone()),
            Ref::Point(p) => self
                .elements
                .iter()
                .find_map(|e| {
                    if e.name.trim().is_empty() {
                        return None;
                    }
                    let role = match e.shape {
                        Shape::Line { a, .. } if a == p => "start",
                        Shape::Line { b, .. } if b == p => "end",
                        Shape::Arc { start, .. } if start == p => "start",
                        Shape::Arc { end, .. } if end == p => "end",
                        Shape::Point { p: q } if q == p => return Some(e.name.clone()),
                        Shape::Circle { center, .. }
                        | Shape::Arc { center, .. }
                        | Shape::Polygon { center, .. }
                            if center == p =>
                        {
                            "centre"
                        }
                        _ => return None,
                    };
                    Some(format!("{} {role}", e.name))
                })
                .unwrap_or_else(|| format!("Point #{}", p.0)),
        }
    }
}

impl Geometry {
    /// A copy of the elements `ids` (a profile with its elements), the points that they use and the constraints that bind only
    /// copied parts. Projected elements do not come along (FR-028).
    pub fn extract(&self, ids: &[Id]) -> Geometry {
        let mut wanted: BTreeSet<Id> = ids.iter().copied().collect();
        for id in ids {
            wanted.extend(self.element(*id).into_iter().flat_map(Element::members));
        }
        self.include_polygon_circles(&mut wanted);
        let elements: Vec<Element> = self
            .elements
            .iter()
            .filter(|e| wanted.contains(&e.id) && e.link.is_none())
            .cloned()
            .collect();
        let used: BTreeSet<Id> = elements.iter().flat_map(|e| e.shape.points()).collect();
        let inside = |r: &Ref| match r {
            Ref::Point(p) => used.contains(p),
            Ref::Element(id) => elements.iter().any(|e| e.id == *id),
        };
        Geometry {
            points: self
                .points
                .iter()
                .filter(|p| used.contains(&p.id))
                .cloned()
                .collect(),
            constraints: self
                .constraints
                .iter()
                .filter(|c| c.refs.iter().all(inside))
                .cloned()
                .collect(),
            elements,
            projections: Vec::new(),
        }
    }

    /// Adds a copy of `copy` with fresh ids, at the same coordinates and in the same sequence,
    /// not linked to its source (FR-029, FR-030). All or nothing: a refused part leaves the
    /// sketch unchanged. The text can come from the clipboard, so each part is checked. Returns
    /// the new rows: the profiles, and the elements in no new profile.
    pub fn insert(&mut self, ids: &mut Ids, copy: &Geometry) -> Result<Vec<Id>, SketchError> {
        const DAMAGED: SketchError = SketchError::BadValue("The copied geometry is damaged.");
        let parts = copy.points.len() + copy.elements.len() + copy.constraints.len();
        ids.next
            .checked_add(parts as u64)
            .ok_or(SketchError::BadValue(
                "The project has no space for new IDs.",
            ))?;
        if !copy.projections.is_empty() {
            return Err(DAMAGED);
        }
        // An id is unique for all kinds of parts.
        let mut seen = BTreeSet::new();
        let all = copy.points.iter().map(|p| p.id);
        let all = all.chain(copy.elements.iter().map(|e| e.id));
        if !all
            .chain(copy.constraints.iter().map(|c| c.id))
            .all(|id| seen.insert(id))
        {
            return Err(DAMAGED);
        }
        let (mut next, mut new_ids) = (self.clone(), ids.clone());
        let mut points = BTreeMap::new();
        for p in &copy.points {
            let id = next.add_point(&mut new_ids, p.pos)?;
            points.insert(p.id, id);
            if p.link.is_some() {
                return Err(DAMAGED);
            }
        }
        let point = |p: &Id| {
            points
                .get(p)
                .copied()
                .ok_or(SketchError::UnknownRef(Ref::Point(*p)))
        };
        // First all ids, because a profile can come before its elements.
        let mut elements = BTreeMap::new();
        for e in &copy.elements {
            elements.insert(e.id, new_ids.fresh());
            // The file cannot hold a width that is not a number.
            let fill = e.fill.is_none() || e.can_fill();
            if e.link.is_some() || !e.style.stroke_mm.is_finite() || !fill {
                return Err(DAMAGED);
            }
        }
        let element = |e: &Id| {
            elements
                .get(e)
                .copied()
                .ok_or(SketchError::UnknownRef(Ref::Element(*e)))
        };
        let mut made = Vec::new();
        for e in &copy.elements {
            let at = e
                .shape
                .points()
                .iter()
                .map(point)
                .collect::<Result<Vec<_>, _>>()?;
            let mut shape = e.shape.with_points(&at).ok_or(DAMAGED)?;
            if let Shape::Profile { elements, .. } = &mut shape {
                *elements = elements.iter().map(element).collect::<Result<_, _>>()?;
            }
            let id = element(&e.id)?;
            next.elements.push(Element {
                id,
                shape,
                ..e.clone()
            });
            made.push(id);
        }
        for e in next.elements.iter().filter(|e| made.contains(&e.id)) {
            next.check_shape(&e.shape)?;
            next.check_arc(&e.shape)?;
        }
        for c in &copy.constraints {
            if c.derived && !c.kind.is_dimension() {
                return Err(DAMAGED);
            }
            if c.kind == ConstraintKind::Fixed && matches!(c.refs.as_slice(), [Ref::Point(_)]) {
                continue;
            }
            let refs = c
                .refs
                .iter()
                .map(|r| match r {
                    Ref::Point(p) => point(p).map(Ref::Point),
                    Ref::Element(e) => element(e).map(Ref::Element),
                })
                .collect::<Result<Vec<_>, _>>()?;
            next.add_constraint(&mut new_ids, c.kind.clone(), refs)?;
            if let Some(added) = next.constraints.last_mut() {
                added.place = c.place;
                added.derived = c.derived;
            }
        }
        let profiles = next.elements.iter().filter(|e| made.contains(&e.id));
        let members: BTreeSet<Id> = profiles.flat_map(|e| e.members().to_vec()).collect();
        made.retain(|id| !members.contains(id));
        *self = next;
        *ids = new_ids;
        Ok(made)
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn point_finds_each_id_in_any_sequence() {
        let point = |id| SketchPoint {
            id: Id(id),
            pos: Point::new(id as f64, 0.0),
            link: None,
        };
        for ids in [vec![1, 4, 7, 9], vec![9, 1, 7, 4], vec![4, 9, 1, 7]] {
            let geometry = Geometry {
                points: ids.iter().copied().map(point).collect(),
                ..Geometry::default()
            };
            for id in ids {
                assert_eq!(geometry.point(Id(id)), Some(&point(id)));
            }
            assert_eq!(geometry.point(Id(5)), None);
        }
    }

    #[test]
    fn rectangles_start_along_x_in_each_direction() {
        for (x, y) in [(40., 20.), (-40., 20.), (40., -20.), (-40., -20.)] {
            let (mut g, mut ids) = (Geometry::default(), Ids::default());
            let a = Point::default();
            let c = Point::new(x, y);
            let id = g.add_rectangle(&mut ids, a, c).unwrap();
            let profile = g.element(id).unwrap();
            assert_eq!(profile.name, "Rectangle 1");
            assert_eq!(profile.fill, None);
            assert_eq!(
                (
                    g.points.len(),
                    g.elements.len(),
                    g.constraints.len(),
                    profile.members().len()
                ),
                (4, 5, 4, 4)
            );
            let points = [a, Point::new(x, 0.), c, Point::new(0., y)];
            for (i, &line) in profile.members().iter().enumerate() {
                let ends = g.element(line).unwrap().shape.ends().unwrap();
                assert_eq!(
                    ends.map(|id| g.point(id).unwrap().pos),
                    [points[i], points[(i + 1) % 4]]
                );
                let rule = &g.constraints[i];
                assert_eq!(rule.refs, [Ref::Element(line)]);
                assert_eq!(
                    rule.kind,
                    if i % 2 == 0 {
                        ConstraintKind::Horizontal
                    } else {
                        ConstraintKind::Vertical
                    }
                );
                assert!(crate::solver::satisfied(&g, rule));
            }
        }
    }

    #[test]
    fn shared_corners_follow_a_line_and_another_rectangle() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        g.add_line(&mut ids, Point::new(-5., 0.), Point::default())
            .unwrap();
        let start = g.points[1].id;
        g.add_rectangle(&mut ids, LineEnd::Shared(start), Point::new(40., 20.))
            .unwrap();
        let joint = g.points[3].id;
        g.add_rectangle(&mut ids, LineEnd::Shared(joint), Point::new(80., 60.))
            .unwrap();
        assert_eq!(g.points.len(), 8);
        g.move_point(start, Point::new(5., 10.)).unwrap();
        assert_eq!(g.point(joint).unwrap().pos, Point::new(40., 20.));
        g.move_point(joint, Point::new(50., 30.)).unwrap();
        let expected = [
            (-5., 0.),
            (5., 10.),
            (50., 10.),
            (50., 30.),
            (5., 30.),
            (80., 30.),
            (80., 60.),
            (50., 60.),
        ];
        assert_eq!(
            g.points.iter().map(|p| p.pos).collect::<Vec<_>>(),
            expected.map(|(x, y)| Point::new(x, y))
        );
        assert!(
            g.constraints
                .iter()
                .all(|c| crate::solver::satisfied(&g, c))
        );
    }

    #[test]
    fn refused_rectangles_keep_the_geometry_and_ids() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        for end in [
            LineEnd::Shared(Id(999)),
            Point::new(0., 5.).into(),
            Point::new(5., crate::SAME_MM).into(),
            Point::new(5., 6.).into(),
        ] {
            if end == LineEnd::New(Point::new(5., 6.)) {
                ids.next = u64::MAX - 12;
            }
            let before = (g.clone(), ids.clone());
            assert!(g.add_rectangle(&mut ids, Point::default(), end).is_err());
            assert_eq!((&g, &ids), (&before.0, &before.1));
        }
    }

    #[test]
    fn add_line_publishes_all_three_records_or_none() {
        let mut geometry = Geometry::default();
        let mut ids = Ids::default();
        let a = Point::new(-1.25, 4.0);
        let b = Point::new(8.125, -3.0);
        assert_eq!(geometry.add_line(&mut ids, a, b), Ok(Id(3)));
        assert_eq!(ids.next, 4);
        assert_eq!(
            geometry.points,
            [
                SketchPoint {
                    id: Id(1),
                    pos: a,
                    link: None
                },
                SketchPoint {
                    id: Id(2),
                    pos: b,
                    link: None
                },
            ]
        );
        assert_eq!(
            geometry.elements,
            [Element {
                id: Id(3),
                name: "Line 1".into(),
                shape: Shape::Line { a: Id(1), b: Id(2) },
                style: Style::default(),
                visible: true,
                locked: false,
                link: None,
                fill: None,
            }]
        );

        for (next, end) in [
            (4, a),
            (4, Point::new(0.0, f64::NAN)),
            (4, Point::new(f64::INFINITY, 0.0)),
            (u64::MAX - 2, b),
        ] {
            ids.next = next;
            let before = geometry.clone();
            assert!(geometry.add_line(&mut ids, a, end).is_err());
            assert_eq!(geometry, before);
            assert_eq!(ids.next, next);
        }
    }

    use super::*;

    /// A square of four lines that share their corners.
    #[test]
    fn new_names_use_only_decimal_suffixes() {
        let (mut g, mut ids, _, _) = square();
        for (e, name) in g.elements.iter_mut().zip([
            "Line 2",
            "Line 06",
            "Line +8",
            "Line 99999999999999999999999",
        ]) {
            e.name = name.into();
        }
        g.elements[1].name = format!("Circle {}", u64::MAX);
        g.elements[2].name = format!("Circle {}", u128::from(u64::MAX) + 1);
        assert_eq!(
            g.next_name("Circle"),
            format!("Circle {}", u128::from(u64::MAX) + 2)
        );
        g.elements[1].name = "Line 06".into();
        g.elements[2].name = "Line +8".into();
        assert_eq!(g.next_name("Line"), "Line 3");
        let p = g
            .add_rectangle(&mut ids, Point::default(), Point::new(8., 9.))
            .unwrap();
        assert_eq!(g.element(p).unwrap().name, "Rectangle 1");
        assert_eq!(g.next_name("Line"), "Line 7");
        let c = g.add_circle(&mut ids, Point::default(), 1.).unwrap();
        assert_eq!(g.element(c).unwrap().name, "Circle 1");
    }

    #[test]
    fn a_shared_point_includes_both_lines_once() {
        let (g, mut ids, p, l) = square();
        let c = Constraint {
            derived: false,
            id: ids.fresh(),
            kind: ConstraintKind::Coincident,
            refs: vec![Ref::Point(p[1]), Ref::Element(l[0])],
            place: None,
        };
        assert_eq!(
            g.elements_of_constraint(&c)
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            [l[0], l[1]]
        );
    }

    fn square() -> (Geometry, Ids, [Id; 4], [Id; 4]) {
        let mut ids = Ids::default();
        let mut s = Geometry::default();
        let p = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]
            .map(|(x, y)| s.add_point(&mut ids, Point::new(x, y)).unwrap());
        let l = [0, 1, 2, 3].map(|i| {
            s.add_element(
                &mut ids,
                format!("L{i}"),
                Shape::Line {
                    a: p[i],
                    b: p[(i + 1) % 4],
                },
            )
            .unwrap()
        });
        (s, ids, p, l)
    }

    #[test]
    fn extract_and_insert_make_an_independent_copy() {
        let (mut s, mut ids, p, l) = square();
        // Bound only copied parts: comes along. Binds L3 too: stays behind.
        s.add_constraint(
            &mut ids,
            ConstraintKind::Horizontal,
            vec![Ref::Element(l[0])],
        )
        .unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Parallel,
            vec![Ref::Element(l[0]), Ref::Element(l[2])],
        )
        .unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Perpendicular,
            vec![Ref::Element(l[0]), Ref::Element(l[3])],
        )
        .unwrap();
        let copy = s.extract(&[l[0], l[1], l[2]]);
        assert_eq!(copy.elements.len(), 3);
        assert_eq!(copy.points.len(), 4);
        assert_eq!(copy.constraints.len(), 2);
        let mut target = Geometry::default();
        let first = target.insert(&mut ids, &copy).unwrap();
        let second = target.insert(&mut ids, &copy).unwrap();
        assert_eq!(target.elements.len(), 6);
        assert_eq!(target.constraints.len(), 4);
        // Fresh ids, independent copies.
        assert!(
            first
                .iter()
                .all(|id| !second.contains(id) && !l.contains(id))
        );
        // Coordinates stay, and the shared corner stays shared.
        let line = |id| target.element(id).unwrap().shape.clone();
        let (Shape::Line { a: a0, b: b0 }, Shape::Line { a: a1, .. }) =
            (line(first[0]), line(first[1]))
        else {
            unreachable!()
        };
        assert_eq!(b0, a1);
        assert_eq!(target.point(a0).unwrap().pos, s.point(p[0]).unwrap().pos);
        // A change of the source does not change the copy.
        s.move_point(p[0], Point::new(-5.0, 0.0)).unwrap();
        assert_eq!(target.point(a0).unwrap().pos, Point::new(0.0, 0.0));
    }

    #[test]
    fn projected_parts_do_not_come_along_and_bad_copies_are_refused() {
        let (mut s, mut ids, _, l) = square();
        let pid = s
            .add_projection(
                &mut ids,
                Id(999),
                Ref::Element(Id(998)),
                &[Point::new(0.0, 0.0), Point::new(1.0, 1.0)],
                Some(&Shape::Line { a: Id(1), b: Id(2) }),
                "p",
            )
            .unwrap();
        let projected = s.elements.iter().find(|e| e.link == Some(pid)).unwrap().id;
        let copy = s.extract(&[l[0], projected]);
        assert_eq!(copy.elements.len(), 1);
        assert!(copy.projections.is_empty());
        // A copy that refers to a missing point changes nothing.
        let mut bad = copy.clone();
        bad.points.clear();
        let before = s.clone();
        assert!(s.insert(&mut ids, &bad).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn resolve_each_shape() {
        let mut ids = Ids::default();
        let mut s = Geometry::default();
        let c = s.add_point(&mut ids, Point::new(0.0, 0.0)).unwrap();
        let a = s.add_point(&mut ids, Point::new(5.0, 0.0)).unwrap();
        let b = s.add_point(&mut ids, Point::new(0.0, 5.0)).unwrap();
        let arc = s
            .add_element(
                &mut ids,
                "arc",
                Shape::Arc {
                    center: c,
                    start: a,
                    end: b,
                },
            )
            .unwrap();
        let e = s.element(arc).unwrap().clone();
        assert_eq!(
            s.resolve(&e),
            Some(Entity::Arc {
                center: Point::new(0.0, 0.0),
                radius: 5.0,
                start_deg: 0.0,
                sweep_deg: 90.0
            })
        );
        // Clockwise points give the long way round: counter-clockwise from start to end.
        let back = s
            .add_element(
                &mut ids,
                "back",
                Shape::Arc {
                    center: c,
                    start: b,
                    end: a,
                },
            )
            .unwrap();
        let e = s.element(back).unwrap().clone();
        assert!(
            matches!(s.resolve(&e), Some(Entity::Arc { sweep_deg, .. }) if (sweep_deg - 270.0).abs() < 1e-9)
        );
        let line = s.add_element(&mut ids, "l", Shape::Line { a, b }).unwrap();
        let e = s.element(line).unwrap().clone();
        assert_eq!(
            s.resolve(&e),
            Some(Entity::Line {
                a: Point::new(5.0, 0.0),
                b: Point::new(0.0, 5.0)
            })
        );
        let poly = s
            .add_element(
                &mut ids,
                "p",
                Shape::Polygon {
                    center: c,
                    radius: 3.0,
                    sides: 6,
                    rotation_deg: 0.0,
                },
            )
            .unwrap();
        let e = s.element(poly).unwrap().clone();
        assert!(matches!(
            s.resolve(&e),
            Some(Entity::Polygon { sides: 6, .. })
        ));
    }

    #[test]
    fn bad_values_are_refused_and_change_nothing() {
        let (mut s, mut ids, p, _) = square();
        let before = s.clone();
        let bad = [
            Shape::Circle {
                center: p[0],
                radius: 0.0,
            },
            Shape::Circle {
                center: p[0],
                radius: f64::NAN,
            },
            Shape::Polygon {
                center: p[0],
                radius: 1.0,
                sides: 2,
                rotation_deg: 0.0,
            },
            Shape::Line { a: p[0], b: p[0] },
            Shape::Line {
                a: p[0],
                b: Id(999),
            },
        ];
        for shape in bad {
            assert!(s.add_element(&mut ids, "x", shape).is_err());
        }
        assert!(
            s.add_point(&mut ids, Point::new(f64::INFINITY, 0.0))
                .is_err()
        );
        assert!(s.move_point(p[0], Point::new(f64::NAN, 0.0)).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn ids_do_not_repeat() {
        let mut ids = Ids::default();
        let a = ids.fresh();
        assert_ne!(a, ids.fresh());
    }

    #[test]
    fn corner_move_changes_both_lines() {
        let (mut s, _, p, l) = square();
        s.move_point(p[1], Point::new(20.0, 0.0)).unwrap();
        let end = |id| match s.resolve(s.element(id).unwrap()) {
            Some(Entity::Line { a, b }) => (a, b),
            _ => unreachable!(),
        };
        assert_eq!(end(l[0]).1, Point::new(20.0, 0.0));
        assert_eq!(end(l[1]).0, Point::new(20.0, 0.0));
    }

    #[test]
    fn users_of_a_shared_point() {
        let (mut s, mut ids, p, l) = square();
        let c = s
            .add_constraint(&mut ids, ConstraintKind::Fixed, vec![Ref::Point(p[0])])
            .unwrap();
        let (elements, constraints) = s.users(Ref::Point(p[0]));
        assert_eq!(elements, vec![l[0], l[3]]);
        assert_eq!(constraints, vec![c]);
    }

    #[test]
    fn delete_keeps_shared_points_and_removes_unused_ones() {
        let (mut s, mut ids, p, l) = square();
        // A lone line: its points go away with it.
        let q = [
            s.add_point(&mut ids, Point::new(50.0, 0.0)).unwrap(),
            s.add_point(&mut ids, Point::new(60.0, 0.0)).unwrap(),
        ];
        let lone = s
            .add_element(&mut ids, "lone", Shape::Line { a: q[0], b: q[1] })
            .unwrap();
        let on_lone = s
            .add_constraint(
                &mut ids,
                ConstraintKind::Distance(10.0),
                vec![Ref::Point(q[0]), Ref::Point(q[1])],
            )
            .unwrap();
        let on_l0 = s
            .add_constraint(
                &mut ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(l[0])],
            )
            .unwrap();
        s.delete_element(&mut crate::Ids::default(), lone).unwrap();
        assert!(s.point(q[0]).is_none() && s.point(q[1]).is_none());
        assert!(s.constraint(on_lone).is_none());
        // One edge of the square: its corners stay, because the next edges use them.
        s.delete_element(&mut crate::Ids::default(), l[0]).unwrap();
        assert!(s.point(p[0]).is_some() && s.point(p[1]).is_some());
        assert!(s.constraint(on_l0).is_none());
        assert_eq!(s.elements.len(), 3);
    }

    #[test]
    fn refused_delete_and_move_leave_the_sketch_equal() {
        let (mut s, _, p, l) = square();
        s.points[0].link = Some(Id(500));
        s.elements[1].link = Some(Id(500));
        let before = s.clone();
        assert_eq!(
            s.move_point(p[0], Point::new(1.0, 1.0)),
            Err(SketchError::ReadOnly(p[0]))
        );
        assert_eq!(
            s.delete_element(&mut crate::Ids::default(), l[1]),
            Err(SketchError::ReadOnly(l[1]))
        );
        assert_eq!(
            s.delete_element(&mut crate::Ids::default(), Id(999)),
            Err(SketchError::NotFound(Id(999)))
        );
        assert_eq!(
            s.delete_constraint(&mut crate::Ids::default(), Id(999)),
            Err(SketchError::NotFound(Id(999)))
        );
        assert_eq!(s, before);
    }

    #[test]
    fn reorder_element_moves_front_middle_back_and_keeps_constraints() {
        let (mut s, mut ids, _, l) = square();
        let c1 = s
            .add_constraint(
                &mut ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(l[0])],
            )
            .unwrap();
        let c2 = s
            .add_constraint(
                &mut ids,
                ConstraintKind::Parallel,
                vec![Ref::Element(l[0]), Ref::Element(l[2])],
            )
            .unwrap();
        let constraints_before = s.constraints.clone();
        let points_before = s.points.clone();

        // Move the back element to the front.
        assert_eq!(s.reorder_element(l[0], 4), Ok(true));
        let order =
            |geometry: &Geometry| geometry.elements.iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(order(&s), vec![l[1], l[2], l[3], l[0]]);

        // Move the front element to the middle.
        assert_eq!(s.reorder_element(l[0], 1), Ok(true));
        assert_eq!(order(&s), vec![l[1], l[0], l[2], l[3]]);

        // Move a middle element to the back.
        assert_eq!(s.reorder_element(l[2], 0), Ok(true));
        assert_eq!(order(&s), vec![l[2], l[1], l[0], l[3]]);

        assert_eq!(s.constraints, constraints_before);
        assert_eq!(s.points, points_before);
        assert!(s.constraint(c1).is_some() && s.constraint(c2).is_some());
    }

    #[test]
    fn reorder_element_keeps_projected_indices_fixed() {
        let mut ids = Ids::default();
        let mut s = Geometry::default();
        let e0 = s
            .add_line(&mut ids, Point::new(0.0, 0.0), Point::new(10.0, 0.0))
            .unwrap();
        let p1_proj = s
            .add_projection(
                &mut ids,
                Id(900),
                Ref::Element(Id(901)),
                &[Point::new(0.0, 1.0), Point::new(10.0, 1.0)],
                Some(&Shape::Line { a: Id(1), b: Id(2) }),
                "Proj 1",
            )
            .unwrap();
        let e1 = s
            .add_line(&mut ids, Point::new(0.0, 2.0), Point::new(10.0, 2.0))
            .unwrap();
        let p2_proj = s
            .add_projection(
                &mut ids,
                Id(900),
                Ref::Element(Id(902)),
                &[Point::new(0.0, 3.0), Point::new(10.0, 3.0)],
                Some(&Shape::Line { a: Id(1), b: Id(2) }),
                "Proj 2",
            )
            .unwrap();
        let e2 = s
            .add_line(&mut ids, Point::new(0.0, 4.0), Point::new(10.0, 4.0))
            .unwrap();
        let p1 = s
            .elements
            .iter()
            .find(|e| e.link == Some(p1_proj))
            .unwrap()
            .id;
        let p2 = s
            .elements
            .iter()
            .find(|e| e.link == Some(p2_proj))
            .unwrap()
            .id;
        let order =
            |geometry: &Geometry| geometry.elements.iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(order(&s), vec![e0, p1, e1, p2, e2]);

        // Move e0 to the front among listed elements.
        assert_eq!(s.reorder_element(e0, 3), Ok(true));
        assert_eq!(order(&s), vec![e1, p1, e2, p2, e0]);

        // Move e0 back to the first listed slot.
        assert_eq!(s.reorder_element(e0, 0), Ok(true));
        assert_eq!(order(&s), vec![e0, p1, e1, p2, e2]);
    }

    #[test]
    fn reorder_element_handles_noops_and_errors_without_mutation() {
        let (mut s, mut ids, _, l) = square();
        let proj = s
            .add_projection(
                &mut ids,
                Id(999),
                Ref::Element(Id(998)),
                &[Point::new(0.0, 0.0), Point::new(1.0, 1.0)],
                Some(&Shape::Line { a: Id(1), b: Id(2) }),
                "Proj",
            )
            .unwrap();
        let proj_elem = s.elements.iter().find(|e| e.link == Some(proj)).unwrap().id;
        let before = s.clone();

        // Both adjacent gaps around the current listed position are no-ops.
        assert_eq!(s.reorder_element(l[1], 1), Ok(false));
        assert_eq!(s.reorder_element(l[1], 2), Ok(false));
        assert_eq!(s.reorder_element(l[0], 0), Ok(false));
        assert_eq!(s.reorder_element(l[3], 4), Ok(false));

        // Refusals leave the sketch unchanged.
        assert_eq!(
            s.reorder_element(proj_elem, 0),
            Err(SketchError::ReadOnly(proj_elem))
        );
        assert_eq!(
            s.reorder_element(Id(u64::MAX), 0),
            Err(SketchError::NotFound(Id(u64::MAX)))
        );
        assert_eq!(
            s.reorder_element(l[0], 5),
            Err(SketchError::BadValue(
                "The target element position is out of range."
            ))
        );
        assert_eq!(s, before);
    }

    #[test]
    fn arc_through_finds_both_sides_and_refuses_points_on_the_line() {
        let s = Point::new(0.0, 0.0);
        let e = Point::new(20.0, 0.0);
        assert_eq!(
            arc_through(s, e, Point::new(10.0, 10.0)),
            Some((Point::new(10.0, 0.0), false))
        );
        assert_eq!(
            arc_through(s, e, Point::new(10.0, -10.0)),
            Some((Point::new(10.0, 0.0), true))
        );
        // More than 180 degrees on both sides.
        let (c, ccw) = arc_through(
            Point::new(6.0, 8.0),
            Point::new(-6.0, 8.0),
            Point::new(0.0, -10.0),
        )
        .unwrap();
        assert!(c.distance(Point::default()) < 1e-9 && !ccw);
        let (c, ccw) = arc_through(
            Point::new(-6.0, 8.0),
            Point::new(6.0, 8.0),
            Point::new(0.0, -10.0),
        )
        .unwrap();
        assert!(c.distance(Point::default()) < 1e-9 && ccw);
        // Within 0.001 mm of a point or of the infinite line through start and end.
        for (a, b, t) in [
            (s, Point::new(crate::SAME_MM, 0.0), Point::new(0.0, 5.0)),
            (s, e, Point::new(0.0, crate::SAME_MM)),
            (s, e, Point::new(20.0, crate::SAME_MM)),
            (s, e, Point::new(10.0, crate::SAME_MM)),
            (s, e, Point::new(35.0, crate::SAME_MM)),
            (s, e, Point::new(-15.0, -crate::SAME_MM)),
            (s, e, Point::new(10.0, f64::NAN)),
            (s, e, Point::new(f64::INFINITY, 10.0)),
        ] {
            assert_eq!(arc_through(a, b, t), None, "{a:?} {b:?} {t:?}");
        }
        assert!(arc_through(s, e, Point::new(10.0, 0.0011)).is_some());
    }

    #[test]
    fn add_arc_connects_ends_binds_centre_and_refusals_keep_the_sketch() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let l1 = g
            .add_line(&mut ids, Point::new(-10.0, 0.0), Point::new(10.0, 0.0))
            .unwrap();
        let l2 = g
            .add_line(&mut ids, Point::new(0.0, -10.0), Point::new(0.0, 10.0))
            .unwrap();
        let origin = g.add_point(&mut ids, Point::default()).unwrap();
        let proj = g
            .add_projection(
                &mut ids,
                Id(900),
                Ref::Point(Id(901)),
                &[Point::new(0.0, 0.0)],
                None,
                "P",
            )
            .unwrap();
        let proj_pt = g.projection_points(proj)[0];
        let a = g.element(l1).unwrap().shape.ends().unwrap()[1];
        let b = g.element(l2).unwrap().shape.ends().unwrap()[1];
        let points_before = g.points.clone();

        let first = g
            .add_arc(
                &mut ids,
                LineEnd::Shared(origin),
                LineEnd::Shared(a),
                LineEnd::Shared(b),
            )
            .unwrap();
        let elem = g.element(first).unwrap();
        assert_eq!(elem.name, "Arc 1");
        assert_eq!(elem.style, Style::default());
        assert_eq!(elem.fill, None);
        let Shape::Arc { center, start, end } = elem.shape else {
            panic!("an arc");
        };
        assert_ne!(center, origin);
        assert_eq!((start, end), (a, b));
        assert_eq!(g.point(center).unwrap().pos, Point::default());
        assert_eq!(&g.points[..points_before.len()], points_before.as_slice());
        assert_eq!(g.constraints.len(), 1);
        assert_eq!(g.constraints[0].kind, ConstraintKind::Coincident);
        assert_eq!(
            g.constraints[0].refs,
            [Ref::Point(center), Ref::Point(origin)]
        );
        assert!(crate::solver::satisfied(&g, &g.constraints[0]));

        // A projected centre point also gets a Coincident constraint; two arcs can share ends.
        let second = g
            .add_arc(
                &mut ids,
                LineEnd::Shared(proj_pt),
                LineEnd::Shared(b),
                LineEnd::Shared(a),
            )
            .unwrap();
        assert_eq!(g.element(second).unwrap().name, "Arc 2");
        assert_eq!(g.constraints.len(), 2);

        // Refusals keep both geometry and ids unchanged.
        for (next, c, s, e) in [
            (
                ids.next,
                Point::default().into(),
                Point::new(crate::SAME_MM, 0.0).into(),
                Point::new(0.0, 10.0).into(),
            ),
            (
                ids.next,
                Point::default().into(),
                Point::new(10.0, 0.0).into(),
                Point::new(10.0, crate::SAME_MM).into(),
            ),
            (
                ids.next,
                Point::default().into(),
                LineEnd::Shared(a),
                LineEnd::Shared(a),
            ),
            (
                ids.next,
                Point::default().into(),
                Point::new(10.0, 0.0).into(),
                Point::new(0.0, 10.002).into(),
            ),
            (
                ids.next,
                LineEnd::Shared(Id(999)),
                Point::new(10.0, 0.0).into(),
                Point::new(0.0, 10.0).into(),
            ),
            (
                ids.next,
                Point::default().into(),
                LineEnd::Shared(Id(999)),
                Point::new(0.0, 10.0).into(),
            ),
            (
                ids.next,
                Point::default().into(),
                LineEnd::Shared(proj_pt),
                Point::new(0.0, 10.0).into(),
            ),
            (
                ids.next,
                Point::default().into(),
                Point::new(10.0, f64::NAN).into(),
                Point::new(0.0, 10.0).into(),
            ),
            (
                u64::MAX - 4,
                Point::default().into(),
                Point::new(10.0, 0.0).into(),
                Point::new(0.0, 10.0).into(),
            ),
        ] {
            let mut trial_ids = Ids { next };
            let before = (g.clone(), trial_ids.clone());
            assert!(g.add_arc(&mut trial_ids, c, s, e).is_err());
            assert_eq!((&g, &trial_ids), (&before.0, &before.1));
        }
    }

    fn on_arc(entity: &Entity, p: Point) -> bool {
        let Entity::Arc {
            center,
            radius,
            start_deg,
            sweep_deg,
        } = *entity
        else {
            return false;
        };
        if (p.distance(center) - radius).abs() > crate::SAME_MM {
            return false;
        }
        let turn =
            ((p.y - center.y).atan2(p.x - center.x).to_degrees() - start_deg).rem_euclid(360.0);
        if turn <= sweep_deg {
            return true;
        }
        let start_rad = start_deg.to_radians();
        let end_rad = (start_deg + sweep_deg).to_radians();
        let s = Point::new(
            center.x + radius * start_rad.cos(),
            center.y + radius * start_rad.sin(),
        );
        let e = Point::new(
            center.x + radius * end_rad.cos(),
            center.y + radius * end_rad.sin(),
        );
        p.distance(s) <= crate::SAME_MM || p.distance(e) <= crate::SAME_MM
    }

    fn random_arcs(target: usize) {
        let mut seed = 0x243F_6A88_85A3_08D3_u64;
        let mut range = |lo: f64, hi: f64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            lo + (hi - lo) * ((seed >> 11) as f64 / ((1_u64 << 53) as f64))
        };

        let (mut made_three, mut refused_three) = (0_usize, 0_usize);
        while made_three < target {
            let (mut g, mut ids) = (Geometry::default(), Ids::default());
            let (s, e, t) = if made_three % 20 == 0 && range(0.0, 1.0) < 0.5 {
                // Inject near-collinear and near-equal cases to check refusal atomicity too.
                let a = Point::new(range(-200.0, 200.0), range(-200.0, 200.0));
                let b = Point::new(a.x + range(-50.0, 50.0), a.y + range(-50.0, 50.0));
                let f = range(-0.5, 1.5);
                let mid = Point::new(a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f);
                (
                    a,
                    b,
                    Point::new(
                        mid.x + range(-0.0005, 0.0005),
                        mid.y + range(-0.0005, 0.0005),
                    ),
                )
            } else {
                let c = Point::new(range(-250.0, 250.0), range(-250.0, 250.0));
                let r = 10.0_f64.powf(range(-1.5, 2.7));
                let a0 = range(-180.0, 180.0);
                let sweep = range(0.2, 359.8) * if range(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
                let mid = a0 + sweep * range(0.02, 0.98);
                let at = |deg: f64| {
                    let rad = deg.to_radians();
                    Point::new(c.x + r * rad.cos(), c.y + r * rad.sin())
                };
                (at(a0), at(a0 + sweep), at(mid))
            };
            let before = (g.clone(), ids.clone());
            match arc_through(s, e, t) {
                Some((center, ccw)) => {
                    let (start, end) = if ccw { (s, e) } else { (e, s) };
                    let id = g.add_arc(&mut ids, center, start, end).unwrap();
                    let elem = g.element(id).unwrap();
                    assert!(g.end_error(&elem.shape) <= crate::SAME_MM);
                    let entity = g.resolve(elem).unwrap();
                    assert!(matches!(entity, Entity::Arc { sweep_deg, .. } if sweep_deg < 360.0));
                    assert!(on_arc(&entity, s), "start off arc: {entity:?} {s:?}");
                    assert!(on_arc(&entity, e), "end off arc: {entity:?} {e:?}");
                    assert!(on_arc(&entity, t), "third off arc: {entity:?} {t:?}");
                    made_three += 1;
                }
                None => {
                    refused_three += 1;
                    assert_eq!((&g, &ids), (&before.0, &before.1));
                }
            }
        }

        let (mut made_centre, mut refused_centre) = (0_usize, 0_usize);
        while made_centre < target {
            let (mut g, mut ids) = (Geometry::default(), Ids::default());
            let c = Point::new(range(-250.0, 250.0), range(-250.0, 250.0));
            let r = 10.0_f64.powf(range(-1.5, 2.7));
            let a0 = range(-180.0, 180.0).to_radians();
            let s = Point::new(c.x + r * a0.cos(), c.y + r * a0.sin());
            let ccw = range(0.0, 1.0) < 0.5;
            let e = if made_centre % 25 == 0 && range(0.0, 1.0) < 0.5 {
                // Inject off-circle or equal-point cases to test refusals.
                Point::new(s.x + range(-0.0005, 0.0005), s.y + range(-0.0005, 0.0005))
            } else {
                let ray_r = r * range(0.1, 3.0);
                let a1 = a0 + range(0.2_f64.to_radians(), 359.8_f64.to_radians());
                let click = Point::new(c.x + ray_r * a1.cos(), c.y + ray_r * a1.sin());
                let d = c.distance(click);
                Point::new(c.x + r * (click.x - c.x) / d, c.y + r * (click.y - c.y) / d)
            };
            let (start, end) = if ccw { (s, e) } else { (e, s) };
            let before = (g.clone(), ids.clone());
            match g.add_arc(&mut ids, c, start, end) {
                Ok(id) => {
                    let elem = g.element(id).unwrap();
                    assert!(g.end_error(&elem.shape) <= crate::SAME_MM);
                    let entity = g.resolve(elem).unwrap();
                    assert!(matches!(entity, Entity::Arc { sweep_deg, .. } if sweep_deg < 360.0));
                    assert!(on_arc(&entity, s), "start off arc: {entity:?} {s:?}");
                    assert!(on_arc(&entity, e), "end off arc: {entity:?} {e:?}");
                    made_centre += 1;
                }
                Err(_) => {
                    refused_centre += 1;
                    assert_eq!((&g, &ids), (&before.0, &before.1));
                }
            }
        }
        assert!(refused_three > 0 && refused_centre > 0);
        if target >= 10_000 {
            println!(
                "Three Points: {made_three} accepted, {refused_three} refused; From Centre: {made_centre} accepted, {refused_centre} refused"
            );
        }
    }

    /// SC-002: normal test run.
    #[test]
    fn random_arcs_in_both_modes_hit_their_points() {
        random_arcs(250);
    }

    /// SC-002: `cargo test --release -p sketchanova-sketch ten_thousand_random_arcs -- --ignored`
    #[test]
    #[ignore = "Run the 10,000 random arcs of SC-002 in each mode in a release build."]
    fn ten_thousand_random_arcs_in_each_mode() {
        random_arcs(10_000);
    }
}
