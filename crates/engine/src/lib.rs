//! L4: the history of an open project (spec 022). Each step keeps a full copy of the project, so
//! an action needs no code of its own for Undo.
mod name;

use name::change_name;
use sketchanova_doc::Project;
use std::collections::VecDeque;

/// The number of steps that Undo can remove (FR-004).
// shortcut: 100 steps with 100 000 elements need about 1.8 GB, share the copies of unchanged sketches when projects become so large.
pub const MAX_STEPS: usize = 100;

/// True if the user sees no difference. The next free id is not content.
pub fn same_content(a: &Project, b: &Project) -> bool {
    a.name == b.name && a.unit == b.unit && a.pages == b.pages
}

struct Step<V> {
    /// The copy from the other side of the step: before it in `undo`, after it in `redo`.
    project: Project,
    name: &'static str,
    before: V,
    after: V,
}

/// The steps of one open project. `V` is what the user interface restores with a step, for
/// example the selection.
pub struct History<V> {
    /// The project after the last step, Undo or Redo.
    now: Project,
    undo: VecDeque<Step<V>>,
    redo: Vec<Step<V>>,
}

impl<V> History<V> {
    pub fn new(project: Project) -> Self {
        Self {
            now: project,
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    /// The project after the last step, Undo or Redo.
    pub fn current(&self) -> &Project {
        &self.now
    }

    /// True if `project` has a change that is not a step yet.
    pub fn is_open(&self, project: &Project) -> bool {
        !same_content(&self.now, project)
    }

    /// Makes a step from the last copy to `project`. A project with the same content makes no
    /// step (FR-010). Without a `name`, the difference gives it.
    pub fn record(&mut self, project: &Project, name: Option<&'static str>, before: V, after: V) {
        if !self.is_open(project) {
            self.now.ids = project.ids.clone();
            return;
        }
        let name = name.unwrap_or_else(|| change_name(&self.now, project));
        self.redo.clear();
        if self.undo.len() == MAX_STEPS {
            self.undo.pop_front();
        }
        self.undo.push_back(Step {
            project: std::mem::replace(&mut self.now, project.clone()),
            name,
            before,
            after,
        });
    }

    /// Goes back one step. The result is the project and the view from before the step.
    pub fn undo(&mut self) -> Option<(&Project, &V)> {
        let mut step = self.undo.pop_back()?;
        self.swap(&mut step);
        self.redo.push(step);
        Some((&self.now, &self.redo.last()?.before))
    }

    /// Applies the last undone step again. The result is the project and the view after it.
    pub fn redo(&mut self) -> Option<(&Project, &V)> {
        let mut step = self.redo.pop()?;
        self.swap(&mut step);
        self.undo.push_back(step);
        Some((&self.now, &self.undo.back()?.after))
    }

    /// The next free id never becomes smaller, so an id never refers to two items.
    fn swap(&mut self, step: &mut Step<V>) {
        std::mem::swap(&mut self.now, &mut step.project);
        self.now.ids.next = self.now.ids.next.max(step.project.ids.next);
    }

    pub fn undo_name(&self) -> Option<&'static str> {
        self.undo.back().map(|s| s.name)
    }

    pub fn redo_name(&self) -> Option<&'static str> {
        self.redo.last().map(|s| s.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_geom::Point;

    fn add_line(project: &mut Project, x: f64) {
        let Project { pages, ids, .. } = project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        geometry
            .add_line(ids, Point::new(x, 0.0), Point::new(x, 1.0))
            .unwrap();
    }

    #[test]
    fn undo_and_redo_give_the_content_the_name_and_the_view() {
        let start = Project::new("Test");
        let mut history = History::new(start.clone());
        assert!(history.undo().is_none() && history.redo().is_none());
        let mut project = start.clone();
        add_line(&mut project, 1.0);
        assert!(history.is_open(&project));
        history.record(&project, Some("Line"), 1, 2);
        assert!(!history.is_open(&project));
        assert_eq!(history.undo_name(), Some("Line"));
        assert_eq!(history.redo_name(), None);

        let (undone, view) = history.undo().unwrap();
        assert!(same_content(undone, &start));
        assert_eq!(*view, 1);
        // A new item after Undo gets a new id.
        assert_eq!(undone.ids.next, project.ids.next);
        assert_eq!(
            (history.undo_name(), history.redo_name()),
            (None, Some("Line"))
        );

        let (redone, view) = history.redo().unwrap();
        assert_eq!((redone, *view), (&project, 2));
    }

    #[test]
    fn a_step_clears_redo_but_an_action_without_effect_does_not() {
        let mut project = Project::new("Test");
        let mut history = History::new(project.clone());
        project.name = "A".into();
        history.record(&project, Some("A"), (), ());
        project = history.undo().unwrap().0.clone();
        // A failed action can use an id.
        project.ids.next += 5;
        history.record(&project, None, (), ());
        assert_eq!(history.undo_name(), None);
        assert_eq!(history.redo_name(), Some("A"));
        project.name = "B".into();
        history.record(&project, Some("B"), (), ());
        assert_eq!(history.redo_name(), None);
        assert_eq!(history.undo_name(), Some("B"));
    }

    #[test]
    fn a_full_history_loses_only_the_oldest_step() {
        let mut project = Project::new("0");
        let mut history = History::new(project.clone());
        for i in 1..=MAX_STEPS + 1 {
            project.name = i.to_string();
            history.record(&project, None, (), ());
        }
        let mut last = String::new();
        let mut count = 0;
        while let Some((project, ())) = history.undo() {
            last.clone_from(&project.name);
            count += 1;
        }
        assert_eq!((count, last.as_str()), (MAX_STEPS, "1"));
    }

    /// SC-001: each state after Undo and Redo is the recorded state.
    #[test]
    fn random_changes_undo_and_redo_give_the_recorded_states() {
        let mut seed = 7_u64;
        let mut random = |n: u64| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) % n
        };
        let mut project = Project::sample("Test");
        let mut history = History::new(project.clone());
        // All states and the index of the current one.
        let (mut states, mut at) = (vec![project.clone()], 0);
        let mut changes = 0;
        while changes < 1_000 {
            match random(5) {
                0 => {
                    if let Some((p, _)) = history.undo() {
                        project = p.clone();
                        at -= 1;
                    }
                }
                1 => {
                    if let Some((p, _)) = history.redo() {
                        project = p.clone();
                        at += 1;
                    }
                }
                _ => {
                    match random(4) {
                        0 => project.name = format!("Name {changes}"),
                        1 if project.pages.len() > 3 => project.delete_page(1).unwrap(),
                        1 => drop(project.add_page()),
                        2 => project.pages[0].width_mm += 1.0,
                        _ => add_line(&mut project, f64::from(changes)),
                    }
                    history.record(&project, None, (), ());
                    changes += 1;
                    states.truncate(at + 1);
                    states.push(project.clone());
                    at += 1;
                }
            }
            assert!(same_content(&project, &states[at]));
            project.validate().unwrap();
        }
        let mut steps = 0;
        while let Some((p, ())) = history.undo() {
            at -= 1;
            steps += 1;
            assert!(same_content(p, &states[at]));
        }
        assert_eq!(steps, MAX_STEPS);
        while let Some((p, ())) = history.redo() {
            at += 1;
            assert!(same_content(p, &states[at]));
        }
        assert_eq!(at, states.len() - 1);
    }
}
