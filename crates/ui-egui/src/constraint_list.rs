//! The constraints of one element or of the members of a composed profile.
use crate::{
    constraint_marks as marks,
    controls::number,
    dimension_tool::{field_number, field_value, stored_number},
    properties::Ask,
    scene_tree_icons as icons,
    theme::{self, DARK as T},
};
use egui::{RichText, Ui, vec2};
use sketchanova_doc::ElementRef;
use sketchanova_geom::Unit;
use sketchanova_sketch::{
    Constraint, ConstraintKind as K, ConstraintState, Element, Geometry, Id, Ref,
};

fn items<'a>(g: &'a Geometry, e: &Element) -> Vec<&'a Constraint> {
    if !e.is_composed() {
        return g.constraints_of(e.id);
    }
    if g.constraints.is_empty() {
        return Vec::new();
    }
    let members: std::collections::BTreeSet<_> = e.members().iter().copied().collect();
    let points: std::collections::BTreeSet<_> = g
        .elements
        .iter()
        .filter(|m| members.contains(&m.id))
        .flat_map(|m| m.shape.points())
        .collect();
    g.constraints
        .iter()
        .filter(|c| {
            c.refs.iter().any(|r| match r {
                Ref::Element(id) => members.contains(id),
                Ref::Point(id) => points.contains(id),
            })
        })
        .collect()
}

#[derive(Default)]
pub(super) struct Hover {
    pub blocked: bool,
    pub reveal: bool,
    pub glow: Option<(Id, crate::Place)>,
    pub related: Vec<ElementRef>,
}

pub(super) fn show(
    ui: &mut Ui,
    g: &Geometry,
    r: ElementRef,
    e: &Element,
    sketch_locked: bool,
    hover: &mut Hover,
    unit: Unit,
) -> Ask {
    crate::heading(ui, "Constraints");
    let mut ask = Ask::Nothing;
    let constraints = items(g, e);
    if constraints.is_empty() {
        ui.label(RichText::new("None").color(T.text_dim));
    }
    for c in constraints {
        let request = Row {
            g,
            sketch: r.sketch,
            sketch_locked,
            unit,
        }
        .show(ui, c, Some(e.id), hover);
        if request != Ask::Nothing {
            ask = request;
        }
    }
    ask
}

/// The same controls serve the list and the selected dimension.
pub(super) struct Row<'a> {
    pub g: &'a Geometry,
    pub sketch: Id,
    pub sketch_locked: bool,
    pub unit: Unit,
}

impl Row<'_> {
    pub(super) fn show(
        self,
        ui: &mut Ui,
        c: &Constraint,
        omit: Option<Id>,
        hover: &mut Hover,
    ) -> Ask {
        let Self {
            g,
            sketch,
            sketch_locked,
            unit,
        } = self;
        let mut ask = Ask::Nothing;
        let related = g.elements_of_constraint(c);
        let polygon = matches!(c.kind, K::Polygon { .. });
        let buttons = if polygon && let Some(row) = crate::polygon::profile(g, c) {
            c.refs
                .first()
                .and_then(|r| match r {
                    Ref::Element(id) => g.element(*id),
                    _ => None,
                })
                .into_iter()
                .chain(g.element(row))
                .collect::<Vec<_>>()
        } else {
            related
                .iter()
                .copied()
                .filter(|e| polygon || Some(e.id) != omit)
                .collect()
        };
        let state = g.constraint_state(c);
        let mut pointed = None;
        // Keep the state glow and the controls above the blue bands.
        let background = ui.painter().add(egui::Shape::Noop);
        let why = if sketch_locked {
            "The sketch is locked."
        } else {
            "A locked element uses this constraint."
        };
        let row = ui.horizontal_top(|ui| {
            ui.spacing_mut().interact_size.y = icons::TARGET;
            let (rect, response) =
                ui.allocate_exact_size(egui::Vec2::splat(icons::TARGET), egui::Sense::hover());
            let (colour, glow) = match state {
                ConstraintState::Satisfied => (T.constraint_icon, Some(T.candidate)),
                ConstraintState::NotSatisfied => (T.constraint_icon, Some(T.danger)),
                ConstraintState::NoEffect => (T.text_dim, None),
            };
            marks::symbol(ui.painter(), rect, &c.kind, 20., colour);
            if let Some(colour) = glow {
                ui.painter().extend(theme::state_glow(rect, colour));
            }
            response.on_hover_text(marks::tooltip(g, c, state, unit));
            let width =
                (ui.available_width() - icons::TARGET - ui.spacing().item_spacing.x).max(1.);
            ui.allocate_ui_with_layout(
                vec2(width, icons::TARGET),
                egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true),
                |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().button_padding = theme::TEXT_SPACE;
                    let free = !sketch_locked && !g.constraint_locked(c);
                    match value_field(ui, g, c, unit, (!free).then_some(why)) {
                        Some(Ok(stored)) => ask = Ask::SetDimension(sketch, c.id, stored),
                        Some(Err(why)) => ask = Ask::Refused(why.to_owned()),
                        None => {}
                    }
                    for other in buttons {
                        let name = g.ref_name(Ref::Element(other.id));
                        let button = ui
                            .add(egui::Button::new(RichText::new(&name).small()).truncate())
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(&name);
                        theme::decorate(ui, &button, false);
                        if button.hovered() && !polygon {
                            pointed = Some(other.id);
                        }
                        if button.clicked() {
                            ask = Ask::Select(ElementRef {
                                sketch,
                                element: other.id,
                            });
                        }
                    }
                },
            );
            let button = ui
                .add_enabled_ui(!sketch_locked && !g.constraint_locked(c), |ui| {
                    icons::icon_button(ui, icons::Role::Close, T.text_dim, "Delete constraint")
                })
                .inner
                .on_hover_text("Delete constraint")
                .on_disabled_hover_text(why);
            if button.clicked() {
                ask = Ask::DeleteConstraint(
                    sketch,
                    c.id,
                    button
                        .interact_pointer_pos()
                        .unwrap_or(button.rect.center()),
                );
            }
        });
        let rect = row.response.rect;
        if !hover.blocked && hover.glow.is_none() && ui.rect_contains_pointer(rect) {
            hover.glow = Some((c.id, crate::Place::List));
            if let Some(id) = pointed {
                hover.related.push(ElementRef {
                    sketch,
                    element: id,
                });
            } else {
                hover.related.extend(related.iter().map(|e| ElementRef {
                    sketch,
                    element: e.id,
                }));
            }
        }
        if hover.glow.is_some_and(|(id, _)| id == c.id) {
            if hover.reveal && !ui.clip_rect().contains_rect(rect.expand(2.)) {
                ui.scroll_to_rect(rect.expand(2.), None);
            }
            ui.painter().set(
                background,
                egui::Shape::Vec(theme::glow(rect.expand(2.), false)),
            );
        }
        ask
    }
}

/// The value of a dimension (specification 039, FR-019). The result is a new stored value, or
/// the reason why the typed text is not a value.
fn value_field(
    ui: &mut Ui,
    g: &Geometry,
    c: &Constraint,
    unit: Unit,
    locked: Option<&str>,
) -> Option<Result<f64, &'static str>> {
    if !c.kind.is_dimension() {
        return None;
    }
    if c.derived {
        use crate::dimension_marks::{DERIVED, sign, text};
        let mut value = g.shown_value(c)?;
        let label = text(sign(g, c), c, value, unit);
        let field = egui::DragValue::new(&mut value).custom_formatter(|_, _| label.clone());
        ui.add_enabled_ui(false, |ui| number(ui, field))
            .inner
            .on_disabled_hover_text(DERIVED);
        return None;
    }
    let angle = matches!(c.kind, K::Angle(_));
    let shown = field_number(g, c, unit)?;
    let format = |v: f64| egui::emath::format_with_decimals_in_range(v, 1..=3);
    // The typed text goes to the parser of the canvas field, and not to the number of egui.
    let typed = std::cell::RefCell::new(None);
    let mut value = shown;
    let field = egui::DragValue::new(&mut value)
        .custom_formatter(|v, _| format(v))
        .custom_parser(|text| {
            typed.replace(Some(text.to_owned()));
            None
        })
        .speed(if angle { 0.5 } else { 0.1 })
        .max_decimals(3)
        .prefix(crate::dimension_marks::sign(g, c))
        .suffix(if angle {
            "°".to_owned()
        } else {
            format!(" {}", unit.suffix())
        });
    let (response, cancelled) = ui
        .add_enabled_ui(locked.is_none(), |ui| {
            crate::controls::edit_number(ui, field)
        })
        .inner;
    if cancelled {
        return None;
    }
    if let Some(reason) = locked {
        response.on_disabled_hover_text(reason);
        return None;
    }
    if let Some(text) = typed.take() {
        return match field_value(g, c, &text, &format(shown), unit) {
            // Only Enter applies the same value again, if the dimension is not satisfied.
            Ok(v)
                if Some(v) == c.kind.value()
                    && (g.constraint_state(c) != ConstraintState::NotSatisfied
                        || !ui.input(|i| i.key_pressed(egui::Key::Enter))) =>
            {
                None
            }
            result => Some(result),
        };
    }
    // A drag or an arrow key. A field that ends without a new value keeps the exact value.
    if !response.changed() || format(value) == format(shown) {
        return None;
    }
    Some(stored_number(g, c, value, unit))
}

pub(super) fn warning(g: &Geometry, c: &Constraint, unit: Unit) -> String {
    if matches!(c.kind, sketchanova_sketch::ConstraintKind::Polygon { .. }) {
        return "Delete the polygon constraint? Normal constraints will replace it.".into();
    }
    let related = g.elements_of_constraint(c);
    let mut names = related
        .iter()
        .take(10)
        .map(|e| g.ref_name(Ref::Element(e.id)))
        .collect::<Vec<_>>()
        .join(", ");
    if related.len() > 10 {
        names.push_str(&format!(" and {} more", related.len() - 10));
    }
    let effect = if related.len() == 1 {
        "This element loses"
    } else {
        "These elements lose"
    };
    format!(
        "Delete {}? {effect} the constraint: {names}.",
        crate::dimension_marks::title(g, c, unit)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_geom::Point;
    use sketchanova_sketch::{Ids, LineEnd};

    #[test]
    fn the_complete_row_reacts_without_a_layout_change() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let circle = g.add_circle(&mut ids, Point::default(), 8.).unwrap();
        let other = g.add_circle(&mut ids, Point::default(), 8.).unwrap();
        g.add_constraint(&mut ids, K::Radius(8.), vec![Ref::Element(circle)])
            .unwrap();
        g.add_constraint(
            &mut ids,
            K::Equal,
            vec![Ref::Element(circle), Ref::Element(other)],
        )
        .unwrap();
        let ctx = egui::Context::default();
        theme::apply(&ctx, &T);
        for c in &g.constraints {
            for sketch_locked in [false, true] {
                let frame = |x| {
                    let mut hover = Hover::default();
                    let mut bounds = egui::Rect::NOTHING;
                    let mut out = ctx.run_ui(
                        egui::RawInput {
                            events: vec![egui::Event::PointerMoved(egui::pos2(x, 14.))],
                            ..Default::default()
                        },
                        |ui| {
                            ui.set_width(280.);
                            Row {
                                g: &g,
                                sketch: Id(99),
                                sketch_locked,
                                unit: Unit::Mm,
                            }
                            .show(ui, c, Some(circle), &mut hover);
                            bounds = ui.min_rect();
                        },
                    );
                    out.textures_delta.clear();
                    let state = out.shapes.iter().find_map(|s| match &s.shape {
                        egui::Shape::Rect(r) if r.stroke.color == T.candidate => Some(r.rect),
                        _ => None,
                    });
                    (hover.glow, bounds, state)
                };
                let (off, bounds, state) = frame(350.);
                assert_eq!(off, None);
                if matches!(c.kind, K::Radius(_)) {
                    assert!(state.is_some());
                }
                for x in (1..280).step_by(5) {
                    assert_eq!(
                        frame(x as f32),
                        (Some((c.id, crate::Place::List)), bounds, state)
                    );
                }
            }
        }
    }

    #[test]
    fn a_derived_field_shows_the_measured_diameter_without_an_edit() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let circle = g.add_circle(&mut ids, Point::default(), 8.).unwrap();
        g.add_constraint(&mut ids, K::Radius(8.), vec![Ref::Element(circle)])
            .unwrap();
        let id = g
            .add_dimension(&mut ids, K::Radius(8.), vec![Ref::Element(circle)], None)
            .unwrap();
        let c = g.constraint(id).unwrap();
        let ctx = egui::Context::default();
        theme::apply(&ctx, &T);
        let mut out = ctx.run_ui(Default::default(), |ui| {
            assert_eq!(value_field(ui, &g, c, Unit::Mm, None), None);
        });
        out.textures_delta.clear();
        assert!(
            out.shapes.iter().any(
                |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="(Ø 16.00 mm)")
            )
        );
        assert_eq!(
            marks::tooltip(&g, c, g.constraint_state(c), Unit::Mm),
            crate::dimension_marks::DERIVED
        );
    }

    #[test]
    fn the_glow_shows_the_state_and_all_single_rows_have_equal_height() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let a = g
            .add_line(&mut ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        let b = g
            .add_line(&mut ids, Point::default(), Point::new(0., 3.))
            .unwrap();
        for kind in [K::Horizontal, K::Vertical] {
            g.add_constraint(&mut ids, kind, vec![Ref::Element(a)])
                .unwrap();
        }
        g.add_constraint(&mut ids, K::Equal, vec![Ref::Element(a), Ref::Element(b)])
            .unwrap();
        g.add_constraint(
            &mut ids,
            K::Parallel,
            vec![Ref::Element(a), Ref::Element(b)],
        )
        .unwrap();
        let ctx = egui::Context::default();
        theme::apply(&ctx, &T);
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.set_width(260.);
            let r = ElementRef {
                sketch: ids.fresh(),
                element: a,
            };
            show(
                ui,
                &g,
                r,
                g.element(a).unwrap(),
                false,
                &mut Hover::default(),
                Unit::Mm,
            );
        });
        out.textures_delta.clear();
        let mut edges = Vec::new();
        let mut icons = Vec::new();
        for entry in &out.shapes {
            match &entry.shape {
                egui::Shape::Rect(rect)
                    if rect.stroke.color == T.candidate || rect.stroke.color == T.danger =>
                {
                    assert!(entry.clip_rect.contains_rect(rect.rect));
                    edges.push((rect.rect, rect.stroke.color));
                }
                egui::Shape::Mesh(mesh)
                    if mesh.calc_bounds().width() <= 20.
                        && mesh.vertices.first().is_some_and(|v| {
                            v.color == T.constraint_icon || v.color == T.text_dim
                        }) =>
                {
                    icons.push((mesh.calc_bounds(), mesh.vertices[0].color));
                }
                egui::Shape::Text(t) => assert!(!matches!(
                    t.galley.text(),
                    "Satisfied" | "Not satisfied" | "No effect yet"
                )),
                _ => {}
            }
        }
        assert_eq!(edges.len(), 3);
        assert_eq!(
            [edges[0].1, edges[1].1, edges[2].1],
            [T.candidate, T.danger, T.danger]
        );
        for (rect, _) in &edges {
            assert_eq!(rect.size(), vec2(28., 28.));
        }
        let symbols: Vec<_> = icons
            .iter()
            .filter(|(rect, _)| rect.center().x == edges[0].0.center().x)
            .collect();
        assert_eq!(symbols.len(), 4);
        for (i, (size, colour)) in [
            (vec2(20., 10.), T.constraint_icon),
            (vec2(10., 20.), T.constraint_icon),
            (vec2(20., 20.), T.constraint_icon),
            (vec2(20., 20.), T.text_dim),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(symbols[i].0.size(), size);
            assert_eq!(symbols[i].1, colour);
            let center = symbols[i].0.center();
            assert_eq!(center.y, edges[0].0.center().y + 34. * i as f32);
            assert!(
                icons
                    .iter()
                    .any(|(rect, _)| rect.center().x > 200. && rect.center().y == center.y)
            );
        }
    }

    #[test]
    fn a_profile_lists_each_rule_once_in_sketch_order() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let profile = g
            .add_rectangle(&mut ids, Point::default(), Point::new(8., 6.))
            .unwrap();
        let members = g.element(profile).unwrap().members().to_vec();
        g.add_constraint(
            &mut ids,
            K::Perpendicular,
            vec![Ref::Element(members[0]), Ref::Element(members[1])],
        )
        .unwrap();
        let list = items(&g, g.element(profile).unwrap());
        assert_eq!(list.len(), 5);
        assert!(list.iter().copied().eq(&g.constraints));
        assert_eq!(
            warning(&g, list[0], Unit::Mm),
            "Delete Horizontal? This element loses the constraint: Line 1."
        );
        assert_eq!(
            items(&g, g.element(members[0]).unwrap()),
            [list[0], list[4]]
        );
        let state = g.constraint_state(list[0]);
        assert!(marks::tooltip(&g, list[0], state, Unit::Mm).ends_with("Satisfied"));
    }

    #[test]
    fn a_circle_shows_the_value_and_the_state() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let circle = g.add_circle(&mut ids, Point::default(), 3.).unwrap();
        g.add_constraint(&mut ids, K::Radius(3.), vec![Ref::Element(circle)])
            .unwrap();
        let c = items(&g, g.element(circle).unwrap())[0];
        let tip = marks::tooltip(&g, c, g.constraint_state(c), Unit::Mm);
        assert!(tip.contains("Diameter Ø 6.00 mm") && tip.contains("Satisfied"));
        assert_eq!(
            warning(&g, c, Unit::Mm),
            "Delete Diameter Ø 6.00 mm? This element loses the constraint: Circle 1."
        );
    }

    #[test]
    fn a_long_name_and_ten_buttons_leave_space_for_delete() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let line = g
            .add_line(&mut ids, Point::default(), Point::new(5., 1.))
            .unwrap();
        let [a, b] = g.element(line).unwrap().shape.ends().unwrap();
        for i in 1..=10 {
            g.add_line(&mut ids, LineEnd::Shared(a), Point::new(0., f64::from(i)))
                .unwrap();
        }
        g.elements[1].name = "Long name ".repeat(20);
        let c = Constraint {
            derived: false,
            id: ids.fresh(),
            kind: K::Coincident,
            refs: vec![Ref::Point(a), Ref::Point(b)],
            place: None,
        };
        assert!(warning(&g, &c, Unit::Mm).ends_with("and 1 more."));
        let state = g.constraint_state(&c);
        assert!(marks::tooltip(&g, &c, state, Unit::Mm).contains("Not satisfied"));
        g.constraints.push(c);
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.set_width(260.);
            let left = ui.next_widget_position().x;
            let r = ElementRef {
                sketch: ids.fresh(),
                element: line,
            };
            show(
                ui,
                &g,
                r,
                g.element(line).unwrap(),
                false,
                &mut Hover::default(),
                Unit::Mm,
            );
            assert!(ui.min_rect().right() <= left + 261.);
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Line 11"))
        );
    }
}
