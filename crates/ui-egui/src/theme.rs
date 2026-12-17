//! Colour and spacing tokens. Every colour the UI draws comes from here (SolidCraft's rule:
//! colours from theme tokens), so a light theme is one more `Tokens` value.
use egui::{Color32, CornerRadius, Stroke, Visuals};

pub struct Tokens {
    pub chrome: Color32,
    pub panel: Color32,
    pub panel_raised: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub canvas: Color32,
    pub sheet: Color32,
    pub sheet_shadow: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub axis: Color32,
    pub selection: Color32,
    pub constraint: Color32,
    /// The fill of a floating card (ribbon, side panels, page strip, menus).
    pub card: Color32,
    pub card_shadow: Color32,
    /// The gap between a card and the window edge, and between two cards, in points.
    pub card_gap: f32,
    pub card_radius: u8,
    /// The mark of a contextual ribbon tab.
    pub contextual: Color32,
    /// Projected geometry on the canvas.
    pub projected: Color32,
    /// Projected geometry whose source is deleted (drawn dashed).
    pub lost: Color32,
    /// Project tool candidates (research D20).
    pub candidate: Color32,
    /// Destructive actions and warning marks only (spec 013, FR-023).
    #[allow(dead_code)]
    // Read from the Layers panel highlights (spec 013, US2); `danger` has no use yet.
    pub danger: Color32,
    /// The fill and the edge of the reference highlight of a Layers panel box.
    #[allow(dead_code)]
    // Read from the Layers panel highlights (spec 013, US2); `danger` has no use yet.
    pub reference_fill: Color32,
    #[allow(dead_code)]
    // Read from the Layers panel highlights (spec 013, US2); `danger` has no use yet.
    pub reference_edge: Color32,
    /// The fill and the edge of the box under the pointer in the Layers panel.
    #[allow(dead_code)]
    // Read from the Layers panel highlights (spec 013, US2); `danger` has no use yet.
    pub row_hover_fill: Color32,
    #[allow(dead_code)]
    // Read from the Layers panel highlights (spec 013, US2); `danger` has no use yet.
    pub row_hover_edge: Color32,
    /// The corner radius of widgets, in points.
    pub widget_radius: u8,
}

pub const DARK: Tokens = Tokens {
    chrome: Color32::from_rgb(22, 24, 28),
    panel: Color32::from_rgb(30, 33, 38),
    panel_raised: Color32::from_rgb(40, 44, 51),
    border: Color32::from_rgb(52, 57, 66),
    text: Color32::from_rgb(222, 226, 232),
    text_dim: Color32::from_rgb(136, 145, 158),
    accent: Color32::from_rgb(50, 139, 211),
    accent_soft: Color32::from_rgb(33, 62, 92),
    canvas: Color32::from_rgb(44, 47, 53),
    sheet: Color32::from_rgb(250, 251, 252),
    sheet_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 90),
    grid_minor: Color32::from_rgb(232, 236, 241),
    grid_major: Color32::from_rgb(208, 215, 224),
    axis: Color32::from_rgb(170, 182, 198),
    selection: Color32::from_rgb(50, 139, 211),
    constraint: Color32::from_rgb(193, 99, 88),
    card: Color32::from_rgb(30, 33, 38),
    card_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 110),
    card_gap: 8.0,
    card_radius: 10,
    contextual: Color32::from_rgb(214, 160, 58),
    projected: Color32::from_rgb(142, 98, 214),
    lost: Color32::from_rgb(168, 84, 84),
    candidate: Color32::from_rgb(38, 166, 154),
    danger: Color32::from_rgb(255, 51, 51),
    reference_fill: Color32::from_rgb(11, 51, 70),
    reference_edge: Color32::from_rgb(199, 238, 255),
    row_hover_fill: Color32::from_rgb(42, 48, 55),
    row_hover_edge: Color32::from_rgb(90, 100, 110),
    widget_radius: 5,
};

pub fn apply(ctx: &egui::Context, t: &Tokens) {
    let mut v = Visuals::dark();
    v.panel_fill = t.panel;
    v.extreme_bg_color = t.chrome;
    v.faint_bg_color = t.panel_raised;
    v.override_text_color = Some(t.text);
    v.hyperlink_color = t.accent;
    v.selection.bg_fill = t.accent_soft;
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.window_stroke = Stroke::new(1.0, t.border);
    // Menus and popups have the card look (FR-025).
    v.window_fill = t.card;
    v.menu_corner_radius = CornerRadius::same(t.card_radius);
    v.window_corner_radius = CornerRadius::same(t.card_radius);
    v.popup_shadow = crate::cards::shadow(t);
    let r = CornerRadius::same(t.widget_radius);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = t.panel_raised;
    v.widgets.hovered.weak_bg_fill = t.panel_raised;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = t.accent_soft;
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The candidate look differs from all other geometry looks (FR-063).
    #[test]
    fn candidate_differs_from_the_other_geometry_colours() {
        let t = &DARK;
        // The construction stroke of the samples (crates/doc/src/sample.rs).
        let construction = Color32::from_rgb(214, 132, 32);
        for other in [
            t.accent,
            t.selection,
            t.constraint,
            t.projected,
            t.lost,
            construction,
        ] {
            let d: i32 = (0..3)
                .map(|i| (i32::from(t.candidate[i]) - i32::from(other[i])).abs())
                .sum();
            assert!(d > 90, "{other:?} is too near");
        }
    }
}
