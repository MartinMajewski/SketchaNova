use super::*;
use eframe::App;

fn edit(f: &mut Fixture, name: &str, text: &str) {
    frame_tall(f, vec![]);
    let at = field(&frame_tall(f, vec![]), name).unwrap();
    for events in [
        click_events(at, true),
        click_events(at, false),
        vec![command_key(Key::A, false)],
        vec![Event::Text(text.into())],
    ] {
        frame_tall(f, events);
    }
}
fn motion(i: i32) -> Event {
    Event::PointerMoved(pos2(100. + i as f32, 100.))
}
#[cfg(target_os = "macos")]
fn menu_edit(system: bool, editing: bool) -> Fixture {
    let mut f = number_fixture("20.0");
    f.app.active_menu = Some(macos_menu::NativeMenu::new(
        Box::new(macos_menu::tests::Fake::default()),
        macos_menu::Queue::default(),
    ));
    if system {
        f.app.set_main_menu(&f.ctx, settings::MainMenuMode::System);
    }
    frame_tall(&mut f, vec![]);
    if editing {
        edit(&mut f, "20.0", "30");
    }
    f
}
#[cfg(target_os = "macos")]
fn queue(f: &Fixture, a: menu_bar::MenuAction) {
    let m = f.app.active_menu.as_ref().unwrap();
    m.pending.lock().unwrap().push_back(m.id(a));
}
#[cfg(target_os = "macos")]
#[test]
fn system_commands_survive_a_new_menu() {
    use menu_bar::MenuAction::*;
    for editing in [true, false] {
        for action in [
            Save,
            NewProject,
            Settings,
            About,
            Glossary,
            CloseProject,
            DeletePage,
            LargerInterface,
            Quit,
        ] {
            let mut f = menu_edit(true, editing);
            let path = std::env::temp_dir()
                .join(format!("length-menu-{}.sketchanova", std::process::id()));
            f.app.tabs[0].path = Some(path.clone());
            if action == DeletePage {
                f.app.tabs[0].project.add_page();
                frame_tall(&mut f, vec![]);
            }
            let size = f.app.interface_size;
            queue(&f, action);
            let mut close = false;
            for _ in 0..3 {
                let out = frame_tall(&mut f, vec![]);
                close |= out
                    .viewport_output
                    .values()
                    .any(|v| v.commands.contains(&egui::ViewportCommand::Close));
            }
            assert!(
                match action {
                    Save => {
                        let ok = path.exists();
                        if ok {
                            std::fs::remove_file(&path).unwrap();
                        }
                        ok
                    }
                    NewProject => f.app.tabs.len() == 2,
                    Settings => f.app.settings_open,
                    About => f.app.about_open,
                    Glossary => f.app.glossary_open,
                    CloseProject | DeletePage => f.app.modal.is_some(),
                    LargerInterface => size != f.app.interface_size,
                    Quit => close,
                    _ => false,
                },
                "{action:?} {editing}"
            );
        }
        let mut f = menu_edit(true, editing);
        queue(&f, LargerInterface);
        queue(&f, Settings);
        let size = f.app.interface_size;
        for _ in 0..4 {
            frame_tall(&mut f, vec![]);
        }
        assert!(f.app.settings_open && size != f.app.interface_size);
    }
}
#[cfg(target_os = "macos")]
#[test]
fn motion_does_not_block_settings() {
    let mut f = menu_edit(false, true);
    queue(&f, menu_bar::MenuAction::Settings);
    for i in 0..20 {
        frame_tall(&mut f, vec![motion(i)]);
    }
    assert!(f.app.settings_open);
}
fn close(f: &mut Fixture, event: Event) {
    let mut raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1280., 1100.),
        )),
        events: vec![event],
        ..Default::default()
    };
    raw.viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .events
        .push(egui::ViewportEvent::Close);
    f.app.raw_input_hook(&f.ctx, &mut raw);
    let _ = f
        .ctx
        .run_ui(raw, |ui| f.app.ui(ui, &mut eframe::Frame::_new_kittest()));
}
#[test]
fn motion_does_not_block_close() {
    for wheel in [false, true] {
        let mut f = number_fixture("20.0");
        f.app.tabs[0].saved = f.app.tabs[0].project.clone();
        edit(&mut f, "20.0", "30");
        let event = |i| {
            if wheel {
                Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Trackpad,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., 1.),
                    modifiers: Default::default(),
                }
            } else {
                motion(i)
            }
        };
        close(&mut f, event(0));
        for i in 0..20 {
            frame_tall(&mut f, vec![event(i)]);
        }
        assert!(matches!(f.app.modal, Some(Modal::ConfirmQuit)));
        let at = text_pos(&frame_tall(&mut f, vec![]), "Cancel").unwrap();
        for p in [true, false] {
            frame_tall(&mut f, click_events(at, p));
        }
        assert!(f.app.modal.is_none());
        close(&mut f, event(0));
        assert!(matches!(f.app.modal, Some(Modal::ConfirmQuit)));
    }
}
#[test]
fn the_triangle_refusal_survives_one_action() {
    for action in ["Enter", "Save", "Page", "Canvas"] {
        let mut f = Fixture::new(TO_CORNER);
        f.app.ribbon.stop_tool();
        let tab = &mut f.app.tabs[0];
        let sketch = tab.active_sketch().unwrap();
        let project = &mut tab.project;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let b = g.add_point(&mut project.ids, Point::new(5., 5.)).unwrap();
        for x in [0., 10.] {
            let a = g.add_point(&mut project.ids, Point::new(x, 0.)).unwrap();
            let element = g
                .add_element(&mut project.ids, format!("Line {x}"), Shape::Line { a, b })
                .unwrap();
            if x == 0. {
                tab.selection = vec![ElementRef { sketch, element }];
            }
            g.constrain(&mut project.ids, C::Pin, &[P(a)]).unwrap();
            g.add_dimension(
                &mut project.ids,
                K::Distance(50f64.sqrt()),
                vec![P(a), P(b)],
                None,
            )
            .unwrap();
        }
        tab.record().unwrap();
        edit(&mut f, "7.071", "50");
        match action {
            "Enter" => {
                frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
            }
            "Save" => {
                let path = std::env::temp_dir()
                    .join(format!("triangle-{}.sketchanova", std::process::id()));
                f.app.tabs[0].path = Some(path.clone());
                frame_tall(&mut f, vec![command_key(Key::S, false)]);
                std::fs::remove_file(path).unwrap();
            }
            _ => {
                let at = if action == "Page" {
                    page_button(&frame_tall(&mut f, vec![]), &f.ctx)
                } else {
                    pos2(400., 400.)
                };
                for p in [true, false] {
                    frame_tall(&mut f, click_events(at, p));
                }
            }
        }
        frame_tall(&mut f, vec![]);
        assert!(
            f.app.ribbon.warning.is_some() || f.app.ribbon.notice.is_some(),
            "{action}"
        );
        for p in [true, false] {
            frame_tall(&mut f, click_events(pos2(400., 400.), p));
        }
        assert!(
            f.app.ribbon.warning.is_none() && f.app.ribbon.notice.is_none(),
            "{action}"
        );
    }
}
#[test]
fn held_escape_permits_eight_sides() {
    let mut f = number_fixture("6");
    frame_tall(&mut f, vec![key_event(Key::Escape, true)]);
    edit(&mut f, "6", "8");
    frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
    assert_eq!(f.geometry().constraints[0].refs.len(), 9);
}
#[test]
fn a_canvas_click_uses_up_the_notice_mark() {
    let mut f = number_fixture("20.0");
    edit(&mut f, "20.0", "0");
    for p in [true, false] {
        frame_tall(&mut f, click_events(pos2(400., 400.), p));
    }
    assert!(f.app.ribbon.notice.is_some());
    edit(&mut f, "297.0", "200");
    frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
    assert!(f.app.ribbon.notice.is_none());
    for _ in 0..6 {
        frame_tall(&mut f, vec![]);
    }
    assert_eq!(
        frame_tall(&mut f, vec![]).viewport_output[&egui::ViewportId::ROOT].repaint_delay,
        std::time::Duration::MAX
    );
}
#[test]
fn a_hidden_field_does_not_own_the_press() {
    let mut f = number_fixture("20.0");
    edit(&mut f, "20.0", "30");
    let mut field = controls::focused_number(&f.ctx).unwrap();
    field.rect = egui::Rect::from_min_max(pos2(735.5, 173.), pos2(775.5, 203.));
    field.interact_rect = field.rect;
    field.interact_rect.min.y = 302.;
    let mut raw = egui::RawInput {
        events: click_events(pos2(755.5, 182.), true),
        ..Default::default()
    };
    f.app.input.divide(&mut raw);
    f.app.input.finish_number(&mut raw, &field, false);
    assert!(raw.events.is_empty());
}
#[test]
fn a_lock_protects_the_stroke_and_lengths() {
    for (name, value) in [
        ("0.35", "2.5"),
        ("10.0", "15"),
        ("50.0", "45"),
        ("30.0", "35"),
    ] {
        for sketch in [false, true] {
            let mut f = number_fixture("10.0");
            edit(&mut f, name, value);
            let tab = &mut f.app.tabs[0];
            let r = tab.selection[0];
            let layer = tab.project.pages[0].sketch_mut(r.sketch).unwrap();
            if sketch {
                layer.locked = true;
            } else {
                layer.geometry.element_mut(r.element).unwrap().locked = true;
            }
            tab.record().unwrap();
            let before = tab.project.clone();
            frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
            frame_tall(&mut f, vec![]);
            assert_eq!(f.app.tabs[0].project, before, "{name} {sketch}");
            assert_eq!(
                f.geometry().element(r.element).unwrap().style.stroke_mm,
                0.35
            );
        }
    }
}
#[test]
fn escape_in_margin_keeps_export() {
    let ctx = egui::Context::default();
    let mut app = flange(&ctx);
    app.ribbon.tool = Some(export::SVG);
    let at = text_pos(&frame_events(&mut app, &ctx, vec![]), "Drawing").unwrap();
    click_at(&mut app, &ctx, at);
    let at = field(&frame_events(&mut app, &ctx, vec![]), "0.0").unwrap();
    click_at(&mut app, &ctx, at);
    type_text(&mut app, &ctx, "12");
    tap_key(&mut app, &ctx, Key::Escape);
    assert_eq!(app.ribbon.tool, Some(export::SVG));
    tap_key(&mut app, &ctx, Key::Escape);
    assert_eq!(app.ribbon.tool, None);
}

#[cfg(target_os = "macos")]
#[test]
fn each_system_item_keeps_its_action() {
    use menu_bar::MenuAction::*;
    for editing in [true, false] {
        let mut f = menu_edit(true, editing);
        let actions = [
            About,
            Settings,
            NewProject,
            Open,
            Save,
            SaveAs,
            DeletePage,
            CloseProject,
            Undo,
            Redo,
            Copy,
            Paste,
            LargerInterface,
            SmallerInterface,
            StandardInterface,
            Glossary,
            Quit,
        ];
        for action in actions {
            queue(&f, action);
        }
        let menu = f.app.active_menu.as_mut().unwrap();
        menu.collect_commands();
        for action in actions {
            assert_eq!(menu.next(), Some(action));
        }
        assert_eq!(menu.next(), None);
    }
}

#[test]
fn the_projected_circle_keeps_its_lengths_and_stroke() {
    let mut f = Fixture::new(TO_CORNER);
    f.app.ribbon.stop_tool();
    let tab = &mut f.app.tabs[0];
    let sketch = tab.active_sketch().unwrap();
    let project = &mut tab.project;
    let page = &mut project.pages[0];
    let mut source = sketchanova_doc::Sketch::new(&mut project.ids, "Source");
    let id = source.id;
    let circle = source
        .geometry
        .add_circle(&mut project.ids, Point::new(43., 31.), 10.)
        .unwrap();
    page.layers.push(sketchanova_doc::TreeNode::Sketch(source));
    page.project(&mut project.ids, sketch, id, E(circle))
        .unwrap();
    let element = page.sketch(sketch).unwrap().geometry.elements[0].id;
    tab.selection = vec![ElementRef { sketch, element }];
    tab.record().unwrap();
    let before = tab.project.clone();
    for name in ["43.0", "31.0", "10.0", "0.35"] {
        edit(&mut f, name, "2.5");
        frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
        frame_tall(&mut f, vec![]);
        assert_eq!(f.app.tabs[0].project, before, "{name}");
    }
}

#[test]
fn the_lock_command_follows_the_diameter_step() {
    let mut f = number_fixture("20.0");
    let before = f.app.tabs[0].project.clone();
    edit(&mut f, "20.0", "30");
    let at = role_images(
        &frame_tall(&mut f, vec![]),
        &f.ctx,
        scene_tree_icons::Role::ValueOpen,
    )[0];
    for p in [true, false] {
        frame_tall(&mut f, click_events(at, p));
    }
    assert!(crate::dimension_marks::locked(&f.geometry().constraints[0]));
    f.app.tabs[0].step(false);
    assert!(!crate::dimension_marks::locked(
        &f.geometry().constraints[0]
    ));
    assert!(field(&frame_tall(&mut f, vec![]), "30.0").is_some());
    f.app.tabs[0].step(false);
    assert_eq!(f.app.tabs[0].project.pages, before.pages);
}
