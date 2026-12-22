//! Right panel: properties of the selection, or of the page when nothing is selected.
use crate::catalogue::Command;
use crate::export::SvgExport;
use crate::insert_tool::InsertTool;
use crate::project_tool::ProjectTool;
use crate::{LayerTool, Tab, cards::side_header, heading, theme::DARK as T};
use egui::{DragValue, Grid, RichText};
use sketchcraft_doc::{ElementRef, Page};
use sketchcraft_geom::{Point, Unit};
use sketchcraft_sketch::{Entity, Ref, Shape};

/// A length field shown in the project unit, stored in millimetres.
pub(crate) fn length(ui: &mut egui::Ui, mm: &mut f64, unit: Unit) -> egui::Response {
    let mut v = unit.from_mm(*mm);
    let response = ui.add(
        DragValue::new(&mut v)
            .speed(0.1)
            .max_decimals(3)
            .suffix(format!(" {}", unit.suffix())),
    );
    crate::theme::decorate(ui, &response, false);
    if response.changed() {
        *mm = unit.to_mm(v);
    }
    response
}

/// Decorates the visible checkbox square without changing the click target of `response`.
pub(crate) fn checkbox(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> egui::Response {
    let response = ui.checkbox(checked, label);
    let side = ui.spacing().icon_width;
    let mut box_response = response.clone();
    box_response.rect = egui::Rect::from_center_size(
        egui::pos2(response.rect.left() + side * 0.5, response.rect.center().y),
        egui::Vec2::splat(side),
    );
    crate::theme::decorate(ui, &box_response, *checked);
    response
}

fn point(ui: &mut egui::Ui, label: &str, p: &mut Point, unit: Unit) {
    ui.label(label);
    ui.horizontal(|ui| {
        length(ui, &mut p.x, unit);
        length(ui, &mut p.y, unit);
    });
    ui.end_row();
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(label);
    add(ui);
    ui.end_row();
}

/// What the panel asks the application to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Nothing,
    /// Remove the selected projection, after a confirmation (FR-067).
    RemoveProjection,
    /// Make the projections of the Project tool, then stop it (FR-068).
    Project,
    /// Insert the chosen sketch, then stop the Insert tool (FR-036).
    Insert,
    /// Ask for the file, then export the current page (spec 016).
    ExportSvg,
    /// Stop the active tool with no change.
    StopTool,
}

/// The content of the Insert from Sketch tool (contracts/ui-changes.md, Properties panel;
/// FR-034).
fn insert_tool(ui: &mut egui::Ui, tab: &Tab, tool: &mut InsertTool) -> Ask {
    heading(ui, "Insert from Sketch");
    ui.label(RichText::new("Insert from Other Page and Sketch").color(T.text_dim));
    ui.add_space(6.0);
    let chosen = tool.chosen.and_then(|(page, layer)| {
        let page = tab.project.pages.iter().find(|p| p.id == page)?;
        Some(format!("{} / {}", page.name, page.layer(layer)?.name))
    });
    if tool.choosing {
        ui.label("Go to a page, then click a layer in the layers panel.");
    }
    let mut ask = Ask::Nothing;
    ui.horizontal(|ui| {
        match (&chosen, tool.choosing) {
            (Some(_), false) => {
                let take = ui.button("Take This Sketch");
                crate::theme::decorate(ui, &take, false);
                if take.clicked() {
                    ask = Ask::Insert;
                }
            }
            _ => {
                let choose = ui
                    .button("Choose Page and Sketch")
                    .on_hover_text("Then click a layer in the layers panel");
                crate::theme::decorate(ui, &choose, false);
                if choose.clicked() {
                    tool.choosing = true;
                }
            }
        }
        if let Some(name) = &chosen {
            let size = egui::TextStyle::Body.resolve(ui.style()).size;
            ui.label(
                RichText::new(name)
                    .font(crate::theme::display(size))
                    .color(T.candidate),
            );
        }
    });
    ui.add_space(6.0);
    let cancel = ui.button("Cancel").on_hover_text("Esc");
    crate::theme::decorate(ui, &cancel, false);
    if cancel.clicked() {
        ask = Ask::StopTool;
    }
    ask
}

/// The content of the Project tool (contracts/ui-changes.md, Project tool; FR-061).
fn project_tool(ui: &mut egui::Ui, tab: &Tab, tool: &mut ProjectTool) -> Ask {
    heading(ui, "Project");
    ui.label(RichText::new("Project Geometry from Other Sketch").color(T.text_dim));
    ui.add_space(6.0);
    let Some(page) = tab.project.pages.get(tab.page) else {
        return Ask::StopTool;
    };
    let mut ask = Ask::Nothing;
    if tool.choosing {
        ui.label("Click a layer in the layers panel.");
    } else if let Some(source) = tool.source.and_then(|id| page.layer(id)) {
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        ui.label(
            RichText::new(&source.name)
                .font(crate::theme::display(size))
                .color(T.candidate),
        );
        ui.label(format!("{} selected", tool.picked.len()));
        ui.horizontal(|ui| {
            let all = ui.button("Select All");
            crate::theme::decorate(ui, &all, false);
            if all.clicked() {
                tool.select_all(page);
            }
            let clear = ui.button("Clear");
            crate::theme::decorate(ui, &clear, false);
            if clear.clicked() {
                tool.clear();
            }
        });
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let choose = ui
            .button("Choose Sketch")
            .on_hover_text("Then click a layer in the layers panel");
        crate::theme::decorate(ui, &choose, false);
        if choose.clicked() {
            tool.choosing = true;
        }
        let project = ui
            .add_enabled(!tool.picked.is_empty(), egui::Button::new("Project"))
            .on_hover_text("Project the selected geometry (Enter)")
            .on_disabled_hover_text("Select geometry of the chosen sketch first");
        crate::theme::decorate(ui, &project, false);
        if project.clicked() {
            ask = Ask::Project;
        }
        let cancel = ui.button("Cancel").on_hover_text("Esc");
        crate::theme::decorate(ui, &cancel, false);
        if cancel.clicked() {
            ask = Ask::StopTool;
        }
    });
    ask
}

/// The SVG export in place of the selection settings (spec 016, FR-005).
pub fn export(ui: &mut egui::Ui, tab: &Tab, export: &mut SvgExport) -> Ask {
    side_header(ui, "Properties", |_| {});
    match tab.project.pages.get(tab.page) {
        Some(page) => export.show(ui, page, tab.project.unit),
        None => Ask::StopTool,
    }
}

/// An active Analyse tool shows its content in place of the selection settings (FR-016).
/// A layer tool shows its own content.
pub fn show(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    analyse_tool: Option<&Command>,
    tool: Option<&mut LayerTool>,
) -> Ask {
    side_header(ui, "Properties", |_| {});
    match tool {
        Some(LayerTool::Project(t)) => return project_tool(ui, tab, t),
        Some(LayerTool::Insert(t)) => return insert_tool(ui, tab, t),
        None => {}
    }
    if let Some(cmd) = analyse_tool {
        // shortcut: no Analyse tool exists, fill the slot in the first Analyse tool spec.
        heading(ui, cmd.label);
        ui.label(RichText::new(cmd.description).color(T.text_dim));
        ui.add_space(8.0);
        ui.label("No findings.");
        return Ask::Nothing;
    }
    let unit = tab.project.unit;
    let mut remove = false;
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            let Tab {
                project,
                page,
                selection,
                ..
            } = tab;
            let Some(page) = project.pages.get_mut(*page) else {
                return;
            };
            match selection[..] {
                [] => page_view(ui, page, &mut project.unit),
                [r] => remove = element(ui, page, r, unit),
                _ => {
                    heading(ui, "Selection");
                    ui.label(format!("{} elements selected", selection.len()));
                }
            }
        });
    if remove {
        Ask::RemoveProjection
    } else {
        Ask::Nothing
    }
}

/// The page and project settings, shown when nothing is selected.
fn page_view(ui: &mut egui::Ui, page: &mut Page, unit: &mut Unit) {
    heading(ui, "Page");
    Grid::new("page_props")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row(ui, "Name", |ui| {
                let name = ui.text_edit_singleline(&mut page.name);
                crate::theme::decorate(ui, &name, false);
            });
            row(ui, "Width", |ui| {
                length(ui, &mut page.width_mm, *unit);
            });
            row(ui, "Height", |ui| {
                length(ui, &mut page.height_mm, *unit);
            });
        });
    heading(ui, "Project");
    Grid::new("project_props")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row(ui, "Units", |ui| {
                let units = egui::ComboBox::from_id_salt("units")
                    .selected_text(unit.suffix())
                    .show_ui(ui, |ui| {
                        for u in Unit::ALL {
                            let entry = ui.selectable_value(unit, u, u.suffix());
                            crate::theme::decorate(ui, &entry, *unit == u);
                        }
                    });
                crate::theme::decorate(ui, &units.response, false);
            });
        });
    ui.add_space(8.0);
    ui.label(
        RichText::new("Select an element on the canvas or in the layers list.").color(T.text_dim),
    );
}

/// The settings of one element. Point fields move the shared point: all elements that use it
/// change. Projected elements are read-only.
fn element(ui: &mut egui::Ui, page: &mut Page, r: ElementRef, unit: Unit) -> bool {
    let state = page.element(r).and_then(|(layer, e)| {
        let pr = layer
            .sketch
            .projections
            .iter()
            .find(|p| Some(p.id) == e.link)?;
        Some(if pr.lost {
            "Lost: the source is deleted".to_owned()
        } else {
            let name = page.layer(pr.source_layer).map_or("?", |l| l.name.as_str());
            format!("Projected from {name}")
        })
    });
    let Some(layer) = page.layer_mut(r.layer) else {
        return false;
    };
    let sketch = &mut layer.sketch;
    let Some(e) = sketch.element(r.element).cloned() else {
        return false;
    };
    let entity = sketch.resolve(&e);
    heading(ui, e.shape.kind());
    let mut remove = false;
    if let Some(state) = state {
        ui.label(RichText::new(state).color(T.text_dim));
        let button = ui
            .button("Remove Projection")
            .on_hover_text("Remove the projected geometry and its constraints (Delete)");
        crate::theme::decorate(ui, &button, false);
        remove = button.clicked();
    }
    ui.scope(|ui| {
        if e.link.is_some() {
            ui.disable();
        }
        Grid::new("item_props")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                if let Some(el) = sketch.element_mut(e.id) {
                    row(ui, "Name", |ui| {
                        let name = ui.text_edit_singleline(&mut el.name);
                        crate::theme::decorate(ui, &name, false);
                    });
                }
            });

        heading(ui, "Geometry");
        Grid::new("geometry")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                let points: Vec<(&str, _)> = match e.shape {
                    Shape::Point { p } => vec![("Position", p)],
                    Shape::Line { a, b } => vec![("Start", a), ("End", b)],
                    Shape::Circle { center, .. } | Shape::Polygon { center, .. } => {
                        vec![("Center", center)]
                    }
                    Shape::Arc { center, start, end } => {
                        vec![("Center", center), ("Start", start), ("End", end)]
                    }
                };
                for (label, id) in points {
                    if let Some(mut pos) = sketch.point(id).map(|p| p.pos) {
                        let before = pos;
                        point(ui, label, &mut pos, unit);
                        if pos != before {
                            // A refused move leaves the point where it is.
                            let _ = sketch.move_point(id, pos);
                        }
                    }
                }
                let mut shape = e.shape.clone();
                match (&mut shape, &entity) {
                    (Shape::Line { .. }, Some(Entity::Line { a, b })) => row(ui, "Length", |ui| {
                        ui.label(format!(
                            "{:.3} {}",
                            unit.from_mm(a.distance(*b)),
                            unit.suffix()
                        ));
                    }),
                    (Shape::Circle { radius, .. }, _) => {
                        row(ui, "Radius", |ui| {
                            length(ui, radius, unit);
                        });
                    }
                    (Shape::Arc { .. }, Some(Entity::Arc { radius, .. })) => {
                        row(ui, "Radius", |ui| {
                            ui.label(format!("{:.3} {}", unit.from_mm(*radius), unit.suffix()));
                        });
                    }
                    (
                        Shape::Polygon {
                            radius,
                            sides,
                            rotation_deg,
                            ..
                        },
                        _,
                    ) => {
                        row(ui, "Radius", |ui| {
                            length(ui, radius, unit);
                        });
                        row(ui, "Sides", |ui| {
                            let sides_edit = ui.add(DragValue::new(sides).range(3..=64));
                            crate::theme::decorate(ui, &sides_edit, false);
                        });
                        row(ui, "Rotation", |ui| {
                            let rotation =
                                ui.add(DragValue::new(rotation_deg).speed(0.5).suffix("°"));
                            crate::theme::decorate(ui, &rotation, false);
                        });
                    }
                    _ => {}
                }
                if shape != e.shape {
                    // A refused value (for example a radius of 0) does not apply.
                    let _ = sketch.set_shape(e.id, shape);
                }
            });

        heading(ui, "Appearance");
        if let Some(el) = sketch.element_mut(e.id) {
            let style = &mut el.style;
            Grid::new("style")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    row(ui, "Stroke", |ui| {
                        let color = ui.color_edit_button_srgba_unmultiplied(&mut style.stroke);
                        crate::theme::decorate(ui, &color, false);
                        let stroke_width = ui.add(
                            DragValue::new(&mut style.stroke_mm)
                                .speed(0.01)
                                .range(0.0..=20.0)
                                .suffix(" mm"),
                        );
                        crate::theme::decorate(ui, &stroke_width, false);
                    });
                    row(ui, "Fill", |ui| {
                        let mut on = style.fill.is_some();
                        if checkbox(ui, &mut on, "").changed() {
                            style.fill = on.then_some([50, 139, 211, 64]);
                        }
                        if let Some(fill) = &mut style.fill {
                            let color = ui.color_edit_button_srgba_unmultiplied(fill);
                            crate::theme::decorate(ui, &color, false);
                        }
                    });
                    row(ui, "Construction", |ui| {
                        checkbox(ui, &mut style.construction, "");
                    });
                });
        }
    });

    heading(ui, "Constraints");
    let own: Vec<Ref> = std::iter::once(Ref::Element(e.id))
        .chain(e.shape.points().into_iter().map(Ref::Point))
        .collect();
    let constraints = sketch.constraints_of(e.id);
    if constraints.is_empty() {
        ui.label(RichText::new("None").color(T.text_dim));
    }
    for c in constraints {
        // Name the other parts that the constraint binds (FR-058).
        let others: Vec<String> = c
            .refs
            .iter()
            .filter(|r| !own.contains(r))
            .map(|&r| sketch.ref_name(r))
            .collect();
        let mut text = format!("●  {}", c.kind.label());
        if !others.is_empty() {
            text = format!("{text} — {}", others.join(", "));
        }
        ui.label(RichText::new(text).color(T.constraint));
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new("Solver status: not implemented (mock)")
            .small()
            .color(T.text_dim),
    );
    remove
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props_frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        tab: &mut Tab,
        mut tool: Option<&mut LayerTool>,
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(320.0, 600.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            show(ui, tab, None, tool.as_deref_mut());
        });
        out.textures_delta.clear();
        out
    }

    fn count_strokes(out: &egui::FullOutput, color: egui::Color32) -> usize {
        out.shapes
            .iter()
            .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == color))
            .count()
    }

    #[test]
    fn focus_and_checked_boxes_preserve_selection_and_skip_disabled_fields() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut tab = Tab::new(sketchcraft_doc::Project::sample("Props"));
        let layer_id = tab.project.pages[0].layers()[0].layer.id;
        let elem_id = tab.project.pages[0]
            .layer(layer_id)
            .unwrap()
            .sketch
            .elements[0]
            .id;
        let selected = ElementRef {
            layer: layer_id,
            element: elem_id,
        };
        tab.selection = vec![selected];
        {
            let el = tab.project.pages[0]
                .layer_mut(layer_id)
                .unwrap()
                .sketch
                .element_mut(elem_id)
                .unwrap();
            el.style.fill = Some([50, 139, 211, 64]);
            el.style.construction = true;
        }

        // Two checked controls (Fill and Construction) each show one bounded glow inside the box.
        let both = props_frame(&ctx, vec![], &mut tab, None);
        assert_eq!(count_strokes(&both, T.selection_edge), 2);
        assert_eq!(count_strokes(&both, T.text), 0);

        // Clear one checked control: only the remaining checked box keeps its glow.
        tab.project.pages[0]
            .layer_mut(layer_id)
            .unwrap()
            .sketch
            .element_mut(elem_id)
            .unwrap()
            .style
            .construction = false;
        let one = props_frame(&ctx, vec![], &mut tab, None);
        assert_eq!(count_strokes(&one, T.selection_edge), 1);

        // Focus a field with Tab: the element keeps its selection and the field gets a focus outline.
        let tab_key = egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let focused = props_frame(&ctx, vec![tab_key.clone()], &mut tab, None);
        assert_eq!(tab.selection, vec![selected]);
        assert_eq!(count_strokes(&focused, T.selection_edge), 2);
        assert_eq!(count_strokes(&focused, T.text), 1);

        // Projected elements disable their editors: only Remove Projection can receive focus.
        let showcase = sketchcraft_doc::Project::showcase("Projected");
        let mut proj_tab = Tab::new(showcase);
        let projected_ref = proj_tab.project.pages[0]
            .layers()
            .into_iter()
            .find_map(|v| {
                v.layer
                    .sketch
                    .elements
                    .iter()
                    .find(|e| e.link.is_some())
                    .map(|e| ElementRef {
                        layer: v.layer.id,
                        element: e.id,
                    })
            })
            .unwrap();
        proj_tab.selection = vec![projected_ref];
        let name_pos = props_frame(&ctx, vec![], &mut proj_tab, None)
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Name" => {
                    Some(t.visual_bounding_rect().right_center() + egui::vec2(24.0, 0.0))
                }
                _ => None,
            })
            .unwrap();
        let hovered_disabled = props_frame(
            &ctx,
            vec![egui::Event::PointerMoved(name_pos)],
            &mut proj_tab,
            None,
        );
        assert_eq!(count_strokes(&hovered_disabled, T.selection_edge), 0);

        // Chosen source names in layer tools use Oxanium SemiBold.
        let active = tab.active_layer().unwrap();
        let source = tab.project.pages[0]
            .layers()
            .into_iter()
            .find(|v| v.layer.name == "Construction")
            .unwrap()
            .layer
            .id;
        let source_name = tab.project.pages[0].layer(source).unwrap().name.clone();
        let mut pt = ProjectTool::start(&tab.project.pages[0], active).unwrap();
        pt.choose(&tab.project.pages[0], source).unwrap();
        let mut layer_tool = LayerTool::Project(pt);
        let tool_out = props_frame(&ctx, vec![], &mut tab, Some(&mut layer_tool));
        let display_family = crate::theme::display(13.).family;
        assert!(tool_out.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Text(t)
                if t.galley.text() == source_name
                    && t.galley.job.sections[0].format.font_id.family == display_family
                    && t.galley.job.sections[0].format.color == T.candidate
        )));
    }
}
