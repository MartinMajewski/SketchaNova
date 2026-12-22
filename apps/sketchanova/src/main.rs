mod preferences;

/// The application name. `eframe` makes the preferences folder from it.
const APP: &str = "SketchaNova";

fn main() -> eframe::Result {
    let mut options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(APP)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 600.0]),
        // The macOS system menu quits with no question about changes (spec 004, research D15).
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
    if let (Some(old), Some(new)) = (eframe::storage_dir("SketchCraft"), eframe::storage_dir(APP))
        && let Err(e) = preferences::take_old(&old, &new)
    {
        eprintln!(
            "SketchaNova cannot copy the SketchCraft preferences: {e}. \
             It uses standard settings. The next start tries again."
        );
        // Without this, `eframe` makes the new file, and no later start copies the old one.
        let name = format!("sketchanova-{}.ron", std::process::id());
        options.persistence_path = Some(std::env::temp_dir().join(name));
    }
    eframe::run_native(
        APP,
        options,
        Box::new(|cc| {
            Ok(Box::new(sketchanova_ui_egui::SketchApp::with_system(
                &cc.egui_ctx,
                cc.storage,
            )))
        }),
    )
}
