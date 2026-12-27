//! The view bar at the bottom: zoom, grid and snap settings, cursor position (spec 025).
use crate::scene_tree_icons::{Role, icon_button};
use crate::{Tab, theme::DARK as T};
use egui::{DragValue, RichText};
use sketchanova_geom::{Point, Unit};

/// Screen points per millimetre at 100 % (CSS reference: 96 points per inch). True 1:1 needs the
/// monitor's physical DPI; shortcut: nominal 96 dpi, upgrade when print/real-size view is specced.
const POINTS_PER_MM_100: f32 = 96.0 / 25.4;
const GRID_STEPS_MM: [f32; 7] = [0.5, 1.0, 2.0, 2.5, 5.0, 10.0, 25.0];

pub fn show(ui: &mut egui::Ui, tab: &mut Tab) {
    let unit = tab.project.unit;
    ui.horizontal_centered(|ui| {
        // The row height is known before the first small label.
        ui.set_min_height(ui.spacing().interact_size.y);
        let view = &mut tab.view;
        let zoom_out = icon_button(ui, Role::Remove, T.text, "Zoom out").on_hover_text("Zoom out");
        if zoom_out.clicked() {
            view.zoom /= 1.25;
        }
        let mut percent = view.zoom / POINTS_PER_MM_100 * 100.0;
        let field = DragValue::new(&mut percent)
            .range(2.0..=10000.0)
            .speed(1.0)
            .max_decimals(0)
            .suffix(" %");
        let before = view.zoom;
        let zoom = crate::controls::number(ui, field);
        if zoom.changed() {
            view.zoom = percent / 100.0 * POINTS_PER_MM_100;
        }
        // The zoom has no step for Undo, so Esc needs the value from before the edit.
        if zoom.gained_focus() || zoom.drag_started() {
            ui.data_mut(|d| d.insert_temp(zoom.id, before));
        } else if (zoom.lost_focus() || zoom.dragged() || zoom.drag_stopped())
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
            && let Some(old) = ui.data(|d| d.get_temp::<f32>(zoom.id))
        {
            view.zoom = old;
        }
        let zoom_in = icon_button(ui, Role::Add, T.text, "Zoom in").on_hover_text("Zoom in");
        if zoom_in.clicked() {
            view.zoom *= 1.25;
        }
        let fit = icon_button(ui, Role::Fit, T.text, "Fit page").on_hover_text("Fit page");
        if fit.clicked() {
            view.fit_pending = true;
        }
        let reset = ui.button("100 %");
        crate::theme::decorate(ui, &reset, false);
        if reset.clicked() {
            view.zoom = POINTS_PER_MM_100;
        }
        ui.separator();

        toggle(ui, &mut view.show_grid, Role::Grid, "Grid");
        let step_combo = egui::ComboBox::from_id_salt("grid_step")
            .width(80.0)
            .selected_text(format!(
                "{} {}",
                unit.from_mm(f64::from(view.grid_mm)),
                unit.suffix()
            ))
            .show_ui(ui, |ui| {
                crate::theme::menu_space(ui);
                for step in GRID_STEPS_MM {
                    let response = ui.selectable_value(
                        &mut view.grid_mm,
                        step,
                        format!("{} {}", unit.from_mm(f64::from(step)), unit.suffix()),
                    );
                    crate::theme::decorate(
                        ui,
                        &response,
                        (view.grid_mm - step).abs() < f32::EPSILON,
                    );
                }
            });
        crate::theme::decorate(ui, &step_combo.response, false);
        toggle(ui, &mut view.snap_grid, Role::SnapGrid, "Snap grid");
        toggle(ui, &mut view.snap_points, Role::SnapPoints, "Snap points")
            .on_hover_text("Placeholder: snapping to geometry");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let text = coordinates(view.cursor_mm, unit);
            ui.label(RichText::new(text).color(T.text_dim));
        });
    });
}

/// A setting that is on or off. It shows only an icon, and `label` is its tooltip (FR-011).
fn toggle(ui: &mut egui::Ui, on: &mut bool, role: Role, label: &str) -> egui::Response {
    let icon = role.atom(ui, None);
    let response = ui.toggle_value(on, icon).on_hover_text(label);
    let info = egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), *on, label);
    response.widget_info(|| info.clone());
    crate::theme::decorate(ui, &response, *on);
    response
}

fn coordinates(position: Option<Point>, unit: Unit) -> String {
    position.map_or_else(
        || "X –   Y –".to_owned(),
        |c| {
            format!(
                "X {:.2}   Y {:.2} {}",
                unit.from_mm(c.x),
                unit.from_mm(c.y),
                unit.suffix()
            )
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_units_use_two_decimals_and_keep_the_model_point() {
        let position = Point::new(-25.4125, 50.8125);
        assert_eq!(
            coordinates(Some(position), Unit::Mm),
            "X -25.41   Y 50.81 mm"
        );
        assert_eq!(coordinates(Some(position), Unit::In), "X -1.00   Y 2.00 in");
        assert_eq!(position, Point::new(-25.4125, 50.8125));
    }

    #[test]
    fn toggles_glow_independently_and_coordinates_stay_tabular() {
        for density in [1.0, 2.0] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::theme::fonts(&[]));
            crate::theme::apply(&ctx, &T);
            let mut tab = Tab::new(sketchanova_doc::Project::showcase("View"));
            let mut frame = |on: bool, at: f64| {
                tab.view.snap_grid = on;
                tab.view.cursor_mm = Some(Point::new(at, at));
                let mut input = egui::RawInput::default();
                let root = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
                root.native_pixels_per_point = Some(density);
                let mut out = ctx.run_ui(input, |ui| show(ui, &mut tab));
                out.textures_delta.clear();
                let edges = out.shapes.iter().filter(
                    |s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == T.selection_edge),
                );
                let texts = out.shapes.iter().filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(&t.galley),
                    _ => None,
                });
                assert!(
                    ["Grid", "Snap grid", "Snap points"]
                        .iter()
                        .all(|l| texts.clone().all(|g| g.text() != *l)),
                    "only icons"
                );
                let position = texts.clone().find(|g| g.text().starts_with("X ")).unwrap();
                assert_eq!(
                    position.job.sections[0].format.font_id.family,
                    egui::FontFamily::Proportional
                );
                (edges.count(), position.size().x)
            };
            // Grid, Snap grid and Snap points.
            let (all, width) = frame(true, 111.0);
            assert_eq!(all, 3);
            assert_eq!(frame(false, 888.0), (2, width));
        }
    }
}
