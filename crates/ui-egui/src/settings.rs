//! The settings of the application (spec 019, FR-039 and FR-040). They belong to the user and not
//! to a project.
use crate::theme::{DARK as T, decorate, display};
use egui::RichText;
use serde::{Deserialize, Serialize};

/// The location of the main menu on macOS (spec 038).
#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MainMenuMode {
    /// The menus are in the window.
    #[default]
    Integrated,
    /// The menus are in the macOS menu bar.
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Create a profile when a new line or Join closes an outline.
    pub auto_profile: bool,
    /// Connect a new element to an existing point at a click. The properties panel shows this
    /// setting for each draw tool (spec 030, FR-011).
    pub connect_points: bool,
    /// The last location that macOS showed (spec 038, FR-007).
    #[cfg(target_os = "macos")]
    pub main_menu: MainMenuMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_profile: false,
            connect_points: true,
            #[cfg(target_os = "macos")]
            main_menu: MainMenuMode::Integrated,
        }
    }
}

/// The settings window. Close, Esc or a click outside closes it. A change applies immediately.
/// `system` adds the settings of the operating system above the other settings.
pub(crate) fn window(
    ctx: &egui::Context,
    open: &mut bool,
    settings: &mut Settings,
    system: impl FnOnce(&mut egui::Ui),
) {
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
        system(ui);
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
