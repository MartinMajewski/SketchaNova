use crate::Tab;
use sketchanova_doc::{Id, Page, SketchView, TreeNode};
use sketchanova_geom::Point;
use sketchanova_sketch::LineEnd;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineTarget {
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

impl LineTarget {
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

/// A position for the Line tool. `end` is the end point that the line uses again (spec 019,
/// FR-002).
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

pub struct LineTool {
    pub target: LineTarget,
    first: Option<Spot>,
    retry: bool,
}

impl LineTool {
    pub fn new(target: LineTarget) -> Self {
        Self {
            target,
            first: None,
            retry: false,
        }
    }

    pub fn place(&mut self, position: impl Into<Spot>) -> Option<[Spot; 2]> {
        let position = position.into();
        match self.first {
            None => {
                self.first = Some(position);
                None
            }
            Some(first) if first.at == position.at => {
                self.retry = true;
                None
            }
            Some(first) => {
                // The tool stays active for the next line (spec 005, FR-009).
                (self.first, self.retry) = (None, false);
                Some([first, position])
            }
        }
    }

    /// Reads the position of a used end point again, because an edit can move it. `None`: the
    /// point does not exist any more.
    pub fn refresh(&mut self, page: &Page) -> Option<()> {
        if let Some(Spot { at, end: Some(id) }) = &mut self.first {
            *at = self
                .target
                .sketch_view(page)?
                .sketch
                .geometry
                .point(*id)?
                .pos;
        }
        Some(())
    }

    pub fn preview(&self, cursor: Point) -> Option<[Point; 2]> {
        Some([self.first?.at, cursor])
    }

    pub fn has_first(&self) -> bool {
        self.first.is_some()
    }

    /// Removes the first point. True if there was one (spec 022).
    pub fn drop_first(&mut self) -> bool {
        self.retry = false;
        self.first.take().is_some()
    }

    pub fn prompt(&self) -> &'static str {
        if self.retry {
            "Click a different second point. Press Escape to cancel."
        } else if self.first.is_some() {
            "Click the second point. Press Escape to cancel."
        } else {
            "Click the first point. Press Escape to cancel."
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
    fn a_new_interval_or_snap_state_does_not_move_the_first_point() {
        let tab = Tab::new(Project::new("Test"));
        let mut line = LineTool::new(LineTarget::active(0, &tab).unwrap());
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
        let mut tool = LineTool::new(LineTarget::active(0, &tab).unwrap());
        let a = Point::new(-1.0, 3.0);
        let b = Point::new(2.0, -4.0);
        assert_eq!(
            tool.prompt(),
            "Click the first point. Press Escape to cancel."
        );
        assert_eq!(tool.preview(b), None);
        assert_eq!(tool.place(a), None);
        assert_eq!(
            tool.prompt(),
            "Click the second point. Press Escape to cancel."
        );
        assert_eq!(tool.preview(b), Some([a, b]));
        assert_eq!(tool.place(a), None);
        assert_eq!(
            tool.prompt(),
            "Click a different second point. Press Escape to cancel."
        );
        assert_eq!(tool.place(b), Some([a.into(), b.into()]));
    }

    use super::*;
    use sketchanova_doc::{Group, Project, TreeNode};

    #[test]
    fn target_uses_tab_page_and_effective_sketch_access() {
        let mut tab = Tab::new(Project::new("Test"));
        let target = LineTarget::active(2, &tab).unwrap();
        assert_eq!(target.tab, 2);
        assert_ne!(Some(target), LineTarget::active(3, &tab));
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
            LineTarget {
                page_id: Id(0),
                ..target
            }
            .access(page),
            Access::Missing
        );
        assert_eq!(
            LineTarget {
                sketch_id: Id(0),
                ..target
            }
            .access(page),
            Access::Missing
        );
    }
}
