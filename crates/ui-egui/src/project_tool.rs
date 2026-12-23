//! The state of the Project tool (spec 004, User Story 8; research D19). No egui here, so the
//! rules have unit tests.
use sketchanova_doc::{Ids, Page, SketchError};
use sketchanova_geom::Point;
use sketchanova_sketch::{Id, Ref};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Free,
    Picked,
    /// Already projected into the target. It cannot be picked (FR-063).
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub source: Ref,
    pub state: State,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectTool {
    pub target_page: Id,
    pub target_sketch: Id,
    pub source: Option<Id>,
    pub picked: Vec<Ref>,
    /// True after Choose Sketch: the next click on a sketch chooses the source.
    pub choosing: bool,
}

/// The tooltip for a sketch that cannot be the source (FR-062).
pub fn reason(e: &SketchError) -> String {
    match e {
        SketchError::SameSketch => "This is the active sketch.".into(),
        SketchError::Cycle => "This sketch projects from the active sketch.".into(),
        other => other.to_string(),
    }
}

impl ProjectTool {
    /// Starts the tool for the active sketch of `page`. Refuses a locked sketch (FR-069).
    pub fn start(page: &Page, target_sketch: Id) -> Result<Self, SketchError> {
        let view = page
            .sketches()
            .into_iter()
            .find(|v| v.sketch.id == target_sketch)
            .ok_or(SketchError::NotFound(target_sketch))?;
        if view.locked {
            return Err(SketchError::LockedSketch);
        }
        Ok(Self {
            target_page: page.id,
            target_sketch,
            source: None,
            picked: Vec::new(),
            choosing: false,
        })
    }

    /// Can `sketch` be the source? `Err` gives the reason (FR-062).
    pub fn choosable(&self, page: &Page, sketch: Id) -> Result<(), SketchError> {
        page.can_project_from(self.target_sketch, sketch)
    }

    /// Makes `sketch` the source and clears the picked candidates.
    pub fn choose(&mut self, page: &Page, sketch: Id) -> Result<(), SketchError> {
        self.choosable(page, sketch)?;
        self.source = Some(sketch);
        self.picked.clear();
        self.choosing = false;
        Ok(())
    }

    fn done(&self, page: &Page, r: Ref) -> bool {
        page.sketch(self.target_sketch).is_some_and(|t| {
            t.geometry
                .projections
                .iter()
                .any(|p| Some(p.source_sketch) == self.source && p.source == r)
        })
    }

    /// All points and elements of the source, with their state.
    pub fn candidates(&self, page: &Page) -> Vec<Candidate> {
        let Some(s) = self.source.and_then(|id| page.sketch(id)) else {
            return Vec::new();
        };
        let refs = s
            .geometry
            .points
            .iter()
            .map(|p| Ref::Point(p.id))
            .chain(s.geometry.shapes().map(|e| Ref::Element(e.id)));
        refs.map(|r| Candidate {
            source: r,
            state: if self.done(page, r) {
                State::Done
            } else if self.picked.contains(&r) {
                State::Picked
            } else {
                State::Free
            },
        })
        .collect()
    }

    /// Picks or clears one candidate. Done candidates do not change (FR-064).
    pub fn toggle(&mut self, page: &Page, r: Ref) {
        if self.done(page, r) {
            return;
        }
        if let Some(i) = self.picked.iter().position(|&p| p == r) {
            self.picked.remove(i);
        } else if self.candidates(page).iter().any(|c| c.source == r) {
            self.picked.push(r);
        }
    }

    /// Picks all elements that are not done, and the points that belong to no element.
    pub fn select_all(&mut self, page: &Page) {
        let Some(s) = self.source.and_then(|id| page.sketch(id)) else {
            return;
        };
        let used = |p: Id| {
            s.geometry
                .elements
                .iter()
                .any(|e| e.shape.points().contains(&p))
        };
        self.picked = self
            .candidates(page)
            .into_iter()
            .filter(|c| c.state != State::Done)
            .filter(|c| !matches!(c.source, Ref::Point(p) if used(p)))
            .map(|c| c.source)
            .collect();
    }

    pub fn clear(&mut self) {
        self.picked.clear();
    }

    /// The candidate under `p`: a point within `tol` wins over a curve (FR-064).
    pub fn candidate_at(&self, page: &Page, p: Point, tol: f64) -> Option<Ref> {
        let s = &page.sketch(self.source?)?.geometry;
        let nearest = |it: &mut dyn Iterator<Item = (f64, Ref)>| {
            it.filter(|(d, _)| *d <= tol)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, r)| r)
        };
        nearest(
            &mut s
                .points
                .iter()
                .map(|q| (q.pos.distance(p), Ref::Point(q.id))),
        )
        .or_else(|| {
            nearest(
                &mut s
                    .shapes()
                    .filter_map(|e| Some((s.resolve(e)?.distance(p), Ref::Element(e.id)))),
            )
        })
    }

    /// Makes one projection for each picked candidate, all or none (FR-068, FR-015). A picked
    /// point of a picked element is part of that projection, so it is skipped.
    pub fn finish(&self, page: &mut Page, ids: &mut Ids) -> Result<Vec<Id>, SketchError> {
        let source = self
            .source
            .ok_or(SketchError::BadValue("Choose a sketch first."))?;
        let s = &page
            .sketch(source)
            .ok_or(SketchError::NotFound(source))?
            .geometry;
        let inside = |p: Id| {
            self.picked.iter().any(|r| match r {
                Ref::Element(e) => s.element(*e).is_some_and(|e| e.shape.points().contains(&p)),
                Ref::Point(_) => false,
            })
        };
        let todo: Vec<Ref> = self
            .picked
            .iter()
            .copied()
            .filter(|r| !matches!(r, Ref::Point(p) if inside(*p)))
            .collect();
        let (mut new_page, mut new_ids) = (page.clone(), ids.clone());
        let made = todo
            .into_iter()
            .map(|r| new_page.project(&mut new_ids, self.target_sketch, source, r))
            .collect::<Result<Vec<_>, _>>()?;
        *page = new_page;
        *ids = new_ids;
        Ok(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::{ElementRef, Project};

    fn sketch(page: &Page, name: &str) -> Id {
        page.sketches()
            .iter()
            .find(|v| v.sketch.name == name)
            .unwrap()
            .sketch
            .id
    }

    fn element(page: &Page, sketch: Id, name: &str) -> Ref {
        let e = page
            .sketch(sketch)
            .unwrap()
            .geometry
            .elements
            .iter()
            .find(|e| e.name == name)
            .unwrap();
        Ref::Element(e.id)
    }

    /// The plate page, the tool on Holes with Outline as source.
    fn setup() -> (Project, ProjectTool, Id, Id) {
        let p = Project::sample("t");
        let page = &p.pages[0];
        let (outline, holes) = (sketch(page, "Outline"), sketch(page, "Holes"));
        let mut tool = ProjectTool::start(page, holes).unwrap();
        tool.choose(page, outline).unwrap();
        (p, tool, outline, holes)
    }

    #[test]
    fn start_and_choose_refuse_bad_sketches() {
        let p = Project::sample("t");
        let page = &p.pages[0];
        let construction = sketch(page, "Construction");
        assert_eq!(
            ProjectTool::start(page, construction),
            Err(SketchError::LockedSketch)
        );
        let (outline, holes) = (sketch(page, "Outline"), sketch(page, "Holes"));
        let mut tool = ProjectTool::start(page, outline).unwrap();
        assert_eq!(tool.choose(page, outline), Err(SketchError::SameSketch));
        // Holes projects from Outline, so Outline cannot project from Holes.
        assert_eq!(tool.choose(page, holes), Err(SketchError::Cycle));
        assert_eq!(
            reason(&SketchError::Cycle),
            "This sketch projects from the active sketch."
        );
        assert!(tool.source.is_none());
        tool.choose(page, construction).unwrap();
        assert_eq!(tool.source, Some(construction));
    }

    #[test]
    fn toggle_select_all_and_done() {
        let (p, mut tool, outline, _) = setup();
        let page = &p.pages[0];
        let left = element(page, outline, "Left edge");
        let top = element(page, outline, "Top edge");
        let state = |tool: &ProjectTool, r| {
            tool.candidates(page)
                .into_iter()
                .find(|c| c.source == r)
                .unwrap()
                .state
        };
        assert_eq!(state(&tool, left), State::Done);
        tool.toggle(page, left);
        assert!(tool.picked.is_empty());
        tool.toggle(page, top);
        assert_eq!(state(&tool, top), State::Picked);
        tool.toggle(page, top);
        assert_eq!(state(&tool, top), State::Free);
        tool.select_all(page);
        // 5 elements, minus the done Left edge; all points belong to elements.
        assert_eq!(tool.picked.len(), 4);
        assert!(!tool.picked.contains(&left));
        tool.clear();
        assert!(tool.picked.is_empty());
    }

    #[test]
    fn a_point_near_the_pointer_wins_over_the_curve() {
        let (p, tool, outline, _) = setup();
        let page = &p.pages[0];
        let bottom = element(page, outline, "Bottom edge");
        // The bottom-left corner (48.5, 45) is a point of the Bottom edge and the Left edge.
        assert!(matches!(
            tool.candidate_at(page, Point::new(49.0, 45.5), 2.0),
            Some(Ref::Point(_))
        ));
        assert_eq!(
            tool.candidate_at(page, Point::new(148.5, 45.5), 2.0),
            Some(bottom)
        );
        assert_eq!(tool.candidate_at(page, Point::new(148.5, 100.0), 2.0), None);
    }

    #[test]
    fn finish_makes_all_or_nothing_and_skips_inner_points() {
        let (mut p, mut tool, outline, holes) = setup();
        let fillet = element(&p.pages[0], outline, "Corner fillet");
        let Ref::Element(fid) = fillet else {
            unreachable!()
        };
        let inner = p.pages[0]
            .sketch(outline)
            .unwrap()
            .geometry
            .element(fid)
            .unwrap()
            .shape
            .points()[1];
        tool.toggle(&p.pages[0], fillet);
        tool.toggle(&p.pages[0], Ref::Point(inner));
        let before = p.pages[0].sketch(holes).unwrap().geometry.projections.len();
        let made = tool.finish(&mut p.pages[0], &mut p.ids).unwrap();
        assert_eq!(made.len(), 1);
        let holes_sketch = &p.pages[0].sketch(holes).unwrap().geometry;
        assert_eq!(holes_sketch.projections.len(), before + 1);
        let r = ElementRef {
            sketch: holes,
            element: holes_sketch.elements.last().unwrap().id,
        };
        assert_eq!(p.pages[0].element(r).unwrap().1.shape.kind(), "Arc");
        // A part that does not exist makes the full finish fail with no change.
        let snapshot = p.clone();
        let top = element(&p.pages[0], outline, "Top edge");
        tool.picked = vec![top, Ref::Element(Id(u64::MAX))];
        assert!(tool.finish(&mut p.pages[0], &mut p.ids).is_err());
        assert_eq!(p, snapshot);
    }
}
