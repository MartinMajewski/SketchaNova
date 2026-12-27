//! Bottom strip: pages, zoom, grid and snap settings, cursor position.
use crate::scene_tree_icons::{Role, icon_button};
use crate::{Guarded, Tab, ToolKind, delete_page_lock, lock_reason, theme::DARK as T};
use egui::{DragValue, RichText};
use sketchanova_doc::Id;
use sketchanova_geom::{Point, Unit};

/// Screen points per millimetre at 100 % (CSS reference: 96 points per inch). True 1:1 needs the
/// monitor's physical DPI; shortcut: nominal 96 dpi, upgrade when print/real-size view is specced.
const POINTS_PER_MM_100: f32 = 96.0 / 25.4;
const GRID_STEPS_MM: [f32; 7] = [0.5, 1.0, 2.0, 2.5, 5.0, 10.0, 25.0];

/// The widths from the last frame, to share the row in the next one.
#[derive(Clone, Copy, Default)]
struct Widths {
    /// There is no space for the labels of the settings: only their icons show.
    compact: bool,
    /// The controls to the right of the pages, as they are now and with their labels.
    controls: f32,
    full: f32,
    /// The last active page, to scroll to a different one.
    page: Option<Id>,
}

/// If the row is too short, the labels of the settings go away first (as spec 017, FR-011). Then
/// the pages scroll. The coordinates always keep their space.
/// `tool` is the active tree tool: it disables page changes (FR-070). The result is the index
/// of a page that the user wants to delete (Delete This Page, FR-038).
pub fn show(ui: &mut egui::Ui, tab: &mut Tab, tool: Option<ToolKind>) -> Option<usize> {
    let unit = tab.project.unit;
    let mut delete = None;
    let delete_lock = delete_page_lock(tab.project.pages.len(), tool);
    ui.horizontal_centered(|ui| {
        // The row height is known before the first small label.
        ui.set_min_height(ui.spacing().interact_size.y);
        let row = ui.max_rect();
        let gap = ui.spacing().item_spacing.x;
        let key = egui::Id::unique("page_strip_widths");
        let old: Widths = ui.data(|d| d.get_temp(key)).unwrap_or_default();
        let width = |text: String, style: egui::TextStyle| {
            let font = style.resolve(ui.style());
            let galley = ui.painter().layout_no_wrap(text, font, T.text_dim);
            galley.size().x
        };
        // The space for a usual position, so that the row does not change with the pointer.
        let usual = coordinates(Some(Point::new(-1000.0, -1000.0)), unit);
        let position = coordinates(tab.view.cursor_mm, unit);
        let position_width =
            width(usual, egui::TextStyle::Body).max(width(position.clone(), egui::TextStyle::Body));
        let heading_width = width("Pages".to_owned(), egui::TextStyle::Small) + gap;
        if !old.compact {
            ui.label(RichText::new("Pages").small().color(T.text_dim));
        }
        let active_page = tab.project.pages.get(tab.page).map(|p| p.id);
        let mut show = None;
        let space = row.right() - ui.cursor().left() - gap - old.controls - position_width;
        let pages = ui.scope(|ui| {
            // The usual wheel also moves the pages.
            ui.style_mut().always_scroll_the_only_direction = true;
            egui::ScrollArea::horizontal()
                .id_salt("pages")
                .max_width(space.max(0.0))
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    for (i, page) in tab.project.pages.iter().enumerate() {
                        let active = tab.page == i;
                        let lock = (!active)
                            .then(|| lock_reason(tool, false, Guarded::OtherPage))
                            .flatten();
                        let label = egui::Button::selectable(active, &page.name);
                        let response = ui
                            .add_enabled(lock.is_none(), label)
                            .on_disabled_hover_text(lock.unwrap_or_default());
                        crate::theme::decorate(ui, &response, active);
                        if response.gained_focus() || (active && old.page != active_page) {
                            response.scroll_to_me(None);
                        }
                        if response.clicked() && !active {
                            show = Some(i);
                        }
                        response.context_menu(|ui| {
                            let delete_btn = ui
                                .add_enabled(
                                    delete_lock.is_none(),
                                    egui::Button::new("Delete This Page"),
                                )
                                .on_disabled_hover_text(delete_lock.unwrap_or_default());
                            crate::theme::decorate(ui, &delete_btn, false);
                            if delete_btn.clicked() {
                                delete = Some(i);
                                ui.close();
                            }
                        });
                    }
                })
                .content_size
                .x
        });
        let start = ui.cursor().left();
        if let Some(i) = show {
            tab.show_page(i);
        }
        let lock = lock_reason(tool, false, Guarded::PageChange);
        let add = ui
            .add_enabled_ui(lock.is_none(), |ui| {
                icon_button(ui, Role::Add, T.text, "Add page")
            })
            .inner
            .on_hover_text("Add page")
            .on_disabled_hover_text(lock.unwrap_or_default());
        if add.clicked() {
            let i = tab.project.add_page();
            tab.show_page(i);
        }
        ui.separator();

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

        let labels = !old.compact;
        toggle(ui, &mut view.show_grid, Role::Grid, "Grid", labels);
        let step_combo = egui::ComboBox::from_id_salt("grid_step")
            .width(80.0)
            .selected_text(format!(
                "{} {}",
                unit.from_mm(f64::from(view.grid_mm)),
                unit.suffix()
            ))
            .show_ui(ui, |ui| {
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
        toggle(ui, &mut view.snap_grid, Role::SnapGrid, "Snap grid", labels);
        toggle(
            ui,
            &mut view.snap_points,
            Role::SnapPoints,
            "Snap points",
            labels,
        )
        .on_hover_text("Placeholder: snapping to geometry");

        let controls = ui.cursor().left() - start;
        let full = if old.compact { old.full } else { controls };
        let needed = heading_width + pages.inner + gap + full + position_width;
        let compact = needed > row.width();
        let settled = compact == old.compact && (controls - old.controls).abs() <= 0.5;
        if !settled {
            ui.ctx().request_repaint();
        }
        let new = Widths {
            compact,
            controls,
            full,
            // The pages scroll again if their space changes.
            page: active_page.filter(|_| settled),
        };
        ui.data_mut(|d| d.insert_temp(key, new));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(position).color(T.text_dim));
        });
    });
    delete
}

/// A setting that is on or off, with an icon and a label. Without the label, a tooltip shows it.
fn toggle(
    ui: &mut egui::Ui,
    on: &mut bool,
    role: Role,
    label: &str,
    show_label: bool,
) -> egui::Response {
    let icon = role.atom(ui, None);
    let response = if show_label {
        ui.toggle_value(on, (icon, label))
    } else {
        let response = ui.toggle_value(on, icon).on_hover_text(label);
        let info = egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), *on, label);
        response.widget_info(|| info.clone());
        response
    };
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

    fn strip_frame(
        ctx: &egui::Context,
        density: f32,
        events: Vec<egui::Event>,
        tab: &mut Tab,
        tool: Option<ToolKind>,
    ) -> egui::FullOutput {
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 80.0),
            )),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(density);
        let mut out = ctx.run_ui(input, |ui| {
            show(ui, tab, tool);
        });
        out.textures_delta.clear();
        out
    }

    fn label_center(out: &egui::FullOutput, label: &str) -> egui::Pos2 {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap()
    }

    fn edge_rects(out: &egui::FullOutput) -> Vec<egui::Rect> {
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.stroke.color == T.selection_edge => Some(r.rect),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_new_active_page_scrolls_into_view_before_the_grid_setting() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut tab = Tab::new(sketchanova_doc::Project::showcase("Pages"));
        while tab.project.pages.len() < 30 {
            tab.project.add_page();
        }
        for page in [29, 0] {
            tab.show_page(page);
            let mut out = strip_frame(&ctx, 1.0, vec![], &mut tab, None);
            for _ in 0..90 {
                out = strip_frame(&ctx, 1.0, vec![], &mut tab, None);
            }
            let x = label_center(&out, &tab.project.pages[page].name).x;
            let zoom = label_center(&out, "100 %").x;
            assert!(x > 0.0 && x < zoom - 150.0, "page {page} at {x}, {zoom}");
        }
    }

    #[test]
    fn active_page_and_toggles_glow_independently_and_coordinates_stay_tabular() {
        for density in [1.0, 2.0] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::theme::fonts(&[]));
            crate::theme::apply(&ctx, &T);
            let mut tab = Tab::new(sketchanova_doc::Project::showcase("Pages"));
            assert!(tab.project.pages.len() >= 2);
            let p0 = tab.project.pages[0].name.clone();
            let p1 = tab.project.pages[1].name.clone();

            tab.view.cursor_mm = Some(Point::new(111.0, 111.0));
            let out_one = strip_frame(&ctx, density, vec![], &mut tab, None);
            let edges = edge_rects(&out_one);
            // Active page + Grid + Snap grid + Snap points.
            assert_eq!(edges.len(), 4);
            assert!(
                edges
                    .iter()
                    .any(|r| r.contains(label_center(&out_one, &p0)))
            );
            assert!(
                !edges
                    .iter()
                    .any(|r| r.contains(label_center(&out_one, &p1)))
            );
            assert!(
                edges
                    .iter()
                    .any(|r| r.contains(label_center(&out_one, "Grid")))
            );
            assert!(
                edges
                    .iter()
                    .any(|r| r.contains(label_center(&out_one, "Snap grid")))
            );
            assert!(
                edges
                    .iter()
                    .any(|r| r.contains(label_center(&out_one, "Snap points")))
            );

            // Clear one active toggle: only that option loses its glow (US2 scenario 2).
            tab.view.snap_grid = false;
            tab.view.cursor_mm = Some(Point::new(888.0, 888.0));
            let out_two = strip_frame(&ctx, density, vec![], &mut tab, None);
            let edges_two = edge_rects(&out_two);
            assert_eq!(edges_two.len(), 3);
            assert!(
                !edges_two
                    .iter()
                    .any(|r| r.contains(label_center(&out_two, "Snap grid")))
            );
            assert!(
                edges_two
                    .iter()
                    .any(|r| r.contains(label_center(&out_two, "Grid")))
            );
            assert!(
                edges_two
                    .iter()
                    .any(|r| r.contains(label_center(&out_two, "Snap points")))
            );

            // Equal-length coordinate readouts use Proportional Oxanium Regular and equal widths.
            let coord_width = |out: &egui::FullOutput, prefix: &str| {
                out.shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text().starts_with(prefix) => {
                            assert_eq!(
                                t.galley.job.sections[0].format.font_id.family,
                                egui::FontFamily::Proportional
                            );
                            Some(t.galley.size().x)
                        }
                        _ => None,
                    })
                    .unwrap()
            };
            assert_eq!(
                coord_width(&out_one, "X 111.00"),
                coord_width(&out_two, "X 888.00")
            );

            // Switch page and lock inactive pages under Project: hover adds no glow on disabled page.
            tab.show_page(1);
            let p0_pos = label_center(&out_two, &p0);
            let out_locked = strip_frame(
                &ctx,
                density,
                vec![egui::Event::PointerMoved(p0_pos)],
                &mut tab,
                Some(ToolKind::Project),
            );
            let edges_locked = edge_rects(&out_locked);
            assert_eq!(edges_locked.len(), 3);
            assert!(
                edges_locked
                    .iter()
                    .any(|r| r.contains(label_center(&out_locked, &p1)))
            );
            assert!(!edges_locked.iter().any(|r| r.contains(p0_pos)));
        }
    }
}
