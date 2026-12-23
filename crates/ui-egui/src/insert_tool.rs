//! The state of the Insert from Sketch tool (spec 004, User Story 4; FR-034 to FR-036). No egui
//! here, so the rules have unit tests.
use sketchanova_doc::{ElementRef, Id, Page, Project, SketchError};

#[derive(Clone, Debug, PartialEq)]
pub struct InsertTool {
    pub target_page: Id,
    pub target_sketch: Id,
    /// The chosen sketch: page id and sketch id.
    pub chosen: Option<(Id, Id)>,
    /// True after Choose Page and Sketch: a click on a sketch chooses it.
    pub choosing: bool,
}

const SAME: &str = "Choose a different sketch.";

impl InsertTool {
    /// Starts the tool for the active sketch of `page`. Refuses a locked sketch (FR-037).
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
            chosen: None,
            choosing: false,
        })
    }

    /// Why `sketch` of `page` cannot be chosen, if it cannot.
    pub fn refused(&self, page: Id, sketch: Id) -> Option<&'static str> {
        (page == self.target_page && sketch == self.target_sketch).then_some(SAME)
    }

    pub fn choose(&mut self, page: Id, sketch: Id) -> Result<(), &'static str> {
        if let Some(why) = self.refused(page, sketch) {
            return Err(why);
        }
        self.chosen = Some((page, sketch));
        self.choosing = false;
        Ok(())
    }

    /// The index of the target page, to go back to it.
    pub fn target_index(&self, project: &Project) -> Option<usize> {
        project.pages.iter().position(|p| p.id == self.target_page)
    }

    /// Inserts a copy of all geometry of the chosen sketch into the target sketch (FR-036).
    /// Projected parts do not come along (FR-028). Returns the target page index and the new
    /// elements.
    pub fn take(&self, project: &mut Project) -> Result<(usize, Vec<ElementRef>), SketchError> {
        let (page, sketch) = self
            .chosen
            .ok_or(SketchError::BadValue("Choose a sketch first."))?;
        let source = project
            .pages
            .iter()
            .find(|p| p.id == page)
            .and_then(|p| p.sketch(sketch))
            .ok_or(SketchError::NotFound(sketch))?;
        let all: Vec<Id> = source.geometry.elements.iter().map(|e| e.id).collect();
        let copy = source.geometry.extract(&all);
        let index = self
            .target_index(project)
            .ok_or(SketchError::NotFound(self.target_page))?;
        let Project { pages, ids, .. } = project;
        let target = pages
            .get_mut(index)
            .and_then(|p| p.sketch_mut(self.target_sketch))
            .ok_or(SketchError::NotFound(self.target_sketch))?;
        let made = target.geometry.insert(ids, &copy)?;
        let refs = made
            .into_iter()
            .map(|element| ElementRef {
                sketch: self.target_sketch,
                element,
            })
            .collect();
        Ok((index, refs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sketch(p: &Project, page: usize, name: &str) -> Id {
        p.pages[page]
            .sketches()
            .iter()
            .find(|v| v.sketch.name == name)
            .unwrap()
            .sketch
            .id
    }

    #[test]
    fn choose_refuses_the_target_and_take_copies_without_projections() {
        let mut p = Project::sample("t");
        let mark = sketch(&p, 1, "Mark");
        let holes = sketch(&p, 0, "Holes");
        let mut tool = InsertTool::start(&p.pages[1], mark).unwrap();
        tool.choosing = true;
        assert_eq!(tool.choose(p.pages[1].id, mark), Err(SAME));
        assert!(tool.choosing, "a refused choice keeps the choose mode");
        assert!(tool.take(&mut p).is_err());
        tool.choose(p.pages[0].id, holes).unwrap();
        assert!(!tool.choosing);
        let before = p.pages[1].sketch(mark).unwrap().geometry.elements.len();
        let (index, refs) = tool.take(&mut p).unwrap();
        assert_eq!(index, 1);
        // The four holes; the projected left edge stays behind.
        assert_eq!(refs.len(), 4);
        let mark_sketch = &p.pages[1].sketch(mark).unwrap().geometry;
        assert_eq!(mark_sketch.elements.len(), before + 4);
        assert!(mark_sketch.elements.iter().all(|e| e.link.is_none()));
        assert_eq!(p.validate(), Ok(()));
    }

    #[test]
    fn start_refuses_a_locked_sketch() {
        let p = Project::sample("t");
        let construction = sketch(&p, 0, "Construction");
        assert_eq!(
            InsertTool::start(&p.pages[0], construction),
            Err(SketchError::LockedSketch)
        );
    }
}
