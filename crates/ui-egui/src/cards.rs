//! The floating cards on the canvas (FR-019 to FR-025): positions, frame and side card header.
use crate::scene_tree_icons::Role;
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

pub fn shadow(t: &Tokens) -> egui::Shadow {
    egui::Shadow {
        offset: [0, 3],
        blur: 14,
        spread: 0,
        color: t.card_shadow,
    }
}

/// The title of a side card and a grip mark. In this feature, the grip mark has no function (FR-023).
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
            if let Some(handle) = Role::Grip.texture(ui.ctx()) {
                let (rect, response) =
                    ui.allocate_exact_size(egui::Vec2::splat(28.0), egui::Sense::hover());
                let icon = egui::Vec2::splat(crate::scene_tree_icons::SIZE);
                let rect = Rect::from_center_size(rect.center(), icon);
                crate::scene_tree_icons::paint(ui.painter(), rect, &handle, T.text_dim);
                response.on_hover_text("Move, collapse and detach come in a later version.");
            }
            add(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_handle_is_an_icon() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            side_header(ui, "Title", |_| {});
        });
        output.textures_delta.clear();
        let grip = Role::Grip.texture(&ctx).map(|handle| handle.id());
        let mut images = 0;
        for shape in &output.shapes {
            match &shape.shape {
                egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == grip => images += 1,
                egui::Shape::Text(text) => assert_ne!(text.galley.text(), "⠿"),
                _ => {}
            }
        }
        assert_eq!(images, 1);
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
    fn grip_hover_adds_no_glow() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut grip_pos = egui::Pos2::ZERO;
        let mut first = ctx.run_ui(egui::RawInput::default(), |ui| {
            side_header(ui, "Properties", |_| {});
        });
        first.textures_delta.clear();
        let grip = Role::Grip.texture(&ctx).map(|handle| handle.id());
        for shape in &first.shapes {
            if let egui::Shape::Mesh(mesh) = &shape.shape
                && Some(mesh.texture_id) == grip
            {
                grip_pos = mesh.calc_bounds().center();
            }
        }
        let mut hovered = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::PointerMoved(grip_pos)],
                ..Default::default()
            },
            |ui| {
                side_header(ui, "Properties", |_| {});
            },
        );
        hovered.textures_delta.clear();
        assert!(!hovered.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Rect(r) if r.stroke.color == T.selection_edge
        )));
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
