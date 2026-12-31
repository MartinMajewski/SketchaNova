//! The interface of the dimensions (specification 039).
#[path = "constraint_hover.rs"]
mod constraint_hover;
use super::*;
use crate::dimension_tool::{ANGLE, DIMENSION, DISTANCE, RADIUS};
use sketchanova_geom::Unit;
use sketchanova_sketch::{Constraint, ConstraintKind as K, Geometry, Ref};

const ZOOM: f32 = 5.0;

struct Fix {
    app: SketchApp,
    ctx: egui::Context,
    sketch: Id,
    /// A line of 40 mm, a second line at an angle, a line on the first line, a circle and an arc.
    e: [Id; 5],
}

fn fix() -> Fix {
    let ctx = egui::Context::default();
    let mut app = SketchApp::new(&ctx, None);
    let mut project = Project::new("Test");
    let page = &mut project.pages[0];
    let sketch = page.sketches()[0].sketch.id;
    let g = &mut page.sketch_mut(sketch).unwrap().geometry;
    let ids = &mut project.ids;
    let p = Point::new;
    let base = g.add_line(ids, p(20., 10.), p(60., 10.)).unwrap();
    let slope = g.add_line(ids, p(20., 30.), p(50., 45.)).unwrap();
    let same = g.add_line(ids, p(70., 10.), p(80., 10.)).unwrap();
    let circle = g.add_circle(ids, p(75., 40.), 6.).unwrap();
    let start = g.add_point(ids, p(45., 25.)).unwrap();
    let end = g.add_point(ids, p(40., 30.)).unwrap();
    let center = g.add_point(ids, p(40., 25.)).unwrap();
    let arc = g
        .add_element(
            ids,
            "Arc 1",
            sketchanova_sketch::Shape::Arc { center, start, end },
        )
        .unwrap();
    app.tabs = vec![Tab::new(project)];
    let view = &mut app.tabs[0].view;
    view.fit_pending = false;
    view.zoom = ZOOM;
    view.center = egui::pos2(50., 30.);
    frame_events(&mut app, &ctx, vec![]);
    frame_events(&mut app, &ctx, vec![]);
    Fix {
        app,
        ctx,
        sketch,
        e: [base, slope, same, circle, arc],
    }
}

impl Fix {
    fn frame(&mut self) -> egui::FullOutput {
        frame_events(&mut self.app, &self.ctx, vec![])
    }

    fn screen(&mut self, x: f64, y: f64) -> egui::Pos2 {
        let output = self.frame();
        let sheet = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == theme::DARK.sheet => Some(r.rect),
                _ => None,
            })
            .unwrap();
        sheet.left_bottom() + egui::vec2(x as f32, -y as f32) * ZOOM
    }

    fn click(&mut self, x: f64, y: f64) {
        let at = self.screen(x, y);
        // A second click in a short time is a double-click.
        self.wait();
        click_at(&mut self.app, &self.ctx, at);
    }

    fn wait(&mut self) {
        for _ in 0..30 {
            self.frame();
        }
    }

    fn start(&mut self, command: &'static str) {
        self.app.ribbon.start_command(command);
        self.frame();
        self.frame();
    }

    fn key(&mut self, key: egui::Key) {
        for pressed in [true, false] {
            frame_events(&mut self.app, &self.ctx, vec![key_event(key, pressed)]);
        }
        self.frame();
    }

    fn enter(&mut self, text: &str) {
        type_text(&mut self.app, &self.ctx, text);
        self.key(egui::Key::Enter);
    }

    fn g(&self) -> &Geometry {
        &self.app.tabs[0].project.pages[0]
            .sketch(self.sketch)
            .unwrap()
            .geometry
    }

    fn g_mut(&mut self) -> &mut Geometry {
        &mut self.app.tabs[0].project.pages[0]
            .sketch_mut(self.sketch)
            .unwrap()
            .geometry
    }

    fn dimensions(&self) -> Vec<Constraint> {
        let all = self.g().constraints.iter();
        all.filter(|c| c.kind.is_dimension()).cloned().collect()
    }

    fn length(&self, e: Id) -> f64 {
        let [a, b] = self.g().element(e).unwrap().shape.ends().unwrap();
        let at = |p| self.g().point(p).unwrap().pos;
        at(a).distance(at(b))
    }

    fn element(&self, element: Id) -> ElementRef {
        ElementRef {
            sketch: self.sketch,
            element,
        }
    }

    fn field(&self) -> Option<&str> {
        self.app.dimension_field.as_ref().map(|f| f.text())
    }

    fn error(&self) -> Option<String> {
        self.app.dimension_field.as_ref()?.error.clone()
    }

    fn steps(&self) -> Option<&'static str> {
        self.app.tabs[0].history.undo_name()
    }

    fn sees(&mut self, text: &str) -> bool {
        text_pos(&self.frame(), text).is_some()
    }

    /// The length dimension of the first line, 8 mm above it.
    fn add_length(&mut self) -> Constraint {
        self.start(DISTANCE);
        self.click(40., 10.);
        self.click(40., 18.);
        self.key(egui::Key::Enter);
        self.key(egui::Key::Escape);
        assert_eq!(self.app.ribbon.tool, None);
        self.dimensions()[0].clone()
    }
}

#[test]
fn a_length_by_clicks_is_one_step_and_the_tool_stays() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    assert_eq!(
        f.app.draw_tool.as_ref().unwrap().parts(),
        [Ref::Element(f.e[0])]
    );
    f.click(40., 18.);
    assert_eq!(f.field(), Some("40"));
    f.enter("30");
    assert_eq!(f.field(), None);
    assert!((f.length(f.e[0]) - 30.).abs() < 1e-6);
    assert_eq!(f.app.tabs[0].selection, [f.element(f.e[0])]);
    assert!(f.app.draw_tool.is_some());
    assert_eq!(f.steps(), Some(DISTANCE));
    assert!(f.sees("30.00 mm"));
    // One step takes away the dimension and the change of the geometry.
    f.app.undo_or_redo(false);
    assert!(f.dimensions().is_empty());
    assert!((f.length(f.e[0]) - 40.).abs() < 1e-9);
}

#[test]
fn the_selection_starts_at_the_position_or_gives_the_first_choice() {
    let mut f = fix();
    f.app.tabs[0].selection = vec![f.element(f.e[3])];
    f.start(RADIUS);
    assert_eq!(
        f.app.draw_tool.as_ref().unwrap().parts(),
        [Ref::Element(f.e[3])]
    );
    f.click(90., 40.);
    assert_eq!(f.field(), Some("12"));
    f.key(egui::Key::Enter);
    assert!(f.sees("Ø 12.00 mm"));
    f.key(egui::Key::Escape);
    // Two lines are complete for Angle.
    f.app.tabs[0].selection = vec![f.element(f.e[0]), f.element(f.e[1])];
    f.start(ANGLE);
    assert_eq!(f.app.draw_tool.as_ref().unwrap().parts().len(), 2);
}

#[test]
fn a_radius_and_the_commands_permit_only_their_types() {
    let mut f = fix();
    f.start(RADIUS);
    f.click(40., 10.);
    assert_eq!(f.app.draw_tool.as_ref().unwrap().parts(), []);
    f.click(45., 25.);
    f.click(52., 33.);
    f.key(egui::Key::Enter);
    assert!(matches!(f.dimensions()[0].kind, K::Radius(_)));
    assert!(f.sees("R 5.00 mm"));
}

#[test]
fn an_angle_shows_the_angle_or_its_supplement() {
    let mut f = fix();
    f.start(ANGLE);
    f.click(40., 10.);
    f.click(35., 37.5);
    assert_eq!(f.app.draw_tool.as_ref().unwrap().parts().len(), 2);
    // The lines meet at (-20, 10).
    f.click(20., 20.);
    let angle = 0.5_f64.atan().to_degrees();
    assert_eq!(f.field(), Some("26.565"));
    f.key(egui::Key::Enter);
    let K::Angle(stored) = f.dimensions()[0].kind else {
        panic!("an angle")
    };
    assert!((stored - angle).abs() < 1e-9);
    assert!(f.sees("26.6°"));
    f.g_mut().constraints.clear();
    f.key(egui::Key::Escape);
    f.app.tabs[0].selection.clear();
    f.start(ANGLE);
    f.click(40., 10.);
    f.click(35., 37.5);
    // Below the first line and on the right of the intersection: the supplement.
    f.click(10., 3.);
    assert_eq!(f.field(), Some("153.435"));
    f.enter("150");
    let K::Angle(stored) = f.dimensions()[0].kind else {
        panic!("an angle")
    };
    assert!((stored - 30.).abs() < 1e-6, "{stored}");
}

#[test]
fn the_command_dimension_gives_the_type_of_the_table() {
    let mut f = fix();
    f.start(DIMENSION);
    f.click(75., 46.);
    f.click(88., 45.);
    f.key(egui::Key::Enter);
    assert!(matches!(f.dimensions()[0].kind, K::Radius(_)));
    // Two points give a distance.
    f.click(20., 30.);
    f.click(20., 10.);
    f.click(12., 20.);
    f.key(egui::Key::Enter);
    assert_eq!(f.dimensions()[1].kind, K::Distance(20.));
}

#[test]
fn escape_and_a_right_click_go_back_one_level() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    f.key(egui::Key::Escape);
    assert_eq!(f.app.draw_tool.as_ref().unwrap().parts(), []);
    for right in [false, true] {
        f.click(40., 10.);
        f.click(40., 18.);
        assert!(f.field().is_some());
        if right {
            let at = f.screen(40., 18.);
            for pressed in [true, false] {
                let button = egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                let events = vec![egui::Event::PointerMoved(at), button];
                frame_events(&mut f.app, &f.ctx, events);
            }
            f.frame();
        } else {
            f.key(egui::Key::Escape);
        }
        assert_eq!(f.field(), None);
        assert!(f.dimensions().is_empty());
        assert_eq!(f.app.draw_tool.as_ref().unwrap().parts(), []);
    }
    f.key(egui::Key::Escape);
    assert!(f.app.draw_tool.is_none());
    assert_eq!(f.steps(), None);
}

#[test]
fn a_choice_with_the_value_zero_is_refused_with_the_reason() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    f.click(75., 10.);
    assert_eq!(
        f.app.ribbon.notice.as_deref(),
        Some("A distance must be more than 0 mm.")
    );
    assert_eq!(
        f.app.draw_tool.as_ref().unwrap().parts(),
        [Ref::Element(f.e[0])]
    );
    assert_eq!(f.field(), None);
}

#[test]
fn a_bad_value_keeps_the_field_open_with_the_reason() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    f.click(40., 18.);
    for (text, why) in [
        ("0", "A distance must be more than 0 mm."),
        ("-1", "A distance must be more than 0 mm."),
        ("abc", "Type a number."),
    ] {
        f.enter(text);
        assert_eq!(f.error().as_deref(), Some(why), "{text}");
        assert!(f.sees(why));
        // The text stays. Select all of it for the next value.
        let select = command_key(egui::Key::A, false);
        frame_events(&mut f.app, &f.ctx, vec![select]);
    }
    f.enter("12,5");
    assert_eq!(f.field(), None);
    assert!((f.length(f.e[0]) - 12.5).abs() < 1e-6);
}

#[test]
fn the_field_uses_the_unit_and_keeps_an_unchanged_value() {
    let mut f = fix();
    let ends = f.g().element(f.e[0]).unwrap().shape.ends().unwrap();
    for point in &mut f.g_mut().points {
        if point.id == ends[1] {
            point.pos = Point::new(60.123_456_789, 10.);
        }
    }
    f.app.tabs[0].project.unit = sketchanova_geom::Unit::In;
    f.start(DISTANCE);
    f.click(40., 10.);
    f.click(40., 18.);
    assert_eq!(f.field(), Some("1.58"));
    f.key(egui::Key::Enter);
    assert_eq!(f.dimensions()[0].kind, K::Distance(40.123_456_789));
}

#[test]
fn a_click_outside_confirms_or_discards_and_chooses_nothing() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    f.click(40., 18.);
    type_text(&mut f.app, &f.ctx, "abc");
    // On the second line: the click must not choose it.
    f.click(35., 37.5);
    assert_eq!(f.field(), None);
    assert!(f.dimensions().is_empty());
    assert_eq!(f.app.draw_tool.as_ref().unwrap().parts(), []);
    f.click(40., 10.);
    f.click(40., 18.);
    type_text(&mut f.app, &f.ctx, "25");
    f.click(35., 37.5);
    assert_eq!(f.field(), None);
    assert!((f.length(f.e[0]) - 25.).abs() < 1e-6);
    assert_eq!(f.app.draw_tool.as_ref().unwrap().parts(), []);
    assert_eq!(f.app.tabs[0].selection, [f.element(f.e[0])]);
}

#[test]
fn keys_do_not_reach_the_drawing_while_the_field_is_open() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    f.click(40., 18.);
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    let elements = f.g().elements.len();
    for key in [egui::Key::Delete, egui::Key::Backspace, egui::Key::S] {
        f.key(key);
    }
    assert_eq!(f.g().elements.len(), elements);
    assert!(!f.app.ribbon.search_open());
    assert!(f.field().is_some());
}

#[test]
fn a_change_below_the_field_closes_it() {
    for change in 0..3 {
        let mut f = fix();
        f.start(DISTANCE);
        f.click(40., 10.);
        f.click(40., 18.);
        let before = f.g().clone();
        match change {
            0 => f.g_mut().elements[1].visible = false,
            1 => {
                let page = &mut f.app.tabs[0].project.pages[0];
                page.sketch_mut(f.sketch).unwrap().locked = true;
            }
            _ => f.app.new_project(),
        }
        f.frame();
        f.frame();
        assert_eq!(f.field(), None, "{change}");
        if change == 1 {
            assert_eq!(f.g(), &before);
        }
    }
}

#[test]
fn a_refused_value_closes_the_field_and_shows_the_causes() {
    let mut f = fix();
    let ends = f.g().element(f.e[0]).unwrap().shape.ends().unwrap();
    let refs = vec![Ref::Point(ends[0]), Ref::Point(ends[1])];
    let sketch = f.sketch;
    let project = &mut f.app.tabs[0].project;
    let page = &mut project.pages[0];
    page.add_dimension(
        &mut project.ids,
        sketch,
        K::Distance(40.),
        refs,
        Some([0., -6.]),
    )
    .unwrap();
    // Two sides of 40 and 20 mm cannot have a third side of 10 mm.
    let top = page
        .sketch(sketch)
        .unwrap()
        .geometry
        .element(f.e[1])
        .unwrap()
        .shape
        .ends()
        .unwrap()[0];
    page.add_dimension(
        &mut project.ids,
        sketch,
        K::Distance(20.),
        vec![Ref::Point(ends[0]), Ref::Point(top)],
        None,
    )
    .unwrap();
    f.frame();
    f.start(DISTANCE);
    f.click(60., 10.);
    f.click(20., 30.);
    f.click(45., 22.);
    f.enter("10");
    assert_eq!(f.field(), None);
    let warning = f.app.ribbon.warning.as_ref().unwrap();
    assert_eq!(warning.constraints.len(), 2);
    assert_eq!(f.dimensions().len(), 2);
    // The cause shows without a selection, and it blinks.
    f.app.tabs[0].selection.clear();
    assert!(f.sees("40.00 mm"));
    let start = f.ctx.input(|i| i.time);
    f.app.ribbon.warning.as_mut().unwrap().start = Some(start - 0.32);
    assert!(!f.sees("40.00 mm"));
}

#[test]
fn a_dimension_replaces_the_symbol_and_the_automatic_label() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection.clear();
    assert!(!f.sees("40.00 mm"));
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    let output = f.frame();
    // Only the dimension, not also the automatic label and not a symbol.
    let texts = output
        .shapes
        .iter()
        .filter(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "40.00 mm"));
    let symbols = output.shapes.iter().filter(|s| {
        matches!(&s.shape, egui::Shape::Rect(r)
            if r.rect.size() == egui::vec2(20., 20.) && r.fill == theme::DARK.panel)
    });
    assert_eq!((texts.count(), symbols.count()), (1, 0));
}

#[test]
fn the_text_selects_the_dimension_and_a_double_click_opens_the_field() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.wait();
    f.click(40., 18.);
    assert!(f.app.tabs[0].selection.is_empty());
    assert_eq!(
        f.app.tabs[0].dimension.as_ref().unwrap().id,
        f.dimensions()[0].id
    );
    assert!(copy_text(&f.app.tabs[0]).is_none());
    f.click(40., 18.);
    assert_eq!(f.field(), None);
    let at = f.screen(40., 18.);
    f.wait();
    click_at(&mut f.app, &f.ctx, at);
    click_at(&mut f.app, &f.ctx, at);
    assert_eq!(f.field(), Some("40"));
    f.enter("35");
    assert_eq!(f.steps(), Some("Change Dimension"));
    assert!((f.length(f.e[0]) - 35.).abs() < 1e-6);
    f.app.undo_or_redo(false);
    assert!((f.length(f.e[0]) - 40.).abs() < 1e-6);
}

fn drag(f: &mut Fix, from: (f64, f64), to: (f64, f64)) {
    let (from, to) = (f.screen(from.0, from.1), f.screen(to.0, to.1));
    f.wait();
    frame_events(&mut f.app, &f.ctx, click_events(from, true));
    for at in [from.lerp(to, 0.5), to] {
        frame_events(&mut f.app, &f.ctx, vec![egui::Event::PointerMoved(at)]);
    }
    frame_events(&mut f.app, &f.ctx, click_events(to, false));
    f.frame();
}

#[test]
fn a_drag_of_the_text_moves_only_the_dimension() {
    let mut f = fix();
    let c = f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    let points = f.g().points.clone();
    drag(&mut f, (40., 18.), (45., 24.));
    assert_eq!(f.g().points, points);
    let [x, y] = f.dimensions()[0].place.unwrap();
    let [old_x, old_y] = c.place.unwrap();
    assert!(
        (x - old_x - 5.).abs() < 0.3 && (y - old_y - 6.).abs() < 0.3,
        "{x} {y}"
    );
    assert_eq!(f.steps(), Some("Move Dimension"));
    f.app.undo_or_redo(false);
    assert_eq!(f.dimensions()[0].place, c.place);
}

#[test]
fn a_locked_sketch_or_element_refuses_the_field_and_the_drag() {
    for sketch in [true, false] {
        let mut f = fix();
        let c = f.add_length();
        f.app.tabs[0].selection = vec![f.element(f.e[0])];
        if sketch {
            let page = &mut f.app.tabs[0].project.pages[0];
            page.sketch_mut(f.sketch).unwrap().locked = true;
        } else {
            let line = f.e[0];
            f.g_mut().element_mut(line).unwrap().locked = true;
        }
        f.wait();
        drag(&mut f, (40., 18.), (45., 24.));
        assert_eq!(f.dimensions()[0].place, c.place);
        assert!(f.app.tabs[0].lock_flash.is_some());
        f.app.tabs[0].lock_flash = None;
        let at = f.screen(40., 18.);
        f.wait();
        click_at(&mut f.app, &f.ctx, at);
        click_at(&mut f.app, &f.ctx, at);
        assert_eq!(f.field(), None);
        assert!(f.app.tabs[0].lock_flash.is_some());
    }
}

#[test]
fn the_number_field_of_the_list_makes_one_step() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.wait();
    let at = text_pos(&f.frame(), "40.0").expect("the field of the list");
    let steps = |f: &Fix| f.app.tabs[0].history.undo_name();
    let before = steps(&f);
    // A drag of the number: many movements, one step.
    frame_events(&mut f.app, &f.ctx, click_events(at, true));
    for i in 1..=5 {
        let to = at + egui::vec2(10. * i as f32, 0.);
        frame_events(&mut f.app, &f.ctx, vec![egui::Event::PointerMoved(to)]);
        assert_eq!(steps(&f), before);
    }
    let to = at + egui::vec2(50., 0.);
    frame_events(&mut f.app, &f.ctx, click_events(to, false));
    f.frame();
    assert!(f.length(f.e[0]) > 41.);
    assert_eq!(steps(&f), Some("Change Dimension"));
    f.app.undo_or_redo(false);
    assert!((f.length(f.e[0]) - 40.).abs() < 1e-6);
    // Typed text: the value changes one time, at the end.
    f.wait();
    let at = text_pos(&f.frame(), "40.0").expect("the field of the list");
    click_at(&mut f.app, &f.ctx, at);
    type_text(&mut f.app, &f.ctx, "22");
    assert!((f.length(f.e[0]) - 40.).abs() < 1e-6);
    f.key(egui::Key::Enter);
    f.frame();
    assert!(
        (f.length(f.e[0]) - 22.).abs() < 1e-6,
        "{}",
        f.length(f.e[0])
    );
    f.app.undo_or_redo(false);
    assert!((f.length(f.e[0]) - 40.).abs() < 1e-6);
}

#[test]
fn the_svg_export_has_no_dimensions() {
    let mut f = fix();
    let export = |f: &Fix| {
        let page = &f.app.tabs[0].project.pages[0];
        sketchanova_io::svg::to_svg(page, &Default::default(), |_| {})
    };
    let without = export(&f);
    f.add_length();
    assert_eq!(export(&f), without);
    assert!(!without.contains("<text"));
}

#[test]
fn the_tool_badge_does_not_cover_the_value_at_the_pointer() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    let at = f.screen(40., 18.);
    let badges = |out: &egui::FullOutput| {
        let near = |r: &egui::epaint::RectShape| {
            r.fill == theme::DARK.panel && r.rect.center().distance(at) < 45.
        };
        let shapes = out.shapes.iter();
        shapes
            .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if near(r)))
            .count()
    };
    frame_events(&mut f.app, &f.ctx, vec![egui::Event::PointerMoved(at)]);
    let out = f.frame();
    assert_eq!(badges(&out), 0);
    assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::None);
    f.key(egui::Key::Escape);
    let out = f.frame();
    assert_eq!(badges(&out), 1);
}

/// A stored distance of 50 mm on the first line, which stays 40 mm (FR-020).
fn not_satisfied(f: &mut Fix) {
    let ends = f.g().element(f.e[0]).unwrap().shape.ends().unwrap();
    let id = f.app.tabs[0].project.ids.fresh();
    f.g_mut().constraints.push(Constraint {
        derived: false,
        id,
        kind: K::Distance(50.),
        refs: vec![Ref::Point(ends[0]), Ref::Point(ends[1])],
        place: Some([0., 8.]),
    });
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
}

/// Types `text` into the field of the list that shows `shown`.
fn list_enter(f: &mut Fix, shown: &str, text: &str) {
    f.wait();
    let at = text_pos(&f.frame(), shown).expect("the field of the list");
    click_at(&mut f.app, &f.ctx, at);
    type_text(&mut f.app, &f.ctx, text);
    f.key(egui::Key::Enter);
    f.frame();
}

#[test]
fn the_list_field_reads_the_text_as_the_canvas_field_does() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    list_enter(&mut f, "40.0", "40,5");
    assert!((f.length(f.e[0]) - 40.5).abs() < 1e-6);
    // A small change is a change, also in inches.
    list_enter(&mut f, "40.5", "40.0004");
    assert!((f.length(f.e[0]) - 40.0004).abs() < 1e-6);
    f.app.tabs[0].project.unit = Unit::In;
    list_enter(&mut f, "1.575", "1.5754");
    assert!((f.length(f.e[0]) - 1.5754 * 25.4).abs() < 1e-6);
    for (text, why) in [
        ("abc", "Type a number."),
        ("-3", "A distance must be more than 0 mm."),
    ] {
        f.app.ribbon.notice = None;
        list_enter(&mut f, "1.575", text);
        assert_eq!(f.app.ribbon.notice.as_deref(), Some(why), "{text}");
        assert!((f.length(f.e[0]) - 1.5754 * 25.4).abs() < 1e-6);
    }
}

#[test]
fn the_list_field_confirms_the_value_of_a_dimension_that_is_not_satisfied() {
    let mut f = fix();
    not_satisfied(&mut f);
    list_enter(&mut f, "50.0", "50");
    assert!((f.length(f.e[0]) - 50.).abs() < 1e-6);
}

#[test]
fn the_focus_alone_does_not_apply_a_value_that_is_not_satisfied() {
    let mut f = fix();
    not_satisfied(&mut f);
    f.wait();
    let at = text_pos(&f.frame(), "50.0").expect("the field of the list");
    click_at(&mut f.app, &f.ctx, at);
    f.key(egui::Key::Tab);
    f.wait();
    assert!((f.length(f.e[0]) - 40.).abs() < 1e-6);
}

#[test]
fn a_dimension_that_is_not_satisfied_keeps_the_automatic_label() {
    let mut f = fix();
    not_satisfied(&mut f);
    f.wait();
    assert!(f.sees("50.00 mm"));
    assert!(f.sees("40.00 mm"));
}

#[test]
fn a_dimension_in_the_dark_phase_of_its_blink_takes_no_pointer_input() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.wait();
    let at = f.screen(40., 18.);
    let id = f.dimensions()[0].id;
    let target = crate::draw_tool::DrawTarget {
        tab: 0,
        page_id: f.app.tabs[0].project.pages[0].id,
        sketch_id: f.sketch,
    };
    let time = f.ctx.input(|i| i.time);
    f.app.ribbon.warning = Some(crate::constraint_marks::Warning {
        target,
        text: "Refused.".to_owned(),
        constraints: [id].into(),
        locked: Vec::new(),
        start: Some(time - 0.3),
    });
    let hover = vec![egui::Event::PointerMoved(at)];
    let out = frame_events(&mut f.app, &f.ctx, hover);
    assert_eq!(f.app.tabs[0].constraint_glow, None);
    assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::Default);
    frame_events(&mut f.app, &f.ctx, click_events(at, true));
    assert!(f.app.tabs[0].control_drag.is_none());
}

/// The size of each arrow and of each text of the value, and the colours of the arrows.
fn arrows_and_texts(out: &egui::FullOutput, text: &str) -> (Vec<f32>, Vec<egui::Vec2>) {
    let mut arrows = Vec::new();
    let mut texts = Vec::new();
    for s in &out.shapes {
        match &s.shape {
            egui::Shape::Path(p)
                if p.points.len() == 3
                    && [theme::DARK.constraint, theme::DARK.danger].contains(&p.fill) =>
            {
                arrows.push(p.points[0].distance(p.points[1]));
            }
            egui::Shape::Text(t) if t.galley.text() == text => texts.push(t.galley.size()),
            _ => {}
        }
    }
    (arrows, texts)
}

#[test]
fn the_dimension_has_a_constant_screen_size_and_the_warning_colour() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.wait();
    let near = arrows_and_texts(&f.frame(), "40.00 mm");
    f.app.tabs[0].view.zoom = 2. * ZOOM;
    f.wait();
    assert_eq!(arrows_and_texts(&f.frame(), "40.00 mm"), near);
    assert_eq!((near.0.len(), near.1.len()), (2, 1));
    let colours = |out: &egui::FullOutput| {
        let fills = out.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Path(p) if p.points.len() == 3 => Some(p.fill),
            _ => None,
        });
        fills
            .filter(|c| [theme::DARK.constraint, theme::DARK.danger].contains(c))
            .collect::<Vec<_>>()
    };
    assert_eq!(colours(&f.frame()), [theme::DARK.constraint; 2]);
    let id = f.dimensions()[0].id;
    let c = f.g_mut().constraints.iter_mut().find(|c| c.id == id);
    c.unwrap().kind = K::Distance(50.);
    f.frame();
    assert_eq!(colours(&f.frame()), [theme::DARK.danger; 2]);
}

/// SC-005 on a temporary copy of the reference sample.
#[test]
fn dimensions_of_the_reference_sample_stay_after_save_and_open() {
    use sketchanova_sketch::Shape;
    let mut project = sketchanova_io::from_json(FLANGE_SAMPLE).unwrap().project;
    let (page, sketch, circles) = project
        .pages
        .iter()
        .enumerate()
        .find_map(|(i, page)| {
            page.sketches().into_iter().find_map(|v| {
                let g = &v.sketch.geometry;
                let free = |e: &&sketchanova_sketch::Element| {
                    matches!(e.shape, Shape::Circle { center, .. }
                        if !g.is_locked(e) && g.point(center).is_some_and(|p| p.link.is_none()))
                };
                let circles: Vec<_> = g.elements.iter().filter(free).map(|e| e.id).collect();
                (!v.sketch.locked && circles.len() > 1).then_some((i, v.sketch.id, circles))
            })
        })
        .expect("two free circles");
    for parts in [
        vec![Ref::Element(circles[0])],
        vec![Ref::Element(circles[0]), Ref::Element(circles[1])],
    ] {
        let g = &project.pages[page].sketch(sketch).unwrap().geometry;
        let d = g.dimension_of(&parts).unwrap();
        project.pages[page]
            .add_dimension(&mut project.ids, sketch, d.kind, d.refs, Some([3., 9.]))
            .unwrap();
    }
    let path = std::env::temp_dir().join(format!("sn039-{}.sketchanova", std::process::id()));
    sketchanova_io::save(&path, &project).unwrap();
    let opened = sketchanova_io::open(&path);
    std::fs::remove_file(&path).unwrap();
    let opened = opened.unwrap().project;
    assert_eq!(opened.pages, project.pages);
    let g = &opened.pages[page].sketch(sketch).unwrap().geometry;
    let dimensions = g.constraints.iter().filter(|c| c.kind.is_dimension());
    assert_eq!(dimensions.count(), 2);
}

#[test]
fn pin_accepts_each_type_of_visible_point() {
    let mut f = fix();
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(f.sketch).unwrap().geometry;
    let center = g.add_point(&mut project.ids, Point::new(95., 35.)).unwrap();
    g.add_element(
        &mut project.ids,
        "Polygon",
        sketchanova_sketch::Shape::Polygon {
            center,
            radius: 5.,
            sides: 5,
            rotation_deg: 0.,
        },
    )
    .unwrap();
    let p = g.add_point(&mut project.ids, Point::new(90., 15.)).unwrap();
    g.add_element(
        &mut project.ids,
        "Point",
        sketchanova_sketch::Shape::Point { p },
    )
    .unwrap();
    f.start("Pin");
    for (x, y) in [
        (20., 10.),
        (60., 10.),
        (75., 40.),
        (45., 25.),
        (40., 30.),
        (40., 25.),
        (95., 35.),
        (90., 15.),
    ] {
        let at = Point::new(x, y);
        let id = f.g().points.iter().find(|p| p.pos == at).unwrap().id;
        f.click(x, y);
        assert!(
            f.g()
                .constraints
                .iter()
                .any(|c| c.kind == K::Fixed && c.refs == [Ref::Point(id)]),
            "{at:?}"
        );
    }
}

#[test]
fn a_duplicate_distance_has_a_derived_preview_and_no_field() {
    let mut f = fix();
    let first = f.add_length();
    let before = f.g().points.clone();
    f.start(DISTANCE);
    let at = f.screen(40., 22.);
    frame_events(&mut f.app, &f.ctx, vec![egui::Event::PointerMoved(at)]);
    assert!(f.sees("(40.00 mm)"));
    f.click(40., 22.);
    assert_eq!(f.field(), None);
    assert_eq!(f.g().points, before);
    assert!(f.dimensions()[1].derived);
    assert!(f.app.draw_tool.as_ref().unwrap().parts().is_empty());
    assert_eq!(f.app.tabs[0].selection, [f.element(f.e[0])]);
    f.app.undo_or_redo(false);
    assert_eq!(f.dimensions(), [first]);
}

#[test]
fn a_changed_sketch_updates_the_preview() {
    let mut f = fix();
    f.start(DISTANCE);
    f.click(40., 10.);
    let at = f.screen(40., 22.);
    frame_events(&mut f.app, &f.ctx, vec![egui::Event::PointerMoved(at)]);
    assert!(f.sees("40.00 mm"));
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(f.sketch).unwrap().geometry;
    let ends = g.element(f.e[0]).unwrap().shape.ends().unwrap();
    g.constrain(
        &mut project.ids,
        sketchanova_doc::ConstraintCommand::Pin,
        &ends.map(Ref::Point),
    )
    .unwrap();
    f.frame();
    assert!(f.sees("(40.00 mm)"));
}

#[test]
fn the_derived_text_moves_but_its_value_has_no_edit() {
    let mut f = fix();
    f.add_length();
    f.start(DISTANCE);
    f.click(40., 22.);
    f.key(egui::Key::Escape);
    f.wait();
    let label = "(40.00 mm)";
    let out = f.frame();
    // The pointer is still on the text. The list now shows the same value.
    let mut labels = [0, 0];
    for s in &out.shapes {
        if let egui::Shape::Text(t) = &s.shape
            && t.galley.text() == label
        {
            labels[usize::from(t.pos.x > 980.)] += 1;
        }
    }
    assert_eq!(labels, [1, 1], "one canvas label and one list value");
    let c = f.dimensions()[1].clone();
    assert_eq!(
        crate::dimension_marks::tooltip(f.g(), &c, f.g().constraint_state(&c), Unit::Mm),
        crate::dimension_marks::DERIVED
    );
    let at = f.screen(40., 22.);
    click_at(&mut f.app, &f.ctx, at);
    click_at(&mut f.app, &f.ctx, at);
    assert_eq!(f.field(), None);
    assert_eq!(f.app.tabs[0].dimension.as_ref().unwrap().id, c.id);
    assert!(f.sees("40.00 mm"));
    let before = f.g().points.clone();
    drag(&mut f, (40., 22.), (45., 26.));
    assert_ne!(f.dimensions()[1].place, c.place);
    assert_eq!(before, f.g().points);
}

#[test]
fn a_derived_diameter_and_supplement_use_the_shown_value() {
    let mut f = fix();
    for (command, picks, at, label) in [
        (RADIUS, vec![(75., 46.)], (88., 45.), "(Ø 12.00 mm)"),
        (ANGLE, vec![(40., 10.), (35., 37.5)], (10., 3.), "(153.4°)"),
    ] {
        f.app.tabs[0].selection.clear();
        f.start(command);
        for _ in 0..2 {
            for &(x, y) in &picks {
                f.click(x, y);
            }
            f.click(at.0, at.1);
            if f.field().is_some() {
                f.key(egui::Key::Enter);
            }
        }
        assert!(f.dimensions().last().unwrap().derived);
        assert!(f.sees(label), "{label}");
        f.key(egui::Key::Escape);
    }
    f.app.tabs[0].project.unit = Unit::In;
    f.app.tabs[0].selection = vec![f.element(f.e[3])];
    assert!(f.sees("(Ø 0.47 in)"));
}

#[test]
fn pin_and_deletion_show_the_dimension_name_and_state() {
    let mut f = fix();
    f.add_length();
    f.start("Pin");
    f.click(20., 10.);
    f.click(60., 10.);
    let notice = f.app.ribbon.notice.as_deref().unwrap();
    assert!(
        notice.starts_with("Distance (Line 1") && notice.ends_with("is now a derived dimension."),
        "{notice}"
    );
    let id = f.g().constraints.last().unwrap().id;
    f.app.tabs[0].project.pages[0]
        .delete_constraint(&mut sketchanova_sketch::Ids::default(), f.sketch, id)
        .unwrap();
    f.app.ribbon.notice = None;
    f.frame();
    let notice = f.app.ribbon.notice.as_deref().unwrap();
    assert!(
        notice.starts_with("Distance (Line 1") && notice.ends_with("is now an acting dimension."),
        "{notice}"
    );
}

#[test]
fn one_notice_names_two_dimensions_and_preserves_a_refusal() {
    for refusal in [false, true] {
        let mut f = fix();
        let project = &mut f.app.tabs[0].project;
        let g = &mut project.pages[0].sketch_mut(f.sketch).unwrap().geometry;
        let mut pins = Vec::new();
        for e in f.e[..2].iter() {
            let d = g.dimension_of(&[Ref::Element(*e)]).unwrap();
            pins.extend_from_slice(&d.refs);
            g.add_dimension(&mut project.ids, d.kind, d.refs, None)
                .unwrap();
        }
        f.app.ribbon.notice = Some("An earlier notice.".into());
        f.frame();
        let project = &mut f.app.tabs[0].project;
        project.pages[0]
            .constrain(
                &mut project.ids,
                f.sketch,
                sketchanova_doc::ConstraintCommand::Pin,
                &pins,
            )
            .unwrap();
        if refusal {
            f.app.ribbon.notice = Some("The point cannot move.".into());
        }
        f.frame();
        let notice = f.app.ribbon.notice.as_deref().unwrap();
        if refusal {
            assert_eq!(notice, "The point cannot move.");
        } else {
            assert_eq!(notice.matches("is now a derived dimension.").count(), 2);
        }
    }
}

fn dimension_menu(f: &mut Fix, at: egui::Pos2) -> egui::Pos2 {
    for pressed in [true, false] {
        let button = egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame_events(
            &mut f.app,
            &f.ctx,
            vec![egui::Event::PointerMoved(at), button],
        );
    }
    f.frame();
    let out = f.frame();
    assert!(text_pos(&out, "Paste").is_none());
    text_pos(&out, "Delete").unwrap()
}

#[test]
fn the_dimension_menu_and_key_ask_before_delete() {
    for menu in [false, true] {
        for derived in [false, true] {
            let mut f = fix();
            f.add_length();
            let y = if derived {
                f.start(DISTANCE);
                f.click(40., 22.);
                f.key(egui::Key::Escape);
                22.
            } else {
                18.
            };
            let before = f.dimensions();
            if menu {
                let at = f.screen(40., y);
                let button = dimension_menu(&mut f, at);
                click_at(&mut f.app, &f.ctx, button);
            } else {
                f.click(40., y);
                f.key(egui::Key::Delete);
            }
            assert!(
                matches!(f.app.modal, Some(Modal::DeleteConstraint { .. })),
                "menu {menu} derived {derived}"
            );
            assert_eq!(f.dimensions(), before);
            choose_dialog(&mut f.app, &f.ctx, "Delete");
            f.frame();
            assert!(f.app.tabs[0].dimension.is_none());
            assert_eq!(f.dimensions().len() + 1, before.len());
            f.app.undo_or_redo(false);
            assert_eq!(f.dimensions(), before);
        }
    }
}

#[test]
fn a_lock_disables_dimension_delete_and_the_key_shows_the_lock() {
    for sketch in [false, true] {
        let mut f = fix();
        f.add_length();
        if sketch {
            f.app.tabs[0].project.pages[0]
                .sketch_mut(f.sketch)
                .unwrap()
                .locked = true;
        } else {
            let e = f.e[0];
            f.g_mut().element_mut(e).unwrap().locked = true;
        }
        let at = f.screen(40., 18.);
        let button = dimension_menu(&mut f, at);
        click_at(&mut f.app, &f.ctx, button);
        assert!(f.app.modal.is_none());
        f.key(egui::Key::Escape);
        f.click(40., 18.);
        f.key(egui::Key::Delete);
        assert!(f.app.modal.is_none());
        assert!(f.app.tabs[0].lock_flash.is_some());
    }
}

#[test]
fn another_selection_or_a_change_of_view_releases_the_dimension() {
    for case in 0..8 {
        let mut f = fix();
        f.add_length();
        f.click(40., 18.);
        assert!(f.app.tabs[0].dimension.is_some());
        match case {
            0 => f.click(35., 37.5),
            1 => {
                f.app.tabs[0].selected_nodes.insert(f.sketch);
            }
            2 => f.app.tabs[0].select_page(0),
            3 => {
                f.app.tabs[0].project.add_page();
                f.app.tabs[0].show_page(1);
            }
            4 => f.app.new_project(),
            5 => f.app.undo_or_redo(false),
            6 => f.g_mut().constraints.clear(),
            _ => f.click(15., 35.),
        }
        f.frame();
        assert!(f.app.tabs[0].dimension.is_none(), "case {case}");
    }
}

#[test]
fn the_layer_tree_replaces_a_dimension_by_a_group_or_sketch() {
    for group in [true, false] {
        let mut f = fix();
        let project = &mut f.app.tabs[0].project;
        let page = &mut project.pages[0];
        let group_id = project.ids.fresh();
        let children = std::mem::take(&mut page.layers);
        page.layers
            .push(sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
                id: group_id,
                name: "Assembly".into(),
                visible: true,
                locked: false,
                children,
            }));
        f.add_length();
        f.click(40., 18.);
        assert!(f.app.tabs[0].dimension.is_some());
        let at = text_pos(&f.frame(), if group { "Assembly" } else { "Sketch 1" }).unwrap();
        click_at(&mut f.app, &f.ctx, at);
        assert!(f.app.tabs[0].dimension.is_none());
        assert!(
            f.app.tabs[0]
                .selected_nodes
                .contains(&if group { group_id } else { f.sketch })
        );
    }
}

#[test]
fn the_selected_dimension_uses_the_list_field_and_element_button() {
    let mut f = fix();
    let c = f.add_length();
    let tip = crate::dimension_marks::tooltip(f.g(), &c, f.g().constraint_state(&c), Unit::Mm);
    assert!(tip.contains("Satisfied") && tip.contains("Line 1"));
    f.click(40., 18.);
    list_enter(&mut f, "40.0", "44");
    assert!((f.length(f.e[0]) - 44.).abs() < 1e-6);
    let at = text_pos(&f.frame(), "Line 1").unwrap();
    click_at(&mut f.app, &f.ctx, at);
    assert_eq!(f.app.tabs[0].selection, [f.element(f.e[0])]);
    assert!(f.app.tabs[0].dimension.is_none());
}

#[test]
fn review_pin_on_locked_element_shows_lock_flash() {
    for profile in [false, true] {
        let mut f = fix();
        let line = f.e[1];
        let project = &mut f.app.tabs[0].project;
        let id = if profile {
            project.pages[0]
                .create_profile(&mut project.ids, f.sketch, &[line, f.e[0]])
                .unwrap()
        } else {
            line
        };
        f.g_mut().element_mut(id).unwrap().locked = true;
        let name = f.g().element(id).unwrap().name.clone();
        f.start("Pin");
        f.click(50., 45.);
        f.frame();
        assert!(f.app.tabs[0].lock_flash.is_some());
        assert!(f.app.ribbon.warning.as_ref().unwrap().text.contains(&name));
    }
}

#[test]
fn review_delete_key_leaves_dimensions_during_active_tool() {
    for tool in ["Line", "Pin", "Distance", "Project", "Insert from Sketch"] {
        let mut f = fix();
        let project = &mut f.app.tabs[0].project;
        let second = sketchanova_doc::Sketch::new(&mut project.ids, "Sketch 2");
        let s2_id = second.id;
        project.pages[0]
            .layers
            .push(sketchanova_doc::TreeNode::Sketch(second));
        project.pages[0]
            .sketch_mut(s2_id)
            .unwrap()
            .geometry
            .add_line(&mut project.ids, Point::new(1., 1.), Point::new(5., 1.))
            .unwrap();
        f.add_length();
        f.click(40., 18.);
        assert!(f.app.tabs[0].dimension.is_some());
        f.start(tool);
        f.frame();
        f.key(egui::Key::Delete);
        assert!(
            f.app.tabs[0].dimension.is_none()
                && !matches!(f.app.modal, Some(Modal::DeleteConstraint { .. })),
            "tool {tool}"
        );
    }
}

#[test]
fn review_delete_key_ignores_hidden_sketch() {
    for parent in [false, true] {
        let mut f = fix();
        f.add_length();
        f.click(40., 18.);
        assert!(f.app.tabs[0].dimension.is_some());
        let project = &mut f.app.tabs[0].project;
        let page = &mut project.pages[0];
        if parent {
            let children = std::mem::take(&mut page.layers);
            page.layers
                .push(sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
                    id: project.ids.fresh(),
                    name: "Group".into(),
                    visible: false,
                    locked: false,
                    children,
                }));
        } else {
            page.sketch_mut(f.sketch).unwrap().visible = false;
        }
        f.frame();
        let still_selected = f.app.tabs[0].dimension.is_some();
        f.key(egui::Key::Delete);
        let modal_opened = matches!(f.app.modal, Some(Modal::DeleteConstraint { .. }));
        assert!(!still_selected);
        assert!(!modal_opened);
    }
}

#[test]
fn review_dimension_marks_skip_sketches_without_visible_dimensions() {
    let mut f = fix();
    f.add_length();
    f.click(40., 18.);
    let tab = &f.app.tabs[0];
    assert!(crate::dimension_in(tab.dimension.as_ref(), f.g()));
    let mut other = f.g().clone();
    for c in &mut other.constraints {
        c.id = Id(c.id.0 + 900);
    }
    assert!(!crate::dimension_in(tab.dimension.as_ref(), &other));
}

#[test]
fn review_lost_projection_fixing_cause_has_a_name() {
    let mut f = fix();
    let second = sketchanova_doc::Sketch::new(&mut f.app.tabs[0].project.ids, "Target");
    let target = second.id;
    let project = &mut f.app.tabs[0].project;
    project.pages[0]
        .layers
        .push(sketchanova_doc::TreeNode::Sketch(second));
    project.pages[0]
        .project(&mut project.ids, target, f.sketch, Ref::Element(f.e[0]))
        .unwrap();
    let proj_el = project.pages[0].sketch(target).unwrap().geometry.elements[0].id;
    let d = project.pages[0]
        .sketch(target)
        .unwrap()
        .geometry
        .dimension_of(&[Ref::Element(proj_el)])
        .unwrap();
    let dim_id = project.pages[0]
        .add_dimension(&mut project.ids, target, d.kind, d.refs, Some([0., 8.]))
        .unwrap();
    project.pages[0].delete_sketch(f.sketch).unwrap();
    let g = &project.pages[0].sketch(target).unwrap().geometry;
    let causes = g.fixing(dim_id);
    assert_eq!(causes.len(), 1);
    let page_id = f.app.tabs[0].project.pages[0].id;
    f.app.tabs[0].active_sketches.insert(page_id, target);
    f.app.tabs[0].selection.clear();
    f.app.tabs[0].dimension = Some(crate::SelectedDimension {
        sketch: target,
        id: dim_id,
        visible: [dim_id].into(),
        fixing: None,
    });
    let out = f.frame();
    let texts: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect();
    assert!(
        texts.iter().any(|t| t.contains("Lost projection (Line 1)")),
        "{texts:?}"
    );
}

#[test]
fn review_dragging_derived_dimension_keeps_fixing() {
    let mut f = fix();
    f.add_length();
    f.start(DISTANCE);
    f.click(40., 22.);
    f.key(egui::Key::Escape);
    f.wait();
    let at = f.screen(40., 22.);
    click_at(&mut f.app, &f.ctx, at);
    f.frame();
    let ptr = |f: &Fix| {
        f.app.tabs[0]
            .dimension
            .as_ref()
            .unwrap()
            .fixing
            .as_ref()
            .unwrap()
            .1
            .as_ptr()
    };
    let mut ptrs = vec![ptr(&f)];
    frame_events(&mut f.app, &f.ctx, click_events(at, true));
    for step in 1..=4 {
        let pos = f.screen(40. + step as f64 * 2., 22. + step as f64 * 2.);
        frame_events(&mut f.app, &f.ctx, vec![egui::Event::PointerMoved(pos)]);
        ptrs.push(ptr(&f));
    }
    let released = f.screen(48., 30.);
    frame_events(&mut f.app, &f.ctx, click_events(released, false));
    let changes = ptrs.windows(2).filter(|w| w[0] != w[1]).count();
    assert_eq!(changes, 0);
}

#[test]
fn r2_fr024_group_selection_keeps_other_sketch_dimensions_visible_on_click() {
    let mut f = fix();
    let project = &mut f.app.tabs[0].project;
    let mut s2 = sketchanova_doc::Sketch::new(&mut project.ids, "Sketch 2");
    let l2 = s2
        .geometry
        .add_line(&mut project.ids, Point::new(20., 40.), Point::new(70., 40.))
        .unwrap();
    let d2 = s2.geometry.dimension_of(&[Ref::Element(l2)]).unwrap();
    s2.geometry
        .add_dimension(&mut project.ids, d2.kind, d2.refs, Some([0., 8.]))
        .unwrap();
    let page = &mut project.pages[0];
    page.layers.push(sketchanova_doc::TreeNode::Sketch(s2));
    let children = std::mem::take(&mut page.layers);
    let group_id = project.ids.fresh();
    page.layers
        .push(sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
            id: group_id,
            name: "Group".into(),
            visible: true,
            locked: false,
            children,
        }));
    f.add_length();
    f.app.tabs[0].selection.clear();
    f.app.tabs[0].selected_nodes = [group_id].into();
    f.wait();
    assert!(f.sees("40.00 mm"));
    assert!(f.sees("50.00 mm"));
    f.click(40., 18.);
    f.frame();
    assert_eq!(f.app.tabs[0].dimension.as_ref().unwrap().visible.len(), 2);
    assert!(f.sees("40.00 mm"));
    assert!(f.sees("50.00 mm"));
}

#[test]
fn r2_hiding_element_of_selected_dimension() {
    let mut f = fix();
    f.add_length();
    f.click(40., 18.);
    assert!(f.app.tabs[0].dimension.is_some());
    let e0 = f.e[0];
    f.g_mut().element_mut(e0).unwrap().visible = false;
    f.frame();
    let sees_dim = f.sees("40.00 mm");
    let still_selected = f.app.tabs[0].dimension.is_some();
    f.key(egui::Key::Delete);
    let modal_opened = matches!(f.app.modal, Some(Modal::DeleteConstraint { .. }));
    assert!(!sees_dim && !still_selected && !modal_opened);
}
