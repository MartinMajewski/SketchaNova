//! The settings of the application (spec 019, FR-039 and FR-040). They belong to the user and not
//! to a project.
use crate::theme::{DARK as T, decorate, display};
use egui::RichText;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Create a profile when a new line or Join closes an outline.
    pub auto_profile: bool,
    /// Connect a new element to an existing point at a click. The properties panel shows this
    /// setting for each draw tool (spec 030, FR-011).
    pub connect_points: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_profile: false,
            connect_points: true,
        }
    }
}

/// The settings window. Close, Esc or a click outside closes it. A change applies immediately.
pub(crate) fn window(ctx: &egui::Context, open: &mut bool, settings: &mut Settings) {
    if !*open {
        return;
    }
    let response = egui::Modal::new(egui::Id::unique("settings")).show(ctx, |ui| {
        ui.set_width(380.0);
        let size = egui::TextStyle::Heading.resolve(ui.style()).size;
        ui.label(
            RichText::new("Settings")
                .font(display(size))
                .color(T.reference_edge),
        );
        crate::heading(ui, "Drawing");
        let label = "Create a profile when an outline closes";
        let text = "If a new line or Join closes an outline, SketchaNova creates a profile without \
                   a fill. Existing outlines do not change.";
        crate::controls::checkbox(ui, &mut settings.auto_profile, label);
        ui.label(RichText::new(text).small().color(T.text_dim));
        ui.add_space(16.0);
        let close = ui.button("Close");
        decorate(ui, &close, false);
        close.clicked()
    });
    if response.inner || response.should_close() {
        *open = false;
    }
}
