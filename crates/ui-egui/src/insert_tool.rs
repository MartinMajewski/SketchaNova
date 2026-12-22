//! The state of the Insert from Sketch tool (spec 004, User Story 4; FR-034 to FR-036). No egui
//! here, so the rules have unit tests.
use sketchanova_doc::{ElementRef, Id, Page, Project, SketchError};

#[derive(Clone, Debug, PartialEq)]
pub struct InsertTool {
    pub target_page: Id,
    pub target_layer: Id,
    /// The chosen sketch: page id and layer id.
    pub chosen: Option<(Id, Id)>,
    /// True after Choose Page and Sketch: a click on a layer chooses its sketch.
    pub choosing: bool,
}

const SAME: &str = "Choose a different sketch.";

impl InsertTool {
    /// Starts the tool for the active layer of `page`. Refuses a locked layer (FR-037).
    pub fn start(page: &Page, target_layer: Id) -> Result<Self, SketchError> {
        let view = page
            .layers()
            .into_iter()
            .find(|v| v.layer.id == target_layer)
            .ok_or(SketchError::NotFound(target_layer))?;
        if view.locked {
            return Err(SketchError::LockedLayer);
        }
        Ok(Self {
            target_page: page.id,
            target_layer,
            chosen: None,
            choosing: false,
        })
    }

    /// Why the layer `layer` of page `page` cannot be chosen, if it cannot.
    pub fn refused(&self, page: Id, layer: Id) -> Option<&'static str> {
        (page == self.target_page && layer == self.target_layer).then_some(SAME)
    }

    pub fn choose(&mut self, page: Id, layer: Id) -> Result<(), &'static str> {
        if let Some(why) = self.refused(page, layer) {
            return Err(why);
        }
        self.chosen = Some((page, layer));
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
        let (page, layer) = self
            .chosen
            .ok_or(SketchError::BadValue("Choose a sketch first."))?;
        let source = project
            .pages
            .iter()
            .find(|p| p.id == page)
            .and_then(|p| p.layer(layer))
            .ok_or(SketchError::NotFound(layer))?;
        let all: Vec<Id> = source.sketch.elements.iter().map(|e| e.id).collect();
        let copy = source.sketch.extract(&all);
        let index = self
            .target_index(project)
            .ok_or(SketchError::NotFound(self.target_page))?;
        let Project { pages, ids, .. } = project;
        let target = pages
            .get_mut(index)
            .and_then(|p| p.layer_mut(self.target_layer))
            .ok_or(SketchError::NotFound(self.target_layer))?;
        let made = target.sketch.insert(ids, &copy)?;
        let refs = made
            .into_iter()
            .map(|element| ElementRef {
                layer: self.target_layer,
                element,
            })
            .collect();
        Ok((index, refs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(p: &Project, page: usize, name: &str) -> Id {
        p.pages[page]
            .layers()
            .iter()
            .find(|v| v.layer.name == name)
            .unwrap()
            .layer
            .id
    }

    #[test]
    fn choose_refuses_the_target_and_take_copies_without_projections() {
        let mut p = Project::sample("t");
        let mark = layer(&p, 1, "Mark");
        let holes = layer(&p, 0, "Holes");
        let mut tool = InsertTool::start(&p.pages[1], mark).unwrap();
        tool.choosing = true;
        assert_eq!(tool.choose(p.pages[1].id, mark), Err(SAME));
        assert!(tool.choosing, "a refused choice keeps the choose mode");
        assert!(tool.take(&mut p).is_err());
        tool.choose(p.pages[0].id, holes).unwrap();
        assert!(!tool.choosing);
        let before = p.pages[1].layer(mark).unwrap().sketch.elements.len();
        let (index, refs) = tool.take(&mut p).unwrap();
        assert_eq!(index, 1);
        // The four holes; the projected left edge stays behind.
        assert_eq!(refs.len(), 4);
        let mark_sketch = &p.pages[1].layer(mark).unwrap().sketch;
        assert_eq!(mark_sketch.elements.len(), before + 4);
        assert!(mark_sketch.elements.iter().all(|e| e.link.is_none()));
        assert_eq!(p.validate(), Ok(()));
    }

    #[test]
    fn start_refuses_a_locked_layer() {
        let p = Project::sample("t");
        let construction = layer(&p, 0, "Construction");
        assert_eq!(
            InsertTool::start(&p.pages[0], construction),
            Err(SketchError::LockedLayer)
        );
    }
}
