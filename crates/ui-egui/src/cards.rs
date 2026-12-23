//! The floating cards on the canvas (FR-019 to FR-025): positions, frame and side card header.
use crate::theme::{DARK as T, Tokens};
use egui::{Frame, Margin, Rect, pos2};

/// The outer rectangles of the cards, and the canvas space that no card covers.
#[derive(Debug, PartialEq)]
pub struct CardRects {
    pub workspace: Rect,
    pub ribbon: Rect,
    /// The maximum rectangle of a side card. The card height agrees with its content.
    pub layers: Rect,
    pub properties: Rect,
    pub strip: Rect,
    /// The canvas space between the cards.
    pub clear: Rect,
}

/// All cards have the distance `gap` to the screen edges and to the adjacent cards.
pub fn card_layout(
    screen: Rect,
    ribbon_height: f32,
    strip_height: f32,
    workspace_width: f32,
    side_widths: [f32; 2],
    gap: f32,
) -> CardRects {
    let (l, r) = (screen.left() + gap, screen.right() - gap);
    let top = screen.top() + gap;
    let ribbon_bottom = top + ribbon_height;
    let strip_top = screen.bottom() - gap - strip_height;
    let side_top = ribbon_bottom + gap;
    let side_bottom = (strip_top - gap).max(side_top);
    let workspace = Rect::from_min_max(pos2(l, top), pos2(l + workspace_width, ribbon_bottom));
    CardRects {
        workspace,
        ribbon: Rect::from_min_max(pos2(workspace.right() + gap, top), pos2(r, ribbon_bottom)),
        layers: Rect::from_min_max(pos2(l, side_top), pos2(l + side_widths[0], side_bottom)),
        properties: Rect::from_min_max(pos2(r - side_widths[1], side_top), pos2(r, side_bottom)),
        strip: Rect::from_min_max(pos2(l, strip_top), pos2(r, strip_top + strip_height)),
        clear: Rect::from_min_max(
            pos2(l + side_widths[0], ribbon_bottom),
            pos2(r - side_widths[1], strip_top),
        ),
    }
}

/// The frame of all cards, menus and popups (FR-020, FR-025).
pub fn card_frame() -> Frame {
    Frame::new()
        .fill(T.card)
        .corner_radius(T.card_radius)
        .stroke(egui::Stroke::new(1.0, T.border))
        .shadow(shadow(&T))
        .inner_margin(Margin::same(CARD_MARGIN - 1))
}

/// The distance between the card edge and the content. It includes the border of one point.
pub const CARD_MARGIN: i8 = 12;

/// The standard width of the Layers card, and the width of the Properties card.
pub const LAYERS_WIDTH: f32 = 272.0;
pub const PROPERTIES_WIDTH: f32 = 292.0;
const LAYERS_LIMITS: std::ops::RangeInclusive<f32> = 240.0..=560.0;
/// The smallest width of the canvas between the side cards.
const CANVAS_WIDTH: f32 = 240.0;
/// The hit area of the card edge, inside and outside the card. The gap has no space for more.
const EDGE: [f32; 2] = [2.0, 10.0];

/// The width of the Layers card from the preferences. A missing or invalid value gives the
/// standard width (spec 021, FR-023).
pub fn saved_layers_width(saved: Option<f32>) -> f32 {
    saved
        .filter(|width| LAYERS_LIMITS.contains(width))
        .unwrap_or(LAYERS_WIDTH)
}

/// The width that the window permits. The selected width stays and returns in a larger window.
pub fn used_layers_width(selected: f32, window: f32) -> f32 {
    let space = window - 2.0 * T.card_gap - PROPERTIES_WIDTH - CANVAS_WIDTH;
    selected
        .min(space)
        .clamp(*LAYERS_LIMITS.start(), *LAYERS_LIMITS.end())
}

/// The right edge of the Layers card. A drag gives the new width (spec 021, FR-022). The area is
/// above the canvas, so the canvas does not get the drag.
pub fn layers_edge(ctx: &egui::Context, card: Rect) -> Option<f32> {
    let rect = Rect::from_x_y_ranges(
        card.right() - EDGE[0]..=card.right() + EDGE[1],
        card.y_range(),
    );
    let area = egui::Area::new(egui::Id::unique("layers_edge"))
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            let (_, response) = ui.allocate_exact_size(rect.size(), egui::Sense::drag());
            response.on_hover_and_drag_cursor(egui::CursorIcon::ResizeHorizontal)
        });
    let response = area.inner;
    if response.hovered() || response.dragged() {
        let round = f32::from(T.card_radius);
        ctx.layer_painter(area.response.layer_id).vline(
            card.right() - 1.0,
            card.top() + round..=card.bottom() - round,
            egui::Stroke::new(2.0, T.accent),
        );
    }
    // The distance between the press and the edge stays the same during the drag.
    let id = response.id;
    let pointer = response.interact_pointer_pos()?;
    if response.drag_started() {
        let origin = ctx.input(|i| i.pointer.press_origin()).unwrap_or(pointer);
        ctx.data_mut(|d| d.insert_temp(id, card.right() - origin.x));
    }
    let offset: f32 = ctx.data(|d| d.get_temp(id))?;
    response
        .dragged()
        .then_some(pointer.x + offset - card.left())
}

pub fn shadow(t: &Tokens) -> egui::Shadow {
    egui::Shadow {
        offset: [0, 3],
        blur: 14,
        spread: 0,
        color: t.card_shadow,
    }
}

/// The title of a side card, and its commands at the right end (spec 021, FR-025).
pub fn side_header(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title.to_uppercase())
                .font(crate::theme::display(12.))
                .extra_letter_spacing(1.5)
                .color(T.reference_edge),
        );
        ui.add_space(2.);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            add(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_row_has_no_grip_mark() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            side_header(ui, "Title", |_| {});
        });
        output.textures_delta.clear();
        let mesh = |entry: &egui::epaint::ClippedShape| matches!(entry.shape, egui::Shape::Mesh(_));
        assert!(!output.shapes.iter().any(mesh));
        assert!(output.shapes.iter().any(|entry| matches!(
            &entry.shape,
            egui::Shape::Text(t)
                if t.galley.text() == "TITLE"
                    && t.galley.job.sections[0].format.font_id == crate::theme::display(12.)
                    && t.galley.job.sections[0].format.extra_letter_spacing == 1.5
                    && t.galley.job.sections[0].format.color == T.reference_edge
        )));
    }

    #[test]
    fn the_layers_width_has_limits_and_keeps_space_for_the_canvas() {
        for bad in [
            None,
            Some(f32::NAN),
            Some(f32::INFINITY),
            Some(-5.0),
            Some(239.0),
            Some(561.0),
        ] {
            assert_eq!(saved_layers_width(bad), LAYERS_WIDTH, "{bad:?}");
        }
        assert_eq!(saved_layers_width(Some(400.0)), 400.0);
        // The smallest window: 960 − 24 − 292 − 240 points.
        assert_eq!(used_layers_width(560.0, 960.0), 404.0);
        assert_eq!(used_layers_width(300.0, 960.0), 300.0);
        assert_eq!(used_layers_width(9_000.0, 3_000.0), 560.0);
        // A window that is too small for all cards still gives the smallest width.
        assert_eq!(used_layers_width(300.0, 100.0), 240.0);
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(960.0, 600.0));
        let sides = [used_layers_width(560.0, 960.0), PROPERTIES_WIDTH];
        let c = card_layout(screen, 90.0, 36.0, 120.0, sides, T.card_gap);
        assert_eq!(c.clear.width(), 240.0);
    }

    #[test]
    fn gaps_are_equal() {
        let screen = Rect::from_min_size(pos2(0.0, 34.0), egui::vec2(1200.0, 766.0));
        let c = card_layout(screen, 90.0, 36.0, 120.0, [260.0, 280.0], 8.0);
        // The gap to the window edges.
        assert_eq!(c.workspace.min, pos2(8.0, 42.0));
        assert_eq!(c.ribbon.right(), 1192.0);
        assert_eq!(c.strip.bottom(), 792.0);
        // The gap between the cards.
        assert_eq!(c.ribbon.left() - c.workspace.right(), 8.0);
        assert_eq!(c.workspace.height(), c.ribbon.height());
        assert_eq!(c.layers.top() - c.ribbon.bottom(), 8.0);
        assert_eq!(c.strip.top() - c.layers.bottom(), 8.0);
        assert_eq!(c.properties.right(), 1192.0);
        assert_eq!(c.properties.top(), c.layers.top());
    }

    #[test]
    fn side_card_height_is_the_space_between_ribbon_and_strip() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(960.0, 600.0));
        let c = card_layout(screen, 90.0, 36.0, 120.0, [260.0, 280.0], 8.0);
        assert_eq!(
            c.layers.height(),
            600.0 - 8.0 - 90.0 - 8.0 - 8.0 - 36.0 - 8.0
        );
        assert_eq!(c.layers.height(), c.properties.height());
    }

    #[test]
    fn small_screen_gives_no_negative_height() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(400.0, 100.0));
        let c = card_layout(screen, 90.0, 36.0, 120.0, [260.0, 280.0], 8.0);
        assert!(c.layers.height() >= 0.0);
    }
}
