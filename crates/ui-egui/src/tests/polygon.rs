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
