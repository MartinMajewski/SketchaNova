//! Right panel: properties of the selection, or of the page when nothing is selected.
use crate::catalogue::Command;
use crate::controls::{
    NameEdit, checkbox, colour, line_width, main_button, mixed_colour, name_field, number,
    tri_checkbox,
};
use crate::export::SvgExport;
use crate::insert_tool::InsertTool;
use crate::layers::Item;
use crate::project_tool::ProjectTool;
use crate::{Tab, TreeTool, cards::side_header, heading, theme::DARK as T};
use egui::{DragValue, Grid, RichText};
use sketchanova_doc::{ElementRef, Page};
use sketchanova_geom::{Point, Unit};
use sketchanova_sketch::{Entity, Id, Shape};

/// A length field shown in the project unit, stored in millimetres. A typed value applies at the
/// end of the edit, because a constraint can refuse its first digits.
pub(crate) fn length(ui: &mut egui::Ui, mm: &mut f64, unit: Unit) -> egui::Response {
    let mut v = unit.from_mm(*mm);
    let field = DragValue::new(&mut v)
        .speed(0.1)
        .max_decimals(3)
        .suffix(format!(" {}", unit.suffix()));
    let mut cancelled = false;
    let response = crate::controls::value_row(ui, None, |ui| {
        let (response, escape) = crate::controls::edit_number(ui, field);
        cancelled = escape;
        response
    });
    if ui.is_enabled() && response.changed() && !cancelled {
        *mm = unit.to_mm(v);
    }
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
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Nothing,
    /// Remove the selected projection (spec 004, FR-067).
    RemoveProjection,
    DeleteConstraint(Id, Id, egui::Pos2),
    /// A new stored value for a dimension: the sketch, the constraint and the value.
    SetDimension(Id, Id, f64),
    Select(ElementRef),
    /// Make the projections of the Project tool, then stop it (FR-068).
    Project,
    /// Insert the chosen sketch, then stop the Insert tool (FR-036).
    Insert,
    /// Ask for the file, then export the current page (spec 016).
    ExportSvg,
    /// Stop the active tool with no change.
    StopTool,
    /// Tell the user why the sketch refused a value.
    Notice(String),
    Refused(String),
}

impl Ask {
    fn combine(&mut self, next: Self) {
        match (&*self, &next) {
            (Self::Refused(_), _) | (_, Self::Nothing) => (),
            (_, Self::Refused(_)) => *self = next,
            (Self::Notice(_), _) => (),
            _ => *self = next,
        }
    }
}

/// The content of the Insert from Sketch tool (contracts/ui-changes.md, Properties panel;
/// FR-034).
fn insert_tool(ui: &mut egui::Ui, tab: &Tab, tool: &mut InsertTool) -> Ask {
    heading(ui, "Insert from Sketch");
    ui.label(RichText::new("Insert from Other Page and Sketch").color(T.text_dim));
    ui.add_space(6.0);
    let chosen = tool.chosen.and_then(|(page, sketch)| {
        let page = tab.project.pages.iter().find(|p| p.id == page)?;
        Some(format!("{} / {}", page.name, page.sketch(sketch)?.name))
    });
    if tool.choosing {
        ui.label("Go to a page, then click a sketch in the layers panel.");
    }
    let mut ask = Ask::Nothing;
    ui.horizontal(|ui| {
        match (&chosen, tool.choosing) {
            (Some(_), false) => {
                if main_button(ui, true, "Take This Sketch").clicked() {
                    ask = Ask::Insert;
                }
            }
            _ => {
                let choose = ui
                    .button("Choose Page and Sketch")
                    .on_hover_text("Then click a sketch in the layers panel");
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

/// The content of the Project tool (spec 024, contracts/project-tool.md).
fn project_tool(ui: &mut egui::Ui, tab: &Tab, tool: &mut ProjectTool) -> Ask {
    heading(ui, "Project");
    ui.label(RichText::new("Click geometry in the layer tree or on the canvas.").color(T.text_dim));
    ui.add_space(6.0);
    let Some(page) = tab.project.pages.get(tab.page) else {
        return Ask::StopTool;
    };
    let line = |ui: &mut egui::Ui, name: RichText, value: RichText| {
        ui.label(name);
        ui.label(value);
        ui.end_row();
    };
    Grid::new("project_choice")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            let target = page.sketch(tool.target_sketch);
            let target = target.map_or("", |s| s.name.as_str());
            let body = egui::TextStyle::Body.resolve(ui.style()).size;
            let strong = |text: &str| RichText::new(text).font(crate::theme::display(body));
            line(ui, RichText::new("Into"), strong(target));
            for (name, count) in tool.counts(page) {
                let name = strong(name).color(T.candidate);
                line(ui, name, RichText::new(count.to_string()));
            }
            line(ui, strong("Total"), strong(&tool.picked.len().to_string()));
        });
    ui.add_space(6.0);
    let mut ask = Ask::Nothing;
    ui.horizontal(|ui| {
        let some = !tool.picked.is_empty();
        let clear = ui.add_enabled(some, egui::Button::new("Clear"));
        crate::theme::decorate(ui, &clear, false);
        if clear.clicked() {
            tool.clear();
        }
        let project = main_button(ui, some, "Project")
            .on_hover_text("Project the selected geometry (Enter)")
            .on_disabled_hover_text("Select geometry first");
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
        Some(page) => scroll(ui, |ui| export.show(ui, page, tab.project.unit)),
        None => Ask::StopTool,
    }
}

/// The label of the setting of all draw tools.
pub const CONNECT: &str = "Connect to existing points";

/// Content that is too high for the card scrolls, so no button goes below the view bar.
fn scroll<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .max_height(ui.available_height())
        .show(ui, add)
        .inner
}

/// An active Analyse tool shows its content in place of the selection settings (FR-016).
/// A tree tool shows its own content. `draw` is the name of the active draw tool with its setting
/// "Connect to existing points" (spec 030, FR-011).
pub struct DrawProperties<'a> {
    pub name: &'a str,
    pub mode: Option<&'a str>,
    pub connect: &'a mut bool,
    pub sides: Option<&'a mut i32>,
}

pub fn show(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    analyse_tool: Option<&Command>,
    tool: Option<&mut TreeTool>,
    draw: Option<DrawProperties<'_>>,
    hover: &mut crate::constraint_list::Hover,
) -> Ask {
    side_header(ui, "Properties", |_| {});
    match tool {
        Some(TreeTool::Project(t)) => return scroll(ui, |ui| project_tool(ui, tab, t)),
        Some(TreeTool::Insert(t)) => return scroll(ui, |ui| insert_tool(ui, tab, t)),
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
    let mut ask = Ask::Nothing;
    scroll(ui, |ui| {
        if let Some(DrawProperties {
            name,
            mode,
            connect,
            sides,
        }) = draw
        {
            heading(ui, name);
            if let Some(mode) = mode {
                ui.label(format!("Mode: {mode}"));
            }
            if let Some(sides) = sides {
                ui.horizontal(|ui| {
                    ui.label("Sides");
                    number(ui, DragValue::new(sides).range(3..=64));
                });
            }
            crate::controls::checkbox(ui, connect, CONNECT);
            let text = "On: a click on an existing point connects the new element to this point. \
                        Off: the new element uses only its position.";
            ui.label(RichText::new(text).small().color(T.text_dim));
            ui.add_space(8.0);
        }
        if let Some(action) = crate::polygon::show(ui, tab) {
            ask = action;
            if let Some(d) = &tab.dimension
                && let Some(page) = tab.project.pages.get(tab.page)
                && let Some(v) = page
                    .sketches()
                    .into_iter()
                    .find(|v| v.sketch.id == d.sketch)
                && let Some(c) = v.sketch.geometry.constraint(d.id)
            {
                heading(ui, "Constraints");
                let row = crate::constraint_list::Row {
                    g: &v.sketch.geometry,
                    sketch: d.sketch,
                    sketch_locked: v.locked,
                    unit,
                }
                .show(ui, c, None, hover);
                ask.combine(row);
                return;
            }
        }
        let Tab {
            project,
            page,
            selection,
            selected_nodes,
            name_edit,
            ..
        } = tab;
        let Some(page) = project.pages.get_mut(*page) else {
            return;
        };
        if let Some(selected) = &mut tab.dimension {
            ask = dimension(ui, page, selected, unit, hover);
            return;
        }
        let mut nodes = selected_nodes.iter();
        match selection[..] {
            [] => match (nodes.next(), nodes.len()) {
                (None, _) => page_view(ui, page, &mut project.unit, name_edit),
                (Some(&id), 0) => node_view(ui, page, id, name_edit),
                (_, more) => {
                    heading(ui, "Selection");
                    ui.label(format!("{} items selected", more + 1));
                }
            },
            [r] => {
                let action = element(ui, page, r, unit, name_edit, hover);
                ask.combine(action);
            }
            _ => {
                heading(ui, "Selection");
                ui.label(format!("{} elements selected", selection.len()));
            }
        }
    });
    ask
}

fn information(ui: &mut egui::Ui, entries: &[&str]) {
    use crate::scene_tree_icons::{self as icons, Role};
    if entries.is_empty() {
        return;
    }
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(18.), egui::Sense::hover());
        if let Some(icon) = Role::Info.texture(ui.ctx()) {
            icons::paint(ui.painter(), rect, &icon, T.text_dim);
        }
        ui.vertical(|ui| {
            for text in entries {
                ui.label(RichText::new(*text).color(T.text_dim));
            }
        });
    });
    ui.add_space(8.);
}

fn lock_entries(entries: &mut Vec<&str>, locked: bool, sketch_locked: bool) {
    if locked {
        entries.push("This element is locked. Unlock it in the layer tree to change it.");
    }
    if sketch_locked {
        entries.push("The sketch is locked. Unlock it in the layer tree to change it.");
    }
}

fn dimension(
    ui: &mut egui::Ui,
    page: &Page,
    selected: &mut crate::SelectedDimension,
    unit: Unit,
    hover: &mut crate::constraint_list::Hover,
) -> Ask {
    use sketchanova_sketch::ConstraintState;
    let sketch = selected.sketch;
    let Some(view) = page.sketches().into_iter().find(|v| v.sketch.id == sketch) else {
        return Ask::Nothing;
    };
    let g = &view.sketch.geometry;
    let Some(c) = g.constraint(selected.id) else {
        return Ask::Nothing;
    };
    let title = if crate::dimension_marks::sign(g, c) == "Ø " {
        "Diameter"
    } else {
        c.kind.name()
    };
    heading(ui, title);
    let state = if c.derived {
        // A text drag changes the position only. It cannot change the causes.
        if let Some((old, _)) = &mut selected.fixing {
            for (saved, current) in old.constraints.iter_mut().zip(&g.constraints) {
                saved.place = current.place;
            }
        }
        if selected.fixing.as_ref().is_none_or(|(old, _)| old != g) {
            selected.fixing = Some((g.clone(), g.fixing(c.id)));
        }
        let names = selected
            .fixing
            .iter()
            .flat_map(|(_, ids)| ids)
            .filter_map(|&id| {
                if let Some(rule) = g.constraint(id) {
                    let parts = rule
                        .refs
                        .iter()
                        .map(|&r| g.ref_name(r))
                        .collect::<Vec<_>>()
                        .join(", ");
                    return Some(format!("{} ({parts})", rule.kind.name()));
                }
                let link = g.projections.iter().find(|p| p.id == id)?;
                let Some(source) = page.sketch(link.source_sketch).filter(|_| !link.lost) else {
                    let name = g
                        .elements
                        .iter()
                        .find(|e| e.link == Some(id))
                        .map(|e| e.name.trim())
                        .filter(|s| !s.is_empty());
                    return Some(name.map_or_else(
                        || "Lost projection".to_owned(),
                        |name| format!("Lost projection ({name})"),
                    ));
                };
                Some(format!(
                    "Projection from {} ({})",
                    source.name,
                    source.geometry.ref_name(link.source)
                ))
            })
            .collect::<Vec<_>>()
            .join(", ");
        let why = if names.is_empty() {
            "Other constraints fix the size. Delete one of them to let this dimension act again."
                .to_owned()
        } else {
            format!(
                "These constraints fix the size: {names}. Delete one of them to let this dimension act again."
            )
        };
        information(
            ui,
            &[
                "This is a derived dimension. It shows the size but does not control the geometry.",
                &why,
            ],
        );
        "Derived"
    } else {
        selected.fixing = None;
        if g.constraint_state(c) == ConstraintState::NotSatisfied {
            information(
                ui,
                &["The geometry does not have this value. Confirm the value again to apply it."],
            );
            "Not satisfied"
        } else {
            "Satisfied"
        }
    };
    ui.label(format!("State: {state}"));
    crate::constraint_list::Row {
        g,
        sketch,
        sketch_locked: view.locked,
        unit,
    }
    .show(ui, c, None, hover)
}

/// The panel of one selected group or sketch (spec 021, FR-019).
fn node_view(ui: &mut egui::Ui, page: &mut Page, id: Id, edit: &mut Option<NameEdit>) {
    let (title, count) = match page.sketch(id) {
        Some(sketch) => ("Sketch", sketch.geometry.rows().len()),
        None => ("Group", page.group_len(id).unwrap_or_default()),
    };
    let refused = page.check_node(id).err().map(|e| e.to_string());
    let page_id = page.id;
    heading(ui, title);
    if refused.is_some() {
        information(
            ui,
            &["This item is locked. Unlock it in the layer tree to change it."],
        );
    }
    Grid::new("node_props")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            row(ui, "Name", |ui| {
                let Some(name) = page.node_name_mut(id) else {
                    return;
                };
                ui.add_enabled_ui(refused.is_none(), |ui| {
                    name_field(ui, name, page_id, Item::Node(id), false, edit)
                        .on_disabled_hover_text(refused.unwrap_or_default());
                });
            });
            row(ui, "Items", |ui| {
                ui.label(count.to_string());
            });
        });
}

/// The page and project settings, shown when nothing is selected.
fn page_view(ui: &mut egui::Ui, page: &mut Page, unit: &mut Unit, edit: &mut Option<NameEdit>) {
    heading(ui, "Page");
    let id = page.id;
    Grid::new("page_props")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            row(ui, "Name", |ui| {
                name_field(ui, &mut page.name, id, Item::Node(id), false, edit);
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
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            row(ui, "Units", |ui| {
                let units = egui::ComboBox::from_id_salt("units")
                    .selected_text(unit.suffix())
                    .show_ui(ui, |ui| {
                        crate::theme::menu_space(ui);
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
        RichText::new("Select an element on the canvas or in the layer tree.").color(T.text_dim),
    );
}

/// The settings of one element. Point fields move the shared point: all elements that use it
/// change. Projected elements are read-only.
/// The first colour of a fill.
const FILL: sketchanova_doc::Rgba = [50, 139, 211, 64];

fn fill_controls(ui: &mut egui::Ui, fill: &mut Option<sketchanova_doc::Rgba>) {
    // One cell of the grid, so that the colour stays beside the checkbox.
    ui.horizontal(|ui| {
        let mut on = fill.is_some();
        if checkbox(ui, &mut on, "").changed() {
            *fill = on.then_some(FILL);
        }
        if let Some(fill) = fill {
            colour(ui, fill);
        }
    });
}

/// The fill of a profile, and Stroke and Construction of all its elements (spec 019, FR-044). The
/// controls show the first element, or the mixed state.
fn appearance(
    ui: &mut egui::Ui,
    geometry: &mut sketchanova_doc::Geometry,
    profile: &sketchanova_doc::Element,
) {
    let index = geometry.index();
    let members = profile.members().iter();
    let members: Vec<_> = members.filter_map(|&id| index.element(id)).collect();
    let Some(first) = members.first().map(|e| e.style.clone()) else {
        return;
    };
    // In the sequence of the elements, so that the quads do not change in each frame.
    let mut colours: Vec<sketchanova_doc::Rgba> = Vec::new();
    for e in &members {
        if !colours.contains(&e.style.stroke) {
            colours.push(e.style.stroke);
        }
    }
    let mut styles = members.iter().map(|e| &e.style);
    let width = styles.clone().any(|s| s.stroke_mm != first.stroke_mm);
    let construction = styles.any(|s| s.construction != first.construction);
    let locked = members.iter().any(|e| index.is_locked(e));
    let mut new = first;
    let mut changed = [false; 3];
    let mut fill = profile.fill;
    Grid::new("profile_style")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            row(ui, "Fill", |ui| fill_controls(ui, &mut fill));
            row(ui, "Stroke", |ui| {
                ui.add_enabled_ui(!locked, |ui| {
                    ui.horizontal(|ui| {
                        changed[0] = mixed_colour(ui, &mut new.stroke, &colours).changed();
                        changed[1] = line_width(ui, &mut new.stroke_mm, width);
                    });
                });
            });
            row(ui, "Construction", |ui| {
                ui.add_enabled_ui(!locked, |ui| {
                    let state = &mut new.construction;
                    changed[2] = tri_checkbox(ui, state, construction, "").changed();
                });
            });
        });
    if let Some(p) = geometry.element_mut(profile.id) {
        p.fill = fill;
    }
    if changed.contains(&true) && ui.is_enabled() {
        // The controls are disabled if an element is locked, so this has no other refusal.
        let _ = geometry.set_profile_style(profile.id, |style| {
            if changed[0] {
                style.stroke = new.stroke;
            }
            if changed[1] {
                style.stroke_mm = new.stroke_mm;
            }
            if changed[2] {
                style.construction = new.construction;
            }
        });
    }
}

/// The panel of a selected profile (spec 019, contract commands.md).
fn profile(
    ui: &mut egui::Ui,
    geometry: &mut sketchanova_doc::Geometry,
    e: &sketchanova_doc::Element,
    sketch_locked: bool,
    name: impl FnOnce(&mut egui::Ui, &mut String),
) {
    heading(ui, "Composed profile");
    let closed = geometry.loops(e.members()).is_closed();
    let mut entries = Vec::new();
    lock_entries(&mut entries, e.locked, sketch_locked);
    let index = geometry.index();
    if e.members()
        .iter()
        .filter_map(|&id| index.element(id))
        .any(|m| m.locked || (!e.locked && index.is_locked(m)))
    {
        entries.push("An element of the profile is locked, so its line cannot change.");
    }
    if !closed {
        entries.push("The fill shows when the outline is closed. The canvas marks the open ends.");
    }
    information(ui, &entries);
    ui.scope(|ui| {
        if e.locked || sketch_locked {
            ui.disable();
        }
        let Some(el) = geometry.element_mut(e.id) else {
            return;
        };
        // The name takes the full width, so it has its own grid.
        let grid = |id| Grid::new(id).num_columns(2).spacing([12.0, 8.0]);
        grid("profile_name").show(ui, |ui| {
            row(ui, "Name", |ui| {
                name(ui, &mut el.name);
            });
        });
        ui.add_space(8.0);
        grid("profile").show(ui, |ui| {
            row(ui, "State", |ui| {
                ui.label(if closed { "Closed" } else { "Open" });
            });
            row(ui, "Elements", |ui| {
                ui.label(e.members().len().to_string());
            });
        });
        heading(ui, "Appearance");
        appearance(ui, geometry, e);
    });
}

fn element(
    ui: &mut egui::Ui,
    page: &mut Page,
    r: ElementRef,
    unit: Unit,
    edit: &mut Option<NameEdit>,
    hover: &mut crate::constraint_list::Hover,
) -> Ask {
    let page_id = page.id;
    let mut name = |ui: &mut egui::Ui, name: &mut String| {
        let item = Item::Element { r, profile: None };
        name_field(ui, name, page_id, item, false, edit);
    };
    let state = page.element(r).and_then(|(sketch, e)| {
        let pr = sketch
            .geometry
            .projections
            .iter()
            .find(|p| Some(p.id) == e.link)?;
        Some(if pr.lost {
            "The source of this projection does not exist.".to_owned()
        } else {
            let name = page
                .sketch(pr.source_sketch)
                .map_or("?", |l| l.name.as_str());
            format!("Projected from {name}. Remove the projection to delete this geometry.")
        })
    });
    let sketch_locked = page
        .sketches()
        .iter()
        .any(|v| v.sketch.id == r.sketch && v.locked);
    let Some(sketch) = page.sketch_mut(r.sketch) else {
        return Ask::Nothing;
    };
    let geometry = &mut sketch.geometry;
    let Some(e) = geometry.element(r.element).cloned() else {
        return Ask::Nothing;
    };
    if e.is_composed() {
        profile(ui, geometry, &e, sketch_locked, name);
        return crate::constraint_list::show(ui, geometry, r, &e, sketch_locked, hover, unit);
    }
    let entity = geometry.resolve(&e);
    heading(ui, e.shape.kind());
    let mut ask = Ask::Nothing;
    let mut entries: Vec<_> = state.as_deref().into_iter().collect();
    lock_entries(&mut entries, geometry.is_locked(&e), sketch_locked);
    if e.style.construction && e.shape.is_closed() {
        entries.push("Construction geometry shows no fill.");
    }
    information(ui, &entries);
    if state.is_some() {
        let button = ui
            .add_enabled(!sketch_locked, egui::Button::new("Remove Projection"))
            .on_hover_text("Remove the projected geometry and its constraints (Delete)")
            .on_disabled_hover_text("The sketch is locked. Unlock it first.");
        crate::theme::decorate(ui, &button, false);
        if button.clicked() {
            ask = Ask::RemoveProjection;
        }
    }
    ui.scope(|ui| {
        if e.link.is_some() || geometry.is_locked(&e) || sketch_locked {
            ui.disable();
        }
        Grid::new("item_props")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                if let Some(el) = geometry.element_mut(e.id) {
                    row(ui, "Name", |ui| name(ui, &mut el.name));
                }
            });

        heading(ui, "Geometry");
        Grid::new("geometry")
            .num_columns(2)
            .spacing([12.0, 8.0])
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
                    Shape::Profile { .. } => Vec::new(),
                };
                for (label, id) in points {
                    if let Some(mut pos) = geometry.point(id).map(|p| p.pos) {
                        let before = pos;
                        point(ui, label, &mut pos, unit);
                        if pos != before {
                            // A refused move leaves the point where it is.
                            if let Err(e) = geometry.move_point(id, pos) {
                                ask = Ask::Refused(e.to_string());
                            }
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
                            number(ui, DragValue::new(sides).range(3..=64));
                        });
                        row(ui, "Rotation", |ui| {
                            number(ui, DragValue::new(rotation_deg).speed(0.5).suffix("°"));
                        });
                    }
                    _ => {}
                }
                if shape != e.shape
                    && let Err(error) = match (&shape, crate::polygon::of(geometry, e.id)) {
                        (Shape::Circle { radius, .. }, Some(c)) => {
                            geometry.set_polygon_diameter(c.id, 2. * radius)
                        }
                        _ => geometry.set_shape(e.id, shape),
                    }
                {
                    ask = Ask::Refused(error.to_string());
                }
            });

        heading(ui, "Appearance");
        let area = e.shape.is_closed() && e.link.is_none();
        let (mut style, mut fill) = (e.style.clone(), e.fill);
        Grid::new("style")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                if area {
                    row(ui, "Fill", |ui| {
                        ui.add_enabled_ui(!style.construction, |ui| fill_controls(ui, &mut fill));
                    });
                }
                row(ui, "Stroke", |ui| {
                    ui.horizontal(|ui| {
                        colour(ui, &mut style.stroke);
                        line_width(ui, &mut style.stroke_mm, false);
                    });
                });
                row(ui, "Construction", |ui| {
                    checkbox(ui, &mut style.construction, "");
                });
            });
        if ui.is_enabled()
            && let Some(el) = geometry.element_mut(e.id)
        {
            (el.style, el.fill) = (style, fill);
        }
    });

    let request = crate::constraint_list::show(ui, geometry, r, &e, sketch_locked, hover, unit);
    if request == Ask::Nothing {
        ask
    } else {
        request
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Style;
    use sketchanova_sketch::Ref;

    fn props_frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        tab: &mut Tab,
        mut tool: Option<&mut TreeTool>,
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
            show(
                ui,
                tab,
                None,
                tool.as_deref_mut(),
                None,
                &mut Default::default(),
            );
        });
        out.textures_delta.clear();
        out
    }

    fn check_area(tab: &mut Tab, expected: &[&str]) {
        let ctx = egui::Context::default();
        let out = props_frame(&ctx, vec![], tab, None);
        let labels: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((t.galley.text(), t.pos.y)),
                _ => None,
            })
            .collect();
        let at = labels
            .iter()
            .position(|(t, _)| *t == expected[0])
            .unwrap_or_else(|| panic!("{labels:?}"));
        let shown = &labels[at..at + expected.len()];
        assert_eq!(shown.iter().map(|(t, _)| *t).collect::<Vec<_>>(), expected);
        assert!(shown.windows(2).all(|pair| pair[0].1 < pair[1].1));
    }

    #[test]
    fn information_precedes_the_controls_even_when_locked() {
        use sketchanova_doc::{Group, Project, TreeNode};
        let mut tab = Tab::new(Project::sample("Props"));
        let Project { pages, ids, .. } = &mut tab.project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let edges = pages[0].sketch(sketch).unwrap().geometry.rows();
        let id = pages[0].create_profile(ids, sketch, &edges[..2]).unwrap();
        let g = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        g.element_mut(edges[0]).unwrap().locked = true;
        tab.selection = vec![ElementRef {
            sketch,
            element: id,
        }];
        check_area(
            &mut tab,
            &[
                "COMPOSED PROFILE",
                "An element of the profile is locked, so its line cannot change.",
                "The fill shows when the outline is closed. The canvas marks the open ends.",
                "Name",
            ],
        );
        let page = &mut tab.project.pages[0];
        let holes = page.sketches()[1].sketch.id;
        let h = page.sketch_mut(holes).unwrap();
        h.locked = true;
        let circle = h
            .geometry
            .elements
            .iter_mut()
            .find(|e| e.shape.is_closed())
            .unwrap();
        circle.style.construction = true;
        circle.locked = true;
        tab.selection = vec![ElementRef {
            sketch: holes,
            element: circle.id,
        }];
        check_area(
            &mut tab,
            &[
                "CIRCLE",
                "This element is locked. Unlock it in the layer tree to change it.",
                "The sketch is locked. Unlock it in the layer tree to change it.",
                "Construction geometry shows no fill.",
                "Name",
            ],
        );
        tab.selection.clear();
        let group = tab.project.ids.fresh();
        tab.project.pages[0].layers.push(TreeNode::Group(Group {
            id: group,
            name: "G".into(),
            visible: true,
            locked: true,
            children: vec![],
        }));
        for (id, title) in [(group, "GROUP"), (holes, "SKETCH")] {
            tab.selected_nodes = [id].into();
            check_area(
                &mut tab,
                &[
                    title,
                    "This item is locked. Unlock it in the layer tree to change it.",
                    "Name",
                ],
            );
        }
    }

    #[test]
    fn the_projection_source_is_above_remove_projection() {
        let mut tab = Tab::new(sketchanova_doc::Project::sample("Props"));
        let page = &tab.project.pages[0];
        let h = page.sketches()[1].sketch;
        let sketch = h.id;
        let element = h
            .geometry
            .elements
            .iter()
            .find(|e| e.link.is_some())
            .unwrap()
            .id;
        let source = &page.sketches()[0].sketch.name;
        let entry =
            format!("Projected from {source}. Remove the projection to delete this geometry.");
        tab.selection = vec![ElementRef { sketch, element }];
        check_area(&mut tab, &["LINE", &entry, "Remove Projection"]);
        tab.project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .projections[0]
            .lost = true;
        check_area(
            &mut tab,
            &[
                "LINE",
                "The source of this projection does not exist.",
                "Remove Projection",
            ],
        );
    }

    #[test]
    fn dimension_information_uses_the_causes_until_the_sketch_changes() {
        use sketchanova_sketch::ConstraintKind as K;
        let mut project = sketchanova_doc::Project::new("Size");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let circle = g
            .add_circle(&mut project.ids, Point::default(), 8.)
            .unwrap();
        let refs = vec![Ref::Element(circle)];
        let rule = g
            .add_dimension(&mut project.ids, K::Radius(8.), refs.clone(), None)
            .unwrap();
        let id = g
            .add_dimension(&mut project.ids, K::Radius(8.), refs, None)
            .unwrap();
        let mut tab = Tab::new(project);
        tab.dimension = Some(crate::SelectedDimension {
            sketch,
            id,
            visible: [id].into(),
            fixing: None,
        });
        let intro =
            "This is a derived dimension. It shows the size but does not control the geometry.";
        let known = [
            "DIAMETER",
            intro,
            "These constraints fix the size: Radius (Circle 1). Delete one of them to let this dimension act again.",
            "State: Derived",
        ];
        check_area(&mut tab, &known);
        let cache = |tab: &Tab| {
            tab.dimension
                .as_ref()
                .unwrap()
                .fixing
                .as_ref()
                .unwrap()
                .1
                .as_ptr()
        };
        let first = cache(&tab);
        check_area(&mut tab, &known);
        assert_eq!(first, cache(&tab));
        let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        g.constraints.retain(|c| c.id != rule);
        check_area(
            &mut tab,
            &[
                "DIAMETER",
                intro,
                "Other constraints fix the size. Delete one of them to let this dimension act again.",
                "State: Derived",
            ],
        );
        let c = &mut tab.project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .constraints[0];
        c.derived = false;
        c.kind = K::Radius(9.);
        check_area(
            &mut tab,
            &[
                "DIAMETER",
                "The geometry does not have this value. Confirm the value again to apply it.",
                "State: Not satisfied",
            ],
        );
        assert!(tab.dimension.as_ref().unwrap().fixing.is_none());
        tab.project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .constraints[0]
            .kind = K::Radius(8.);
        check_area(&mut tab, &["DIAMETER", "State: Satisfied"]);
    }

    fn count_strokes(out: &egui::FullOutput, color: egui::Color32) -> usize {
        out.shapes
            .iter()
            .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == color))
            .count()
    }

    /// Goes through all fields with the Tab key and types a number into each one.
    #[test]
    fn a_locked_sketch_or_group_keeps_its_values() {
        use sketchanova_doc::{Group, Project, TreeNode};
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for (sketch_locked, group_locked) in [(false, false), (true, false), (false, true)] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::theme::fonts(&[]));
            let mut project = Project::sample("Props");
            let mut sketch = match project.pages[0].layers.remove(0) {
                TreeNode::Sketch(l) => l,
                TreeNode::Group(_) => unreachable!(),
            };
            sketch.locked = sketch_locked;
            let selected = ElementRef {
                sketch: sketch.id,
                element: sketch.geometry.elements[0].id,
            };
            let group = Group {
                id: project.ids.fresh(),
                name: "G".into(),
                visible: true,
                locked: group_locked,
                children: vec![TreeNode::Sketch(sketch)],
            };
            project.pages[0].layers.insert(0, TreeNode::Group(group));
            let mut tab = Tab::new(project.clone());
            tab.selection = vec![selected];
            props_frame(&ctx, vec![], &mut tab, None);
            for _ in 0..8 {
                props_frame(&ctx, vec![key(egui::Key::Tab)], &mut tab, None);
                props_frame(&ctx, vec![egui::Event::Text("77".into())], &mut tab, None);
            }
            let same = tab.project == project;
            assert_eq!(same, sketch_locked || group_locked);
        }
    }

    #[test]
    fn focus_and_checked_boxes_preserve_selection_and_skip_disabled_fields() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut tab = Tab::new(sketchanova_doc::Project::sample("Props"));
        // A circle with a fill.
        let sketch_id = tab.project.pages[0].sketches()[1].sketch.id;
        let elem_id = tab.project.pages[0]
            .sketch(sketch_id)
            .unwrap()
            .geometry
            .elements[0]
            .id;
        let selected = ElementRef {
            sketch: sketch_id,
            element: elem_id,
        };
        tab.selection = vec![selected];
        {
            let el = tab.project.pages[0]
                .sketch_mut(sketch_id)
                .unwrap()
                .geometry
                .element_mut(elem_id)
                .unwrap();
            el.style.construction = true;
            el.fill = Some(FILL);
        }

        // Construction is checked. The checked Fill has no effect, so it is dim (spec 031, FR-014).
        let checked = |out: &egui::FullOutput| {
            out.shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == T.selection_edge))
                .count()
        };
        let both = props_frame(&ctx, vec![], &mut tab, None);
        assert_eq!(checked(&both), 1);
        assert_eq!(count_strokes(&both, T.text), 0);

        // Without Construction, the box of Fill is active.
        tab.project.pages[0]
            .sketch_mut(sketch_id)
            .unwrap()
            .geometry
            .element_mut(elem_id)
            .unwrap()
            .style
            .construction = false;
        let one = props_frame(&ctx, vec![], &mut tab, None);
        assert_eq!(checked(&one), 1);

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
        assert_eq!(checked(&focused), 1);
        assert_eq!(count_strokes(&focused, T.text), 1);

        // Projected elements disable their editors: only Remove Projection can receive focus.
        let showcase = sketchanova_doc::Project::showcase("Projected");
        let mut proj_tab = Tab::new(showcase);
        let projected_ref = proj_tab.project.pages[0]
            .sketches()
            .into_iter()
            .find_map(|v| {
                v.sketch
                    .geometry
                    .elements
                    .iter()
                    .find(|e| e.link.is_some())
                    .map(|e| ElementRef {
                        sketch: v.sketch.id,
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

        // Chosen source names in tree tools use Oxanium SemiBold.
        let active = tab.active_sketch().unwrap();
        let source = tab.project.pages[0]
            .sketches()
            .into_iter()
            .find(|v| v.sketch.name == "Construction")
            .unwrap()
            .sketch
            .id;
        let source_name = tab.project.pages[0].sketch(source).unwrap().name.clone();
        let mut pt = ProjectTool::start(&tab.project.pages[0], active).unwrap();
        let row = Item::Node(source);
        pt.click(&tab.project.pages[0], row, crate::layers::Pick::Only, &[]);
        let mut tree_tool = TreeTool::Project(pt);
        let tool_out = props_frame(&ctx, vec![], &mut tab, Some(&mut tree_tool));
        let display_family = crate::theme::display(13.).family;
        assert!(tool_out.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Text(t)
                if t.galley.text() == source_name
                    && t.galley.job.sections[0].format.font_id.family == display_family
                    && t.galley.job.sections[0].format.color == T.candidate
        )));
    }

    /// Spec 019, FR-044: the mixed state shows, and a click on the dash switches all on.
    #[test]
    fn a_profile_shows_and_changes_the_style_of_its_elements() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut tab = Tab::new(sketchanova_doc::Project::sample("Props"));
        let sketch = tab.project.pages[0].sketches()[0].sketch.id;
        let sketchanova_doc::Project { pages, ids, .. } = &mut tab.project;
        let edges = pages[0].sketch(sketch).unwrap().geometry.rows();
        let id = pages[0].create_profile(ids, sketch, &edges).unwrap();
        tab.selection = vec![ElementRef {
            sketch,
            element: id,
        }];
        let styles = |tab: &Tab| -> Vec<Style> {
            let geometry = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
            let all = edges.iter().map(|&e| geometry.element(e).unwrap());
            all.map(|e| e.style.clone()).collect()
        };
        let mixed = |out: &egui::FullOutput| {
            let mut texts = out.shapes.iter();
            texts.any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "Mixed"))
        };
        assert!(!mixed(&props_frame(&ctx, vec![], &mut tab, None)));

        let geometry = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let one = &mut geometry.element_mut(edges[1]).unwrap().style;
        (one.stroke_mm, one.construction) = (1.0, true);
        props_frame(&ctx, vec![], &mut tab, None);
        let before = styles(&tab);
        let out = props_frame(&ctx, vec![], &mut tab, None);
        assert!(mixed(&out));
        assert_eq!(styles(&tab), before, "a look changes nothing");

        // The square with the dash is the only checked box: the profile has no fill.
        let square = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill == T.selection_edge => Some(r.rect.center()),
            _ => None,
        });
        let pos = square.unwrap();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
        ] {
            props_frame(&ctx, events, &mut tab, None);
        }
        let after = styles(&tab);
        assert!(after.iter().all(|s| s.construction));
        let widths = |all: &[Style]| all.iter().map(|s| s.stroke_mm).collect::<Vec<_>>();
        assert_eq!(widths(&after), widths(&before), "only one setting changes");
    }

    /// A file can have a line that is wider than the range of the field.
    #[test]
    fn a_look_at_a_wide_line_changes_nothing_and_a_typed_value_reaches_all() {
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for (first, typed, want) in [
            (25.0, None, None),
            (1.0, Some("1"), Some(1.0)),
            (1.0, Some("12"), Some(12.0)),
        ] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::theme::fonts(&[]));
            let mut tab = Tab::new(sketchanova_doc::Project::sample("Props"));
            let sketch = tab.project.pages[0].sketches()[0].sketch.id;
            let sketchanova_doc::Project { pages, ids, .. } = &mut tab.project;
            let edges = pages[0].sketch(sketch).unwrap().geometry.rows();
            let id = pages[0].create_profile(ids, sketch, &edges).unwrap();
            let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
            geometry.element_mut(edges[0]).unwrap().style.stroke_mm = first;
            tab.selection = vec![ElementRef {
                sketch,
                element: id,
            }];
            let before = tab.project.clone();
            for _ in 0..3 {
                props_frame(&ctx, vec![], &mut tab, None);
            }
            assert_eq!(tab.project, before);
            let (Some(typed), Some(want)) = (typed, want) else {
                continue;
            };
            let out = props_frame(&ctx, vec![], &mut tab, None);
            let pos = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Mixed" => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            });
            let pos = pos.unwrap();
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            for events in [
                vec![egui::Event::PointerMoved(pos)],
                vec![button(true)],
                vec![button(false)],
                vec![],
                vec![egui::Event::Text(typed[..1].into())],
                vec![egui::Event::Text(typed[1..].into())],
                vec![key(egui::Key::Enter)],
                vec![],
            ] {
                let typing = matches!(events.first(), Some(egui::Event::Text(_)));
                props_frame(&ctx, events, &mut tab, None);
                if typing {
                    assert_eq!(tab.project, before);
                }
            }
            let geometry = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
            for e in &edges {
                assert_eq!(geometry.element(*e).unwrap().style.stroke_mm, want);
            }
        }
    }

    /// Spec 031, FR-003 and FR-014: a click on Fill changes only the circle.
    #[test]
    fn the_fill_of_a_circle_adds_no_element() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, &T);
        let mut project = sketchanova_doc::Project::new("Fill");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let sketchanova_doc::Project { pages, ids, .. } = &mut project;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let at = sketchanova_geom::Point::new(10.0, 10.0);
        let circle = geometry.add_circle(ids, at, 5.0).unwrap();
        let mut tab = Tab::new(project);
        tab.selection = vec![ElementRef {
            sketch,
            element: circle,
        }];
        let text = |out: &egui::FullOutput, label: &str| {
            out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => Some(t.visual_bounding_rect()),
                _ => None,
            })
        };
        const HINT: &str = "Construction geometry shows no fill.";
        for construction in [false, true] {
            let geometry = |tab: &mut Tab| {
                let page = &mut tab.project.pages[0];
                page.sketch_mut(sketch).unwrap().geometry.clone()
            };
            let page = &mut tab.project.pages[0];
            let g = &mut page.sketch_mut(sketch).unwrap().geometry;
            let e = g.element_mut(circle).unwrap();
            (e.fill, e.style.construction) = (None, construction);
            props_frame(&ctx, vec![], &mut tab, None);
            let out = props_frame(&ctx, vec![], &mut tab, None);
            assert_eq!(text(&out, HINT).is_some(), construction);
            // The checkbox is in the column of the stroke colour.
            let fill = text(&out, "Fill").unwrap();
            let stroke = text(&out, "Construction").unwrap();
            let pos = egui::pos2(stroke.right() + 12.0 + 8.0, fill.center().y);
            for pressed in [true, false] {
                let click = egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                props_frame(
                    &ctx,
                    vec![egui::Event::PointerMoved(pos), click],
                    &mut tab,
                    None,
                );
            }
            let g = geometry(&mut tab);
            assert_eq!(g.elements.len(), 1);
            assert_eq!(g.elements[0].fill, (!construction).then_some(FILL));
        }
    }
}
