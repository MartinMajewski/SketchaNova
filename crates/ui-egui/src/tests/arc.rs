//! Arc input through the app and the canvas (specification 040).
use super::*;
use crate::draw_tool::ArcPreview;
use sketchanova_sketch::{Entity, Geometry, Shape};

struct Fixture {
    app: SketchApp,
    ctx: egui::Context,
    origin: egui::Pos2,
    sketch: Id,
}

impl Fixture {
    fn new(mode: ArcMode, project: Project) -> Self {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let sketch = project.pages[0].sketches()[0].sketch.id;
        app.tabs = vec![Tab::new(project)];
        app.settings.auto_profile = false;
        app.settings.connect_points = true;
        let view = &mut app.tabs[0].view;
        view.fit_pending = false;
        view.zoom = 5.;
        view.center = egui::pos2(50., 30.);
        view.snap_points = true;
        view.snap_grid = false;
        app.ribbon.set_mode(crate::draw_tool::ARC, mode.name());
        app.ribbon.start_command(ARC);
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        let origin = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == theme::DARK.sheet => Some(r.rect.left_bottom()),
                _ => None,
            })
            .unwrap();
        Self {
            app,
            ctx,
            origin,
            sketch,
        }
    }

    fn screen(&self, x: f32, y: f32) -> egui::Pos2 {
        self.origin + egui::vec2(x, -y) * 5.
    }

    fn click(&mut self, x: f32, y: f32) {
        let pos = self.screen(x, y);
        click_at(&mut self.app, &self.ctx, pos);
    }

    fn hover(&mut self, x: f32, y: f32) -> egui::FullOutput {
        let pos = self.screen(x, y);
        frame_events(
            &mut self.app,
            &self.ctx,
            vec![egui::Event::PointerMoved(pos)],
        )
    }

    fn geometry(&self) -> &Geometry {
        &self.app.tabs[0].project.pages[0]
            .sketch(self.sketch)
            .unwrap()
            .geometry
    }

    fn prompt(&self) -> &'static str {
        self.app.draw_tool.as_ref().unwrap().prompt()
    }

    fn check_preview(&mut self, x: f32, y: f32, text: &str) {
        let before = self.app.tabs[0].project.clone();
        let output = self.hover(x, y);
        assert!(text_count(&output, text) > 0, "{text}");
        assert_eq!(self.app.tabs[0].project, before);
        let tool = self.app.draw_tool.as_ref().unwrap();
        let ArcPreview::Arc(plan) = tool
            .arc_preview(self.app.tabs[0].view.cursor_mm.unwrap())
            .unwrap()
        else {
            panic!()
        };
        self.click(x, y);
        let g = self.geometry();
        assert_eq!(g.resolve(g.elements.last().unwrap()), Some(plan.entity));
        assert_eq!(self.app.step_names()[0], Some(ARC));
        assert_eq!(self.app.ribbon.tool, Some(ARC));
    }
}

#[test]
fn three_clicks_keep_both_ends_and_one_undo_removes_one_arc() {
    let mut f = Fixture::new(ArcMode::ThreePoints, Project::new("Test"));
    for (i, y) in [40., 20.].into_iter().enumerate() {
        let before = f.app.tabs[0].project.clone();
        assert!(f.prompt().contains("start point"));
        f.click(40., 30.);
        assert!(f.prompt().contains("end point"));
        f.click(60., 30.);
        assert!(f.prompt().contains("point on the arc"));
        f.click(50., 30.);
        assert!(f.prompt().contains("beside the line"));
        assert_eq!(f.app.tabs[0].project, before);
        f.check_preview(50., y, "R 10.00 mm · 180.0°");
        let g = f.geometry();
        assert_eq!(g.elements.len(), i + 1);
        let e = &g.elements[i];
        assert_eq!(e.name, format!("Arc {}", i + 1));
        assert_eq!(e.style, Default::default());
        let ends = e.shape.ends().unwrap();
        assert_eq!(g.point(ends[i]).unwrap().pos, Point::new(60., 30.));
        assert_eq!(g.point(ends[1 - i]).unwrap().pos, Point::new(40., 30.));
        if i == 1 {
            assert_eq!(g.elements[0].shape.ends().unwrap(), [ends[1], ends[0]]);
            undo_key(&mut f.app, &f.ctx);
            assert_eq!(f.geometry().elements.len(), 1);
            assert_eq!(
                f.geometry(),
                &before.pages[0].sketch(f.sketch).unwrap().geometry
            );
        }
    }
}

#[test]
fn pointer_turns_control_the_sweep_and_the_click_uses_the_preview() {
    for (sign, angle) in [(1., 270.), (-1., 90.)] {
        let mut f = Fixture::new(ArcMode::FromCentre, Project::new("Test"));
        f.click(50., 30.);
        f.click(60., 30.);
        f.hover(50., 40.);
        if sign > 0. {
            f.hover(40., 30.);
        } else {
            f.hover(60., 29.);
        }
        f.check_preview(50., 5., &format!("R 10.00 mm · {angle:.1}°"));
        let g = f.geometry();
        assert!(
            matches!(g.resolve(&g.elements[0]),Some(Entity::Arc{radius:10.,sweep_deg,..}) if sweep_deg==angle)
        );
        assert!(g.points.iter().any(|p| p.pos == Point::new(50., 20.)));
    }
}

#[test]
fn cancel_removes_all_kept_points_before_the_tool_stops() {
    for mode in [ArcMode::ThreePoints, ArcMode::FromCentre] {
        for count in 1..=2 {
            for action in 0..3 {
                let mut f = Fixture::new(mode, Project::new("Cancel"));
                let before = f.app.tabs[0].project.clone();
                let prompt = f.prompt();
                f.click(40., 30.);
                if count == 2 {
                    f.click(60., 30.);
                }
                assert_eq!(f.app.step_names()[0], Some("Point"));
                let pos = f.screen(50., 40.);
                match action {
                    0 => undo_key(&mut f.app, &f.ctx),
                    1 => {
                        for pressed in [true, false] {
                            let event = egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Secondary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            };
                            frame_events(
                                &mut f.app,
                                &f.ctx,
                                vec![egui::Event::PointerMoved(pos), event],
                            );
                        }
                    }
                    _ => {
                        for pressed in [true, false] {
                            frame_events(
                                &mut f.app,
                                &f.ctx,
                                vec![key_event(egui::Key::Escape, pressed)],
                            );
                        }
                    }
                }
                assert_eq!(f.prompt(), prompt);
                assert_eq!(f.app.step_names()[0], None);
                frame_events(&mut f.app, &f.ctx, vec![key_event(egui::Key::Escape, true)]);
                assert_eq!(f.app.ribbon.tool, None);
                assert_eq!(f.app.tabs[0].project, before);
            }
        }
    }
}

#[test]
fn a_mode_change_drops_both_points_and_a_refusal_keeps_the_ids() {
    let mut f = Fixture::new(ArcMode::ThreePoints, Project::new("Refusal"));
    f.click(40., 30.);
    f.click(60., 30.);
    f.app
        .ribbon
        .set_mode(crate::draw_tool::ARC, ArcMode::FromCentre.name());
    f.hover(50., 40.);
    assert!(f.prompt().contains("Click the centre"));
    f.click(50., 30.);
    f.click(60., 30.);
    f.app.tabs[0].project.ids.next = u64::MAX;
    let before = f.app.tabs[0].project.clone();
    f.click(50., 40.);
    assert_eq!(f.app.tabs[0].project, before);
    assert!(
        f.app
            .ribbon
            .notice
            .as_ref()
            .is_some_and(|s| s.contains("space for an arc"))
    );
}

#[test]
fn snap_points_override_the_grid_and_only_permitted_connections_survive_save() {
    for connect in [false, true] {
        for end_y in [20., 10.] {
            let mut project = Project::new("Snap");
            let sketch = project.pages[0].sketches()[0].sketch.id;
            let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
            let p = Point::new;
            let circle = g.add_circle(&mut project.ids, p(51., 30.), 3.).unwrap();
            let line = g
                .add_line(&mut project.ids, p(61., 30.), p(51., end_y))
                .unwrap();
            let [a, b] = g.element(line).unwrap().shape.ends().unwrap();
            let c = g.element(circle).unwrap().shape.points()[0];
            let old = g.clone();
            let mut f = Fixture::new(ArcMode::FromCentre, project);
            f.app.tabs[0].view.snap_grid = true;
            f.app.settings.connect_points = connect;
            f.click(50.6, 30.);
            f.click(60.6, 30.);
            f.click(50.6, end_y as f32);
            let g = f.geometry();
            assert!(g.points.starts_with(&old.points));
            assert!(g.elements.starts_with(&old.elements));
            let Shape::Arc { center, start, end } = g.elements[2].shape else {
                panic!()
            };
            assert_ne!(center, c);
            assert_eq!(g.point(center).unwrap().pos, p(51., 30.));
            assert_eq!(g.constraints.len(), usize::from(connect));
            assert_eq!(end == a, connect);
            assert_eq!(start == b, connect && end_y == 20.);
            assert_eq!(g.point(start).unwrap().pos, p(51., 20.));
            let project = &f.app.tabs[0].project;
            let text = sketchanova_io::to_json(project).unwrap();
            assert_eq!(&sketchanova_io::from_json(&text).unwrap().project, project);
        }
    }
}

#[test]
fn a_line_and_an_arc_can_close_a_profile_on_the_grid() {
    let mut project = Project::new("Profile");
    let sketch = project.pages[0].sketches()[0].sketch.id;
    let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
    g.add_line(&mut project.ids, Point::new(40., 30.), Point::new(60., 30.))
        .unwrap();
    let mut f = Fixture::new(ArcMode::ThreePoints, project);
    f.app.settings.auto_profile = true;
    f.app.tabs[0].view.snap_grid = true;
    for (x, y) in [(42., 32.), (62., 32.), (52., 42.)] {
        f.click(x, y);
    }
    let g = f.geometry();
    assert_eq!(g.elements.len(), 3);
    let [a, b] = g.elements[0].shape.ends().unwrap();
    assert_eq!(g.elements[1].shape.ends(), Some([b, a]));
    assert!(g.elements[2].is_composed());
    assert!(g.loops(g.elements[2].members()).is_closed());
}

#[test]
fn only_the_centre_gets_a_constraint_on_projected_geometry() {
    let mut project = Project::new("Projection");
    let page = &mut project.pages[0];
    let target = page.sketches()[0].sketch.id;
    let mut source = sketchanova_doc::Sketch::new(&mut project.ids, "Source");
    let id = source.id;
    let a = Point::new(40., 30.);
    let b = Point::new(60., 30.);
    let line = source.geometry.add_line(&mut project.ids, a, b).unwrap();
    page.layers.push(sketchanova_doc::TreeNode::Sketch(source));
    page.project(
        &mut project.ids,
        target,
        id,
        sketchanova_sketch::Ref::Element(line),
    )
    .unwrap();
    for mode in [ArcMode::ThreePoints, ArcMode::FromCentre] {
        let mut f = Fixture::new(mode, project.clone());
        assert_eq!(f.app.tabs[0].active_sketch(), Some(target));
        f.click(40.6, 30.);
        f.click(60.6, 30.);
        f.click(50., 40.);
        let g = f.geometry();
        let arc = &g.elements[1];
        assert!(
            arc.shape
                .points()
                .iter()
                .all(|&id| g.point(id).unwrap().link.is_none())
        );
        assert_eq!(
            g.constraints.len(),
            usize::from(mode == ArcMode::FromCentre)
        );
        assert!(g.points.iter().any(|p| p.pos == a && p.link.is_none()));
        assert!(g.points.iter().any(|p| p.pos == b && p.link.is_none()));
        f.app.tabs[0].project.validate().unwrap();
    }
}

#[test]
fn two_arcs_close_a_slot_that_can_have_a_fill() {
    let mut project = Project::new("Slot");
    let sketch = project.pages[0].sketches()[0].sketch.id;
    let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
    for y in [20., 40.] {
        g.add_line(&mut project.ids, Point::new(30., y), Point::new(70., y))
            .unwrap();
    }
    let mut f = Fixture::new(ArcMode::ThreePoints, project);
    f.app.settings.auto_profile = true;
    for (x, y) in [
        (70., 20.),
        (70., 40.),
        (80., 30.),
        (30., 40.),
        (30., 20.),
        (20., 30.),
    ] {
        f.click(x, y);
    }
    let g = f.geometry();
    assert_eq!(g.elements.len(), 5);
    let slot = &g.elements[4];
    assert!(slot.is_composed() && slot.can_fill());
    assert_eq!(slot.members().len(), 4);
    assert!(g.loops(slot.members()).is_closed());
}

struct RibbonTest {
    app: SketchApp,
    ctx: egui::Context,
    now: f64,
    size: egui::Vec2,
    button: egui::Pos2,
    arrow: egui::Pos2,
}

impl RibbonTest {
    fn new() -> Self {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::new("Arc"))];
        let mut f = Self {
            app,
            ctx,
            now: 0.,
            size: egui::vec2(1440., 900.),
            button: egui::Pos2::ZERO,
            arrow: egui::Pos2::ZERO,
        };
        for _ in 0..3 {
            f.frame(0.1, vec![]);
        }
        let out = f.frame(0.1, vec![]);
        let arc = f.app.ribbon.ws().find(ARC).unwrap();
        let icon = scene_tree_icons::texture(
            &f.ctx,
            f.app.ribbon.icon(arc),
            scene_tree_icons::RIBBON_SIZE,
        )
        .unwrap()
        .id();
        let caret = scene_tree_icons::Role::Caret
            .texture_at(&f.ctx, scene_tree_icons::CARET_SIZE)
            .unwrap()
            .id();
        let positions = |id| {
            out.shapes.iter().filter_map(move |s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == id => Some(m.calc_bounds().center()),
                _ => None,
            })
        };
        f.button = positions(icon).next().unwrap();
        f.arrow = positions(caret)
            .find(|p| p.x > f.button.x && p.x - f.button.x < 55. && (p.y - f.button.y).abs() < 18.)
            .unwrap();
        f
    }

    fn frame(&mut self, dt: f64, events: Vec<egui::Event>) -> egui::FullOutput {
        use eframe::App;
        self.now += dt;
        let mut raw = egui::RawInput {
            time: Some(self.now),
            events,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            ..Default::default()
        };
        self.app.raw_input_hook(&self.ctx, &mut raw);
        let mut frame = eframe::Frame::_new_kittest();
        let mut out = self.ctx.run_ui(raw, |ui| self.app.ui(ui, &mut frame));
        out.textures_delta.clear();
        out
    }

    fn click(&mut self, p: egui::Pos2) {
        self.frame(0.1, click_events(p, true));
        self.frame(0.1, click_events(p, false));
        self.frame(0.1, vec![]);
    }

    fn key(&mut self, k: egui::Key) {
        for pressed in [true, false] {
            self.frame(0.05, vec![key_event(k, pressed)]);
        }
    }
}

#[test]
fn short_and_long_presses_and_a_departure_use_the_input_queue() {
    for seconds in [0.3, 0.6, 1.1] {
        let mut f = RibbonTest::new();
        f.frame(0.1, click_events(f.button, true));
        f.frame(seconds - 0.01, vec![]);
        assert_eq!(egui::Popup::is_any_open(&f.ctx), seconds > 0.5);
        f.frame(0.01, click_events(f.button, false));
        assert_eq!(egui::Popup::is_any_open(&f.ctx), seconds > 0.5);
        assert_eq!(f.app.ribbon.tool, (seconds < 0.5).then_some(ARC));
        if seconds < 0.5 {
            f.click(f.button);
            assert_eq!(f.app.ribbon.tool, None);
        }
    }
    let mut f = RibbonTest::new();
    f.frame(0.1, click_events(f.button, true));
    f.frame(0.2, vec![egui::Event::PointerMoved(f.arrow)]);
    f.frame(0.4, click_events(f.button, false));
    assert!(!egui::Popup::is_any_open(&f.ctx));
    assert_eq!(f.app.ribbon.tool, None);
}

#[test]
fn the_mode_menu_owns_escape_and_the_outside_click() {
    let mut f = RibbonTest::new();
    f.click(f.button);
    f.click(egui::pos2(700., 450.));
    assert_eq!(f.app.step_names()[0], Some("Point"));
    f.click(f.arrow);
    assert!(egui::Popup::is_any_open(&f.ctx));
    f.key(egui::Key::Escape);
    assert!(!egui::Popup::is_any_open(&f.ctx));
    let before = f.app.draw_tool.as_ref().unwrap().prompt();
    assert!(before.contains("end point"));
    f.click(f.arrow);
    f.click(egui::pos2(740., 490.));
    assert!(!egui::Popup::is_any_open(&f.ctx));
    assert_eq!(f.app.draw_tool.as_ref().unwrap().prompt(), before);
}

#[test]
fn tab_and_enter_select_from_centre() {
    let mut f = RibbonTest::new();
    f.click(f.arrow);
    assert!(f.ctx.memory(|m| m.focused().is_some()));
    f.key(egui::Key::Tab);
    f.key(egui::Key::Enter);
    assert_eq!(
        f.app.ribbon.draw_kind(),
        Some(DrawKind::Arc(ArcMode::FromCentre))
    );
    assert!(!egui::Popup::is_any_open(&f.ctx));
}

#[test]
fn the_keyboard_reaches_the_chevron_and_the_current_mode() {
    for key in [egui::Key::Enter, egui::Key::Space] {
        let mut f = RibbonTest::new();
        let focused = |f: &RibbonTest| {
            f.ctx
                .memory(|m| m.focused())
                .and_then(|id| f.ctx.read_response(id))
                .map(|r| r.rect)
        };
        for _ in 0..80 {
            f.key(egui::Key::Tab);
            if focused(&f).is_some_and(|r| r.contains(f.arrow) && r.width() == 24.) {
                break;
            }
        }
        let arrow = focused(&f).unwrap();
        assert!(arrow.contains(f.arrow));
        assert_eq!(arrow.size(), egui::vec2(24., 60.));
        f.key(key);
        assert!(egui::Popup::is_any_open(&f.ctx));
        let current = focused(&f).unwrap();
        assert!(current.width() >= 44. && current.height() >= 44.);
        f.key(egui::Key::Tab);
        assert!(focused(&f).unwrap().left() > current.left());
        f.key(egui::Key::Enter);
        assert_eq!(
            f.app.ribbon.draw_kind(),
            Some(DrawKind::Arc(ArcMode::FromCentre))
        );
    }
}

#[test]
fn a_locked_sketch_disables_both_parts_of_arc() {
    let mut f = RibbonTest::new();
    let sketch = f.app.tabs[0].active_sketch().unwrap();
    f.app.tabs[0].project.pages[0]
        .sketch_mut(sketch)
        .unwrap()
        .locked = true;
    f.frame(0.1, vec![]);
    f.click(f.button);
    f.click(f.arrow);
    assert!(!egui::Popup::is_any_open(&f.ctx));
    assert_eq!(f.app.ribbon.tool, None);
    assert_eq!(
        f.app.ribbon.locked(f.app.ribbon.ws().find(ARC).unwrap()),
        Some("The active sketch is locked.")
    );
}

#[test]
fn the_draw_row_selects_a_mode_and_search_and_the_badge_use_it() {
    let mut f = RibbonTest::new();
    f.size = egui::vec2(960., 600.);
    f.frame(0.1, vec![]);
    f.frame(0.1, vec![]);
    let output = f.frame(0.1, vec![]);
    let draw = text_pos(&output, "Draw").unwrap();
    f.click(draw);
    let output = f.frame(0.2, vec![]);
    let arc = f.app.ribbon.ws().find(ARC).unwrap();
    let position = |out: &egui::FullOutput, id| {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == id => Some(m.calc_bounds().center()),
                _ => None,
            })
            .unwrap()
    };
    let row = position(
        &output,
        scene_tree_icons::texture(&f.ctx, arc.modes[0].icon, scene_tree_icons::SIZE)
            .unwrap()
            .id(),
    );
    let caret = scene_tree_icons::Role::Caret
        .texture_at(&f.ctx, scene_tree_icons::CARET_SIZE)
        .unwrap()
        .id();
    let arrow = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Mesh(m)
                if m.texture_id == caret
                    && (m.calc_bounds().center().y - row.y).abs() < 2.
                    && m.calc_bounds().center().x > row.x =>
            {
                Some(m.calc_bounds().center())
            }
            _ => None,
        })
        .unwrap();
    f.click(arrow);
    let output = f.frame(0.2, vec![]);
    let centre = position(
        &output,
        scene_tree_icons::texture(&f.ctx, arc.modes[1].icon, scene_tree_icons::RIBBON_SIZE)
            .unwrap()
            .id(),
    );
    f.click(centre);
    assert!(!egui::Popup::is_any_open(&f.ctx));
    assert_eq!(
        f.app.ribbon.draw_kind(),
        Some(DrawKind::Arc(ArcMode::FromCentre))
    );
    f.key(egui::Key::Escape);
    assert_eq!(f.app.ribbon.tool, None);
    f.app.ribbon.focus_search = true;
    f.frame(0.1, vec![]);
    f.frame(0.1, vec![egui::Event::Text("Arc".into())]);
    f.key(egui::Key::Enter);
    assert_eq!(
        f.app.ribbon.draw_kind(),
        Some(DrawKind::Arc(ArcMode::FromCentre))
    );
    let pointer = egui::pos2(490., 400.);
    let output = f.frame(0.2, vec![egui::Event::PointerMoved(pointer)]);
    let id = scene_tree_icons::texture(&f.ctx, arc.modes[1].icon, scene_tree_icons::SIZE)
        .unwrap()
        .id();
    assert!(position(&output, id).distance(pointer) < 40.);
}

#[test]
fn the_current_mode_starts_a_new_arc_even_if_it_is_active() {
    let mut f = RibbonTest::new();
    f.click(f.button);
    f.click(egui::pos2(700., 450.));
    assert_eq!(f.app.step_names()[0], Some("Point"));
    f.click(f.arrow);
    f.key(egui::Key::Enter);
    assert_eq!(f.app.ribbon.tool, Some(ARC));
    assert_eq!(f.app.step_names()[0], None);
    assert!(
        f.app
            .draw_tool
            .as_ref()
            .unwrap()
            .prompt()
            .contains("start point")
    );
}

#[test]
fn the_properties_show_only_the_active_mode() {
    let mut f = RibbonTest::new();
    for (tool, mode, expected) in [
        (ARC, ArcMode::ThreePoints, [1, 0]),
        (ARC, ArcMode::FromCentre, [0, 1]),
        (CIRCLE, ArcMode::FromCentre, [0, 0]),
    ] {
        f.app.ribbon.set_mode(crate::draw_tool::ARC, mode.name());
        f.app.ribbon.start_command(tool);
        let output = f.frame(0.1, vec![]);
        assert_eq!(
            ["Mode: Three Points", "Mode: From Centre"].map(|s| text_count(&output, s)),
            expected
        );
        assert_eq!(text_count(&output, properties::CONNECT), 1);
    }
}

#[test]
fn the_collapsed_draw_category_keeps_the_mode_menu() {
    let ctx = egui::Context::default();
    theme::apply(&ctx, &theme::DARK);
    let mut ribbon = crate::ribbon::RibbonState::default();
    let cmd = ribbon.ws().find(ARC).unwrap();
    let mut frame = |events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 600.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                // Leave 500 points for the ribbon to force all categories to collapse.
                ui.set_width(500.);
                ribbon.show(ui);
            },
        );
        out.textures_delta.clear();
        out
    };
    let out = frame(vec![]);
    let draw = text_pos(&out, "Draw").unwrap();
    let button = scene_tree_icons::texture(&ctx, cmd.modes[0].icon, scene_tree_icons::RIBBON_SIZE)
        .unwrap()
        .id();
    assert!(
        !out.shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Mesh(m) if m.texture_id==button))
    );
    for pressed in [true, false] {
        frame(click_events(draw, pressed));
    }
    frame(vec![]);
    let out = frame(vec![]);
    let row = text_pos(&out, ARC).unwrap();
    let caret = scene_tree_icons::Role::Caret
        .texture_at(&ctx, scene_tree_icons::CARET_SIZE)
        .unwrap()
        .id();
    let arrow = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Mesh(m)
                if m.texture_id == caret && (m.calc_bounds().center().y - row.y).abs() < 3. =>
            {
                Some(m.calc_bounds().center())
            }
            _ => None,
        })
        .unwrap();
    for pressed in [true, false] {
        frame(click_events(arrow, pressed));
    }
    let out = frame(vec![]);
    assert!(
        out.shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Mesh(m) if m.texture_id==button))
    );
    let out = frame(vec![key_event(egui::Key::Escape, true)]);
    assert!(egui::Popup::is_any_open(&ctx));
    assert!(text_pos(&out, ARC).is_some());
    assert!(
        !out.shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Mesh(m) if m.texture_id==button))
    );
}

#[test]
fn the_kept_line_survives_an_invalid_third_point() {
    for mode in [ArcMode::ThreePoints, ArcMode::FromCentre] {
        let mut f = Fixture::new(mode, Project::new("Preview"));
        f.click(40., 30.);
        f.click(60., 30.);
        for x in [60., 50., 40.] {
            let out = f.hover(x, 30.);
            assert!(out.shapes.iter().any(|s|matches!(s.shape,egui::Shape::LineSegment{stroke,..} if stroke==egui::Stroke::new(1.5,theme::DARK.accent))));
            assert_eq!(
                text_count(&out, "R 20.00 mm"),
                usize::from(mode == ArcMode::FromCentre)
            );
            f.click(x, 30.);
            assert!(f.geometry().elements.is_empty());
        }
    }
}

#[test]
fn edits_of_kept_points_reset_the_turn_and_explain_equal_positions() {
    let mut project = Project::new("Edit");
    let sketch = project.pages[0].sketches()[0].sketch.id;
    let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
    let a = Point::new(40., 20.);
    let b = Point::new(50., 20.);
    let line = g
        .add_line(&mut project.ids, a, Point::new(20., 20.))
        .unwrap();
    let id = g.element(line).unwrap().shape.ends().unwrap()[0];
    let mut f = Fixture::new(ArcMode::FromCentre, project);
    f.click(40., 20.);
    f.click(50., 20.);
    f.hover(40., 30.);
    let move_to = |f: &mut Fixture, p| {
        f.app.tabs[0].project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .move_point(id, p)
            .unwrap();
        f.app.sync_draw_tool();
    };
    move_to(&mut f, Point::new(40., 40.));
    let preview = f
        .app
        .draw_tool
        .as_ref()
        .unwrap()
        .arc_preview(Point::new(40., 30.));
    assert!(
        matches!(preview,Some(ArcPreview::Arc(plan)) if matches!(plan.entity,Entity::Arc{sweep_deg,..} if sweep_deg<27.))
    );
    move_to(&mut f, b);
    assert_eq!(
        f.app.ribbon.notice.as_deref(),
        Some("The two points are at the same position.")
    );
}

#[test]
fn the_chevron_toggles_on_press_and_ignores_release() {
    let mut f = RibbonTest::new();
    for open in [true, false, true, false] {
        f.frame(0.1, click_events(f.arrow, true));
        assert_eq!(egui::Popup::is_any_open(&f.ctx), open);
        f.frame(if open { 1.1 } else { 0.1 }, click_events(f.arrow, false));
        assert_eq!(egui::Popup::is_any_open(&f.ctx), open);
    }
}
#[test]
fn arc_clicks_preserve_the_open_menu_state_and_kept_point() {
    for long in [true, false] {
        let mut f = RibbonTest::new();
        f.click(f.button);
        f.click(egui::pos2(700., 450.));
        f.click(f.arrow);
        f.frame(0.1, click_events(f.button, true));
        if long {
            f.frame(0.55, vec![]);
        }
        f.frame(0.05, click_events(f.button, false));
        assert_eq!(f.app.ribbon.tool, Some(ARC));
        assert_eq!(f.app.step_names()[0], Some("Point"));
        assert_eq!(egui::Popup::is_any_open(&f.ctx), long);
    }
}
#[test]
fn one_long_click_and_one_mode_click_survive_a_settings_restart() {
    let mut f = RibbonTest::new();
    f.frame(0.1, click_events(f.button, true));
    f.frame(0.55, vec![]);
    f.frame(0.05, click_events(f.button, false));
    let out = f.frame(0.2, vec![]);
    let mode = &f.app.ribbon.ws().find(ARC).unwrap().modes[1];
    let id = scene_tree_icons::texture(&f.ctx, mode.icon, scene_tree_icons::RIBBON_SIZE)
        .unwrap()
        .id();
    let pos = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Mesh(m) if m.texture_id == id => Some(m.calc_bounds().center()),
            _ => None,
        })
        .unwrap();
    f.click(pos);
    assert_eq!(
        f.app.ribbon.draw_kind(),
        Some(DrawKind::Arc(ArcMode::FromCentre))
    );
    let mut storage = MemoryStorage::default();
    eframe::App::save(&mut f.app, &mut storage);
    let mut app = SketchApp::new(&egui::Context::default(), Some(&storage));
    app.ribbon.start_command(ARC);
    assert_eq!(
        app.ribbon.draw_kind(),
        Some(DrawKind::Arc(ArcMode::FromCentre))
    );
}

#[test]
fn the_repaint_deadline_is_the_end_of_the_half_second_press() {
    let mut f = RibbonTest::new();
    // The default tooltip requests a repaint at the same time.
    f.ctx.global_style_mut(|s| s.interaction.tooltip_delay = 2.);
    f.frame(0.1, click_events(f.button, true));
    f.frame(0.05, vec![]);
    for i in 2..=8 {
        let out = f.frame(0.05, vec![]);
        let delay = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!((delay.as_secs_f64() - (0.5 - f64::from(i) * 0.05)).abs() < 0.001);
    }
}

#[test]
fn mode_tooltips_give_the_name_and_the_clicks() {
    let mut f = RibbonTest::new();
    f.click(f.arrow);
    let cmd = f.app.ribbon.ws().find(ARC).unwrap();
    for m in cmd.modes {
        let out = f.frame(0.1, vec![]);
        let id = scene_tree_icons::texture(&f.ctx, m.icon, scene_tree_icons::RIBBON_SIZE)
            .unwrap()
            .id();
        let pos = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id == id => {
                    Some(mesh.calc_bounds().center())
                }
                _ => None,
            })
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        f.frame(0.1, vec![egui::Event::PointerMoved(pos)]);
        for _ in 0..6 {
            f.frame(0.2, vec![]);
        }
        let out = f.frame(0.1, vec![]);
        assert!(out.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==format!("{}\n{}",m.name,m.description))));
    }
}
