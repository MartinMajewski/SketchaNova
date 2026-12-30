//! The shared glow of the list and the canvas (specification 043).
use super::*;
use egui::{Event::PointerMoved, FullOutput, Pos2, Rect, Shape, vec2};

fn symbol(out: &FullOutput) -> Rect {
    out.shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Rect(r) if r.rect.size() == vec2(20., 20.) && r.fill == T.panel => Some(r.rect),
            _ => None,
        })
        .unwrap()
}

fn row(out: &FullOutput) -> Option<Rect> {
    out.shapes.iter().find_map(|s| match &s.shape {
        Shape::Vec(bands) => match bands.first()? {
            Shape::Rect(r)
                if r.stroke.color == T.selection_edge
                    && r.rect.width() > 150.
                    && r.rect.left() > 950. =>
            {
                Some(r.rect)
            }
            _ => None,
        },
        _ => None,
    })
}

fn axis() -> (Fix, Id) {
    let mut f = fix();
    let line = f.e[0];
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(f.sketch).unwrap().geometry;
    let id = g
        .add_constraint(&mut project.ids, K::Horizontal, vec![Ref::Element(line)])
        .unwrap();
    f.app.tabs[0].selection = vec![f.element(line)];
    f.wait();
    (f, id)
}

fn point(f: &mut Fix, at: Pos2) -> FullOutput {
    frame_events(&mut f.app, &f.ctx, vec![PointerMoved(at)])
}

#[test]
fn the_symbol_and_row_glow_in_both_directions() {
    let (mut f, id) = axis();
    let before = symbol(&f.frame());
    let out = point(&mut f, before.center());
    assert_eq!(symbol(&out), before);
    assert_eq!(f.app.tabs[0].constraint_glow, Some((id, Place::Canvas)));
    assert_eq!(f.app.tabs[0].constraint_hover, [f.element(f.e[0])]);
    assert!(row(&out).is_some());
    f.wait();
    let list = row(&f.frame()).unwrap();
    point(&mut f, list.center());
    assert_eq!(f.app.tabs[0].constraint_glow, Some((id, Place::List)));
    let out = f.frame();
    assert_eq!(row(&out), Some(list));
    assert!(out.shapes.iter().any(|s| matches!(&s.shape,Shape::Rect(r) if r.rect == before.expand(2.) && r.stroke.color == T.selection_edge)));
    point(&mut f, Pos2::ZERO);
    assert_eq!(f.app.tabs[0].constraint_glow, None);
    assert!(f.app.tabs[0].constraint_hover.is_empty());
}

#[test]
fn a_window_menu_or_drag_blocks_the_symbol() {
    for case in 0..3 {
        let (mut f, _) = axis();
        let at = symbol(&f.frame()).center();
        match case {
            0 => f.app.about_open = true,
            1 => egui::Popup::open_id(&f.ctx, egui::Id::unique("menu")),
            _ => {
                frame_events(&mut f.app, &f.ctx, click_events(at - vec2(40., 40.), true));
            }
        }
        point(&mut f, at);
        assert_eq!(f.app.tabs[0].constraint_glow, None);
    }
}

#[test]
fn the_text_of_an_acting_or_derived_dimension_highlights_its_row() {
    for derived in [false, true] {
        let mut f = fix();
        let c = f.add_length();
        f.g_mut().constraints[0].derived = derived;
        f.app.tabs[0].selection = vec![f.element(f.e[0])];
        f.wait();
        let at = f.screen(40., 18.);
        let out = point(&mut f, at);
        assert_eq!(f.app.tabs[0].constraint_glow, Some((c.id, Place::Canvas)));
        let list = row(&out).unwrap();
        let bounds = |out: &FullOutput| {
            out.shapes.iter().find_map(|s| match &s.shape {
                Shape::Rect(r) if r.stroke.color == T.selection_edge && r.rect.contains(at) => {
                    Some(r.rect)
                }
                _ => None,
            })
        };
        let before = bounds(&out).unwrap();
        f.wait();
        let visible = row(&f.frame()).unwrap();
        assert_eq!(visible.size(), list.size());
        point(&mut f, visible.center());
        assert_eq!(f.app.tabs[0].constraint_glow, Some((c.id, Place::List)));
        assert_eq!(bounds(&f.frame()), Some(before));
        f.g_mut().constraints[0].place = Some([-20., 0.]);
        let control = f.screen(20., 10.);
        point(&mut f, control);
        assert_eq!(f.app.tabs[0].constraint_glow, None);
    }
}

#[test]
fn a_long_list_scrolls_only_for_a_new_canvas_value() {
    let (mut f, id) = long_list();
    let out = f.frame();
    let first = symbol(&out).center();
    let at = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Rect(r) if r.rect.size() == vec2(20., 20.) && r.fill == T.panel => {
                Some(r.rect.center())
            }
            _ => None,
        })
        .rfind(|p| p.x > 300. && p.x < 950. && p.y > 260. && p.y < 720.)
        .unwrap();
    point(&mut f, at);
    let Some((last, Place::Canvas)) = f.app.tabs[0].constraint_glow else {
        panic!()
    };
    assert_ne!(last, id);
    f.wait();
    let visible = row(&f.frame()).unwrap();
    assert!(
        visible.top() > 265. && visible.bottom() < 735.,
        "{visible:?}"
    );
    point(&mut f, visible.center());
    assert_eq!(f.app.tabs[0].constraint_glow, Some((last, Place::List)));
    f.wait();
    assert_eq!(row(&f.frame()), Some(visible));
    point(&mut f, at);
    f.wait();
    // Move the row out of view. The same canvas value must not scroll again.
    let g = f.g_mut();
    let index = g.constraints.iter().position(|c| c.id == last).unwrap();
    g.constraints.swap(0, index);
    // Keep the pointer over the same symbol at its new position.
    point(&mut f, first);
    f.wait();
    assert!(row(&f.frame()).is_none_or(|r| r.bottom() < 265.));
    point(&mut f, Pos2::ZERO);
    point(&mut f, first);
    f.wait();
    assert!(row(&f.frame()).unwrap().top() > 265.);
}

fn both_ways(f: &mut Fix) {
    f.wait();
    let at = symbol(&f.frame()).center();
    point(f, at);
    f.wait();
    let Some((id, Place::Canvas)) = f.app.tabs[0].constraint_glow else {
        panic!()
    };
    let list = row(&f.frame()).unwrap();
    point(f, list.center());
    assert_eq!(f.app.tabs[0].constraint_glow, Some((id, Place::List)));
    assert!(f.frame().shapes.iter().any(|s| matches!(&s.shape, Shape::Rect(r) if r.rect.center()==at && r.stroke.color==T.selection_edge)));
}

#[test]
fn locks_and_inactive_sketches_keep_both_directions() {
    use sketchanova_doc::{Group, Sketch, TreeNode};
    for mode in 0..4 {
        let (mut f, _) = axis();
        let tab = &mut f.app.tabs[0];
        let project = &mut tab.project;
        let page = &mut project.pages[0];
        let sketch = page.sketch_mut(f.sketch).unwrap();
        match mode {
            0 => sketch.geometry.element_mut(f.e[0]).unwrap().locked = true,
            1 => sketch.locked = true,
            2 => {
                let children = std::mem::take(&mut page.layers);
                page.layers.push(TreeNode::Group(Group {
                    id: project.ids.fresh(),
                    name: "Group".into(),
                    visible: true,
                    locked: true,
                    children,
                }));
            }
            _ => {
                let other = Sketch::new(&mut project.ids, "Other");
                tab.active_sketches.insert(page.id, other.id);
                page.layers.push(TreeNode::Sketch(other));
            }
        }
        both_ways(&mut f);
    }
}

#[test]
fn a_projection_and_a_composed_profile_keep_both_directions() {
    for profile in [false, true] {
        let mut f = fix();
        let project = &mut f.app.tabs[0].project;
        let page = &mut project.pages[0];
        let ids = &mut project.ids;
        let element = if profile {
            page.sketch_mut(f.sketch)
                .unwrap()
                .geometry
                .add_rectangle(ids, Point::new(25., 15.), Point::new(55., 30.))
                .unwrap()
        } else {
            let other = sketchanova_doc::Sketch::new(ids, "Other");
            let id = other.id;
            page.layers.push(sketchanova_doc::TreeNode::Sketch(other));
            page.project(ids, id, f.sketch, Ref::Element(f.e[0]))
                .unwrap();
            f.sketch = id;
            let g = &mut page.sketch_mut(id).unwrap().geometry;
            let line = g.elements[0].id;
            g.add_constraint(ids, K::Horizontal, vec![Ref::Element(line)])
                .unwrap();
            line
        };
        f.app.tabs[0].selection = vec![f.element(element)];
        both_ways(&mut f);
    }
}

#[test]
fn two_elements_have_only_the_canvas_glow_and_no_change_to_the_project() {
    use sketchanova_io::svg;
    let (mut f, id) = axis();
    f.app.tabs[0].selection = vec![f.element(f.e[0]), f.element(f.e[1])];
    let project = f.app.tabs[0].project.clone();
    let export = |p: &Project| svg::to_svg(&p.pages[0], &svg::SvgOptions::default(), |_| {});
    let steps = f.app.step_names();
    let at = symbol(&f.frame()).center();
    let out = point(&mut f, at);
    assert_eq!(f.app.tabs[0].constraint_glow, Some((id, Place::Canvas)));
    assert_eq!(f.app.tabs[0].constraint_hover, [f.element(f.e[0])]);
    assert!(row(&out).is_none());
    assert_eq!(f.app.step_names(), steps);
    assert_eq!(export(&f.app.tabs[0].project), export(&project));
    assert_eq!(f.app.tabs[0].project, project);
}

#[test]
fn undo_removes_the_glow_of_a_selected_dimension() {
    let mut f = fix();
    let c = f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.click(40., 18.);
    assert!(f.app.tabs[0].dimension.is_some());
    let at = f.screen(40., 18.);
    let out = point(&mut f, at);
    assert_eq!(f.app.tabs[0].constraint_glow, Some((c.id, Place::Canvas)));
    f.app.tabs[0].expanded_sketches.insert(f.sketch);
    f.wait();
    assert!(tree_reference(&f.frame()));
    let list = row(&out).unwrap();
    point(&mut f, list.center());
    assert!(tree_reference(&f.frame()));
    assert_eq!(f.app.tabs[0].constraint_glow, Some((c.id, Place::List)));
    f.app.undo_or_redo(false);
    f.frame();
    assert!(f.dimensions().is_empty());
    assert_eq!(f.app.tabs[0].constraint_glow, None);
}

#[test]
fn the_properties_card_covers_the_symbol() {
    let (mut f, _) = axis();
    f.app.tabs[0].view.center.x -= 100.;
    f.wait();
    let at = symbol(&f.frame()).center();
    assert!(at.x > 980. && at.x < 1260.);
    point(&mut f, at);
    assert_eq!(f.app.tabs[0].constraint_glow, None);
}

#[test]
fn a_stationary_pointer_does_not_request_continuous_frames() {
    let (mut f, _) = axis();
    let at = symbol(&f.frame()).center();
    point(&mut f, at);
    for _ in 0..90 {
        f.frame();
    }
    let out = f.frame();
    assert!(
        !out.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .is_zero()
    );
}

fn tree_reference(out: &FullOutput) -> bool {
    out.shapes.iter().any(
        |s| matches!(&s.shape,Shape::Rect(r) if r.rect.left()<350. && r.fill==T.reference_fill),
    )
}

#[test]
fn related_tree_rows_keep_their_sketch() {
    for mode in 0..3 {
        let (mut f, _) = axis();
        let other = f.e[1];
        let c = &mut f.g_mut().constraints[0];
        c.kind = K::Equal;
        c.refs.push(Ref::Element(other));
        let extra = f.element(f.e[2]);
        let t = &mut f.app.tabs[0];
        t.expanded_sketches.insert(f.sketch);
        if mode == 0 {
            t.selection.push(extra);
        } else {
            t.selection.clear();
            let page = &mut t.project.pages[0];
            let group = t.project.ids.fresh();
            let children = std::mem::take(&mut page.layers);
            page.layers
                .push(sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
                    id: group,
                    name: "Group".into(),
                    visible: true,
                    locked: false,
                    children,
                }));
            t.selected_nodes
                .insert(if mode == 1 { f.sketch } else { group });
        }
        f.wait();
        let at = symbol(&f.frame()).center();
        point(&mut f, at);
        assert!(tree_reference(&f.frame()), "{mode}");
    }
}

#[test]
fn active_tools_ignore_canvas_constraints() {
    for tool in [LINE, "Perpendicular", DIMENSION, "SVG"] {
        let (mut f, _) = axis();
        if tool == "SVG" {
            f.app.ribbon.set_workspace(1);
        }
        f.start(tool);
        assert_eq!(f.app.ribbon.tool, Some(tool));
        let at = symbol(&f.frame()).center();
        let out = point(&mut f, at);
        assert!(f.app.tabs[0].constraint_glow.is_none(), "{tool}");
        assert!(f.app.tabs[0].constraint_hover.is_empty() && row(&out).is_none());
    }
}

fn warning(f: &mut Fix, causes: Vec<Id>) {
    f.app.ribbon.warning = Some(crate::constraint_marks::Warning {
        target: crate::draw_tool::DrawTarget {
            tab: 0,
            page_id: f.app.tabs[0].project.pages[0].id,
            sketch_id: f.sketch,
        },
        text: "This constraint is not possible with the selected elements.".into(),
        constraints: causes.into_iter().collect(),
        locked: vec![],
        start: Some(f.ctx.input(|i| i.time) - 0.3),
    });
}

fn place_text(f: &mut Fix, at: Pos2) {
    let delta = (at - f.screen(40., 10.)) / ZOOM;
    f.g_mut().constraints[0].place = Some([delta.x as f64, -delta.y as f64]);
}

#[test]
fn the_warning_covers_the_dimension() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    let at = egui::pos2(630., 287.);
    place_text(&mut f, at);
    f.wait();
    point(&mut f, at);
    assert!(f.app.tabs[0].constraint_glow.is_some());
    warning(&mut f, vec![]);
    let out = point(&mut f, at);
    assert!(f.app.ribbon.warning.is_some());
    assert!(f.app.tabs[0].constraint_glow.is_none() && row(&out).is_none());
}

/// Defect record warning-card-press.
#[test]
fn a_press_on_the_warning_only_closes_it() {
    let at = egui::pos2(630., 287.);
    let button = |pos, button, pressed| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Default::default(),
    };
    for covered in [true, false] {
        // A drag of the dimension text.
        let mut f = fix();
        f.add_length();
        f.app.tabs[0].selection = vec![f.element(f.e[0])];
        place_text(&mut f, at);
        f.wait();
        point(&mut f, at);
        if covered {
            warning(&mut f, vec![]);
        }
        point(&mut f, at);
        let before = f.app.tabs[0].project.clone();
        let events = vec![button(at, egui::PointerButton::Primary, true)];
        frame_events(&mut f.app, &f.ctx, events);
        assert!(f.app.ribbon.warning.is_none());
        for x in [20., 60.] {
            point(&mut f, at + vec2(x, 30.));
        }
        let end = at + vec2(60., 30.);
        let events = vec![button(end, egui::PointerButton::Primary, false)];
        frame_events(&mut f.app, &f.ctx, events);
        f.wait();
        assert_eq!(f.app.tabs[0].project == before, covered);
        assert!(!f.app.tabs[0].control_press);
        // The next press operates again.
        point(&mut f, at);
        for pressed in [true, false] {
            let events = vec![button(at, egui::PointerButton::Primary, pressed)];
            frame_events(&mut f.app, &f.ctx, events);
        }
        assert!(!covered || f.app.tabs[0].dimension.is_some());
    }
    // A tool and the context menu.
    for secondary in [false, true] {
        let mut f = fix();
        if !secondary {
            f.app.ribbon.start_command("Line");
        }
        f.wait();
        warning(&mut f, vec![]);
        point(&mut f, at);
        assert!(f.app.ribbon.warning.is_some());
        let kind = if secondary {
            egui::PointerButton::Secondary
        } else {
            egui::PointerButton::Primary
        };
        for pressed in [true, false] {
            frame_events(&mut f.app, &f.ctx, vec![button(at, kind, pressed)]);
        }
        f.frame();
        assert!(f.app.ribbon.warning.is_none());
        assert!(!egui::Popup::is_any_open(&f.ctx));
        if !secondary {
            assert!(!f.app.draw_tool.as_mut().unwrap().end_series());
        }
    }
}

#[test]
fn navigation_clears_the_glow() {
    for mode in 0..3 {
        let (mut f, _) = axis();
        both_ways(&mut f);
        let t = &mut f.app.tabs[0];
        match mode {
            0 => {
                t.restore(t.project.clone(), t.shown_now());
            }
            1 => t.show_page(0),
            _ => {
                f.app.tabs.push(Tab::new(Project::new("Other")));
                f.app.activate_project(1);
            }
        }
        let t = &f.app.tabs[0];
        assert!(t.constraint_glow.is_none() && t.constraint_hover.is_empty());
    }
}

#[test]
fn dimension_wins_at_a_shared_position() {
    let mut f = fix();
    let c = f.add_length();
    let p = &mut f.app.tabs[0].project;
    p.pages[0]
        .sketch_mut(f.sketch)
        .unwrap()
        .geometry
        .add_constraint(&mut p.ids, K::Horizontal, vec![Ref::Element(f.e[0])])
        .unwrap();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    let at = symbol(&f.frame()).center();
    place_text(&mut f, at);
    point(&mut f, at);
    assert_eq!(f.app.tabs[0].constraint_glow, Some((c.id, Place::Canvas)));
}

#[test]
fn pointer_exit_and_search_clear_the_first_picture() {
    for search in [true, false] {
        let (mut f, _) = axis();
        let at = symbol(&f.frame()).center();
        both_ways(&mut f);
        if search {
            f.app.ribbon.focus_search = true;
            f.frame();
        }
        let out = frame_events(
            &mut f.app,
            &f.ctx,
            vec![if search {
                egui::Event::Text("l".into())
            } else {
                egui::Event::PointerGone
            }],
        );
        assert_eq!(f.app.ribbon.search_open(), search);
        assert!(f.app.tabs[0].constraint_glow.is_none() && row(&out).is_none());
        assert!(!out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.rect.center()==at && r.stroke.color==T.selection_edge)));
    }
}

#[test]
fn locked_controls_explain_the_lock() {
    let mut f = fix();
    f.add_length();
    point(&mut f, Pos2::ZERO);
    let line = f.e[0];
    f.g_mut().element_mut(line).unwrap().locked = true;
    f.app.tabs[0].selection = vec![f.element(line)];
    f.wait();
    let at = f.screen(40., 18.);
    point(&mut f, at);
    f.wait();
    let out = f.frame();
    let rect = row(&out).unwrap();
    let value = rect.left_center() + vec2(60., 0.);
    for at in [value, rect.right_center() - vec2(16., 0.)] {
        point(&mut f, at);
        for _ in 0..70 {
            f.frame();
        }
        assert!(f.sees("A locked element uses this constraint."), "{at:?}");
        click_at(&mut f.app, &f.ctx, at);
        assert!(f.app.modal.is_none() && !f.ctx.text_edit_focused());
    }
}

fn long_list() -> (Fix, Id) {
    let (mut f, id) = axis();
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(f.sketch).unwrap().geometry;
    for _ in 1..100 {
        let mut copy = g.constraints[0].clone();
        copy.id = project.ids.fresh();
        g.constraints.push(copy);
    }
    f.wait();
    (f, id)
}

#[test]
#[ignore = "Run the frame time test in release mode"]
fn sc004_frame_times() {
    let (mut f, _) = long_list();
    let out = f.frame();
    let symbols: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Rect(r)
                if r.rect.size() == vec2(20., 20.)
                    && r.fill == T.panel
                    && r.rect.top() > 260.
                    && r.rect.bottom() < 720.
                    && r.rect.left() > 300.
                    && r.rect.right() < 950. =>
            {
                Some(r.rect.center())
            }
            _ => None,
        })
        .collect();
    assert!(symbols.len() > 10);
    point(&mut f, *symbols.last().unwrap());
    f.wait();
    let list = row(&f.frame()).unwrap();
    for canvas in [false, true] {
        let mut times = Vec::new();
        for n in 0..200 {
            let at = if canvas {
                symbols[n % symbols.len()]
            } else {
                list.center() - vec2(0., (n % 8) as f32 * 36.)
            };
            let start = std::time::Instant::now();
            let out = point(&mut f, at);
            let _ = f.ctx.tessellate(out.shapes, out.pixels_per_point);
            times.push(start.elapsed().as_secs_f64() * 1000.);
        }
        times.sort_by(f64::total_cmp);
        eprintln!(
            "SC-004 canvas={canvas} median {:.3} ms, p95 {:.3} ms, max {:.3} ms",
            times[100], times[189], times[199]
        );
        assert!(times[189] < 16.67);
    }
}

#[test]
fn the_list_keeps_the_glow_with_an_active_tool_or_an_offscreen_symbol() {
    let (mut f, id) = axis();
    both_ways(&mut f);
    f.start("Perpendicular");
    f.wait();
    assert_eq!(f.app.tabs[0].constraint_glow, Some((id, Place::List)));
    let out = f.frame();
    let at = symbol(&out).center();
    assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Rect(r) if r.rect.center()==at && r.stroke.color==T.selection_edge)));
    f.app.tabs[0].view.center.x += 500.;
    let center = f.app.tabs[0].view.center;
    f.wait();
    assert!(row(&f.frame()).is_some());
    assert_eq!(f.app.tabs[0].view.center, center);
}

#[test]
fn only_one_symbol_glows_and_keeps_its_warning_colour() {
    let (mut f, id) = axis();
    let project = &mut f.app.tabs[0].project;
    let g = &mut project.pages[0].sketch_mut(f.sketch).unwrap().geometry;
    let bad = g
        .add_constraint(&mut project.ids, K::Vertical, vec![Ref::Element(f.e[0])])
        .unwrap();
    let boxes: Vec<_> = f
        .frame()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Rect(r) if r.rect.size() == vec2(20., 20.) && r.fill == T.panel => {
                Some(r.rect.center())
            }
            _ => None,
        })
        .collect();
    assert_eq!(boxes.len(), 2);
    for (at, want) in boxes.iter().zip([id, bad]) {
        let out = point(&mut f, *at);
        assert_eq!(f.app.tabs[0].constraint_glow, Some((want, Place::Canvas)));
        assert_eq!(out.shapes.iter().filter(|s|matches!(&s.shape,Shape::Rect(r) if boxes.contains(&r.rect.center()) && r.stroke.color==T.selection_edge)).count(),1);
    }
    f.wait();
    let out = f.frame();
    assert!(out.shapes.iter().any(
        |s| matches!(&s.shape,Shape::Rect(r) if r.stroke.color==T.danger && r.rect.left()>950.)
    ));
    assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Mesh(m) if m.calc_bounds().center()==boxes[1] && m.vertices[0].color==T.danger)));
    warning(&mut f, vec![bad]);
    f.frame();
    assert_eq!(f.app.tabs[0].constraint_glow, None);
}

#[test]
fn a_modal_popup_or_drag_blocks_the_list() {
    for mode in 0..3 {
        let (mut f, _) = axis();
        both_ways(&mut f);
        let at = row(&f.frame()).unwrap().center();
        match mode {
            0 => f.app.modal = Some(Modal::ConfirmClose { tab: 0 }),
            1 => egui::Popup::open_id(&f.ctx, egui::Id::unique("popup")),
            _ => {
                frame_events(&mut f.app, &f.ctx, click_events(at, true));
            }
        }
        let out = point(&mut f, at);
        assert!(row(&out).is_none() && f.app.tabs[0].constraint_glow.is_none());
    }
}

#[test]
fn the_dimension_field_blocks_the_list() {
    let mut f = fix();
    f.add_length();
    f.app.tabs[0].selection = vec![f.element(f.e[0])];
    f.wait();
    let at = f.screen(40., 18.);
    click_at(&mut f.app, &f.ctx, at);
    let list = row(&point(&mut f, at)).unwrap();
    click_at(&mut f.app, &f.ctx, at);
    assert!(f.field().is_some());
    let out = point(&mut f, list.center());
    assert!(row(&out).is_none() && f.app.tabs[0].constraint_glow.is_none());
}
