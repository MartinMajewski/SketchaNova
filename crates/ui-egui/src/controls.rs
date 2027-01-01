//! The controls that the egui style cannot draw (spec 017, contracts/controls.md).
use crate::layers::Item;
use crate::theme::{DARK as T, decorate, display};
use egui::{Color32, Response, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use sketchanova_doc::Id;

/// The side of the checkbox square, in points.
const BOX: f32 = 18.0;

/// The tooltip of a control whose elements have different values (spec 019, FR-044).
const MIXED_TIP: &str = "The elements have different values. A change applies to all.";

/// A checkbox. The label and the space between belong to the hit area.
pub(crate) fn checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    tri_checkbox(ui, checked, false, label)
}

/// A checkbox with a dash if `mixed`. A click on a mixed checkbox switches it on.
pub(crate) fn tri_checkbox(ui: &mut Ui, checked: &mut bool, mixed: bool, label: &str) -> Response {
    let gap = if label.is_empty() {
        0.0
    } else {
        crate::theme::TEXT_SPACE.x
    };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text = ui.painter().layout_no_wrap(label.to_owned(), font, T.text);
    let height = ui.spacing().interact_size.y;
    let width = (BOX + 2.0 * gap + text.size().x).max(height);
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if response.clicked() {
        *checked = mixed || !*checked;
        response.mark_changed();
    }
    response.widget_info(|| {
        // The accessibility data has no third state, so the name tells it.
        let name = if mixed { "Mixed" } else { label };
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *checked, name)
    });
    let square = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - BOX / 2.0),
        vec2(BOX, BOX),
    );
    let (fill, edge) = match (*checked || mixed, response.hovered()) {
        (true, false) => (T.selection_edge, T.selection_edge),
        (true, true) => (T.reference_edge, T.reference_edge),
        (false, false) => (T.chrome, T.border_control),
        (false, true) => (T.chrome, T.text_dim),
    };
    let painter = ui.painter();
    painter.rect(square, 4, fill, Stroke::new(1.5, edge), StrokeKind::Inside);
    if mixed {
        let dash = [square.left() + 4.5, square.right() - 4.5];
        painter.hline(
            dash[0]..=dash[1],
            square.center().y,
            Stroke::new(2.0, T.chrome),
        );
    } else if *checked {
        let at = |x: f32, y: f32| square.min + vec2(x, y);
        let mark = vec![at(4.5, 9.5), at(7.5, 12.5), at(13.5, 6.0)];
        painter.line(mark, Stroke::new(2.0, T.chrome));
    }
    let top = rect.center().y - text.size().y / 2.0;
    painter.galley(egui::pos2(square.right() + gap, top), text, T.text);
    let mut focus = response.clone();
    focus.rect = square;
    decorate(ui, &focus, false);
    if mixed {
        response = response.on_hover_text(MIXED_TIP);
    }
    response
}

/// A colour with an edge, so that a dark colour is visible on the card.
pub(crate) fn colour(ui: &mut Ui, value: &mut [u8; 4]) -> Response {
    // egui rounds a transparent colour in each frame. Only a change of the user is an edit.
    let mut new = *value;
    let response = ui.color_edit_button_srgba_unmultiplied(&mut new);
    if response.changed() {
        *value = new;
    }
    let edge = Stroke::new(1.0, T.border_control);
    ui.painter()
        .rect_stroke(response.rect, 6, edge, StrokeKind::Inside);
    decorate(ui, &response, false);
    response
}

/// The colour index of the four quads (top left, top right, bottom left, bottom right) for
/// `count` different colours. Adjacent quads always differ.
const fn quads(count: usize) -> [usize; 4] {
    match count {
        0 | 1 => [0; 4],
        2 => [0, 1, 1, 0],
        3 => [0, 1, 2, 0],
        _ => [0, 1, 2, 3],
    }
}

/// A colour field. `colours`: the different colours of the elements, `value` first. Two or more
/// show as four quads.
pub(crate) fn mixed_colour(ui: &mut Ui, value: &mut [u8; 4], colours: &[[u8; 4]]) -> Response {
    let response = colour(ui, value);
    if colours.len() < 2 {
        return response;
    }
    let field = response.rect.shrink(1.0);
    let corners = [
        (
            field.left_top(),
            egui::CornerRadius {
                nw: 5,
                ..Default::default()
            },
        ),
        (
            field.right_top(),
            egui::CornerRadius {
                ne: 5,
                ..Default::default()
            },
        ),
        (
            field.left_bottom(),
            egui::CornerRadius {
                sw: 5,
                ..Default::default()
            },
        ),
        (
            field.right_bottom(),
            egui::CornerRadius {
                se: 5,
                ..Default::default()
            },
        ),
    ];
    for ((corner, radius), index) in corners.into_iter().zip(quads(colours.len())) {
        if let Some(&[r, g, b, a]) = colours.get(index) {
            let quad = egui::Rect::from_two_pos(corner, field.center());
            let color = Color32::from_rgba_unmultiplied(r, g, b, a);
            ui.painter().rect_filled(quad, radius, color);
        }
    }
    response.on_hover_text(MIXED_TIP)
}

/// The width of a line in mm, or "Mixed". True if the user gave a value.
pub(crate) fn line_width(ui: &mut Ui, value: &mut f32, mixed: bool) -> bool {
    const RANGE: std::ops::RangeInclusive<f32> = 0.0..=20.0;
    // A file can have a wider line. The field must not change it without an input.
    let field = |value| {
        egui::DragValue::new(value)
            .speed(0.01)
            .range(RANGE)
            .clamp_existing_to_range(false)
    };
    let old = *value;
    if !mixed {
        let (response, cancelled) = edit_number(ui, field(value).suffix(" mm"));
        if cancelled {
            *value = old;
        }
        return response.changed() && !cancelled;
    }
    // The first element can have the typed value already. Then the field reports no change.
    let typed = std::cell::Cell::new(None);
    let mut shown = *value;
    let (response, cancelled) = edit_number(
        ui,
        field(&mut shown)
            .custom_formatter(|_, _| "Mixed".to_owned())
            .custom_parser(|text| {
                let text = text.trim().trim_end_matches("mm").trim().replace(',', ".");
                let number = text.parse::<f64>().ok().filter(|n| n.is_finite());
                typed.set(number.or(typed.get()));
                number
            }),
    );
    let changed = !cancelled && (response.changed() || typed.get().is_some());
    if changed {
        *value = typed.get().map_or(shown, |n| n as f32);
        *value = value.clamp(*RANGE.start(), *RANGE.end());
    }
    response.on_hover_text(MIXED_TIP);
    changed
}

/// The one main action of a panel (FR-005).
pub(crate) fn main_button(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    let fills = [T.selection_edge, T.reference_edge, T.accent];
    filled(ui, enabled, text, fills, None, T.chrome)
}

/// An action that removes content or changes.
pub(crate) fn danger_button(ui: &mut Ui, text: &str) -> Response {
    filled(ui, true, text, [T.card; 3], Some(T.danger), T.danger)
}

/// `fills`: at rest, under the pointer, pressed.
fn filled(
    ui: &mut Ui,
    enabled: bool,
    text: &str,
    fills: [Color32; 3],
    edge: Option<Color32>,
    color: Color32,
) -> Response {
    let size = egui::TextStyle::Button.resolve(ui.style()).size;
    let response = ui
        .scope(|ui| {
            let w = &mut ui.visuals_mut().widgets;
            for (state, fill) in [&mut w.inactive, &mut w.hovered, &mut w.active]
                .into_iter()
                .zip(fills)
            {
                state.weak_bg_fill = fill;
                state.bg_stroke = Stroke::new(1.0, edge.unwrap_or(fill));
            }
            let text = RichText::new(text).font(display(size)).color(color);
            ui.add_enabled(enabled, egui::Button::new(text).min_size(vec2(0.0, 32.0)))
        })
        .inner;
    decorate(ui, &response, false);
    response
}

/// An optional lock beside a value.
pub(crate) struct ValueLock<'a> {
    pub locked: &'a mut bool,
    pub flash: bool,
    pub reveal: bool,
    pub name: &'static str,
}

pub(crate) fn value_row(
    ui: &mut Ui,
    lock: Option<ValueLock<'_>>,
    field: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let Some(lock) = lock else { return field(ui) };
    ui.horizontal(|ui| {
        let response = field(ui);
        // The text field hides the unit. Keep the lock at its position during the edit.
        let key = response.id.with("width with unit");
        if response.has_focus() {
            if let Some(width) = ui.data(|d| d.get_temp::<f32>(key)) {
                ui.add_space((width - response.rect.width()).max(0.));
            }
        } else {
            ui.data_mut(|d| d.insert_temp(key, response.rect.width()));
        }
        use crate::scene_tree_icons::{self, Role};
        let (icon, action, detail) = if *lock.locked {
            (Role::ValueLock, "Unlock", "A drag can change the value.")
        } else {
            (
                Role::ValueOpen,
                "Lock",
                "Only a direct input can change the value.",
            )
        };
        let title = format!("{action} the {}", lock.name);
        let button = ui
            .add(
                egui::Button::new("")
                    .min_size(egui::Vec2::splat(24.))
                    .selected(lock.flash),
            )
            .on_hover_text(format!("{title}\n{detail}"));
        button
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &title));
        if let Some(handle) = icon.texture(ui.ctx()) {
            scene_tree_icons::paint(
                ui.painter(),
                egui::Rect::from_center_size(button.rect.center(), egui::Vec2::splat(18.)),
                &handle,
                if lock.flash { T.accent } else { T.text },
            );
        }
        if lock.reveal && !ui.clip_rect().contains_rect(button.rect) {
            button.scroll_to_me(Some(egui::Align::Center));
        }
        if button.clicked() {
            *lock.locked = !*lock.locked;
        }
        response
    })
    .inner
}

/// A number field with the look of a text field.
pub(crate) fn number(ui: &mut Ui, value: egui::DragValue<'_>) -> Response {
    let response = ui
        .scope(|ui| {
            let w = &mut ui.visuals_mut().widgets;
            w.inactive.weak_bg_fill = T.chrome;
            w.hovered.weak_bg_fill = T.chrome;
            ui.add(value)
        })
        .inner;
    decorate(ui, &response, false);
    response
}

/// Only a number field needs a separate frame to apply its text.
pub(crate) fn focused_number(ctx: &egui::Context) -> Option<egui::Response> {
    let id = ctx.memory(egui::Memory::focused)?;
    let number = ctx.data(|d| d.get_temp::<egui::Id>(egui::Id::unique("focused number")));
    ctx.read_response(id).filter(|_| number == Some(id))
}

/// After Escape, egui can submit the text again on the next frame.
/// Ignore both results, also for a field with its own parser.
pub(crate) fn edit_number(ui: &mut Ui, value: egui::DragValue<'_>) -> (Response, bool) {
    let response = number(ui, value.update_while_editing(false));
    if response.has_focus() {
        ui.data_mut(|d| d.insert_temp(egui::Id::unique("focused number"), response.id));
    }
    let key = response.id.with("cancel number");
    let frame = ui.ctx().cumulative_frame_nr();
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui.data_mut(|d| d.insert_temp(key, frame));
    }
    let cancelled = ui.data(|d| d.get_temp::<u64>(key).is_some_and(|f| frame <= f + 1));
    (response, cancelled)
}

/// Gives all entries of a context menu the frame of a button (spec 025, FR-005d). The menu style
/// of egui has no frame at rest, so an entry looks like a label.
pub(crate) fn menu_buttons(ui: &mut Ui) {
    crate::theme::menu_space(ui);
    ui.spacing_mut().item_spacing.y = 6.0;
    let widgets = &mut ui.visuals_mut().widgets;
    for (state, fill, edge) in [
        (&mut widgets.inactive, T.panel_raised, T.border_control),
        (&mut widgets.hovered, T.row_hover_fill, T.accent),
        (&mut widgets.active, T.row_hover_fill, T.accent),
    ] {
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, edge);
    }
}

/// The Rename row of a context menu. `why` is the reason if it is disabled. True after a click.
pub(crate) fn rename_entry(ui: &mut Ui, shortcut: Option<&str>, why: Option<&str>) -> bool {
    let icon = crate::scene_tree_icons::Role::Rename.atom(ui, None);
    let mut entry = egui::Button::new((icon, "Rename"));
    if let Some(shortcut) = shortcut {
        entry = entry.shortcut_text(shortcut);
    }
    let response = ui
        .add_enabled(why.is_none(), entry)
        .on_disabled_hover_text(why.unwrap_or_default());
    decorate(ui, &response, false);
    response.clicked()
}

/// An edit of a name (spec 021, FR-018 to FR-021). The text goes directly into the project, so
/// the tree and the properties panel always show the same name.
#[derive(Clone, Debug)]
pub(crate) struct NameEdit {
    pub page: Id,
    /// The page itself is `Item::Node` with the id of the page.
    pub item: Item,
    /// The name before the edit. Esc and an empty name restore it.
    pub before: String,
    /// The field is in the row of the tree or on the page tab, not in the properties panel.
    pub in_tree: bool,
    /// The field gets the focus and selects its text in the next frame.
    pub start: bool,
    /// A panel showed the field in this frame. If not, the application ends the edit.
    pub seen: bool,
}

impl NameEdit {
    /// The end of the edit: no spaces at the ends, and the old name for an empty one.
    pub fn end(&self, name: &mut String) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            name.clone_from(&self.before);
        } else if trimmed.len() != name.len() {
            *name = trimmed.to_owned();
        }
    }
}

/// The text field for a name. `edit` keeps the old name while the field has the focus.
pub(crate) fn name_field(
    ui: &mut Ui,
    name: &mut String,
    page: Id,
    item: Item,
    in_tree: bool,
    edit: &mut Option<NameEdit>,
) -> Response {
    let before = name.clone();
    // The identity contains the item: a different item never gets the cursor of this one.
    let id = egui::Id::unique(("name_field", in_tree, format!("{item:?}")));
    let mut output = egui::TextEdit::singleline(name)
        .id(id)
        .align(egui::Align2::LEFT_CENTER)
        .desired_width(if in_tree {
            // Keep the frame and its glow away from the count.
            ui.available_width() - 6.0
        } else {
            ui.spacing().text_edit_width
        })
        .show(ui);
    let response = output.response.response.clone();
    decorate(ui, &response, false);
    let own = |e: &NameEdit| (e.page, e.item, e.in_tree) == (page, item, in_tree);
    match edit.as_mut().filter(|e| own(e)) {
        Some(e) if e.start => {
            e.start = false;
            e.seen = true;
            response.request_focus();
            let all = egui::text::CCursorRange::select_all(&output.galley);
            output.state.cursor.set_char_range(Some(all));
            output.state.store(ui.ctx(), id);
        }
        Some(e) if response.has_focus() => e.seen = true,
        Some(e) => {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                name.clone_from(&e.before);
            } else {
                e.end(name);
            }
            *edit = None;
        }
        None if response.has_focus() => {
            *edit = Some(NameEdit {
                page,
                item,
                before,
                in_tree,
                start: false,
                seen: true,
            });
        }
        None => {}
    }
    response
}

/// Exclusive values in one frame, so that they look like one setting (FR-006). The tooltip
/// shows on each value.
pub(crate) fn value_group<V: PartialEq + Copy>(
    ui: &mut Ui,
    value: &mut V,
    values: &[(V, &str)],
    tip: &str,
) {
    egui::Frame::new()
        .fill(T.chrome)
        .stroke(Stroke::new(1.0, T.border_control))
        .corner_radius(T.widget_radius)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().interact_size.y -= 2.0;
            ui.horizontal(|ui| {
                for &(v, name) in values {
                    let response = ui.selectable_value(value, v, name).on_hover_text(tip);
                    decorate(ui, &response, *value == v);
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_to_four_colours_show_and_adjacent_quads_differ() {
        for count in 2..7 {
            let [a, b, c, d] = quads(count);
            assert!(a != b && a != c && b != d && c != d, "{count}");
            let shown = std::collections::BTreeSet::from([a, b, c, d]);
            assert_eq!(shown.len(), count.min(4));
        }
    }

    #[test]
    fn a_dark_colour_has_a_visible_edge() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, &T);
        let mut rect = egui::Rect::NOTHING;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            rect = colour(ui, &mut [0, 0, 0, 255]).rect;
        });
        output.textures_delta.clear();
        assert!(output.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Rect(r) if r.rect == rect && r.stroke.color == T.border_control
        )));
    }

    fn frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        add: impl FnMut(&mut Ui),
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, add);
        out.textures_delta.clear();
        out
    }

    #[test]
    fn a_hidden_lock_keeps_the_layout_and_a_visible_lock_accepts_the_keyboard() {
        let ctx = egui::Context::default();
        let layout = |wrap: bool| {
            let mut rects = [egui::Rect::NOTHING; 2];
            frame(&ctx, vec![], |ui| {
                let field = |ui: &mut Ui| number(ui, egui::DragValue::new(&mut 20.));
                rects[0] = if wrap {
                    value_row(ui, None, field)
                } else {
                    field(ui)
                }
                .rect;
                rects[1] = ui.label("Next").rect;
            });
            rects
        };
        assert_eq!(layout(false), layout(true));
        let mut locked = false;
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![],
            vec![key(egui::Key::Tab)],
            vec![key(egui::Key::Enter)],
        ] {
            frame(&ctx, events, |ui| {
                value_row(
                    ui,
                    Some(ValueLock {
                        locked: &mut locked,
                        flash: false,
                        reveal: false,
                        name: "diameter",
                    }),
                    |ui| ui.label("Diameter"),
                );
            });
        }
        assert!(locked);
    }

    #[test]
    fn a_click_on_the_label_changes_the_checkbox() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut on = false;
        let mut rect = egui::Rect::NOTHING;
        let draw = |on: &mut bool, rect: &mut egui::Rect, events| {
            frame(&ctx, events, |ui| {
                *rect = checkbox(ui, on, "Hidden sketches").rect;
            })
        };
        let off = draw(&mut on, &mut rect, vec![]);
        let filled = |out: &egui::FullOutput| {
            out.shapes.iter().any(|s| {
                matches!(&s.shape, egui::Shape::Rect(r) if r.fill == T.selection_edge
                    || r.fill == T.reference_edge)
            })
        };
        let edged = off.shapes.iter().any(
            |s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == T.border_control),
        );
        assert!(edged && !filled(&off));
        let pos = rect.right_center() - vec2(4.0, 0.0);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        draw(&mut on, &mut rect, vec![egui::Event::PointerMoved(pos)]);
        draw(&mut on, &mut rect, vec![button(true)]);
        let out = draw(&mut on, &mut rect, vec![button(false)]);
        assert!(on && filled(&out));
    }

    #[test]
    fn only_the_main_button_has_the_main_fill() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let out = frame(&ctx, vec![], |ui| {
            main_button(ui, true, "Export…");
            let _ = ui.button("Cancel");
            danger_button(ui, "Delete");
        });
        let rects = |test: fn(&egui::epaint::RectShape) -> bool| {
            out.shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if test(r)))
                .count()
        };
        assert_eq!(rects(|r| r.fill == T.selection_edge), 1);
        assert_eq!(rects(|r| r.stroke.color == T.border_control), 1);
        assert_eq!(rects(|r| r.stroke.color == T.danger), 1);
    }
}
