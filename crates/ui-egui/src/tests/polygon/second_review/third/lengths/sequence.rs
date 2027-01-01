//! Cases from the second review of the length fields.
use super::*;
use egui::{RawInput, ViewportEvent, ViewportId};
#[cfg(target_os = "macos")]
use menu_bar::MenuAction;

fn step(
    app: &mut SketchApp,
    ctx: &egui::Context,
    events: Vec<Event>,
    close: bool,
) -> egui::FullOutput {
    let mut raw = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1280., 1100.),
        )),
        events,
        ..Default::default()
    };
    if close {
        raw.viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .events
            .push(ViewportEvent::Close);
    }
    app.raw_input_hook(ctx, &mut raw);
    let mut out = ctx.run_ui(raw, |ui| app.ui(ui, &mut eframe::Frame::_new_kittest()));
    out.textures_delta.clear();
    out
}

fn radius(f: &Fixture) -> f64 {
    let g = f.geometry();
    let E(id) = g.constraints[0].refs[0] else {
        unreachable!()
    };
    let Shape::Circle { radius, .. } = g.element(id).unwrap().shape else {
        unreachable!()
    };
    radius
}

#[test]
fn the_last_event_precedes_close() {
    for (start, event, want) in [
        ("3", Event::Text("0".into()), 15.),
        ("99", key_event(Key::Escape, true), 10.),
        ("3", Event::Paste("30".into()), 15.),
    ] {
        let mut f = number_fixture("20.0");
        f.app.tabs[0].saved = f.app.tabs[0].project.clone();
        edit(&mut f, "20.0", start);
        if matches!(event, Event::Paste(_)) {
            frame_tall(&mut f, vec![command_key(Key::A, false)]);
        }
        step(&mut f.app, &f.ctx, vec![event], true);
        frame_tall(&mut f, vec![]);
        assert_eq!(radius(&f), want);
        assert_eq!(matches!(f.app.modal, Some(Modal::ConfirmQuit)), want == 15.);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn the_last_event_precedes_the_system_save() {
    for (start, event, want) in [
        ("3", Event::Text("0".into()), 15.),
        ("99", key_event(Key::Escape, true), 10.),
    ] {
        let mut f = menu_edit(true, false);
        let path =
            std::env::temp_dir().join(format!("sequence-save-{}.sketchanova", std::process::id()));
        f.app.tabs[0].path = Some(path.clone());
        edit(&mut f, "20.0", start);
        queue(&f, MenuAction::Save);
        frame_tall(&mut f, vec![event]);
        assert_eq!(radius(&f), want);
        assert_eq!(
            sketchanova_io::open(&path).unwrap().project,
            f.app.tabs[0].project
        );
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(target_os = "macos")]
#[test]
fn add_page_precedes_the_menu_and_text_undo_stays_in_the_field() {
    for command in [MenuAction::NewProject, MenuAction::Save, MenuAction::Undo] {
        let mut f = menu_edit(true, true);
        let path =
            std::env::temp_dir().join(format!("sequence-page-{}.sketchanova", std::process::id()));
        f.app.tabs[0].path = Some(path.clone());
        let add = page_button(&frame_tall(&mut f, vec![]), &f.ctx);
        let mut events = click_events(add, true);
        events.extend(click_events(add, false));
        queue(&f, command);
        frame_tall(&mut f, events);
        assert_eq!(f.app.tabs[0].project.pages.len(), 2);
        assert_eq!(
            f.app.tabs.len(),
            if command == MenuAction::NewProject {
                2
            } else {
                1
            }
        );
        if command == MenuAction::Save {
            assert_eq!(
                sketchanova_io::open(&path).unwrap().project,
                f.app.tabs[0].project
            );
            std::fs::remove_file(path).unwrap();
        }
        f.app.tabs[0].step(false);
        assert_eq!(radius(&f), 15.);
    }
}

#[test]
fn an_unchanged_edit_does_not_restore_an_old_refusal() {
    let (mut f, s, _, _) = hex();
    let tab = &mut f.app.tabs[0];
    tab.selection.clear();
    tab.project.pages[0].sketch_mut(s).unwrap().locked = true;
    tab.record().unwrap();
    edit(&mut f, "297.0", "0");
    frame_tall(&mut f, vec![key_event(Key::Enter, true)]);
    assert!(
        f.app
            .ribbon
            .notice
            .as_deref()
            .is_some_and(|n| n.starts_with(REFUSED))
    );
    let out = frame_tall(&mut f, vec![]);
    for at in [
        field(&out, "297.0").unwrap(),
        text_pos(&out, "Line").unwrap(),
    ] {
        for p in [true, false] {
            frame_tall(&mut f, click_events(at, p));
        }
    }
    assert!(
        f.app
            .ribbon
            .notice
            .as_deref()
            .is_some_and(|n| n.contains("locked"))
    );
}

#[cfg(target_os = "macos")]
#[test]
fn five_hundred_frame_sequences_match_single_events() {
    let mut seed = 0x5ce7c4a020261231_u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    let path = std::env::temp_dir().join(format!(
        "sequence-random-{}.sketchanova",
        std::process::id()
    ));
    for case in 0..500 {
        let bits = random();
        let value = (100 + random() % 150).to_string();
        let run = |packed: bool| {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            app.tabs = vec![Tab::new(Project::new("Sequence"))];
            app.tabs[0].path = Some(path.clone());
            app.active_menu = Some(macos_menu::NativeMenu::new(
                Box::new(macos_menu::tests::Fake::default()),
                macos_menu::Queue::default(),
            ));
            app.set_main_menu(&ctx, settings::MainMenuMode::System);
            step(&mut app, &ctx, vec![], false);
            let out = frame_events(&mut app, &ctx, vec![]);
            let at = text_at_right(&out, "Width") + egui::vec2(60., 0.);
            let add = page_button(&out, &ctx);
            let mut events = click_events(at, true);
            events.extend(click_events(at, false));
            events.push(command_key(Key::A, false));
            if bits & 1 == 0 {
                events.push(Event::Paste(value.clone()));
            } else {
                events.extend(value.chars().map(|c| Event::Text(c.to_string())));
            }
            if bits & 2 != 0 {
                events.push(key_event(Key::Escape, true));
            }
            events.push(motion(case % 20));
            if bits & 4 != 0 {
                events.push(Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., 1.),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Trackpad,
                    modifiers: Default::default(),
                });
            }
            if bits & 8 != 0 {
                events.extend(click_events(add, true));
                events.extend(click_events(add, false));
            }
            if bits & 16 != 0 {
                events.push(command_key(Key::K, false));
            }
            let mut batch = Vec::new();
            for (i, event) in events.into_iter().enumerate() {
                batch.push(event);
                if !packed || bits & (1 << (i + 6)) != 0 {
                    step(&mut app, &ctx, std::mem::take(&mut batch), false);
                }
            }
            let menu = app.active_menu.as_ref().unwrap();
            menu.pending
                .lock()
                .unwrap()
                .push_back(menu.id(MenuAction::Save));
            let together = packed && bits & 32 != 0;
            step(&mut app, &ctx, batch, together);
            if !together {
                step(&mut app, &ctx, vec![], true);
            }
            for _ in 0..32 {
                if app.input.is_empty() {
                    break;
                }
                step(&mut app, &ctx, vec![], false);
            }
            assert!(app.input.is_empty());
            let saved = sketchanova_io::open(&path).unwrap().project;
            std::fs::remove_file(&path).unwrap();
            assert_eq!(
                saved.pages[0].width_mm,
                if bits & 2 != 0 {
                    297.
                } else {
                    value.parse::<f64>().unwrap()
                },
                "case {case}"
            );
            assert_eq!(
                saved.pages.len(),
                1 + usize::from(bits & 8 != 0),
                "case {case}"
            );
            let tab = &mut app.tabs[0];
            let mut chain = vec![tab.project.clone()];
            while tab.step(false).is_some() {
                chain.push(tab.project.clone());
            }
            (saved, chain)
        };
        assert_eq!(run(false), run(true), "case {case}, bits {bits}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn the_menu_waits_for_release_but_close_does_not() {
    for close in [true, false] {
        let mut f = menu_edit(true, false);
        let at = pos2(400., 400.);
        step(&mut f.app, &f.ctx, click_events(at, true), false);
        queue(&f, MenuAction::Settings);
        step(&mut f.app, &f.ctx, vec![], false);
        assert!(!f.app.settings_open && !f.app.input.needs_frame());
        if close {
            step(&mut f.app, &f.ctx, vec![], true);
            assert!(matches!(f.app.modal, Some(Modal::ConfirmQuit)));
        } else {
            step(&mut f.app, &f.ctx, click_events(at, false), false);
            frame_tall(&mut f, vec![]);
            assert!(f.app.settings_open);
        }
    }
}

/// Finding 15: the second request of the app must close the window, also if the pointer moves.
#[test]
fn a_clean_project_closes_while_the_pointer_moves() {
    use egui::ViewportCommand::{CancelClose, Close};
    for typed in [None, Some("20"), Some("0")] {
        let mut f = number_fixture("20.0");
        f.app.tabs[0].saved = f.app.tabs[0].project.clone();
        if let Some(typed) = typed {
            edit(&mut f, "20.0", typed);
        }
        let mut request = true;
        let closed = (0..20).any(|i| {
            let moved = Event::PointerMoved(egui::pos2(200. + i as f32, 200.));
            let out = step(&mut f.app, &f.ctx, vec![moved], request);
            let commands = &out.viewport_output[&ViewportId::ROOT].commands;
            let closes = request && !commands.contains(&CancelClose);
            request = commands.contains(&Close);
            closes
        });
        assert!(closed && f.app.modal.is_none(), "{typed:?}");
    }
}

/// Finding 16: the clipboard reply completes Paste, also after a movement in the same frame.
#[cfg(target_os = "macos")]
#[test]
fn a_movement_before_the_clipboard_reply_keeps_paste_before_undo() {
    let mut f = menu_edit(true, false);
    frame_tall(&mut f, vec![]);
    let before = f.app.tabs[0].project.clone();
    for command in [MenuAction::Copy, MenuAction::Paste, MenuAction::Undo] {
        queue(&f, command);
    }
    let out = step(&mut f.app, &f.ctx, vec![], false);
    let copied = out.platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    step(&mut f.app, &f.ctx, vec![], false);
    let moved = Event::PointerMoved(egui::pos2(300., 300.));
    let reply = vec![moved, Event::Paste(copied.unwrap())];
    step(&mut f.app, &f.ctx, reply, false);
    // Undo waits in the queue, thus the copy must exist now.
    assert_ne!(f.app.tabs[0].project.pages, before.pages);
    for _ in 0..4 {
        step(&mut f.app, &f.ctx, vec![], false);
    }
    assert_eq!(f.app.tabs[0].project.pages, before.pages);
}
