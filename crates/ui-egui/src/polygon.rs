//! The properties of a polygon constraint and its parts.
use crate::{Tab, controls::edit_number, heading, properties::length_input};
use sketchanova_doc::ElementRef;
use sketchanova_sketch::{Constraint, ConstraintKind, Geometry, Id, PolygonCircle, Ref, Shape};

pub fn profile(g: &Geometry, c: &Constraint) -> Option<Id> {
    g.polygon_profile(c)
}

pub fn of(g: &Geometry, id: Id) -> Option<&Constraint> {
    g.constraints.iter().find(|c| {
        matches!(c.kind, ConstraintKind::Polygon { .. })
            && (c.id == id || c.refs.contains(&Ref::Element(id)) || profile(g, c) == Some(id))
    })
}

pub fn show(ui: &mut egui::Ui, tab: &mut Tab) -> Option<crate::properties::Ask> {
    use crate::properties::Ask;
    let (sketch, id) = if let Some(d) = &tab.dimension {
        (d.sketch, d.id)
    } else if let [r] = tab.selection[..] {
        (r.sketch, r.element)
    } else {
        return None;
    };
    let page = tab.project.pages.get_mut(tab.page)?;
    let view = page
        .sketches()
        .into_iter()
        .find(|v| v.sketch.id == sketch)?;
    let g = &view.sketch.geometry;
    let c = of(g, id)?;
    let ConstraintKind::Polygon { circle, locked } = c.kind else {
        return None;
    };
    let Ref::Element(round) = *c.refs.first()? else {
        return None;
    };
    let Shape::Circle { radius, .. } = g.element(round)?.shape else {
        return None;
    };
    let (cid, row) = (c.id, profile(g, c).unwrap_or(round));
    let mut sides = c.refs.len() - 1;
    let mut mode = circle;
    let mut diameter = 2. * radius;
    let mut new_lock = locked;
    let (flash, reveal) =
        tab.value_flash
            .as_mut()
            .map_or((false, false), |(_, _, start, reveal)| {
                (
                    crate::layers::flash(ui.ctx(), *start) == Some(true),
                    std::mem::take(reveal),
                )
            });
    heading(ui, "Polygon");
    ui.add_enabled_ui(
        view.visible && !view.locked && !g.constraint_locked(c),
        |ui| {
            egui::Grid::new(("polygon", cid))
                .spacing([12., 8.])
                .show(ui, |ui| {
                    ui.label("Sides");
                    let saved = sides;
                    let key = ui.scope_id().with("side drag");
                    let mut cancelled = ui.input(|i| i.key_down(egui::Key::Escape));
                    if let Some((number, stop)) =
                        ui.data_mut(|d| d.remove_temp::<(usize, bool)>(key))
                    {
                        sides = number;
                        cancelled |= stop;
                    }
                    let (field, escape) =
                        edit_number(ui, egui::DragValue::new(&mut sides).range(3..=64));
                    cancelled |= escape;
                    if field.dragged() {
                        cancelled |= ui.input(|i| i.key_pressed(egui::Key::Escape));
                        if let Some(delta) = ui.input(|i| {
                            i.pointer
                                .interact_pos()
                                .zip(i.pointer.press_origin())
                                .map(|(at, start)| at - start)
                        }) {
                            sides =
                                (saved as f32 + delta.x - delta.y).round().clamp(3., 64.) as usize;
                        }
                        if cancelled {
                            sides = saved;
                        }
                        ui.data_mut(|d| d.insert_temp(key, (sides, cancelled)));
                        sides = saved;
                    } else if cancelled {
                        sides = saved;
                    }
                    ui.end_row();
                    ui.label("Circle");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut mode, PolygonCircle::Outer, "Outer");
                        ui.selectable_value(&mut mode, PolygonCircle::Inner, "Inner");
                    });
                    ui.end_row();
                    ui.label("Diameter");
                    crate::controls::value_row(
                        ui,
                        Some(crate::controls::ValueLock {
                            locked: &mut new_lock,
                            flash,
                            reveal,
                            name: "diameter",
                        }),
                        |ui| length_input(ui, &mut diameter, tab.project.unit, false),
                    );
                    ui.end_row();
                });
        },
    );
    let result = if new_lock != locked {
        page.set_polygon_lock(sketch, cid, new_lock).map(|_| 0)
    } else if sides != c.refs.len() - 1 {
        page.set_polygon_sides(&mut tab.project.ids, sketch, cid, sides)
    } else if mode != circle {
        page.set_polygon_circle(sketch, cid, mode).map(|_| 0)
    } else if diameter != 2. * radius {
        page.set_polygon_diameter(sketch, cid, diameter).map(|_| 0)
    } else {
        return tab.dimension.as_ref().map(|_| Ask::Nothing);
    };
    ui.ctx().request_repaint();
    Some(match result {
        Err(e) => Ask::Refused(e.to_string()),
        Ok(count) => {
            tab.step_name = Some("Polygon");
            if tab.dimension.is_none()
                && page
                    .element(ElementRef {
                        sketch,
                        element: id,
                    })
                    .is_none()
            {
                tab.selection = vec![ElementRef {
                    sketch,
                    element: row,
                }];
            }
            if count > 0 {
                Ask::Notice(format!("Number of constraints removed: {count}."))
            } else {
                Ask::Nothing
            }
        }
    })
}

/// The lock applies to a corner even when a different element owns the point.
pub fn drag_circle(
    g: &Geometry,
    element: Id,
    key: sketchanova_sketch::ControlKey,
    blocked: impl Fn(sketchanova_geom::Point, f64) -> bool,
) -> Option<f64> {
    use sketchanova_sketch::ControlKey;
    let mut connected = std::collections::BTreeSet::new();
    if let ControlKey::Point(q) = key {
        connected.insert(q);
        let active = g.active_constraints();
        let mut edges = std::collections::BTreeMap::<Id, Vec<Id>>::new();
        for c in &g.constraints {
            if c.kind == ConstraintKind::Coincident
                && active.contains(&c.id)
                && let [Ref::Point(a), Ref::Point(b)] = c.refs[..]
            {
                edges.entry(a).or_default().push(b);
                edges.entry(b).or_default().push(a);
            }
        }
        let mut stack = vec![q];
        while let Some(id) = stack.pop() {
            for &other in edges.get(&id).into_iter().flatten() {
                if connected.insert(other) {
                    stack.push(other);
                }
            }
        }
    }

    for c in g
        .constraints
        .iter()
        .filter(|c| crate::dimension_marks::locked(c))
    {
        let (circle, sides) = c.refs.split_first()?;
        let applies = match key {
            ControlKey::Point(_) => sides.iter().any(|r| {
                let Ref::Element(side) = r else { return false };
                g.element(*side)
                    .is_some_and(|e| e.shape.points().iter().any(|q| connected.contains(q)))
            }),
            ControlKey::Circumference => *circle == Ref::Element(element),
            _ => false,
        };
        if applies && !g.constraint_locked(c) {
            let Ref::Element(id) = *circle else {
                return None;
            };
            let Shape::Circle { center, radius } = g.element(id)?.shape else {
                return None;
            };
            let at = g.point(center)?.pos;
            let distance = if key == ControlKey::Circumference {
                radius
            } else {
                let Ref::Element(side) = *sides.first()? else {
                    return None;
                };
                let Shape::Line { a, .. } = g.element(side)?.shape else {
                    return None;
                };
                at.distance(g.point(a)?.pos)
            };
            if blocked(at, distance) {
                return Some(radius * 2.);
            }
        }
    }
    None
}

/// Check the completed step. This includes a change that removes only one side.
pub fn replaced(before: &sketchanova_doc::Project, after: &sketchanova_doc::Project) -> bool {
    before.pages.iter().any(|page| {
        page.sketches().iter().any(|v| {
            v.sketch.geometry.constraints.iter().any(|c| {
                matches!(c.kind, ConstraintKind::Polygon { .. })
                    && after
                        .pages
                        .iter()
                        .find(|p| p.id == page.id)
                        .and_then(|p| p.sketch(v.sketch.id))
                        .is_some_and(|s| {
                            let g = &s.geometry;
                            g.constraint(c.id).is_none()
                                && c.refs.iter().any(
                                    |r| matches!(r,Ref::Element(id) if g.element(*id).is_some()),
                                )
                        })
            })
        })
    })
}
