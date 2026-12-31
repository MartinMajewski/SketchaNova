use super::*;
use crate::draw_tool::{POLYGON, TO_CORNER, TO_SIDE};
use egui::{Event, Key, Pos2, pos2};
use sketchanova_sketch::PolygonCircle;

struct Fixture {
    app: SketchApp,
    ctx: egui::Context,
    origin: Pos2,
}
impl Fixture {
    fn new(mode: &str) -> Self {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::new("Test"))];
        let view = &mut app.tabs[0].view;
        view.fit_pending = false;
        view.zoom = 5.;
        view.center = pos2(50., 30.);
        view.snap_grid = false;
        view.snap_points = true;
        app.ribbon.set_mode(POLYGON, mode);
        app.ribbon.start_command(POLYGON);
        frame_events(&mut app, &ctx, vec![]);
        let out = frame_events(&mut app, &ctx, vec![]);
        let origin = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == theme::DARK.sheet => Some(r.rect.left_bottom()),
                _ => None,
            })
            .unwrap();
        Self { app, ctx, origin }
    }
    fn screen(&self, x: f32, y: f32) -> Pos2 {
        self.origin + egui::vec2(x, -y) * 5.
    }
    fn click(&mut self, x: f32, y: f32) {
        let p = self.screen(x, y);
        click_at(&mut self.app, &self.ctx, p);
    }
    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        frame_events(&mut self.app, &self.ctx, events)
    }
    fn sides(&self) -> i32 {
        self.app.ribbon.prefs.polygon_sides
    }
}

#[test]
fn sides_follow_the_keys_and_survive_a_restart() {
    use eframe::App;
    let mut f = Fixture::new(TO_CORNER);
    assert_eq!(f.sides(), 6);
    let before = f.app.tabs[0].project.clone();
    f.click(50., 30.);
    let cursor = f.screen(60., 30.);
    let out = f.frame(vec![Event::PointerMoved(cursor)]);
    for text in ["Sides", "Mode: To Corner", "Ø 20.00 mm · 6 sides"] {
        assert!(text_pos(&out, text).is_some(), "{text}");
    }
    let focus = f.ctx.memory(|m| m.focused());
    let out = f.frame(vec![key_event(Key::ArrowUp, true)]);
    assert_eq!(f.sides(), 7);
    assert!(text_pos(&out, "Ø 20.00 mm · 7 sides").is_some());
    assert_eq!(f.ctx.memory(|m| m.focused()), focus);
    let mut repeat = key_event(Key::ArrowUp, true);
    if let Event::Key { repeat, .. } = &mut repeat {
        *repeat = true;
    }
    f.frame(vec![repeat]);
    assert_eq!(f.sides(), 8);
    f.frame(vec![
        key_event(Key::ArrowUp, false),
        key_event(Key::ArrowDown, true),
    ]);
    assert_eq!(f.sides(), 7);
    f.frame(vec![
        Event::PointerMoved(pos2(40., 300.)),
        key_event(Key::ArrowUp, true),
    ]);
    assert_eq!(f.sides(), 7);
    assert_eq!(f.app.tabs[0].project, before);
    f.app.ribbon.set_mode(POLYGON, TO_SIDE);
    f.frame(vec![]);
    assert_eq!(
        f.app.ribbon.draw_kind(),
        Some(DrawKind::Polygon(PolygonCircle::Inner))
    );
    assert!(!f.app.draw_tool.as_ref().unwrap().has_only_first());
    let mut storage = MemoryStorage::default();
    f.app.save(&mut storage);
    let app = SketchApp::new(&f.ctx, Some(&storage));
    assert_eq!(app.ribbon.prefs.polygon_sides, 7);
    assert_eq!(app.ribbon.prefs.modes[POLYGON], TO_SIDE);
}

#[test]
fn saved_sides_stay_in_range() {
    for (saved, expected) in [(-1, 3), (3, 3), (64, 64), (999, 64)] {
        let prefs = crate::ribbon::RibbonPrefs {
            polygon_sides: saved,
            ..Default::default()
        };
        assert_eq!(
            crate::ribbon::RibbonState::from_prefs(prefs)
                .prefs
                .polygon_sides,
            expected
        );
    }
}

#[test]
fn the_sides_field_and_canvas_have_separate_keys() {
    let mut f = Fixture::new(TO_SIDE);
    let out = f.frame(vec![]);
    let field = text_pos(&out, "6").unwrap();
    click_at(&mut f.app, &f.ctx, field);
    assert!(f.ctx.text_edit_focused());
    let cursor = f.screen(50., 30.);
    f.frame(vec![
        Event::PointerMoved(cursor),
        key_event(Key::ArrowUp, true),
    ]);
    assert_eq!(f.sides(), 6);
    f.frame(vec![
        key_event(Key::ArrowUp, false),
        command_key(Key::A, false),
    ]);
    type_text(&mut f.app, &f.ctx, "90");
    f.frame(vec![key_event(Key::Enter, true)]);
    assert_eq!(f.sides(), 64);
    f.frame(vec![
        key_event(Key::Enter, false),
        key_event(Key::ArrowUp, true),
    ]);
    assert_eq!(f.sides(), 64);
    f.app.ribbon.prefs.polygon_sides = 3;
    f.frame(vec![
        key_event(Key::ArrowUp, false),
        key_event(Key::ArrowDown, true),
    ]);
    assert_eq!(f.sides(), 3);
    f.app.settings_open = true;
    f.frame(vec![
        key_event(Key::ArrowDown, false),
        key_event(Key::ArrowUp, true),
    ]);
    assert_eq!(f.sides(), 3);
}

impl Fixture {
    fn geometry(&self) -> &sketchanova_sketch::Geometry {
        &self.app.tabs[0].project.pages[0].sketches()[0]
            .sketch
            .geometry
    }
}

#[test]
fn the_preview_and_the_result_keep_the_same_corners() {
    for (mode, circle) in [
        (TO_CORNER, PolygonCircle::Outer),
        (TO_SIDE, PolygonCircle::Inner),
    ] {
        let mut f = Fixture::new(mode);
        f.app.settings.auto_profile = true;
        f.app.tabs[0].view.snap_grid = true;
        let before = f.app.tabs[0].project.clone();
        f.click(51., 31.);
        f.click(51., 31.);
        assert!(
            f.app
                .draw_tool
                .as_ref()
                .unwrap()
                .prompt()
                .contains("different")
        );
        let cursor = f.screen(61., 31.);
        let out = f.frame(vec![
            Event::PointerMoved(cursor),
            key_event(Key::ArrowUp, true),
        ]);
        assert!(text_pos(&out, "Ø 20.00 mm · 7 sides").is_some());
        assert_eq!(f.app.tabs[0].project, before);
        f.click(61., 31.);
        let g = f.geometry();
        assert_eq!(g.elements.len(), 9);
        assert_eq!(g.elements[0].name, "Circle 1");
        assert_eq!(g.elements[8].name, "Polygon 1");
        assert_eq!(g.elements[8].members().len(), 7);
        let corners = circle
            .corners(Point::new(50., 30.), Point::new(60., 30.), 7)
            .unwrap();
        for (i, p) in corners.into_iter().enumerate() {
            let line = &g.elements[i + 1];
            assert_eq!(line.name, format!("Line {}", i + 1));
            assert_eq!(g.point(line.shape.ends().unwrap()[0]).unwrap().pos, p);
        }
        assert_eq!(f.app.step_names()[0], Some(POLYGON));
        assert_eq!(f.app.ribbon.tool, Some(POLYGON));
        f.click(30., 30.);
        undo_key(&mut f.app, &f.ctx);
        assert_eq!(f.geometry().elements.len(), 9);
        undo_key(&mut f.app, &f.ctx);
        assert!(f.geometry().elements.is_empty());
    }
}

#[test]
fn snap_to_a_centre_and_an_end() {
    for mode in [TO_CORNER, TO_SIDE] {
        for connect in [false, true] {
            let mut f = Fixture::new(mode);
            f.app.settings.connect_points = connect;
            f.app.tabs[0].view.snap_grid = true;
            let project = &mut f.app.tabs[0].project;
            let sketch = project.pages[0].sketches()[0].sketch.id;
            let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
            let circle = g
                .add_circle(&mut project.ids, Point::new(51., 30.), 3.)
                .unwrap();
            let center = g.element(circle).unwrap().shape.points()[0];
            let line = g
                .add_line(&mut project.ids, Point::new(61., 30.), Point::new(65., 35.))
                .unwrap();
            let a = g.element(line).unwrap().shape.ends().unwrap()[0];
            f.click(50.6, 30.);
            let cursor = f.screen(60.6, 30.);
            let out = f.frame(vec![Event::PointerMoved(cursor)]);
            let mark=out.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Circle(c) if c.radius==7. && c.center.distance(f.screen(61.,30.))<0.1));
            assert_eq!(mark, mode == TO_CORNER);
            f.click(60.6, 30.);
            let g = f.geometry();
            assert_eq!(g.constraints.len(), 1 + usize::from(connect));
            let c = g.elements[2].shape.points()[0];
            assert_ne!(c, center);
            assert_eq!(g.point(c).unwrap().pos, Point::new(51., 30.));
            assert_eq!(
                g.elements[3].shape.ends().unwrap()[0] == a,
                connect && mode == TO_CORNER
            );
            assert!(matches!(
                g.elements[2].shape,
                sketchanova_sketch::Shape::Circle { radius: 10., .. }
            ));
        }
    }
}

#[test]
fn projection_connects_only_the_centre() {
    for mode in [TO_CORNER, TO_SIDE] {
        let mut f = Fixture::new(mode);
        f.app.settings.connect_points = true;
        let project = &mut f.app.tabs[0].project;
        let page = &mut project.pages[0];
        let target = page.sketches()[0].sketch.id;
        let mut source = sketchanova_doc::Sketch::new(&mut project.ids, "Source");
        let id = source.id;
        let line = source
            .geometry
            .add_line(&mut project.ids, Point::new(40., 30.), Point::new(60., 30.))
            .unwrap();
        page.layers.push(sketchanova_doc::TreeNode::Sketch(source));
        page.project(
            &mut project.ids,
            target,
            id,
            sketchanova_sketch::Ref::Element(line),
        )
        .unwrap();
        f.click(40.6, 30.);
        f.click(60.6, 30.);
        let g = f.geometry();
        assert_eq!(g.constraints.len(), 2);
        assert_eq!(
            g.constraints[0].kind,
            sketchanova_sketch::ConstraintKind::Coincident
        );
        assert!(
            g.elements[2]
                .shape
                .points()
                .iter()
                .all(|&id| g.point(id).unwrap().link.is_none())
        );
        f.app.tabs[0].project.validate().unwrap();
    }
}

#[test]
fn cancel_or_refuse_a_short_side() {
    for mode in [TO_CORNER, TO_SIDE] {
        for right in [true, false] {
            let mut f = Fixture::new(mode);
            let before = f.app.tabs[0].project.clone();
            f.app.ribbon.prefs.polygon_sides = 64;
            f.app.place_draw_point(Point::new(50., 30.));
            f.app.place_draw_point(Point::new(50.002, 30.));
            assert!(f.app.ribbon.notice.is_some());
            assert!(f.app.draw_tool.as_ref().unwrap().has_only_first());
            for stop in [false, true] {
                for pressed in [true, false] {
                    let pos = f.screen(50., 30.);
                    let key = if right {
                        Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Secondary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        }
                    } else {
                        key_event(Key::Escape, pressed)
                    };
                    f.frame(vec![Event::PointerMoved(pos), key]);
                }
                assert_eq!(f.app.ribbon.tool.is_none(), stop);
            }
            assert_eq!(f.app.tabs[0].project, before);
        }
    }
}

#[test]
fn the_centre_follows_the_end_of_a_line() {
    let mut f = Fixture::new(TO_CORNER);
    f.app.settings.connect_points = true;
    let project = &mut f.app.tabs[0].project;
    let sketch = project.pages[0].sketches()[0].sketch.id;
    let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
    let line = g
        .add_line(&mut project.ids, Point::new(50., 30.), Point::new(30., 10.))
        .unwrap();
    let end = g.element(line).unwrap().shape.ends().unwrap()[0];
    f.click(50., 30.);
    f.click(60., 30.);
    let g = &mut f.app.tabs[0].project.pages[0]
        .sketch_mut(sketch)
        .unwrap()
        .geometry;
    let center = g.elements[1].shape.points()[0];
    assert_ne!(center, end);
    let to = Point::new(54., 35.);
    g.drag_control(line, sketchanova_sketch::ControlKey::Point(end), to)
        .unwrap();
    assert!(g.point(center).unwrap().pos.distance(to) < 1e-6);
    assert_eq!(g.active_constraints().len(), 2);
}

#[test]
fn a_menu_keeps_the_arrow_keys() {
    let mut f = Fixture::new(TO_CORNER);
    let cursor = f.screen(50., 30.);
    f.frame(vec![Event::PointerMoved(cursor)]);
    egui::Popup::open_id(&f.ctx, egui::Id::unique("polygon test"));
    f.frame(vec![key_event(Key::ArrowUp, true)]);
    assert_eq!(f.sides(), 6);
}

#[test]
fn the_parts_show_the_same_polygon_fields() {
    let mut f = Fixture::new(TO_CORNER);
    f.click(50., 30.);
    f.click(60., 30.);
    f.app.ribbon.stop_tool();
    let g = f.geometry();
    let c = &g.constraints[0];
    let row = crate::polygon::profile(g, c).unwrap();
    let sketch = f.app.tabs[0].project.pages[0].sketches()[0].sketch.id;
    let id = c.id;
    let parts = c.refs.clone();
    for part in parts
        .into_iter()
        .chain([sketchanova_sketch::Ref::Element(row)])
    {
        let sketchanova_sketch::Ref::Element(element) = part else {
            unreachable!()
        };
        f.app.tabs[0].selection = vec![ElementRef { sketch, element }];
        let out = f.frame(vec![]);
        for text in ["Sides", "Outer", "Inner", "Diameter"] {
            assert!(text_pos(&out, text).is_some(), "{text}");
        }
    }
    let out = f.frame(vec![]);
    assert!(text_pos(&out, "Sides").is_some());
    let inner = text_pos(&out, "Inner").unwrap();
    click_at(&mut f.app, &f.ctx, inner);
    assert!(matches!(
        f.geometry().constraint(id).unwrap().kind,
        sketchanova_sketch::ConstraintKind::Polygon {
            circle: PolygonCircle::Inner,
            ..
        }
    ));
}

#[test]
fn the_lock_icon_selects_the_row_and_the_diameter_text_selects_the_constraint() {
    let mut f = Fixture::new(TO_CORNER);
    f.click(50., 30.);
    f.click(60., 30.);
    f.app.ribbon.stop_tool();
    let tab = &mut f.app.tabs[0];
    let sketch = tab.active_sketch().unwrap();
    let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
    let id = g.constraints[0].id;
    let row = crate::polygon::profile(g, &g.constraints[0]).unwrap();
    g.set_polygon_lock(id, true).unwrap();
    let r = ElementRef {
        sketch,
        element: row,
    };
    tab.selection = vec![r];
    f.frame(vec![]);
    let out = f.frame(vec![]);
    let pos = text_pos(&out, "Ø 20.00 mm").unwrap();
    let icon = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Ø 20.00 mm" => {
                Some(pos + egui::vec2(t.galley.size().x / 2. + 12., 0.))
            }
            _ => None,
        })
        .unwrap();
    let out = click_at(&mut f.app, &f.ctx, pos);
    assert_eq!(f.app.tabs[0].dimension.as_ref().unwrap().id, id);
    assert!(text_pos(&out, "Sides").is_some());
    f.frame(vec![key_event(Key::Delete, true)]);
    assert_eq!(
        f.app.ribbon.notice.as_deref(),
        Some(crate::dimension_marks::KEEP)
    );
    click_at(&mut f.app, &f.ctx, icon);
    assert_eq!(f.app.tabs[0].selection, [r]);
    assert!(f.app.tabs[0].value_flash.is_some());
    assert!(crate::dimension_marks::locked(&f.geometry().constraints[0]));
    let corner = f.screen(60., 30.);
    f.frame(click_events(corner, true));
    let far = f.screen(70., 30.);
    f.frame(vec![Event::PointerMoved(far)]);
    let out = f.frame(vec![]);
    assert!(
        text_pos(
            &out,
            "The diameter is locked at 20.00 mm. Unlock it in the properties panel."
        )
        .is_some()
    );
}

#[test]
fn the_row_names_the_circle_and_profile_and_a_release_gives_a_notice() {
    for remove_side in [false, true] {
        let mut f = Fixture::new(TO_CORNER);
        f.click(50., 30.);
        f.click(60., 30.);
        f.app.ribbon.stop_tool();
        let sketch = f.app.tabs[0].active_sketch().unwrap();
        let g = f.geometry();
        let c = &g.constraints[0];
        let id = c.id;
        let sketchanova_sketch::Ref::Element(side) = c.refs[1] else {
            unreachable!()
        };
        let row = crate::polygon::profile(g, c).unwrap();
        let mut visible = BTreeSet::new();
        visible.insert(id);
        f.app.tabs[0].selection.clear();
        f.app.tabs[0].dimension = Some(SelectedDimension {
            sketch,
            id,
            visible,
            fixing: None,
        });
        f.frame(vec![]);
        let out = f.frame(vec![]);
        for text in ["Circle 1", "Polygon 1"] {
            assert!(out.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==text && t.pos.x>900.)),"{text}");
        }
        let tab = &mut f.app.tabs[0];
        let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        if remove_side {
            g.delete_element(&mut tab.project.ids, side).unwrap();
        } else {
            g.release_polygon(&mut tab.project.ids, id).unwrap();
        }
        assert!(g.element(row).is_some());
        assert!(
            tab.record()
                .unwrap()
                .unwrap()
                .contains("Normal constraints")
        );
    }
}

#[test]
fn the_lock_explains_a_blocked_rim_and_a_shared_corner_but_not_the_centre() {
    use sketchanova_sketch::{ControlKey::*, Ref, Shape};
    let mut f = Fixture::new(TO_CORNER);
    f.click(50., 30.);
    f.click(60., 30.);
    let mut g = f.geometry().clone();
    let c = &g.constraints[0];
    let Ref::Element(circle) = c.refs[0] else {
        unreachable!()
    };
    let Ref::Element(side) = c.refs[1] else {
        unreachable!()
    };
    let Shape::Line { a, .. } = g.element(side).unwrap().shape else {
        unreachable!()
    };
    let Shape::Circle { center, .. } = g.element(circle).unwrap().shape else {
        unreachable!()
    };
    assert_eq!(
        crate::polygon::drag_circle(&g, circle, Circumference).map(|v| v.2),
        None
    );
    g.set_polygon_lock(c.id, true).unwrap();
    assert_eq!(
        crate::polygon::drag_circle(&g, circle, Circumference).map(|v| v.2),
        Some(20.)
    );
    assert_eq!(
        crate::polygon::drag_circle(&g, circle, Point(center)).map(|v| v.2),
        None
    );
    assert_eq!(
        crate::polygon::drag_circle(&g, Id(999), Point(a)).map(|v| v.2),
        Some(20.)
    );
}

mod second_review;
