use super::*;
fn frame_tall(f: &mut Fixture, evs: Vec<Event>) -> egui::FullOutput {
    use eframe::App;
    let mut events = Some(evs);
    loop {
        let mut inp = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280., 1100.),
            )),
            events: events.take().unwrap_or_default(),
            ..Default::default()
        };
        f.app.raw_input_hook(&f.ctx, &mut inp);
        let mut frame = eframe::Frame::_new_kittest();
        let mut out = f.ctx.run_ui(inp, |ui| f.app.ui(ui, &mut frame));
        out.textures_delta.clear();
        if f.app.input.is_empty() {
            return out;
        }
    }
}

#[test]
fn finding_6_keep_refusal() {
    let (mut f, s, _, _) = hex();
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
    let E(side0) = g.constraints[0].refs[1] else {
        unreachable!()
    };
    let Shape::Line { a, .. } = g.element(side0).unwrap().shape else {
        unreachable!()
    };
    let q = g.add_point(&mut project.ids, Point::new(70., 30.)).unwrap();
    g.constrain(&mut project.ids, C::Pin, &[P(q)]).unwrap();
    g.add_dimension(&mut project.ids, K::Distance(10.), vec![P(a), P(q)], None)
        .unwrap();
    f.app.tabs[0].record().unwrap();
    let out = frame_tall(&mut f, vec![]);
    let diam_pos = field(&out, "20.0").unwrap();
    let circle_btn = field(&out, "Circle 1").unwrap();
    frame_tall(&mut f, click_events(diam_pos, true));
    frame_tall(&mut f, click_events(diam_pos, false));
    frame_tall(&mut f, vec![command_key(Key::A, false)]);
    frame_tall(&mut f, vec![Event::Text("3".into())]);
    use eframe::App;
    let mut run_raw = |evs: Vec<Event>| {
        let inp = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(1280., 1100.),
            )),
            events: evs,
            ..Default::default()
        };
        let mut frame = eframe::Frame::_new_kittest();
        let mut out = f.ctx.run_ui(inp, |ui| f.app.ui(ui, &mut frame));
        out.textures_delta.clear();
        out
    };
    let mut evs = click_events(circle_btn, true);
    evs.extend(click_events(circle_btn, false));
    run_raw(evs);
    assert!(f.app.ribbon.notice.is_some());
}
#[test]
fn finding_1_cancel() {
    for (name, input) in [("6", "12"), ("20.0", "30"), ("10.0", "15"), ("8.0", "9")] {
        for switch in [false, true] {
            let mut f = number_fixture(name);
            let tab = &mut f.app.tabs[0];
            let selection = tab.selection.clone();
            let before = tab.project.clone();
            for key in [Key::Escape, Key::Enter] {
                let at = field(&frame_tall(&mut f, vec![]), name).unwrap();
                for events in [
                    click_events(at, true),
                    click_events(at, false),
                    vec![command_key(Key::A, false)],
                    vec![Event::Text(input.into())],
                    vec![key_event(key, true)],
                ] {
                    frame_tall(&mut f, events);
                }
                if switch {
                    f.app.tabs[0].selection.clear();
                }
                frame_tall(&mut f, vec![key_event(key, false)]);
                f.app.tabs[0].selection = selection.clone();
                for _ in 0..3 {
                    frame_tall(&mut f, vec![]);
                }
                assert_eq!(
                    f.app.tabs[0].project == before,
                    key == Key::Escape,
                    "{name} {switch}"
                );
            }
            f.app.tabs[0].step(false);
            assert_eq!(f.app.tabs[0].project.pages, before.pages);
            f.app.tabs[0].step(false);
            assert_ne!(f.app.tabs[0].project.pages, before.pages);
        }
    }
}
#[test]
fn finding_2_valid_step() {
    let (mut f, _, _, _) = hex();
    for text in ["0", "30"] {
        let at = field(&f.frame(vec![]), "20.0").unwrap();
        click_at(&mut f.app, &f.ctx, at);
        f.frame(vec![command_key(Key::A, false)]);
        type_text(&mut f.app, &f.ctx, text);
        f.frame(vec![key_event(Key::Enter, true)]);
        f.frame(vec![key_event(Key::Enter, false)]);
        assert_eq!(f.app.ribbon.notice.is_some(), text == "0");
    }
}
fn tip(case: u8) -> bool {
    let (mut f, s, _, circle) = hex();
    let tab = &mut f.app.tabs[0];
    let project = &mut tab.project;
    let sketch = project.pages[0].sketch_mut(s).unwrap();
    sketch.locked = case == 5;
    let g = &mut sketch.geometry;
    g.element_mut(circle).unwrap().locked = case == 15;
    if case == 3 {
        let E(side) = g.constraints[0].refs[1] else {
            unreachable!()
        };
        let Shape::Line { a, .. } = g.element(side).unwrap().shape else {
            unreachable!()
        };
        g.add_polygon(
            &mut project.ids,
            Point::new(72., 30.),
            sketchanova_sketch::LineEnd::Shared(a),
            6,
            PolygonCircle::Outer,
        )
        .unwrap();
        for i in 0..2 {
            let E(id) = g.constraints[i].refs[0] else {
                unreachable!()
            };
            let Shape::Circle { center, .. } = g.element(id).unwrap().shape else {
                unreachable!()
            };
            g.constrain(&mut project.ids, C::Pin, &[P(center)]).unwrap();
        }
        g.set_polygon_lock(g.constraints[1].id, true).unwrap();
    } else {
        tab.selection[0].element = circle;
    }
    g.element_mut(circle).unwrap().locked = false;
    g.set_polygon_lock(g.constraints[0].id, true).unwrap();
    g.element_mut(circle).unwrap().locked = case == 15;
    tab.record().unwrap();
    f.frame(vec![]);
    let from = f.screen(60., 30.);
    let end = if case == 3 {
        f.screen(50., 40.)
    } else {
        f.screen(75., 30.)
    };
    f.frame(click_events(from, true));
    f.frame(vec![Event::PointerMoved(end)]);
    let msg = if case == 3 {
        "The diameter is locked at 24.00 mm. Unlock it in the properties panel."
    } else {
        "The diameter is locked at 20.00 mm. Unlock it in the properties panel."
    };
    if case == 4 {
        assert!(text_pos(&f.frame(vec![]), msg).is_some());
        f.frame(vec![key_event(Key::Escape, true)]);
        f.frame(vec![key_event(Key::Escape, false)]);
    }
    text_pos(&f.frame(vec![]), msg).is_some()
}
#[test]
fn finding_3_second_lock() {
    assert!(tip(3));
}
#[test]
fn finding_4_escape() {
    assert!(!tip(4));
}
#[test]
fn finding_5_layer_lock() {
    assert!(!tip(5));
    assert!(!tip(15));
}
#[test]
fn finding_7_paste() {
    let (mut f, _, _, circle) = hex();
    let copy = f.geometry().extract(&[circle]);
    let text = sketchanova_io::selection_to_text(&copy, [circle].into());
    f.frame(vec![Event::Paste(text)]);
    assert_eq!(f.app.tabs[0].selection.len(), 1);
}

#[test]
fn finding_7_old_versions_ignore_the_implicit_circles() {
    let (f, _, _, _) = hex();
    let text = copy_text(&f.app.tabs[0]).unwrap();
    for version in 1..=5 {
        let old = if version < 3 {
            format!(
                r#"{{"sketchanova_geometry":{version},"implicit_circles":"invalid","sketch":{{"points":[],"elements":[],"constraints":[],"projections":[]}}}}"#
            )
        } else {
            text.replace(
                "\"sketchanova_geometry\":6",
                &format!("\"sketchanova_geometry\":{version}"),
            )
        };
        assert!(
            sketchanova_io::selection_from_text(&old)
                .unwrap()
                .unwrap()
                .implicit_circles
                .is_empty()
        );
    }
}

#[test]
fn finding_2_drag_recovers() {
    for radius in [false, true] {
        let (mut f, _, _, circle) = hex();
        if radius {
            f.app.tabs[0].selection[0].element = circle;
        }
        let at = field(&f.frame(vec![]), if radius { "10.0" } else { "20.0" }).unwrap();
        let before = f.app.tabs[0].project.pages.clone();
        f.frame(click_events(at, true));
        for x in [50., -250., 80.] {
            f.frame(vec![Event::PointerMoved(at + egui::vec2(x, 0.))]);
            if x < 0. {
                assert!(f.app.ribbon.notice.is_some());
            }
        }
        f.frame(click_events(at + egui::vec2(80., 0.), false));
        assert!(f.app.ribbon.notice.is_none());
        assert_ne!(f.app.tabs[0].project.pages, before);
        f.app.tabs[0].step(false);
        assert_eq!(f.app.tabs[0].project.pages, before);
    }
}

#[test]
fn length_digits_wait_for_the_end_of_the_edit() {
    for name in ["10.0", "43.0", "297.0"] {
        let mut f = Fixture::new(TO_CORNER);
        f.app.ribbon.stop_tool();
        let tab = &mut f.app.tabs[0];
        let sketch = tab.active_sketch().unwrap();
        let project = &mut tab.project;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let element = g
            .add_circle(&mut project.ids, Point::new(43., 30.), 10.)
            .unwrap();
        if name == "43.0" {
            // The distance permits X = 0.5. It refuses X = 0.
            let Shape::Circle { center, .. } = g.element(element).unwrap().shape else {
                unreachable!()
            };
            let q = g
                .add_point(&mut project.ids, Point::new(21.75, 30.))
                .unwrap();
            g.constrain(&mut project.ids, C::Pin, &[P(q)]).unwrap();
            g.add_dimension(
                &mut project.ids,
                K::Distance(21.25),
                vec![P(center), P(q)],
                None,
            )
            .unwrap();
            assert!(g.clone().move_point(center, Point::new(0., 30.)).is_err());
        }
        if name != "297.0" {
            tab.selection = vec![ElementRef { sketch, element }];
        }
        tab.record().unwrap();
        let before = tab.project.clone();
        frame_tall(&mut f, vec![]);
        let at = field(&frame_tall(&mut f, vec![]), name).unwrap();
        for events in [
            click_events(at, true),
            click_events(at, false),
            vec![command_key(Key::A, false)],
            vec![Event::Text("0".into())],
            vec![Event::Text(".5".into())],
        ] {
            frame_tall(&mut f, events);
            assert_eq!(f.app.tabs[0].project, before, "{name}");
            assert!(f.app.ribbon.notice.is_none(), "{name}");
        }
        frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
        let page = &f.app.tabs[0].project.pages[0];
        let g = &page.sketch(sketch).unwrap().geometry;
        let Shape::Circle { center, radius } = g.element(element).unwrap().shape else {
            unreachable!()
        };
        assert_eq!(
            match name {
                "10.0" => radius,
                "43.0" => g.point(center).unwrap().pos.x,
                _ => page.width_mm,
            },
            0.5
        );
    }
}

fn number_fixture(name: &str) -> Fixture {
    let (mut f, s, _, circle) = hex();
    let tab = &mut f.app.tabs[0];
    if name == "10.0" {
        tab.selection[0].element = circle;
    }
    if name == "8.0" {
        let project = &mut tab.project;
        let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
        let E(side) = g.constraints[0].refs[1] else {
            unreachable!()
        };
        let Shape::Line { a, .. } = g.element(side).unwrap().shape else {
            unreachable!()
        };
        let q = g.add_point(&mut project.ids, Point::new(68., 30.)).unwrap();
        g.add_dimension(&mut project.ids, K::Distance(8.), vec![P(a), P(q)], None)
            .unwrap();
        tab.record().unwrap();
    }
    f
}

#[test]
fn the_number_precedes_the_next_action() {
    use eframe::App;
    for (name, input) in [("10.0", "15"), ("20.0", "30"), ("8.0", "9")] {
        for action in [
            "Enter",
            "New",
            "Save",
            "Tab",
            "Project",
            "Other",
            "Page",
            "Line",
            "Close",
            "System",
            "Refused",
            "Escape",
            "Close project",
        ] {
            let mut f = number_fixture(name);
            let before = f.app.tabs[0].project.clone();
            f.app.tabs[0].saved = before.clone();
            f.app.tabs.push(Tab::new(Project::new("Other")));
            #[cfg(target_os = "macos")]
            if action == "System" {
                f.app.active_menu = Some(macos_menu::NativeMenu::new(
                    Box::new(macos_menu::tests::Fake::default()),
                    macos_menu::Queue::default(),
                ));
            }
            frame_tall(&mut f, vec![]);
            let out = frame_tall(&mut f, vec![]);
            let at = field(&out, name).unwrap();
            for events in [
                click_events(at, true),
                click_events(at, false),
                vec![command_key(Key::A, false)],
                vec![Event::Text(
                    if action == "Refused" { "0" } else { input }.into(),
                )],
            ] {
                frame_tall(&mut f, events);
            }
            assert_eq!(f.app.tabs[0].project, before);
            match action {
                "Enter" | "Tab" => {
                    frame_tall(
                        &mut f,
                        vec![key_event(
                            if action == "Tab" {
                                Key::Tab
                            } else {
                                Key::Enter
                            },
                            true,
                        )],
                    );
                }
                "New" => {
                    frame_tall(&mut f, vec![command_key(Key::N, false)]);
                    assert_eq!(f.app.tabs.len(), 3);
                }
                "Close project" => {
                    frame_tall(&mut f, vec![command_key(Key::W, false)]);
                    assert!(f.app.modal.is_some());
                }
                "Save" | "Escape" | "Refused" => {
                    let path = std::env::temp_dir()
                        .join(format!("length-{}-{name}.sketchanova", std::process::id()));
                    f.app.tabs[0].path = Some(path.clone());
                    let mut events = vec![command_key(Key::S, false)];
                    if action == "Escape" {
                        events.insert(0, key_event(Key::Escape, true));
                    }
                    frame_tall(&mut f, events);
                    let saved = sketchanova_io::open(&path).unwrap().project;
                    std::fs::remove_file(path).unwrap();
                    if action != "Save" {
                        assert_eq!(saved, before);
                        assert_eq!(f.app.tabs[0].project, before);
                        assert_eq!(
                            f.app.ribbon.notice.is_some(),
                            action == "Refused",
                            "{name} {action}"
                        );
                        continue;
                    }
                    assert_ne!(saved, before);
                    assert_eq!(saved, f.app.tabs[0].project);
                }
                "Close" => {
                    let mut raw = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            Pos2::ZERO,
                            egui::vec2(1280., 1100.),
                        )),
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
                    frame_tall(&mut f, vec![]);
                    assert!(matches!(f.app.modal, Some(Modal::ConfirmQuit)));
                }
                "System" => {
                    #[cfg(target_os = "macos")]
                    {
                        let menu = f.app.active_menu.as_ref().unwrap();
                        menu.pending
                            .lock()
                            .unwrap()
                            .push_back(menu.id(menu_bar::MenuAction::Settings));
                        frame_tall(&mut f, vec![]);
                        frame_tall(&mut f, vec![]);
                        assert!(f.app.settings_open);
                    }
                    #[cfg(not(target_os = "macos"))]
                    continue;
                }
                _ => {
                    let pos = if action == "Page" {
                        page_button(&out, &f.ctx)
                    } else {
                        text_pos(&out, action).unwrap()
                    };
                    frame_tall(&mut f, click_events(pos, true));
                    frame_tall(&mut f, click_events(pos, false));
                    match action {
                        "Project" => {
                            let pos = text_pos(&frame_tall(&mut f, vec![]), "New").unwrap();
                            frame_tall(&mut f, click_events(pos, true));
                            frame_tall(&mut f, click_events(pos, false));
                            assert_eq!(f.app.tabs.len(), 3);
                        }
                        "Other" => assert_eq!(f.app.active, 1),
                        "Page" => {
                            assert_eq!(f.app.tabs[0].page, 1);
                            f.app.tabs[0].step(false);
                        }
                        "Line" => assert!(f.app.ribbon.tool.is_some()),
                        _ => unreachable!(),
                    }
                }
            }
            let tab = &mut f.app.tabs[0];
            assert_ne!(tab.project.pages, before.pages, "{name} {action}");
            tab.step(false);
            assert_eq!(tab.project.pages, before.pages, "{name} {action}");
        }
    }
}
mod lengths;
