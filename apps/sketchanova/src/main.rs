#[cfg(test)]
mod build_number;
mod preferences;

/// The application name. `eframe` makes the preferences folder from it.
const APP: &str = "SketchaNova";

fn main() -> eframe::Result {
    let mut options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(APP)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 600.0]),
        // The default macOS menu quits with no question about changes (spec 004, research D15).
        // `SketchApp` installs its own menu (spec 038).
        #[cfg(target_os = "macos")]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_default_menu(false);
        })),
        ..Default::default()
    };
    if let Some(icon) = sketchanova_ui_egui::app_icon() {
        options.viewport = options.viewport.with_icon(icon);
    }
    // Before `run_native`: `eframe` reads the preferences before it makes the application.
    options.persistence_path = preferences::prepare(eframe::storage_dir(APP));
    let temporary = options.persistence_path.clone();
    let result = eframe::run_native(
        APP,
        options,
        Box::new(|cc| {
            Ok(Box::new(sketchanova_ui_egui::SketchApp::with_system(
                &cc.egui_ctx,
                cc.storage,
                env!("SKETCHANOVA_BUILD"),
            )))
        }),
    );
    if let Some(folder) = temporary.as_deref().and_then(std::path::Path::parent) {
        // The folder is missing if the application saved nothing.
        let _ = std::fs::remove_dir_all(folder);
    }
    result
}

#[cfg(test)]
mod tests {
    /// Spec 038, FR-001: the linked list has the exact application name.
    #[test]
    fn the_macos_menu_bar_name_is_the_application_name() {
        let name = format!("<key>CFBundleName</key>\n\t<string>{}</string>", super::APP);
        assert!(include_str!("../Info.plist").contains(&name));
    }
}
