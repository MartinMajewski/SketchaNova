//! The interface of the dimensions (specification 039).
use super::*;
use crate::dimension_tool::{ANGLE, DIMENSION, DISTANCE, RADIUS};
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
    f.frame();
    f.start(DISTANCE);
    f.click(40., 10.);
    f.click(40., 18.);
    f.enter("20");
    assert_eq!(f.field(), None);
    let warning = f.app.ribbon.warning.as_ref().unwrap();
    assert_eq!(warning.constraints.len(), 1);
    assert_eq!(f.dimensions().len(), 1);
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
fn the_text_keeps_the_selection_and_a_double_click_opens_the_field() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.wait();
    f.click(40., 18.);
    assert_eq!(f.app.tabs[0].selection, [f.element(f.e[0])]);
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
