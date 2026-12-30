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
    assert_eq!(f.app.tabs[0].constraint_hover, [Ref::Element(f.e[0])]);
    let list = row(&out).unwrap();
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
        assert!(row(&out).is_some());
        f.g_mut().constraints[0].place = Some([-20., 0.]);
        let control = f.screen(20., 10.);
        point(&mut f, control);
        assert_eq!(f.app.tabs[0].constraint_glow, None);
    }
}
