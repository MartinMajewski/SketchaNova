fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("SketchCraft")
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
    eframe::run_native(
        "SketchCraft",
        options,
        Box::new(|cc| {
            Ok(Box::new(sketchcraft_ui_egui::SketchApp::with_system(
                &cc.egui_ctx,
                cc.storage,
            )))
        }),
    )
}
