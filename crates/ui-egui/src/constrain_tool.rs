//! The constraint commands use the target and the cancellation rules of the draw tools.
use crate::draw_tool::{DrawKind, DrawTool};
use sketchanova_doc::{ConstraintCommand as Command, Geometry};
use sketchanova_geom::Point;
use sketchanova_sketch::{Ref, Shape};

pub const EQUAL: &str = "Equal";
pub const TANGENT: &str = "Tangent";
pub const PIN: &str = "Pin";
pub const AXIS: &str = "Horizontal / Vertical";
pub const SAME: &str = "Coincident";
pub const RIGHT: &str = "Perpendicular";

pub const fn label(command: Command) -> &'static str {
    match command {
        Command::HorizontalVertical => AXIS,
        Command::Coincident => SAME,
        Command::Pin => PIN,
        Command::Equal => EQUAL,
        Command::Tangent => TANGENT,
        Command::Perpendicular => RIGHT,
    }
}

fn accepts(command: Command, first: Option<&Shape>, next: &Shape) -> bool {
    let line = matches!(next, Shape::Line { .. });
    if !line && !matches!(next, Shape::Arc { .. } | Shape::Circle { .. }) {
        return false;
    }
    let Some(first) = first else { return true };
    let first_line = matches!(first, Shape::Line { .. });
    match command {
        Command::Equal => line == first_line,
        Command::Tangent => !line || !first_line,
        _ => false,
    }
}

impl DrawTool {
    fn first_shape<'a>(&self, g: &'a Geometry) -> Option<&'a Shape> {
        let Ref::Element(id) = self.first? else {
            return None;
        };
        Some(&g.element(id)?.shape)
    }

    pub fn second_prompt(&self, g: &Geometry) -> Option<&'static str> {
        let line = matches!(self.first_shape(g)?, Shape::Line { .. });
        Some(match (self.command()?, line) {
            (Command::Equal, true) => "Click another line. Press Escape to remove the first line.",
            (Command::Equal, false) | (Command::Tangent, true) => {
                "Click a circle or an arc. Press Escape to remove the first element."
            }
            (Command::Tangent, false) => {
                "Click a line, a circle or an arc. Press Escape to remove the first element."
            }
            _ => return None,
        })
    }

    pub fn command(&self) -> Option<Command> {
        if let DrawKind::Constrain(c) = self.kind {
            Some(c)
        } else {
            None
        }
    }
    pub fn constraint_prompt(&self) -> Option<&'static str> {
        Some(match (self.command()?, self.first) {
            (Command::HorizontalVertical, None) => {
                "Click a line or the first point. Press Escape to stop."
            }
            (Command::HorizontalVertical, Some(_)) => {
                "Click the second point. Press Escape to remove the first point."
            }
            (Command::Coincident, None) => "Click the point to move. Press Escape to stop.",
            (Command::Coincident, Some(Ref::Element(_))) => {
                "Click the point to move onto the first element. Press Escape to remove the first element."
            }
            (Command::Coincident, Some(Ref::Point(_))) => {
                "Click another point, a line, a circle or an arc. Press Escape to remove the first point."
            }
            (Command::Equal | Command::Tangent, _) => {
                "Click the line, circle or arc that stays in position. Press Escape to stop."
            }
            (Command::Pin, _) => "Click a point to pin it. Press Escape to stop.",
            (Command::Perpendicular, None) => "Click the first line. Press Escape to stop.",
            (Command::Perpendicular, Some(_)) => {
                "Click the line to turn. Press Escape to remove the first line."
            }
        })
    }

    pub fn pick(&self, g: &Geometry, at: Point, tolerance: f64) -> Option<Ref> {
        let Some(command) = self.command() else {
            return self.dimension_pick(g, at, tolerance);
        };
        // An element cannot have a Coincident constraint with its own point.
        let own = match self.first {
            Some(Ref::Element(id)) => g.element(id).map(|e| e.shape.points()),
            _ => None,
        }
        .unwrap_or_default();
        let first = self.first_shape(g);
        let mut point = None;
        let mut curve = None;
        let mut dp = tolerance;
        let mut dc = tolerance;
        for item in g.drawing().into_iter().filter(|item| item.visible) {
            let e = item.element;
            if !matches!(
                command,
                Command::Perpendicular | Command::Equal | Command::Tangent
            ) {
                for id in e.shape.points() {
                    if self.first != Some(Ref::Point(id))
                        && !own.contains(&id)
                        && let Some(p) = g.point(id)
                    {
                        let d = p.pos.distance(at);
                        if d <= dp {
                            point = Some(Ref::Point(id));
                            dp = d;
                        }
                    }
                }
            }
            let allowed = match command {
                Command::HorizontalVertical => {
                    self.first.is_none() && matches!(e.shape, Shape::Line { .. })
                }
                Command::Coincident => {
                    matches!(self.first,Some(Ref::Point(p)) if !e.shape.points().contains(&p))
                        && matches!(
                            e.shape,
                            Shape::Line { .. } | Shape::Circle { .. } | Shape::Arc { .. }
                        )
                }
                Command::Equal | Command::Tangent => accepts(command, first, &e.shape),
                Command::Pin => false,
                Command::Perpendicular => matches!(e.shape, Shape::Line { .. }),
            };
            if allowed
                && self.first != Some(Ref::Element(e.id))
                && let Some(entity) = g.resolve(e)
            {
                let d = entity.distance(at);
                if d <= dc {
                    curve = Some(Ref::Element(e.id));
                    dc = d;
                }
            }
        }
        point.or(curve)
    }

    pub fn choose(&mut self, part: Ref) -> Option<Vec<Ref>> {
        let command = self.command()?;
        if command == Command::Pin {
            return matches!(part, Ref::Point(_)).then_some(vec![part]);
        }
        if self.first == Some(part) {
            return None;
        }
        if let Some(first) = self.first.take() {
            // The point that moves is the first part of Coincident (spec 033, FR-015).
            return Some(match (first, part) {
                (Ref::Element(_), Ref::Point(_)) => vec![part, first],
                _ => vec![first, part],
            });
        }
        if command == Command::HorizontalVertical && matches!(part, Ref::Element(_)) {
            return Some(vec![part]);
        }
        self.first = Some(part);
        None
    }
}

/// Keep the symbols visible after the pointer leaves the last pick.
pub fn completed_selection(
    sketch: &sketchanova_doc::Sketch,
    parts: &[Ref],
) -> Vec<sketchanova_doc::ElementRef> {
    let mut selected = Vec::new();
    for &part in parts {
        let element = match part {
            Ref::Element(id) => id,
            Ref::Point(p) => {
                // For a shared point, use the last visible owner as in pick.
                let Some(item) = sketch
                    .geometry
                    .drawing()
                    .into_iter()
                    .rev()
                    .find(|item| item.visible && item.element.shape.points().contains(&p))
                else {
                    continue;
                };
                item.element.id
            }
        };
        let r = sketchanova_doc::ElementRef {
            sketch: sketch.id,
            element,
        };
        if !selected.contains(&r) {
            selected.push(r);
        }
    }
    selected
}

/// The parts that the command can use, if it accepts each selected element. Only Point elements
/// supply points. A pick can also supply an end or a centre.
fn selected_parts(
    command: Command,
    tab: &crate::Tab,
    sketch: sketchanova_doc::Id,
) -> Option<Vec<Ref>> {
    let g = &tab.project.pages.get(tab.page)?.sketch(sketch)?.geometry;
    let mut parts = Vec::new();
    for r in &tab.selection {
        if r.sketch != sketch {
            return None;
        }
        let e = g.element(r.element)?;
        parts.push(match (&e.shape, command) {
            (
                Shape::Point { p },
                Command::Pin | Command::Coincident | Command::HorizontalVertical,
            ) => Ref::Point(*p),
            (_, Command::Pin) => return None,
            (Shape::Line { .. }, _)
            | (
                Shape::Circle { .. } | Shape::Arc { .. },
                Command::Coincident | Command::Equal | Command::Tangent,
            ) => Ref::Element(e.id),
            _ => return None,
        });
    }
    Some(parts)
}

/// The selected element that becomes the first choice of the tool (spec 033, FR-013). A hidden
/// element would stop the tool.
pub fn first_choice(
    command: Command,
    tab: &crate::Tab,
    sketch: sketchanova_doc::Id,
) -> Option<Ref> {
    let &[part] = selected_parts(command, tab, sketch)?.as_slice() else {
        return None;
    };
    let id = tab.selection.first()?.element;
    let g = &tab.project.pages.get(tab.page)?.sketch(sketch)?.geometry;
    let drawing = g.drawing();
    let shown = drawing.iter().any(|i| i.visible && i.element.id == id);
    shown.then_some(part)
}

/// The parts of a complete selection. The command then needs no tool.
pub fn selection(
    command: Command,
    tab: &crate::Tab,
    sketch: sketchanova_doc::Id,
) -> Option<Vec<Ref>> {
    let mut parts = selected_parts(command, tab, sketch)?;
    if matches!(command, Command::Equal | Command::Tangent) {
        let [Ref::Element(first), rest @ ..] = parts.as_slice() else {
            return None;
        };
        if rest.is_empty() || command == Command::Tangent && rest.len() != 1 {
            return None;
        }
        let g = &tab.project.pages.get(tab.page)?.sketch(sketch)?.geometry;
        let shape = &g.element(*first)?.shape;
        for &part in rest {
            let Ref::Element(id) = part else { return None };
            if id == *first || !accepts(command, Some(shape), &g.element(id)?.shape) {
                return None;
            }
        }
        return Some(parts);
    }
    let lines = parts.iter().all(|p| matches!(p, Ref::Element(_)));
    match (command, parts.as_slice()) {
        (Command::Pin, [_, ..]) => Some(parts),
        (Command::HorizontalVertical, [_, ..]) if lines => Some(parts),
        (Command::HorizontalVertical, [Ref::Point(_), Ref::Point(_)])
        | (Command::Perpendicular, [_, _])
        | (Command::Coincident, [Ref::Point(_), _]) => Some(parts),
        (Command::Coincident, [Ref::Element(_), Ref::Point(_)]) => {
            parts.reverse();
            Some(parts)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SketchApp, Tab, draw_tool::DrawTarget};
    use sketchanova_doc::Project;
    use sketchanova_sketch::Ids;

    #[test]
    fn only_the_permitted_parts_have_a_pick() {
        let mut g = Geometry::default();
        let mut ids = Ids::default();
        let a = g
            .add_line(&mut ids, Point::default(), Point::new(10., 0.))
            .unwrap();
        let b = g
            .add_line(&mut ids, Point::new(20., 0.), Point::new(20., 5.))
            .unwrap();
        let [p, q] = g.element(a).unwrap().shape.ends().unwrap();
        let tab = Tab::new(Project::new("Test"));
        let target = DrawTarget::active(0, &tab).unwrap();
        let mut tool = DrawTool::new(DrawKind::Constrain(Command::Coincident), target);
        assert_eq!(tool.pick(&g, Point::new(0.6, 0.), 0.6), Some(Ref::Point(p)));
        assert_eq!(tool.pick(&g, Point::new(5., 0.), 0.6), None);
        tool.choose(Ref::Point(p));
        assert_eq!(tool.pick(&g, Point::default(), 0.6), None);
        assert_eq!(
            tool.pick(&g, Point::new(20., 2.), 0.6),
            Some(Ref::Element(b))
        );
        assert_eq!(
            tool.choose(Ref::Point(q)),
            Some(vec![Ref::Point(p), Ref::Point(q)])
        );
        tool.kind = DrawKind::Constrain(Command::HorizontalVertical);
        assert_eq!(tool.choose(Ref::Element(a)), Some(vec![Ref::Element(a)]));
        tool.choose(Ref::Point(p));
        assert_eq!(tool.pick(&g, Point::new(20., 2.), 0.6), None);
        assert!(tool.end_series());
        tool.kind = DrawKind::Constrain(Command::Perpendicular);
        assert_eq!(tool.pick(&g, Point::default(), 0.6), Some(Ref::Element(a)));
        tool.choose(Ref::Element(a));
        assert_eq!(tool.pick(&g, Point::new(5., 0.), 0.6), None);
        assert_eq!(
            tool.choose(Ref::Element(b)),
            Some(vec![Ref::Element(a), Ref::Element(b)])
        );
    }

    #[test]
    fn access_and_undo_apply_to_the_first_choice() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let l = page
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .add_line(&mut project.ids, Point::default(), Point::new(2., 0.))
            .unwrap();
        app.tabs = vec![Tab::new(project)];
        app.ribbon.start_command(RIGHT);
        app.sync_draw_tool();
        app.draw_tool.as_mut().unwrap().choose(Ref::Element(l));
        app.undo_or_redo(false);
        assert_eq!(app.draw_tool.as_ref().unwrap().first, None);
        let layer = app.tabs[0].project.pages[0].sketch_mut(sketch).unwrap();
        layer.locked = true;
        app.sync_draw_tool();
        assert!(app.draw_tool.is_none());
        let layer = app.tabs[0].project.pages[0].sketch_mut(sketch).unwrap();
        layer.locked = false;
        layer.visible = false;
        app.ribbon.start_command(RIGHT);
        app.sync_draw_tool();
        assert!(matches!(app.modal, Some(crate::Modal::ShowSketch(..))));
    }

    #[test]
    fn review_pick_skips_the_first_choice() {
        let mut g = Geometry::default();
        let mut ids = Ids::default();
        let a = g
            .add_line(&mut ids, Point::default(), Point::new(10., 0.))
            .unwrap();
        let b = g
            .add_line(&mut ids, Point::new(10., 0.), Point::new(20., 0.))
            .unwrap();
        let p = g.element(a).unwrap().shape.ends().unwrap()[1];
        let q = g.element(b).unwrap().shape.ends().unwrap()[0];
        let tab = Tab::new(Project::new("Test"));
        let mut t = DrawTool::new(
            DrawKind::Constrain(Command::Coincident),
            DrawTarget::active(0, &tab).unwrap(),
        );
        t.choose(Ref::Point(q));
        assert_eq!(t.pick(&g, Point::new(10., 0.), 0.6), Some(Ref::Point(p)));
        assert_eq!(t.pick(&g, Point::new(15., 0.), 0.6), None);
        let r = g.add_point(&mut ids, Point::new(5., 0.)).unwrap();
        g.add_element(&mut ids, "P", Shape::Point { p: r }).unwrap();
        t.first = Some(Ref::Point(r));
        assert_eq!(t.pick(&g, Point::new(5.1, 0.), 0.6), Some(Ref::Element(a)));
    }
    #[test]
    fn review_hidden_or_deleted_choice_stops_the_tool() {
        for deleted in [false, true] {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let page = &mut project.pages[0];
            let sketch = page.sketches()[0].sketch.id;
            let l = page
                .sketch_mut(sketch)
                .unwrap()
                .geometry
                .add_line(&mut project.ids, Point::default(), Point::new(10., 0.))
                .unwrap();
            app.tabs = vec![Tab::new(project)];
            app.ribbon.start_command(RIGHT);
            app.sync_draw_tool();
            app.draw_tool.as_mut().unwrap().choose(Ref::Element(l));
            let g = &mut app.tabs[0].project.pages[0]
                .sketch_mut(sketch)
                .unwrap()
                .geometry;
            if deleted {
                g.elements.clear();
            } else {
                g.element_mut(l).unwrap().visible = false;
            }
            app.sync_draw_tool();
            assert!(app.draw_tool.is_none());
            assert!(
                app.ribbon
                    .notice
                    .as_ref()
                    .unwrap()
                    .contains("first element")
            );
        }
    }

    #[test]
    fn equal_and_tangent_filter_each_pick_and_keep_the_selection_order() {
        use Ref::Element as E;
        use sketchanova_doc::ElementRef;
        let mut project = Project::new("Test");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let ids = &mut project.ids;
        let a = g
            .add_line(ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        let b = g
            .add_line(ids, Point::new(10., 0.), Point::new(16., 0.))
            .unwrap();
        let circle = g.add_circle(ids, Point::new(20., 0.), 2.).unwrap();
        let center = g.add_point(ids, Point::new(30., 0.)).unwrap();
        let start = g.add_point(ids, Point::new(32., 0.)).unwrap();
        let end = g.add_point(ids, Point::new(30., 2.)).unwrap();
        let arc = g
            .add_element(ids, "Arc", Shape::Arc { center, start, end })
            .unwrap();
        let third = g.add_circle(ids, Point::new(40., 0.), 4.).unwrap();
        let mut tab = Tab::new(project);
        let target = DrawTarget::active(0, &tab).unwrap();
        let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
        for command in [Command::Equal, Command::Tangent] {
            for first in [a, circle, arc] {
                let mut tool = DrawTool::new(DrawKind::Constrain(command), target);
                assert!(tool.prompt().contains("Escape to stop"));
                tool.choose(E(first));
                let prompt = tool.second_prompt(g).unwrap();
                assert!(prompt.contains("Escape to remove"));
                let only_lines = command == Command::Equal && first == a;
                let only_curves = command == Command::Tangent && first == a
                    || command == Command::Equal && first != a;
                assert_eq!(prompt.contains("circle or an arc"), !only_lines);
                assert_eq!(prompt.contains("line"), !only_curves);
                for (id, x) in [(a, 0.), (b, 10.), (circle, 22.), (arc, 32.)] {
                    let allowed = if [a, b].contains(&id) {
                        !only_curves
                    } else {
                        !only_lines
                    };
                    assert_eq!(
                        tool.pick(g, Point::new(x, 0.), 0.1),
                        (allowed && first != id).then_some(E(id))
                    );
                }
            }
        }
        for (ids, equal, tangent) in [
            (vec![arc, circle, third], true, false),
            (vec![circle, arc], true, true),
            (vec![circle, a], false, true),
            (vec![a, arc], false, true),
            (vec![b, a], true, false),
            (vec![b, a, arc], false, false),
        ] {
            tab.selection = ids
                .iter()
                .map(|&element| ElementRef { sketch, element })
                .collect();
            for (cmd, ok) in [(Command::Equal, equal), (Command::Tangent, tangent)] {
                assert_eq!(
                    selection(cmd, &tab, sketch),
                    ok.then(|| ids.iter().copied().map(E).collect())
                );
            }
        }
    }
}
