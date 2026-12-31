use super::*;
use sketchanova_geom::Point;
use sketchanova_sketch::{
    ConstraintCommand as C, ConstraintKind as K,
    Ref::{Element as E, Point as P},
    Shape,
};

fn hex() -> (Fixture, Id, Id, Id) {
    let mut f = Fixture::new(TO_CORNER);
    f.click(50., 30.);
    f.click(60., 30.);
    f.app.ribbon.stop_tool();
    let sketch = f.app.tabs[0].active_sketch().unwrap();
    let g = f.geometry();
    let c = &g.constraints[0];
    let row = crate::polygon::profile(g, c).unwrap();
    let E(circle) = c.refs[0] else { unreachable!() };
    f.app.tabs[0].selection = vec![ElementRef {
        sketch,
        element: row,
    }];
    f.frame(vec![]);
    (f, sketch, row, circle)
}
fn field(out: &egui::FullOutput, name: &str) -> Option<Pos2> {
    out.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.pos.x > 850. && t.galley.text() == name => {
            Some(t.pos + t.galley.size() / 2.)
        }
        _ => None,
    })
}
#[test]
fn finding_2_sides_wait_for_release() {
    let (mut f, s, _, _) = hex();
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
    let E(last) = g.constraints[0].refs[6] else {
        unreachable!()
    };
    g.element_mut(last).unwrap().style.stroke_mm = 3.5;
    g.constrain(
        &mut project.ids,
        C::HorizontalVertical,
        &[g.constraints[0].refs[5]],
    )
    .unwrap();
    f.app.tabs[0].record().unwrap();
    let before = f.app.tabs[0].project.clone();
    let at = field(&f.frame(vec![]), "6").unwrap();
    f.frame(click_events(at, true));
    for i in (0..=15).chain((0..15).rev()) {
        f.frame(vec![Event::PointerMoved(
            at - egui::vec2(i as f32 * 4., 0.),
        )]);
        assert_eq!(f.app.tabs[0].project, before);
    }
    f.frame(click_events(at, false));
    assert_eq!(f.app.tabs[0].project, before);
}
#[test]
fn finding_3_wait_for_both_digits() {
    for radius in [false, true] {
        let (mut f, s, _, circle) = hex();
        let tab = &mut f.app.tabs[0];
        if radius {
            tab.selection[0].element = circle;
        }
        let project = &mut tab.project;
        let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
        let E(side) = g.constraints[0].refs[1] else {
            unreachable!()
        };
        let Shape::Line { a, .. } = g.element(side).unwrap().shape else {
            unreachable!()
        };
        let q = g.add_point(&mut project.ids, Point::new(70., 30.)).unwrap();
        g.constrain(&mut project.ids, C::Pin, &[P(q)]).unwrap();
        g.add_dimension(&mut project.ids, K::Distance(10.), vec![P(a), P(q)], None)
            .unwrap();
        tab.record().unwrap();
        f.frame(vec![]);
        let at = field(&f.frame(vec![]), if radius { "10.0" } else { "20.0" }).unwrap();
        click_at(&mut f.app, &f.ctx, at);
        f.frame(vec![command_key(Key::A, false)]);
        type_text(&mut f.app, &f.ctx, if radius { "1" } else { "3" });
        assert!(f.app.ribbon.notice.is_none());
        type_text(&mut f.app, &f.ctx, if radius { "5" } else { "0" });
        f.frame(vec![key_event(Key::Enter, true)]);
        assert_eq!(
            f.geometry().shown_value(&f.geometry().constraints[0]),
            Some(30.)
        );
    }
}
#[test]
fn finding_4_hole_keeps_the_polygon_row() {
    let (mut f, s, row, _) = hex();
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
    let hole = g
        .add_circle(&mut project.ids, Point::new(50., 30.), 3.)
        .unwrap();
    g.add_to_profile(row, &[hole]).unwrap();
    assert_eq!(crate::polygon::profile(g, &g.constraints[0]), Some(row));
    let old = g.element(hole).unwrap().clone();
    let id = g.constraints[0].id;
    g.set_polygon_sides(&mut project.ids, id, 8).unwrap();
    g.set_polygon_diameter(id, 30.).unwrap();
    g.set_polygon_circle(id, PolygonCircle::Inner).unwrap();
    assert_eq!(g.element(hole), Some(&old));
    assert!(field(&f.frame(vec![]), "Sides").is_some());
}
fn tooltip(case: u8) -> bool {
    let (mut f, s, _, circle) = hex();
    let tab = &mut f.app.tabs[0];
    let project = &mut tab.project;
    let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
    let E(side) = g.constraints[0].refs[1] else {
        unreachable!()
    };
    let Shape::Line { mut a, .. } = g.element(side).unwrap().shape else {
        unreachable!()
    };
    if case == 5 {
        tab.selection[0].element = circle;
    }
    if case == 6 {
        for y in [40., 42.] {
            let l = g
                .add_line(&mut project.ids, Point::new(60., 30.), Point::new(80., y))
                .unwrap();
            let Shape::Line { a: q, .. } = g.element(l).unwrap().shape else {
                unreachable!()
            };
            g.constrain(&mut project.ids, C::Coincident, &[P(q), P(a)])
                .unwrap();
            a = q;
            tab.selection[0].element = l;
        }
    }
    if case == 7 {
        g.add_constraint(
            &mut project.ids,
            K::Horizontal,
            vec![g.constraints[0].refs[2]],
        )
        .unwrap();
    }
    g.set_polygon_lock(g.constraints[0].id, true).unwrap();
    tab.record().unwrap();
    f.frame(vec![]);
    let from = f.screen(60., 30.);
    let end = if case == 7 {
        f.screen(50., 40.)
    } else {
        f.screen(75., 30.)
    };
    f.frame(click_events(from, true));
    f.frame(vec![Event::PointerMoved(end)]);
    text_pos(
        &f.frame(vec![]),
        "The diameter is locked at 20.00 mm. Unlock it in the properties panel.",
    )
    .is_some()
}
#[test]
fn finding_5_rim() {
    assert!(tooltip(5));
}
#[test]
fn finding_6_chain() {
    assert!(tooltip(6));
}
#[test]
fn finding_7_rotation() {
    assert!(!tooltip(7));
}
#[test]
fn finding_9_dissolved() {
    let (mut f, s, row, circle) = hex();
    let tab = &mut f.app.tabs[0];
    tab.project.pages[0].dissolve_profile(s, row).unwrap();
    tab.selection[0].element = circle;
    f.frame(vec![]);
    let out = f.ctx.run_ui(egui::RawInput::default(), |ui| {
        let g = f.geometry();
        crate::constraint_list::show(
            ui,
            g,
            ElementRef {
                sketch: s,
                element: circle,
            },
            g.element(circle).unwrap(),
            false,
            &mut Default::default(),
            sketchanova_geom::Unit::Mm,
        );
    });
    for i in 1..=6 {
        assert!(text_pos(&out, &format!("Line {i}")).is_some());
    }
}
#[test]
fn suspicion_1_paste() {
    for explicit in [false, true] {
        let (mut f, sketch, _, circle) = hex();
        if explicit {
            f.app.tabs[0].selection.push(ElementRef {
                sketch,
                element: circle,
            });
        }
        let text = copy_text(&f.app.tabs[0]).unwrap();
        f.frame(vec![Event::Paste(text)]);
        assert_eq!(f.app.tabs[0].selection.len(), if explicit { 2 } else { 1 });
    }
}
#[test]
fn suspicion_2_keep_sections() {
    let (mut f, _, _, _) = hex();
    let at = field(&f.frame(vec![]), "Inner").unwrap();
    f.frame(click_events(at, true));
    let out = f.frame(click_events(at, false));
    assert!(field(&out, "Name").is_some());
}
#[test]
fn sides_commit_once_or_cancel() {
    for cancel in [false, true] {
        let (mut f, _, _, _) = hex();
        let before = f.app.tabs[0].project.clone();
        let at = field(&f.frame(vec![]), "6").unwrap();
        let end = at + egui::vec2(12., 0.);
        f.frame(click_events(at, true));
        f.frame(vec![Event::PointerMoved(end)]);
        if cancel {
            f.frame(vec![key_event(Key::Escape, true)]);
        }
        f.frame(click_events(end, false));
        if !cancel {
            assert_eq!(f.geometry().constraints[0].refs.len(), 19);
            f.app.tabs[0].step(false).unwrap();
        }
        assert_eq!(f.app.tabs[0].project.pages, before.pages, "cancel {cancel}");
        if cancel {
            assert_eq!(f.app.tabs[0].project, before);
        }
    }
}

#[test]
fn shared_parts_show_one_group_and_each_row_selects_its_polygon() {
    for index in [0, 1] {
        let (mut f, s, first, _) = hex();
        let tab = &mut f.app.tabs[0];
        let project = &mut tab.project;
        let g = &mut project.pages[0].sketch_mut(s).unwrap().geometry;
        let second = g
            .add_polygon(
                &mut project.ids,
                Point::new(50., 30.),
                Point::new(60., 30.),
                6,
                PolygonCircle::Outer,
            )
            .unwrap();
        let E(shared) = g.constraints[0].refs[index] else {
            unreachable!()
        };
        if index == 0 {
            g.constraints[1].refs[0] = E(shared);
        } else {
            let E(old) = g.constraints[1].refs[1] else {
                unreachable!()
            };
            let Shape::Line { a, b } = g.element(shared).unwrap().shape else {
                unreachable!()
            };
            let Shape::Line { a: from, b: to } = g.element(old).unwrap().shape else {
                unreachable!()
            };
            for r in g.constraints[1].refs.clone() {
                let E(id) = r else { unreachable!() };
                if let Shape::Line { a: start, b: end } = &mut g.element_mut(id).unwrap().shape {
                    if *start == to {
                        *start = b;
                    }
                    if *end == from {
                        *end = a;
                    }
                }
            }
            g.constraints[1].refs[1] = E(shared);
            if let Shape::Profile { elements, .. } = &mut g.element_mut(second).unwrap().shape {
                for member in elements {
                    if *member == old {
                        *member = shared;
                    }
                }
            }
        }
        for (i, row) in [first, second].into_iter().enumerate() {
            let c = &g.constraints[i];
            sketchanova_sketch::check_refs(&c.kind, &c.refs, g).unwrap();
            assert_eq!(crate::polygon::of(g, row).unwrap().id, c.id);
        }
        assert_eq!(
            crate::polygon::of(g, shared).unwrap().id,
            g.constraints[0].id
        );
        tab.selection[0].element = shared;
        let out = f.frame(vec![]);
        assert_eq!(out.shapes.iter().filter(|s| matches!(&s.shape,egui::Shape::Text(t) if t.pos.x>850. && t.galley.text()=="Sides")).count(),1);
    }
}
mod third;
