//! Colour and spacing tokens. Every colour the UI draws comes from here (SolidCraft's rule:
//! colours from theme tokens), so a light theme is one more `Tokens` value.
use egui::{Color32, CornerRadius, Stroke, Visuals};

pub struct Tokens {
    pub group_icon: Color32,
    pub sketch_icon: Color32,
    pub constraint_icon: Color32,
    pub utility_icon: Color32,
    pub geometry_icon: Color32,
    pub modify_icon: Color32,
    pub arrange_icon: Color32,
    pub insert_icon: Color32,
    pub chrome: Color32,
    pub panel: Color32,
    pub panel_raised: Color32,
    /// The edge of a card.
    pub border: Color32,
    pub border_strong: Color32,
    /// The edge of a control, and the colour of a command that comes later.
    pub border_control: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub selection_edge: Color32,
    pub accent_soft: Color32,
    pub canvas: Color32,
    pub sheet: Color32,
    pub sheet_shadow: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub axis: Color32,
    pub selection: Color32,
    pub constraint: Color32,
    /// The fill of a floating card (ribbon, side panels, view bar, menus).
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
    /// Project tool candidates (research D20) and satisfied constraints (spec 037).
    pub candidate: Color32,
    /// The row of a chosen candidate (spec 024).
    pub candidate_fill: Color32,
    /// Destructive actions and warning marks only (spec 013, FR-023), and the X that removes a
    /// row from the choice of the Project tool (spec 024, FR-019).
    pub danger: Color32,
    /// A closed lock in the layer tree. Lighter than `danger`, which has a contrast of only 2.4:1
    /// on `accent_soft` (spec 028, FR-010).
    pub locked: Color32,
    /// The fill and the edge of the reference highlight of a Layers panel box.
    pub reference_fill: Color32,
    pub reference_edge: Color32,
    /// The fill and the edge of the box under the pointer in the Layers panel.
    pub row_hover_fill: Color32,
    pub row_hover_edge: Color32,
    /// The corner radius of widgets, in points.
    pub widget_radius: u8,
}

/// The MartinMajewski.net brand values (design tokens v1.4.0), copied into the code (spec 014).
pub const DARK: Tokens = Tokens {
    group_icon: Color32::from_rgb(190, 162, 255),
    sketch_icon: Color32::from_rgb(255, 189, 133),
    constraint_icon: Color32::from_rgb(255, 144, 207),
    utility_icon: Color32::from_rgb(86, 226, 206),
    geometry_icon: Color32::from_rgb(159, 224, 255),
    modify_icon: Color32::from_rgb(210, 242, 74),
    arrange_icon: Color32::from_rgb(125, 141, 249),
    insert_icon: Color32::from_rgb(201, 148, 120),
    chrome: Color32::from_rgb(5, 7, 10),
    panel: Color32::from_rgb(15, 17, 20),
    panel_raised: Color32::from_rgb(29, 33, 38),
    border: Color32::from_rgba_unmultiplied_const(199, 238, 255, 0x2e),
    border_strong: Color32::from_rgba_unmultiplied_const(199, 238, 255, 0x66),
    border_control: Color32::from_rgb(128, 138, 147),
    text: Color32::from_rgb(243, 245, 246),
    text_dim: Color32::from_rgb(184, 192, 196),
    accent: Color32::from_rgb(61, 179, 230),
    selection_edge: Color32::from_rgb(159, 224, 255),
    accent_soft: Color32::from_rgb(17, 80, 109),
    canvas: Color32::from_rgb(5, 7, 10),
    sheet: Color32::from_rgb(250, 251, 252),
    sheet_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 90),
    grid_minor: Color32::from_rgb(232, 236, 241),
    grid_major: Color32::from_rgb(208, 215, 224),
    axis: Color32::from_rgb(170, 182, 198),
    selection: Color32::from_rgb(33, 144, 194),
    constraint: Color32::from_rgb(193, 99, 88),
    card: Color32::from_rgb(21, 24, 28),
    card_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 140),
    card_gap: 12.0,
    card_radius: 14,
    contextual: Color32::from_rgb(255, 180, 61),
    projected: Color32::from_rgb(142, 98, 214),
    lost: Color32::from_rgb(255, 51, 51),
    candidate: Color32::from_rgb(79, 213, 138),
    candidate_fill: Color32::from_rgb(18, 58, 39),
    danger: Color32::from_rgb(255, 51, 51),
    locked: Color32::from_rgb(255, 112, 112),
    reference_fill: Color32::from_rgb(11, 51, 70),
    reference_edge: Color32::from_rgb(199, 238, 255),
    row_hover_fill: Color32::from_rgb(42, 48, 55),
    row_hover_edge: Color32::from_rgb(90, 100, 110),
    widget_radius: 7,
};

/// The Arial files of the supported systems. The font stays on the system (spec 013, FR-016).
pub const ARIAL_PATHS: [&str; 3] = [
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/Library/Fonts/Arial.ttf",
    "C:\\Windows\\Fonts\\arial.ttf",
];

/// Register the embedded UI fonts and use the first readable Arial file as a fallback.
/// Oxanium uses the proportional family for missing characters.
pub fn fonts(paths: &[&str]) -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(data) = paths.iter().find_map(|p| std::fs::read(p).ok()) {
        fonts.font_data.insert(
            "Arial".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(data)),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "Arial".to_owned());
        }
    }
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("Hack".to_owned());
    let regular = "Oxanium Regular".to_owned();
    fonts.font_data.insert(
        regular.clone(),
        oxanium(include_bytes!(
            "../../../assets/fonts/oxanium/Oxanium-Regular.ttf"
        )),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, regular.clone());
    }
    let name = "Oxanium".to_owned();
    fonts.font_data.insert(
        name.clone(),
        oxanium(include_bytes!(
            "../../../assets/fonts/oxanium/Oxanium-SemiBold.ttf"
        )),
    );
    let mut list = fonts.families[&egui::FontFamily::Proportional].clone();
    list.insert(0, name);
    fonts.families.insert(display(13.).family, list);
    fonts
}

/// The Oxanium files have a line gap of 25 %, and epaint puts it below the text. The offset
/// moves the capital letters back to the centre of the line (spec 017, R1).
fn oxanium(file: &'static [u8]) -> std::sync::Arc<egui::FontData> {
    let mut data = egui::FontData::from_static(file);
    data.tweak.y_offset_factor = 0.18;
    std::sync::Arc::new(data)
}

pub fn display(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("Oxanium".into()))
}

/// Paint an active or focused control inside its existing hit area.
pub fn decorate(ui: &egui::Ui, response: &egui::Response, active: bool) {
    if !response.enabled()
        || !(active || response.has_focus())
        || !ui.is_rect_visible(response.rect)
    {
        return;
    }
    let painter = ui
        .painter()
        .with_clip_rect(response.rect.intersect(ui.clip_rect()));
    painter.extend(glow(response.rect, false));
    if response.has_focus() {
        painter.rect_stroke(
            response.rect.shrink(1.),
            3,
            Stroke::new(1., DARK.text),
            egui::StrokeKind::Inside,
        );
    }
}

/// The class colour of a command that comes later (spec 017, FR-022).
pub fn later(class: Color32) -> Color32 {
    class.gamma_multiply(0.65)
}

/// Keep the centre clear on short labels. Each band is one logical point wide.
pub fn glow(rect: egui::Rect, tab: bool) -> Vec<egui::Shape> {
    glow_shapes(rect, tab, 3.0, DARK.selection_edge, DARK.accent)
}

/// The glow of a box with a larger corner radius.
pub fn glow_rounded(rect: egui::Rect, radius: f32) -> Vec<egui::Shape> {
    glow_shapes(rect, false, radius, DARK.selection_edge, DARK.accent)
}

/// Keep the state colour inside the symbol box.
pub fn state_glow(rect: egui::Rect, colour: Color32) -> Vec<egui::Shape> {
    glow_shapes(rect, false, 3., colour, colour)
}

fn glow_shapes(
    rect: egui::Rect,
    tab: bool,
    radius: f32,
    edge: Color32,
    glow: Color32,
) -> Vec<egui::Shape> {
    let mut bands = Vec::new();
    let depth = if tab {
        6.0
    } else {
        (rect.height().min(rect.width()) * 0.2).floor().min(6.)
    };
    for i in 0..=depth as usize {
        let d = i as f32;
        let color = if i == 0 {
            edge
        } else {
            glow.gamma_multiply(0.6 * (1. - (d - 1.) / depth).powi(2))
        };
        if tab {
            let mut line = rect;
            line.min.y = rect.bottom() - 2. - d;
            if i > 0 {
                line.max.y = line.min.y + 1.;
            }
            bands.push(egui::Shape::rect_filled(line, 0, color));
        } else {
            bands.push(egui::Shape::rect_stroke(
                rect.shrink(d),
                (radius - d).max(0.),
                Stroke::new(1., color),
                egui::StrokeKind::Inside,
            ));
        }
    }
    bands
}

/// A vertical line with a steady glow of 4 points on each side (spec 020, FR-004).
pub fn line_glow(line: egui::Rect, colour: Color32) -> Vec<egui::Shape> {
    const BANDS: u8 = 4;
    let mut shapes = vec![egui::Shape::rect_filled(line, 0, colour)];
    for i in 0..BANDS {
        let d = f32::from(i);
        let colour = colour.gamma_multiply(0.4 * (1. - d / f32::from(BANDS)).powi(2));
        for x in [line.left() - d - 1., line.right() + d] {
            let band =
                egui::Rect::from_min_size(egui::pos2(x, line.top()), egui::vec2(1., line.height()));
            shapes.push(egui::Shape::rect_filled(band, 0, colour));
        }
    }
    shapes
}

/// The smallest space between a text and the edge of its control (spec 027, FR-013).
pub(crate) const TEXT_SPACE: egui::Vec2 = egui::vec2(8.0, 4.0);
/// The space between a text and the edge of a menu entry (spec 027, FR-013).
const MENU_SPACE: egui::Vec2 = egui::vec2(12.0, 6.0);

/// Gives the entries of a menu their space. Call it first in each menu, because the menu style
/// of egui has only 2 points.
pub fn menu_space(ui: &mut egui::Ui) {
    ui.spacing_mut().button_padding = MENU_SPACE;
}

/// The text of a keyboard shortcut. A space or a binding sign is between a key symbol and the
/// next part (spec 027, FR-021). egui writes the symbols of macOS with no space.
pub(crate) fn shortcut_label(ctx: &egui::Context, shortcut: &egui::KeyboardShortcut) -> String {
    space_symbols(ctx.format_shortcut(shortcut))
}

fn space_symbols(mut text: String) -> String {
    for symbol in ["⌃", "⌥", "⇧", "⌘"] {
        text = text.replace(symbol, &format!("{symbol} "));
    }
    text
}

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
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border_strong);
    v.widgets.inactive.weak_bg_fill = t.panel_raised;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, t.border_control);
    v.widgets.inactive.bg_fill = t.panel_raised;
    v.widgets.hovered.weak_bg_fill = t.panel_raised;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, t.text_dim);
    v.widgets.active.weak_bg_fill = t.accent_soft;
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        // The sizes of spec 017. The smallest corporate text size is 11 points.
        for (style, size) in [
            (egui::TextStyle::Small, 11.0),
            (egui::TextStyle::Body, 13.0),
            (egui::TextStyle::Button, 13.0),
            (egui::TextStyle::Monospace, 13.0),
        ] {
            if let Some(font) = s.text_styles.get_mut(&style) {
                font.size = size;
            }
        }
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.0);
        s.spacing.interact_size = egui::vec2(40.0, 30.0);
        s.spacing.menu_margin = egui::Margin::same(8);
        // The scroll bar does not cover the controls.
        s.spacing.scroll.floating_allocated_width = s.spacing.scroll.bar_width;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance(a: Color32, b: Color32) -> i32 {
        (0..3)
            .map(|i| (i32::from(a[i]) - i32::from(b[i])).abs())
            .sum()
    }

    /// Every pair of `colours` has a distance above `min`.
    fn all_differ(colours: &[(&str, Color32)], min: i32) {
        for (i, (na, a)) in colours.iter().enumerate() {
            for (nb, b) in &colours[i + 1..] {
                assert!(distance(*a, *b) > min, "{na} and {nb} are too near");
            }
        }
    }

    /// The brand token values of the contract (`contracts/theme-tokens.md`).
    #[test]
    fn brand_values() {
        let t = &DARK;
        let rgb = Color32::from_rgb;
        assert_eq!(t.chrome, rgb(0x05, 0x07, 0x0a));
        assert_eq!(t.panel, rgb(0x0f, 0x11, 0x14));
        assert_eq!(t.panel_raised, rgb(0x1d, 0x21, 0x26));
        assert_eq!(
            t.border,
            Color32::from_rgba_unmultiplied(0xc7, 0xee, 0xff, 0x2e)
        );
        assert_eq!(t.text, rgb(0xf3, 0xf5, 0xf6));
        assert_eq!(t.text_dim, rgb(0xb8, 0xc0, 0xc4));
        assert_eq!(t.accent, rgb(0x3d, 0xb3, 0xe6));
        assert_eq!(t.accent_soft, rgb(0x11, 0x50, 0x6d));
        assert_eq!(t.canvas, rgb(0x05, 0x07, 0x0a));
        assert_eq!(
            t.border_strong,
            Color32::from_rgba_unmultiplied(0xc7, 0xee, 0xff, 0x66)
        );
        assert_eq!(t.border_control, rgb(0x80, 0x8a, 0x93));
        assert_eq!(t.modify_icon, rgb(0xd2, 0xf2, 0x4a));
        assert_eq!(t.arrange_icon, rgb(0x7d, 0x8d, 0xf9));
        assert_eq!(t.insert_icon, rgb(0xc9, 0x94, 0x78));
        assert_eq!(t.selection, rgb(0x21, 0x90, 0xc2));
        assert_eq!(t.card, rgb(0x15, 0x18, 0x1c));
        assert_eq!(
            t.card_shadow,
            Color32::from_rgba_premultiplied(0, 0, 0, 140)
        );
        assert_eq!(t.card_radius, 14);
        assert_eq!(t.widget_radius, 7);
        assert_eq!(t.contextual, rgb(0xff, 0xb4, 0x3d));
        assert_eq!(t.lost, rgb(0xff, 0x33, 0x33));
        assert_eq!(t.candidate, rgb(0x4f, 0xd5, 0x8a));
        assert_eq!(t.danger, rgb(0xff, 0x33, 0x33));
        assert_eq!(t.reference_fill, rgb(0x0b, 0x33, 0x46));
        assert_eq!(t.reference_edge, rgb(0xc7, 0xee, 0xff));
        assert_eq!(t.row_hover_fill, rgb(0x2a, 0x30, 0x37));
        assert_eq!(t.row_hover_edge, rgb(0x5a, 0x64, 0x6e));
        // Unchanged: the sheet, its shadow, its grid and its axis (FR-024), and the tokens
        // without a brand equivalent.
        assert_eq!(t.sheet, rgb(250, 251, 252));
        assert_eq!(
            t.sheet_shadow,
            Color32::from_rgba_premultiplied(0, 0, 0, 90)
        );
        assert_eq!(t.grid_minor, rgb(232, 236, 241));
        assert_eq!(t.grid_major, rgb(208, 215, 224));
        assert_eq!(t.axis, rgb(170, 182, 198));
        assert_eq!(t.constraint, rgb(193, 99, 88));
        assert_eq!(t.projected, rgb(142, 98, 214));
        assert_eq!(t.card_gap, 12.0);
    }

    /// The looks of canvas geometry differ from each other (FR-017, SC-005).
    #[test]
    fn canvas_geometry_looks_differ() {
        let t = &DARK;
        // The construction stroke of the samples (`sketchanova_doc` sample style).
        let construction = Color32::from_rgb(214, 132, 32);
        all_differ(
            &[
                ("selection", t.selection),
                ("constraint", t.constraint),
                ("projected", t.projected),
                ("lost", t.lost),
                ("candidate", t.candidate),
                ("construction", construction),
            ],
            90,
        );
    }

    /// The highlights differ from each other and from the selection look (FR-010, FR-021).
    #[test]
    fn sketch_highlights_differ() {
        let t = &DARK;
        all_differ(
            &[
                ("panel", t.panel),
                ("panel_raised", t.panel_raised),
                ("row_hover_fill", t.row_hover_fill),
                ("reference_fill", t.reference_fill),
                ("accent_soft", t.accent_soft),
            ],
            40,
        );
        all_differ(
            &[
                ("reference_edge", t.reference_edge),
                ("row_hover_edge", t.row_hover_edge),
                ("accent", t.accent),
            ],
            90,
        );
    }

    fn luminance(c: Color32) -> f64 {
        let lin = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    /// The WCAG contrast ratio of two colours.
    fn contrast(a: Color32, b: Color32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn class_contrast() {
        let t = &DARK;
        for fill in [t.card, t.row_hover_fill] {
            assert!(contrast(t.reference_edge, fill) >= 4.5);
        }
        // The guide lines of the layer tree (spec 020, SC-006).
        for colour in [t.group_icon, t.sketch_icon, t.modify_icon] {
            assert!(contrast(colour, t.card) >= 3.0);
        }
        for colour in [t.constraint_icon, t.utility_icon, t.geometry_icon] {
            for fill in [t.card, t.panel_raised] {
                assert!(contrast(colour, fill) >= 3.);
            }
        }
        assert!(contrast(t.locked, t.candidate_fill) >= 3.0);
        assert!(contrast(t.locked, t.chrome) >= 4.5);
        for colour in [
            t.group_icon,
            t.sketch_icon,
            t.geometry_icon,
            t.modify_icon,
            t.locked,
        ] {
            for fill in [
                t.panel,
                t.card,
                t.reference_fill,
                t.row_hover_fill,
                t.accent_soft,
            ] {
                assert!(contrast(colour, fill) >= 3.0);
            }
        }
    }

    /// Edges and separators have 3:1, class icons have 4.5:1 on the card (spec 017, SC-001).
    #[test]
    fn control_contrast() {
        let t = &DARK;
        // The colours are premultiplied, so the sum with the rest of the card is the result.
        let on_card = |c: Color32| {
            let rest = 1.0 - f32::from(c.a()) / 255.0;
            let mix = |a: u8, b: u8| (f32::from(a) + f32::from(b) * rest).round() as u8;
            Color32::from_rgb(
                mix(c.r(), t.card.r()),
                mix(c.g(), t.card.g()),
                mix(c.b(), t.card.b()),
            )
        };
        for edge in [t.border_strong, t.border_control] {
            assert!(contrast(on_card(edge), t.card) >= 3.0);
        }
        assert!(contrast(t.border_control, t.card) >= 4.5);
        assert!(contrast(t.danger, t.card) >= 4.5);
        // An icon needs 3:1.
        assert!(contrast(t.danger, t.candidate_fill) >= 3.0);
        assert!(contrast(t.chrome, t.selection_edge) >= 4.5);
        for class in [t.modify_icon, t.arrange_icon, t.insert_icon] {
            assert!(contrast(class, t.card) >= 4.5);
            assert!(contrast(class, t.row_hover_fill) >= 3.0);
        }
        for class in [
            t.geometry_icon,
            t.modify_icon,
            t.constraint_icon,
            t.arrange_icon,
            t.insert_icon,
            t.utility_icon,
        ] {
            assert!(contrast(on_card(later(class)), t.card) >= 3.0);
        }
    }

    /// The capital letters are in the centre of the line (spec 017, FR-007).
    #[test]
    fn capital_letters_are_centred() {
        for (density, tolerance) in [(1.0, 1.0), (2.0, 0.5)] {
            let ctx = egui::Context::default();
            ctx.set_fonts(fonts(&[]));
            ctx.set_pixels_per_point(density);
            for _ in 0..2 {
                let mut output = ctx.run_ui(Default::default(), |ui| {
                    if ui.ctx().pixels_per_point() != density {
                        return;
                    }
                    for size in [11.0, 13.0, 14.0, 18.0] {
                        for font in [egui::FontId::proportional(size), display(size)] {
                            let text = ui.painter().layout_no_wrap("H".into(), font, DARK.text);
                            let offset = text.mesh_bounds.center().y - text.size().y / 2.0;
                            assert!(offset.abs() <= tolerance, "{size} at {density}: {offset}");
                        }
                    }
                });
                output.textures_delta.clear();
            }
        }
    }

    #[test]
    fn text_contrast() {
        let t = &DARK;
        for (name, fill) in [
            ("panel", t.panel),
            ("card", t.card),
            ("panel_raised", t.panel_raised),
            ("accent_soft", t.accent_soft),
            ("reference_fill", t.reference_fill),
            ("row_hover_fill", t.row_hover_fill),
        ] {
            for (text_name, text) in [("text", t.text), ("text_dim", t.text_dim)] {
                let ratio = contrast(text, fill);
                assert!(ratio >= 4.5, "{text_name} on {name}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn display_font_and_inner_glow() {
        let defs = fonts(&[]);
        let family = display(13.0).family;
        let names = &defs.families[&family];
        assert_eq!(names[0], "Oxanium");
        assert_eq!(names[1..], defs.families[&egui::FontFamily::Proportional]);
        assert!(defs.font_data.contains_key("Oxanium"));
        for tab in [false, true] {
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(60., 20.));
            let shapes = glow(rect, tab);
            assert!(shapes.len() > 1);
            for shape in shapes {
                let egui::Shape::Rect(r) = shape else {
                    panic!()
                };
                assert!(rect.contains_rect(r.rect));
                if tab {
                    assert!(r.rect.top() >= rect.bottom() - 8.);
                }
            }
        }
    }

    #[test]
    fn a_shortcut_has_space_between_its_parts() {
        for (text, expected) in [
            ("⇧⌘Z", "⇧ ⌘ Z"),
            ("⌘Backspace", "⌘ Backspace"),
            ("Ctrl+Shift+Z", "Ctrl+Shift+Z"),
        ] {
            assert_eq!(space_symbols(text.to_owned()), expected);
        }
    }

    #[test]
    fn focus_and_selection_share_one_edge() {
        for (active, focused, enabled, expected) in [
            (true, false, true, 1),
            (false, true, true, 1),
            (true, true, true, 1),
            (false, false, true, 0),
            (true, false, false, 0),
        ] {
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(Default::default(), |ui| {
                let response = ui.add_enabled(enabled, egui::Button::new("Profile"));
                if focused {
                    response.request_focus();
                }
                decorate(ui, &response, active);
            });
            let edges=output.shapes.iter().filter(|s| matches!(&s.shape,egui::Shape::Rect(r) if r.stroke.color==DARK.selection_edge)).count();
            output.textures_delta.clear();
            assert_eq!(edges, expected);
        }
    }

    #[test]
    fn regular_font_preserves_measurements_and_shortcuts() {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts(&[]));
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.fonts_mut(|f| {
                let face = egui::FontId::proportional(14.);
                for c in "Øä±°−●⌘⇧".chars() {
                    assert!(f.has_glyph(&face, c), "{c}");
                }
                let mut width = |s: &str| {
                    f.layout_no_wrap(s.to_owned(), face.clone(), DARK.text)
                        .size()
                        .x
                };
                assert_eq!(width("111.00"), width("888.00"));
            });
        });
        output.textures_delta.clear();
    }

    #[test]
    fn fonts_fall_back_without_arial() {
        let fonts = fonts(&["/no/such/dir/Arial.ttf", "/no/such/dir/arial.ttf"]);
        let default = egui::FontDefinitions::default();
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let names = &fonts.families[&family];
            assert_eq!(names[0], "Oxanium Regular");
            assert!(names[1..].starts_with(&default.families[&family]));
        }
        assert!(!fonts.font_data.contains_key("Arial"));
    }
}
