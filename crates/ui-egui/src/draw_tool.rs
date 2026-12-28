use crate::dimension_tool::{self as dimension, DimensionCommand};
use crate::{Tab, constrain_tool as constraint};
use sketchanova_doc::ConstraintCommand;
use sketchanova_doc::{Id, Page, SketchView, TreeNode};
use sketchanova_geom::Point;
use sketchanova_sketch::{Geometry, LineEnd};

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

/// The element that a draw tool makes (spec 030).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Line,
    Rectangle,
    Circle,
    Constrain(ConstraintCommand),
    Dimension(DimensionCommand),
}

impl DrawKind {
    /// The kind of the ribbon tool with this label. `None`: the command is not a draw tool.
    pub fn of(tool: Option<&str>) -> Option<Self> {
        match tool {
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
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Line => LINE,
            Self::Circle => CIRCLE,
            Self::Rectangle => RECTANGLE,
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

/// The active draw tool. A circle is a series of one element: its first point is the centre.
pub struct DrawTool {
    pub kind: DrawKind,
    pub target: DrawTarget,
    pub first: Option<sketchanova_sketch::Ref>,
    /// The second part of a dimension.
    pub second: Option<sketchanova_sketch::Ref>,
    /// The first point of the series.
    start: Option<Spot>,
    /// The lines of the series (spec 029). The last line gives the start of the next line.
    lines: Vec<Id>,
    /// The start of the next line. `refresh` calculates it.
    from: Option<Spot>,
    retry: bool,
}

impl DrawTool {
    pub fn new(kind: DrawKind, target: DrawTarget) -> Self {
        Self {
            kind,
            target,
            first: None,
            second: None,
            start: None,
            lines: Vec::new(),
            from: None,
            retry: false,
        }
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
                    && ((p.at.x - position.at.x).abs() <= sketchanova_sketch::SAME_MM
                        || (p.at.y - position.at.y).abs() <= sketchanova_sketch::SAME_MM))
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
        self.from = self.start;
        if let Some(id) = self.start.and_then(|s| s.end) {
            self.from = Some(spot(id)?);
        }
        Some(())
    }

    pub fn preview(&self, cursor: Point) -> Option<[Point; 2]> {
        Some([self.from?.at, cursor])
    }

    /// True if there is a first point without a line. It is not in the project.
    pub fn has_only_first(&self) -> bool {
        self.first.is_some() || (self.start.is_some() && self.lines.is_empty())
    }

    /// Removes the first point or ends the series. The lines stay in the sketch. False if there
    /// was no point.
    pub fn end_series(&mut self) -> bool {
        self.lines.clear();
        (self.from, self.retry, self.second) = (None, false, None);
        self.start.take().is_some() || self.first.take().is_some()
    }

    pub fn prompt(&self) -> &'static str {
        if let Some(text) = self.dimension_prompt().or(self.constraint_prompt()) {
            return text;
        }
        if self.kind == DrawKind::Rectangle {
            return match (self.from, self.retry) {
                (None, _) => "Click the first corner. Press Escape to stop Rectangle.",
                (_, false) => "Click the opposite corner. Press Escape to remove the first corner.",
                (_, true) => "Change both coordinates. Press Escape to remove the first corner.",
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
}
