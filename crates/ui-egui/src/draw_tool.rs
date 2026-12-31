use crate::dimension_tool::{self as dimension, DimensionCommand};
use crate::{Tab, constrain_tool as constraint};
use sketchanova_doc::{ConstraintCommand, PolygonCircle};
use sketchanova_doc::{Id, Page, SketchView, TreeNode};
use sketchanova_geom::Point;
use sketchanova_sketch::{Entity, Geometry, LineEnd, SAME_MM, arc_through};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawTarget {
    pub tab: usize,
    pub page_id: Id,
    pub sketch_id: Id,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Access {
    Editable,
    Hidden,
    Locked,
    Missing,
}

impl DrawTarget {
    pub fn active(index: usize, tab: &Tab) -> Option<Self> {
        Some(Self {
            tab: index,
            page_id: tab.project.pages.get(tab.page)?.id,
            sketch_id: tab.active_sketch()?,
        })
    }

    pub fn sketch_view(self, page: &Page) -> Option<SketchView<'_>> {
        if page.id != self.page_id {
            return None;
        }
        page.sketches()
            .into_iter()
            .find(|v| v.sketch.id == self.sketch_id)
    }

    pub fn access(self, page: &Page) -> Access {
        match self.sketch_view(page) {
            Some(v) if v.locked => Access::Locked,
            Some(v) if v.visible => Access::Editable,
            Some(_) => Access::Hidden,
            None => Access::Missing,
        }
    }
}

pub fn hidden_groups(nodes: &[TreeNode], sketch_id: Id) -> Option<Vec<&str>> {
    nodes.iter().find_map(|node| match node {
        TreeNode::Sketch(sketch) if sketch.id == sketch_id => Some(Vec::new()),
        TreeNode::Group(group) => {
            let mut names = hidden_groups(&group.children, sketch_id)?;
            if !group.visible {
                names.push(&group.name);
            }
            Some(names)
        }
        TreeNode::Sketch(_) => None,
    })
}

pub const LINE: &str = "Line";
pub const RECTANGLE: &str = "Rectangle";
pub const CIRCLE: &str = "Circle";
pub const POLYGON: &str = "Polygon";
pub const TO_CORNER: &str = "To Corner";
pub const TO_SIDE: &str = "To Side";
pub const ARC: &str = "Arc";

/// One of the ways in which the Arc tool draws an arc (spec 040).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArcMode {
    #[default]
    ThreePoints,
    FromCentre,
}

impl ArcMode {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ThreePoints => "Three Points",
            Self::FromCentre => "From Centre",
        }
    }
}

/// The element that a draw tool makes (spec 030).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Line,
    Rectangle,
    Circle,
    Arc(ArcMode),
    Polygon(PolygonCircle),
    Constrain(ConstraintCommand),
    Dimension(DimensionCommand),
}

impl DrawKind {
    /// The kind of the ribbon tool with this label. `None`: the command is not a draw tool.
    pub fn in_mode(tool: Option<&str>, mode: Option<&str>) -> Option<Self> {
        match tool {
            Some(constraint::EQUAL) => Some(Self::Constrain(ConstraintCommand::Equal)),
            Some(constraint::TANGENT) => Some(Self::Constrain(ConstraintCommand::Tangent)),
            Some(constraint::PIN) => Some(Self::Constrain(ConstraintCommand::Pin)),
            Some(constraint::AXIS) => Some(Self::Constrain(ConstraintCommand::HorizontalVertical)),
            Some(constraint::SAME) => Some(Self::Constrain(ConstraintCommand::Coincident)),
            Some(constraint::RIGHT) => Some(Self::Constrain(ConstraintCommand::Perpendicular)),
            Some(dimension::DIMENSION) => Some(Self::Dimension(DimensionCommand::Any)),
            Some(dimension::DISTANCE) => Some(Self::Dimension(DimensionCommand::Distance)),
            Some(dimension::RADIUS) => Some(Self::Dimension(DimensionCommand::Radius)),
            Some(dimension::ANGLE) => Some(Self::Dimension(DimensionCommand::Angle)),
            Some(LINE) => Some(Self::Line),
            Some(RECTANGLE) => Some(Self::Rectangle),
            Some(CIRCLE) => Some(Self::Circle),
            Some(ARC) => Some(Self::Arc(if mode == Some(ArcMode::FromCentre.name()) {
                ArcMode::FromCentre
            } else {
                ArcMode::ThreePoints
            })),
            Some(POLYGON) => Some(Self::Polygon(if mode == Some(TO_SIDE) {
                PolygonCircle::Inner
            } else {
                PolygonCircle::Outer
            })),
            _ => None,
        }
    }

    pub const fn mode_name(self) -> Option<&'static str> {
        match self {
            Self::Arc(mode) => Some(mode.name()),
            Self::Polygon(PolygonCircle::Outer) => Some(TO_CORNER),
            Self::Polygon(PolygonCircle::Inner) => Some(TO_SIDE),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Line => LINE,
            Self::Circle => CIRCLE,
            Self::Rectangle => RECTANGLE,
            Self::Arc(_) => ARC,
            Self::Polygon(_) => POLYGON,
            Self::Constrain(c) => constraint::label(c),
            Self::Dimension(c) => c.label(),
        }
    }
}

/// A position for a draw tool. `end` is the existing point at this position. A line uses it
/// again (spec 019, FR-002), and a circle connects to it (spec 030, FR-012).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Point,
    pub end: Option<Id>,
}

impl From<Point> for Spot {
    fn from(at: Point) -> Self {
        Self { at, end: None }
    }
}

impl From<Spot> for LineEnd {
    fn from(s: Spot) -> Self {
        s.end.map_or(LineEnd::New(s.at), LineEnd::Shared)
    }
}

/// A counter-clockwise arc with its three model inputs and its resolved shape.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedArc {
    pub center: Spot,
    pub start: Spot,
    pub end: Spot,
    pub entity: Entity,
}

/// The preview of an arc in progress (spec 040, FR-005).
#[derive(Clone, Debug, PartialEq)]
pub enum ArcPreview {
    /// A straight line from the first point to the pointer. `radius` is set in From Centre.
    Line {
        a: Point,
        b: Point,
        radius: Option<f64>,
    },
    /// The arc that the next click adds.
    Arc(PlannedArc),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArcRetry {
    SamePoint,
    OnLine,
    SameDirection,
}

fn resolved_arc(center: Point, start: Point, end: Point) -> Option<Entity> {
    let angle = |q: Point| (q.y - center.y).atan2(q.x - center.x).to_degrees();
    let start_deg = angle(start);
    let sweep_deg = (angle(end) - start_deg).rem_euclid(360.0);
    if !(1e-9..360.0).contains(&sweep_deg) {
        return None;
    }
    let radius = center.distance(start);
    if (radius - center.distance(end)).abs() > SAME_MM {
        return None;
    }
    Some(Entity::Arc {
        center,
        radius,
        start_deg,
        sweep_deg,
    })
}

/// The active draw tool. A circle or an arc is a series of one element.
pub struct DrawTool {
    pub kind: DrawKind,
    pub target: DrawTarget,
    pub first: Option<sketchanova_sketch::Ref>,
    /// The second part of a dimension.
    pub second: Option<sketchanova_sketch::Ref>,
    /// The last complete choice and its size check.
    pub(crate) size_check: Option<(Geometry, sketchanova_sketch::Dimension, bool)>,
    /// The first point of the series.
    start: Option<Spot>,
    /// The second kept point of an arc in progress.
    via_start: Option<Spot>,
    /// The lines of the series (spec 029). The last line gives the start of the next line.
    lines: Vec<Id>,
    /// The start of the next line, or the refreshed first point. `refresh` calculates it.
    from: Option<Spot>,
    /// The refreshed second point of an arc in progress.
    via: Option<Spot>,
    /// The last pointer angle in degrees around the centre in From Centre.
    last_angle: Option<f64>,
    /// The signed turn in degrees from the start ray in From Centre.
    turn: f64,
    retry: bool,
    arc_retry: Option<ArcRetry>,
}

impl DrawTool {
    pub fn new(kind: DrawKind, target: DrawTarget) -> Self {
        Self {
            kind,
            target,
            first: None,
            second: None,
            size_check: None,
            start: None,
            via_start: None,
            lines: Vec::new(),
            from: None,
            via: None,
            last_angle: None,
            turn: 0.0,
            retry: false,
            arc_retry: None,
        }
    }

    /// True if `snap_end` also uses the centres of shapes on the next click (spec 040, FR-011).
    pub const fn snaps_to_centres(&self) -> bool {
        matches!(self.kind, DrawKind::Circle)
            || (matches!(
                self.kind,
                DrawKind::Arc(ArcMode::FromCentre) | DrawKind::Polygon(_)
            ) && self.from.is_none())
    }

    /// True if a snapped point at `at` connects and shows its mark on the canvas (FR-013).
    pub fn keeps_snap(&self, at: Point) -> bool {
        match (self.kind, self.from, self.via) {
            (DrawKind::Polygon(PolygonCircle::Inner), Some(_), _) => false,
            (DrawKind::Arc(ArcMode::FromCentre), Some(center), Some(start)) => {
                (center.at.distance(at) - center.at.distance(start.at)).abs() <= SAME_MM
            }
            _ => true,
        }
    }

    /// True if the first kept point exists after a refresh, so that a failure comes from the
    /// second point.
    pub const fn first_kept_exists(&self) -> bool {
        self.from.is_some()
    }

    pub fn kept_points_overlap(&self) -> bool {
        self.from
            .zip(self.via)
            .is_some_and(|(a, b)| a.at.distance(b.at) <= SAME_MM)
    }

    fn next_turn(&self, cursor: Point) -> Option<(f64, f64)> {
        let (DrawKind::Arc(ArcMode::FromCentre), Some(center), Some(start)) =
            (self.kind, self.from, self.via)
        else {
            return None;
        };
        if !cursor.x.is_finite() || !cursor.y.is_finite() || center.at.distance(cursor) <= SAME_MM {
            return None;
        }
        let deg = |q: Point| (q.y - center.at.y).atan2(q.x - center.at.x).to_degrees();
        let start_deg = deg(start.at);
        let angle = deg(cursor);
        let last = self.last_angle.unwrap_or(start_deg);
        let mut step = (angle - last).rem_euclid(360.0);
        if step > 180.0 {
            step -= 360.0;
        }
        let raw = (self.turn + step) % 360.0;
        let ccw = (angle - start_deg).rem_euclid(360.0);
        let turn = if !(1e-12..360.0 - 1e-12).contains(&ccw) {
            0.0
        } else if raw >= 0.0 {
            ccw
        } else {
            ccw - 360.0
        };
        Some((angle, turn))
    }

    /// Records a pointer movement for the turn direction in From Centre (decision 6).
    pub fn steer(&mut self, cursor: Point) {
        if let Some((angle, turn)) = self.next_turn(cursor) {
            self.last_angle = Some(angle);
            self.turn = turn;
        }
    }

    fn plan_arc(
        &self,
        mode: ArcMode,
        first: Spot,
        second: Spot,
        third: Spot,
    ) -> Result<PlannedArc, ArcRetry> {
        let same_spot = |a: Spot, b: Spot| {
            a.at.distance(b.at) <= SAME_MM || (a.end.is_some() && a.end == b.end)
        };
        if !third.at.x.is_finite() || !third.at.y.is_finite() {
            return Err(ArcRetry::SamePoint);
        }
        match mode {
            ArcMode::ThreePoints => {
                if same_spot(first, third) || same_spot(second, third) {
                    return Err(ArcRetry::SamePoint);
                }
                let Some((center_pos, ccw)) = arc_through(first.at, second.at, third.at) else {
                    return Err(ArcRetry::OnLine);
                };
                let (start, end) = if ccw {
                    (first, second)
                } else {
                    (second, first)
                };
                let entity = resolved_arc(center_pos, start.at, end.at).ok_or(ArcRetry::OnLine)?;
                Ok(PlannedArc {
                    center: Spot::from(center_pos),
                    start,
                    end,
                    entity,
                })
            }
            ArcMode::FromCentre => {
                let d = first.at.distance(third.at);
                if d <= SAME_MM || (first.end.is_some() && first.end == third.end) {
                    return Err(ArcRetry::SamePoint);
                }
                let radius = first.at.distance(second.at);
                let on_circle = Point::new(
                    first.at.x + radius * (third.at.x - first.at.x) / d,
                    first.at.y + radius * (third.at.y - first.at.y) / d,
                );
                let user_end = if third.end.is_some() && (d - radius).abs() <= SAME_MM {
                    third
                } else {
                    Spot::from(on_circle)
                };
                if on_circle.distance(second.at) <= SAME_MM || same_spot(second, user_end) {
                    return Err(ArcRetry::SameDirection);
                }
                let (_, turn) = self.next_turn(third.at).ok_or(ArcRetry::SameDirection)?;
                if turn == 0.0 {
                    return Err(ArcRetry::SameDirection);
                }
                let (start, end) = if turn > 0.0 {
                    (second, user_end)
                } else {
                    (user_end, second)
                };
                let entity =
                    resolved_arc(first.at, start.at, end.at).ok_or(ArcRetry::SameDirection)?;
                Ok(PlannedArc {
                    center: first,
                    start,
                    end,
                    entity,
                })
            }
        }
    }

    /// Places one click of an arc. Returns the planned counter-clockwise arc on the third click.
    pub fn place_arc(&mut self, position: impl Into<Spot>) -> Option<PlannedArc> {
        let DrawKind::Arc(mode) = self.kind else {
            return None;
        };
        let position = position.into();
        if !position.at.x.is_finite() || !position.at.y.is_finite() {
            return None;
        }
        let Some(first) = self.from else {
            (self.start, self.from) = (Some(position), Some(position));
            (self.via_start, self.via) = (None, None);
            (self.last_angle, self.turn, self.arc_retry) = (None, 0.0, None);
            return None;
        };
        let Some(second) = self.via else {
            if first.at.distance(position.at) <= SAME_MM
                || (first.end.is_some() && first.end == position.end)
            {
                self.arc_retry = Some(ArcRetry::SamePoint);
                return None;
            }
            (self.via_start, self.via) = (Some(position), Some(position));
            (self.last_angle, self.turn, self.arc_retry) = (None, 0.0, None);
            return None;
        };
        self.steer(position.at);
        match self.plan_arc(mode, first, second, position) {
            Ok(planned) => {
                self.arc_retry = None;
                Some(planned)
            }
            Err(why) => {
                self.arc_retry = Some(why);
                None
            }
        }
    }

    /// The preview of an arc at `cursor`. Uses the same calculation as [`Self::place_arc`].
    pub fn arc_preview(&self, cursor: impl Into<Spot>) -> Option<ArcPreview> {
        let DrawKind::Arc(mode) = self.kind else {
            return None;
        };
        let cursor = cursor.into();
        let first = self.from?;
        if let Some(second) = self.via
            && let Ok(arc) = self.plan_arc(mode, first, second, cursor)
        {
            return Some(ArcPreview::Arc(arc));
        }
        let b = self.via.unwrap_or(cursor).at;
        Some(ArcPreview::Line {
            a: first.at,
            b,
            radius: (mode == ArcMode::FromCentre).then(|| first.at.distance(b)),
        })
    }

    /// Gives the two points of the next line, rectangle or circle. The series gets the line only in [`Self::add`].
    pub fn place(&mut self, position: impl Into<Spot>) -> Option<[Spot; 2]> {
        let position = position.into();
        let from = self.from;
        // The visible end of an arc can be beside its stored point, so the point also counts.
        let same =
            |from: Spot| from.at == position.at || (from.end.is_some() && from.end == position.end);
        self.retry = from.is_some_and(|p| {
            same(p)
                || (self.kind == DrawKind::Rectangle
                    && ((p.at.x - position.at.x).abs() <= SAME_MM
                        || (p.at.y - position.at.y).abs() <= SAME_MM))
        });
        if from.is_none() {
            (self.start, self.from) = (Some(position), Some(position));
        }
        Some([from.filter(|_| !self.retry)?, position])
    }

    /// The start point of the series, if a line to `at` closes the outline. A different point can
    /// be at the same position, so the position decides.
    pub fn closing(&self, at: Point, page: &Page) -> Option<Id> {
        let geometry = &self.target.sketch_view(page)?.sketch.geometry;
        let start = geometry.element(*self.lines.first()?)?.shape.ends()?[0];
        (geometry.point(start)?.pos == at).then_some(start)
    }

    /// Continues the series after `line`. A circle or rectangle ends its series. A line to the start of the
    /// series ends it (spec 029, FR-004).
    pub fn add(&mut self, line: Id, geometry: &Geometry) {
        if self.kind != DrawKind::Line {
            self.end_series();
            return;
        }
        self.lines.push(line);
        let ends = |id: Id| geometry.element(id)?.shape.ends();
        let start = self.lines.first().and_then(|&id| ends(id)).map(|e| e[0]);
        if start.is_some() && start == ends(line).map(|e| e[1]) {
            self.end_series();
        } else {
            self.update(geometry);
        }
    }

    /// Reads the start of the next line again, because an edit can move or remove it. `None`: the
    /// first point does not exist any more.
    pub fn refresh(&mut self, page: &Page) -> Option<()> {
        let sketch = self.target.sketch_view(page)?.sketch;
        for r in [self.first, self.second].into_iter().flatten() {
            sketch.geometry.drawing().into_iter().find(|item| {
                item.visible
                    && match r {
                        sketchanova_sketch::Ref::Point(p) => {
                            item.element.shape.points().contains(&p)
                        }
                        sketchanova_sketch::Ref::Element(e) => item.element.id == e,
                    }
            })?;
        }
        self.check_dimension(&sketch.geometry);
        self.update(&sketch.geometry)
    }

    /// Undo and Delete can remove the last lines. The series then continues from the line before
    /// them (spec 029, FR-005).
    fn update(&mut self, geometry: &Geometry) -> Option<()> {
        let spot = |id| {
            let at = geometry.point(id)?.pos;
            Some(Spot { at, end: Some(id) })
        };
        let end = |&id: &Id| spot(geometry.element(id)?.shape.ends()?[1]);
        while let Some(line) = self.lines.last() {
            self.from = end(line);
            if self.from.is_some() {
                return Some(());
            }
            self.lines.pop();
            self.retry = false;
        }
        let old_from = self.from.take();
        self.from = match self.start {
            Some(Spot { end: Some(id), .. }) => Some(spot(id)?),
            other => other,
        };
        let old_via = self.via.take();
        self.via = match self.via_start {
            Some(Spot { end: Some(id), .. }) => Some(spot(id)?),
            other => other,
        };
        if let (Some(a), Some(b)) = (self.from, self.via) {
            if a.at.distance(b.at) <= SAME_MM {
                return None;
            }
            if old_from != self.from || old_via != self.via {
                (self.last_angle, self.turn) = (None, 0.0);
            }
        }
        Some(())
    }

    pub fn preview(&self, cursor: Point) -> Option<[Point; 2]> {
        Some([self.from?.at, cursor])
    }

    /// True if there are unplaced points without a completed line in the series.
    pub fn has_only_first(&self) -> bool {
        self.first.is_some() || (self.start.is_some() && self.lines.is_empty())
    }

    /// Removes the kept points or ends the series. The lines stay in the sketch. False if there
    /// was no point.
    pub fn end_series(&mut self) -> bool {
        self.size_check = None;
        self.lines.clear();
        (self.from, self.via, self.retry, self.arc_retry, self.second) =
            (None, None, false, None, None);
        (self.last_angle, self.turn) = (None, 0.0);
        self.via_start = None;
        self.start.take().is_some() || self.first.take().is_some()
    }

    pub fn prompt(&self) -> &'static str {
        if let Some(text) = self.dimension_prompt().or(self.constraint_prompt()) {
            return text;
        }
        if let DrawKind::Arc(mode) = self.kind {
            return match (mode, self.from, self.via, self.arc_retry) {
                (ArcMode::ThreePoints, None, ..) => {
                    "Click the start point. Press Escape to stop Arc."
                }
                (ArcMode::ThreePoints, Some(_), None, None) => {
                    "Click the end point. Press Escape to remove the start point."
                }
                (ArcMode::ThreePoints, Some(_), None, Some(_)) => {
                    "Click a different point. Press Escape to remove the start point."
                }
                (ArcMode::ThreePoints, Some(_), Some(_), None) => {
                    "Click a point on the arc. Press Escape to remove the points."
                }
                (ArcMode::ThreePoints, Some(_), Some(_), Some(ArcRetry::SamePoint)) => {
                    "Click a different point. Press Escape to remove the points."
                }
                (ArcMode::ThreePoints, Some(_), Some(_), Some(_)) => {
                    "Click a point beside the line. Press Escape to remove the points."
                }
                (ArcMode::FromCentre, None, ..) => "Click the centre. Press Escape to stop Arc.",
                (ArcMode::FromCentre, Some(_), None, None) => {
                    "Click the start point. Press Escape to remove the centre."
                }
                (ArcMode::FromCentre, Some(_), None, Some(_)) => {
                    "Click a different point. Press Escape to remove the centre."
                }
                (ArcMode::FromCentre, Some(_), Some(_), None) => {
                    "Click the end point. Press Escape to remove the points."
                }
                (ArcMode::FromCentre, Some(_), Some(_), Some(ArcRetry::SamePoint)) => {
                    "Click a different point. Press Escape to remove the points."
                }
                (ArcMode::FromCentre, Some(_), Some(_), Some(_)) => {
                    "Click a different direction. Press Escape to remove the points."
                }
            };
        }
        if self.kind == DrawKind::Rectangle {
            return match (self.from, self.retry) {
                (None, _) => "Click the first corner. Press Escape to stop Rectangle.",
                (_, false) => "Click the opposite corner. Press Escape to remove the first corner.",
                (_, true) => "Change both coordinates. Press Escape to remove the first corner.",
            };
        }
        if let DrawKind::Polygon(circle) = self.kind {
            return match (self.from, self.retry, circle) {
                (None, ..) => "Click the centre. Press Escape to stop Polygon.",
                (_, true, _) => "Click a different point. Press Escape to remove the centre.",
                (_, _, PolygonCircle::Outer) => {
                    "Click a corner. Press Escape to remove the centre."
                }
                (_, _, PolygonCircle::Inner) => {
                    "Click the middle of a side. Press Escape to remove the centre."
                }
            };
        }
        if self.kind == DrawKind::Circle {
            return match (self.from, self.retry) {
                (None, _) => "Click the centre. Press Escape to stop Circle.",
                (_, false) => {
                    "Click a point on the circumference. Press Escape to remove the centre."
                }
                (_, true) => "Click a different point. Press Escape to remove the centre.",
            };
        }
        match (self.from, self.lines.is_empty(), self.retry) {
            (None, ..) => "Click the first point. Press Escape to stop Line.",
            (_, true, false) => "Click the second point. Press Escape to remove the first point.",
            (_, true, true) => "Click a different point. Press Escape to remove the first point.",
            (_, false, false) => {
                "Click the next point. Press Escape or right-click to end the series."
            }
            (_, false, true) => {
                "Click a different point. Press Escape or right-click to end the series."
            }
        }
    }
}

impl Access {
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            Self::Editable => None,
            Self::Hidden => Some("The active sketch is hidden."),
            Self::Locked => crate::lock_reason(None, true, crate::Guarded::SketchTool),
            Self::Missing => Some("The active sketch is unavailable."),
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn rectangle_keeps_the_first_corner_until_both_coordinates_change() {
        let tab = Tab::new(Project::new("Test"));
        let mut tool = DrawTool::new(DrawKind::Rectangle, DrawTarget::active(0, &tab).unwrap());
        assert!(tool.prompt().contains("first corner"));
        let a = Point::default();
        assert_eq!(tool.place(a), None);
        assert!(tool.prompt().contains("opposite corner"));
        for b in [
            Point::new(0., 2.),
            Point::new(3., 0.),
            Point::new(0.001, 2.),
        ] {
            assert_eq!(tool.place(b), None);
            assert!(tool.prompt().contains("Change both"));
            assert_eq!(tool.preview(b), Some([a, b]));
        }
        let b = Point::new(-1., 3.);
        assert_eq!(tool.place(b), Some([a.into(), b.into()]));
    }

    #[test]
    fn a_new_interval_or_snap_state_does_not_move_the_first_point() {
        let tab = Tab::new(Project::new("Test"));
        let mut line = DrawTool::new(DrawKind::Line, DrawTarget::active(0, &tab).unwrap());
        let first = Point::new(-5.0, 5.0);
        let new_interval = Point::new(10.0, 10.0);
        let free = Point::new(9.0, 11.0);
        assert_eq!(line.place(first), None);
        assert_eq!(line.place(first), None);
        assert_eq!(line.preview(new_interval), Some([first, new_interval]));
        assert_eq!(line.preview(free), Some([first, free]));
        assert_eq!(line.place(free), Some([first.into(), free.into()]));
    }

    #[test]
    fn prompts_preview_retry_and_completion_use_the_first_point() {
        let tab = Tab::new(Project::new("Test"));
        let mut tool = DrawTool::new(DrawKind::Line, DrawTarget::active(0, &tab).unwrap());
        let a = Point::new(-1.0, 3.0);
        let b = Point::new(2.0, -4.0);
        assert_eq!(
            tool.prompt(),
            "Click the first point. Press Escape to stop Line."
        );
        assert_eq!(tool.preview(b), None);
        assert_eq!(tool.place(a), None);
        assert_eq!(
            tool.prompt(),
            "Click the second point. Press Escape to remove the first point."
        );
        assert_eq!(tool.preview(b), Some([a, b]));
        assert_eq!(tool.place(a), None);
        assert_eq!(
            tool.prompt(),
            "Click a different point. Press Escape to remove the first point."
        );
        assert_eq!(tool.place(b), Some([a.into(), b.into()]));
    }

    use super::*;
    use sketchanova_doc::{Group, Ids, Project, TreeNode};

    /// Spec 029, FR-001, FR-004, FR-005 and FR-007.
    #[test]
    fn a_series_continues_steps_back_and_ends_at_its_start() {
        let tab = Tab::new(Project::new("Test"));
        let mut tool = DrawTool::new(DrawKind::Line, DrawTarget::active(0, &tab).unwrap());
        let (mut geometry, mut ids) = (Geometry::default(), Ids::default());
        let at = [(0.0, 0.0), (9.0, 0.0), (9.0, 9.0)].map(|(x, y)| Point::new(x, y));
        tool.place(at[0]);
        let mut lines = Vec::new();
        for p in &at[1..] {
            let [a, b] = tool.place(*p).unwrap();
            let line = geometry.add_line(&mut ids, a, b).unwrap();
            tool.add(line, &geometry);
            lines.push(line);
            assert_eq!(tool.preview(at[0]), Some([*p, at[0]]));
            assert!(!tool.has_only_first());
        }
        assert_eq!(
            tool.prompt(),
            "Click the next point. Press Escape or right-click to end the series."
        );
        assert_eq!(tool.place(at[2]), None);
        assert_eq!(
            tool.prompt(),
            "Click a different point. Press Escape or right-click to end the series."
        );
        let ends = |g: &Geometry, i: usize| g.element(lines[i]).unwrap().shape.ends().unwrap();
        assert_eq!(ends(&geometry, 0)[1], ends(&geometry, 1)[0]);

        let full = geometry.clone();
        geometry.elements.pop();
        assert_eq!(tool.update(&geometry), Some(()));
        assert_eq!(tool.preview(at[2]), Some([at[1], at[2]]));
        assert_eq!(tool.update(&Geometry::default()), Some(()));
        assert_eq!(tool.preview(at[2]), Some([at[0], at[2]]));
        assert!(tool.has_only_first());

        tool.lines = lines.clone();
        geometry = full;
        tool.update(&geometry);
        let start = Spot {
            at: at[0],
            end: Some(ends(&geometry, 0)[0]),
        };
        let [a, b] = tool.place(start).unwrap();
        let line = geometry.add_line(&mut ids, a, b).unwrap();
        tool.add(line, &geometry);
        assert_eq!(tool.preview(at[1]), None);
        assert!(!tool.end_series());
    }

    #[test]
    fn target_uses_tab_page_and_effective_sketch_access() {
        let mut tab = Tab::new(Project::new("Test"));
        let target = DrawTarget::active(2, &tab).unwrap();
        assert_eq!(target.tab, 2);
        assert_ne!(Some(target), DrawTarget::active(3, &tab));
        let page = &mut tab.project.pages[0];
        assert_eq!(target.access(page), Access::Editable);
        page.layers = vec![TreeNode::Group(Group {
            id: tab.project.ids.fresh(),
            name: "Group".into(),
            visible: false,
            locked: true,
            children: std::mem::take(&mut page.layers),
        })];
        assert_eq!(target.access(page), Access::Locked);
        let TreeNode::Group(group) = &mut page.layers[0] else {
            panic!()
        };
        group.locked = false;
        assert_eq!(target.access(page), Access::Hidden);
        assert_eq!(
            DrawTarget {
                page_id: Id(0),
                ..target
            }
            .access(page),
            Access::Missing
        );
        assert_eq!(
            DrawTarget {
                sketch_id: Id(0),
                ..target
            }
            .access(page),
            Access::Missing
        );
    }

    #[test]
    fn three_points_arc_prompts_preview_refusals_and_shared_end_swap() {
        let tab = Tab::new(Project::new("Test"));
        let target = DrawTarget::active(0, &tab).unwrap();
        let mut tool = DrawTool::new(
            DrawKind::in_mode(Some(ARC), Some(ArcMode::ThreePoints.name())).unwrap(),
            target,
        );
        assert_eq!(
            tool.prompt(),
            "Click the start point. Press Escape to stop Arc."
        );
        assert_eq!(tool.arc_preview(Point::new(10.0, 0.0)), None);
        assert!(!tool.snaps_to_centres());

        let s = Spot {
            at: Point::new(0.0, 0.0),
            end: Some(Id(11)),
        };
        let e = Spot {
            at: Point::new(20.0, 0.0),
            end: Some(Id(22)),
        };
        assert_eq!(tool.place_arc(s), None);
        assert!(tool.has_only_first());
        assert_eq!(
            tool.prompt(),
            "Click the end point. Press Escape to remove the start point."
        );
        assert_eq!(
            tool.arc_preview(e),
            Some(ArcPreview::Line {
                a: s.at,
                b: e.at,
                radius: None,
            })
        );
        assert_eq!(tool.place_arc(Point::new(0.0005, 0.0)), None);
        assert_eq!(
            tool.prompt(),
            "Click a different point. Press Escape to remove the start point."
        );

        assert_eq!(tool.place_arc(e), None);
        assert!(tool.has_only_first());
        assert_eq!(
            tool.prompt(),
            "Click a point on the arc. Press Escape to remove the points."
        );
        assert_eq!(tool.place_arc(Point::new(20.0, 0.0005)), None);
        assert_eq!(
            tool.prompt(),
            "Click a different point. Press Escape to remove the points."
        );
        assert_eq!(tool.place_arc(Point::new(10.0, 0.001)), None);
        assert_eq!(
            tool.prompt(),
            "Click a point beside the line. Press Escape to remove the points."
        );
        assert!(matches!(
            tool.arc_preview(Point::new(10., 0.)),
            Some(ArcPreview::Line { radius: None, .. })
        ));

        // Clockwise arc swaps start and end with their shared points, and ignores third.end.
        let third_cw = Spot {
            at: Point::new(10.0, 10.0),
            end: Some(Id(33)),
        };
        let preview = tool.arc_preview(third_cw);
        let placed = tool.place_arc(third_cw).unwrap();
        assert_eq!(preview, Some(ArcPreview::Arc(placed.clone())));
        assert_eq!(placed.center, Spot::from(Point::new(10.0, 0.0)));
        assert_eq!((placed.start, placed.end), (e, s));
        assert_eq!(
            placed.entity,
            Entity::Arc {
                center: Point::new(10.0, 0.0),
                radius: 10.0,
                start_deg: 0.0,
                sweep_deg: 180.0,
            }
        );

        // Counter-clockwise arc keeps start and end in order.
        assert!(tool.end_series());
        assert!(!tool.has_only_first());
        tool.place_arc(s);
        tool.place_arc(e);
        let third_ccw = Point::new(10.0, -10.0);
        let preview = tool.arc_preview(third_ccw);
        let placed = tool.place_arc(third_ccw).unwrap();
        assert_eq!(preview, Some(ArcPreview::Arc(placed.clone())));
        assert_eq!((placed.start, placed.end), (s, e));
    }

    #[test]
    fn from_centre_arc_tracks_turn_direction_full_turn_and_circle_tolerance() {
        let tab = Tab::new(Project::new("Test"));
        let target = DrawTarget::active(0, &tab).unwrap();
        let mut tool = DrawTool::new(
            DrawKind::in_mode(Some(ARC), Some(ArcMode::FromCentre.name())).unwrap(),
            target,
        );
        assert_eq!(tool.prompt(), "Click the centre. Press Escape to stop Arc.");
        assert!(tool.snaps_to_centres());

        let center = Spot {
            at: Point::default(),
            end: Some(Id(1)),
        };
        let start = Spot {
            at: Point::new(10.0, 0.0),
            end: Some(Id(2)),
        };
        assert_eq!(tool.place_arc(center), None);
        assert!(!tool.snaps_to_centres());
        assert_eq!(
            tool.prompt(),
            "Click the start point. Press Escape to remove the centre."
        );
        assert_eq!(
            tool.arc_preview(start),
            Some(ArcPreview::Line {
                a: center.at,
                b: start.at,
                radius: Some(10.0),
            })
        );
        assert_eq!(tool.place_arc(Point::new(0.0, 0.0005)), None);
        assert_eq!(
            tool.prompt(),
            "Click a different point. Press Escape to remove the centre."
        );

        assert_eq!(tool.place_arc(start), None);
        assert_eq!(
            tool.prompt(),
            "Click the end point. Press Escape to remove the points."
        );
        // Without movement: shorter way applies, and half a circle goes counter-clockwise.
        let Some(ArcPreview::Arc(short_cw)) = tool.arc_preview(Point::new(0.0, -25.0)) else {
            panic!("clockwise preview");
        };
        assert_eq!(short_cw.start, Spot::from(Point::new(0.0, -10.0)));
        assert_eq!(short_cw.end, start);
        let Some(ArcPreview::Arc(half)) = tool.arc_preview(Point::new(-25.0, 0.0)) else {
            panic!("half circle preview");
        };
        assert_eq!(
            (half.start, half.end),
            (start, Spot::from(Point::new(-10.0, 0.0)))
        );

        // Steer counter-clockwise past 180 degrees to 270 degrees.
        for p in [
            Point::new(0.0, 10.0),
            Point::new(-10.0, 0.0),
            Point::new(0.0, -25.0),
        ] {
            tool.steer(p);
        }
        let Some(ArcPreview::Arc(major)) = tool.arc_preview(Point::new(0.0, -25.0)) else {
            panic!("major arc preview");
        };
        assert!(
            matches!(major.entity, Entity::Arc { sweep_deg, .. } if (sweep_deg - 270.0).abs() < 1e-9)
        );
        assert_eq!(
            (major.start, major.end),
            (start, Spot::from(Point::new(0.0, -10.0)))
        );

        // Turn back over the start to clockwise 90 degrees.
        for p in [
            Point::new(-10.0, 0.0),
            Point::new(0.0, 10.0),
            Point::new(10.0, -2.0),
            Point::new(0.0, -10.0),
        ] {
            tool.steer(p);
        }
        let Some(ArcPreview::Arc(back)) = tool.arc_preview(Point::new(0.0, -10.0)) else {
            panic!("turned back preview");
        };
        assert!(
            matches!(back.entity, Entity::Arc { sweep_deg, .. } if (sweep_deg - 90.0).abs() < 1e-9)
        );
        assert_eq!(
            (back.start, back.end),
            (Spot::from(Point::new(0.0, -10.0)), start)
        );

        // Turn back counter-clockwise and complete a full turn: restarts at the start.
        for p in [
            Point::new(10.0, 2.0),
            Point::new(0.0, 10.0),
            Point::new(-10.0, 0.0),
            Point::new(0.0, -10.0),
            Point::new(10.0, 2.0),
            Point::new(0.0, 10.0),
        ] {
            tool.steer(p);
        }
        let Some(ArcPreview::Arc(restarted)) = tool.arc_preview(Point::new(0.0, 10.0)) else {
            panic!("restarted preview");
        };
        assert!(
            matches!(restarted.entity, Entity::Arc { sweep_deg, .. } if (sweep_deg - 90.0).abs() < 1e-9)
        );

        // Refusals on the centre and on the start direction.
        assert_eq!(tool.place_arc(Point::default()), None);
        assert_eq!(
            tool.prompt(),
            "Click a different point. Press Escape to remove the points."
        );
        assert_eq!(tool.place_arc(Point::new(25.0, 0.0)), None);
        assert_eq!(
            tool.prompt(),
            "Click a different direction. Press Escape to remove the points."
        );

        // Off-circle existing point gives only direction; on-circle existing point connects.
        let off = Spot {
            at: Point::new(0.0, 25.0),
            end: Some(Id(3)),
        };
        assert!(!tool.keeps_snap(off.at));
        let placed_off = tool.place_arc(off).unwrap();
        assert_eq!(placed_off.end, Spot::from(Point::new(0.0, 10.0)));

        tool.end_series();
        tool.place_arc(center);
        tool.place_arc(start);
        let on = Spot {
            at: Point::new(0.0, 10.0005),
            end: Some(Id(4)),
        };
        assert!(tool.keeps_snap(on.at));
        let preview_on = tool.arc_preview(on);
        let placed_on = tool.place_arc(on).unwrap();
        assert_eq!(preview_on, Some(ArcPreview::Arc(placed_on.clone())));
        assert_eq!(placed_on.end, on);
    }

    #[test]
    fn refresh_updates_and_validates_both_kept_points_of_an_arc() {
        let mut tab = Tab::new(Project::new("Test"));
        let target = DrawTarget::active(0, &tab).unwrap();
        let (p1, p2) = {
            let Project { pages, ids, .. } = &mut tab.project;
            let g = &mut pages[0].sketch_mut(target.sketch_id).unwrap().geometry;
            let l = g
                .add_line(ids, Point::new(0.0, 0.0), Point::new(20.0, 0.0))
                .unwrap();
            let [a, b] = g.element(l).unwrap().shape.ends().unwrap();
            (a, b)
        };
        let mut tool = DrawTool::new(DrawKind::Arc(ArcMode::ThreePoints), target);
        tool.place_arc(Spot {
            at: Point::new(0.0, 0.0),
            end: Some(p1),
        });
        tool.place_arc(Spot {
            at: Point::new(20.0, 0.0),
            end: Some(p2),
        });
        tab.project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap()
            .geometry
            .move_point(p2, Point::new(30.0, 0.0))
            .unwrap();
        assert_eq!(tool.refresh(&tab.project.pages[0]), Some(()));
        let placed = tool.place_arc(Point::new(15.0, -15.0)).unwrap();
        assert_eq!(placed.end.at, Point::new(30.0, 0.0));

        tab.project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap()
            .geometry
            .points
            .retain(|p| p.id != p2);
        assert_eq!(tool.refresh(&tab.project.pages[0]), None);
        assert!(tool.first_kept_exists());
    }
}
