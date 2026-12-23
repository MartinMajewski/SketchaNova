//! The SVG export in the properties panel (`specs/016-svg-export/contracts/export-panel.md`).
//! A worker thread writes a copy of the page, so the application continues to react.
use crate::controls::{checkbox, main_button, value_group};
use crate::properties::{Ask, length};
use crate::{heading, theme, theme::DARK as T, with_extension};
use egui::{Grid, RichText};
use sketchanova_doc::{Page, Project};
use sketchanova_geom::Unit;
use sketchanova_io::FileError;
use sketchanova_io::svg::{self, Area, SvgOptions};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

/// The label of the ribbon command.
pub const SVG: &str = "SVG";

// The tooltip texts of the option table in the specification (FR-019).
const CONSTRUCTION: &str = "Construction geometry only helps you to draw. If you include it, the file contains it as dashed lines. A laser would cut or engrave these lines as part of the workpiece.";
const HIDDEN: &str = "Include sketches and elements that are hidden on the canvas. They stay hidden in the file, and you can show them in Inkscape, for example. Caution: some laser programs ignore the hidden state and cut this geometry.";
const PROJECTED: &str = "Projected geometry is a copy of geometry from a different sketch. The file usually contains the source already. If you include projected geometry, the same line appears two or more times in the file, exactly on top of itself. Example: a laser cuts or engraves this line two times. This burns the edge, makes the cut wider and takes more time. Include it only if you use each sketch separately, or if the source sketch is hidden or deleted.";
const FILLS: &str = "Include the fill colours of closed shapes. Example: many laser programs engrave a filled area line by line and do not only cut its outline. Set this option to off for a file that you only want to cut.";
const AREA: &str = "Page: the file has the size of the page, and all positions on the page stay the same. Geometry outside the page stays in the file, but a viewer does not show it. Drawing: the file fits tightly around the exported geometry, plus the margin. The scale is 1:1 in the two cases.";
const MARGIN: &str =
    "The empty space between the exported geometry and the edge of the file, on all four sides.";
const LINES: &str = "As drawn: each line keeps its width from the drawing. Hairline: all lines are 0.01 mm wide and keep their colours. Many laser programs cut only very thin lines and engrave thicker lines. Hairlines are almost invisible on a screen.";

/// One setting with its label and its values. The tooltip shows on all of them (FR-019).
fn choice<V: PartialEq + Copy>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut V,
    values: [(V, &str); 2],
    tip: &str,
) {
    ui.label(label).on_hover_text(tip);
    value_group(ui, value, &values, tip);
    ui.end_row();
}

fn options(ui: &mut egui::Ui, o: &mut SvgOptions, unit: Unit) {
    heading(ui, "Content");
    for (value, label, tip) in [
        (&mut o.construction, "Construction geometry", CONSTRUCTION),
        (&mut o.hidden, "Hidden sketches", HIDDEN),
        (&mut o.projected, "Projected geometry", PROJECTED),
        (&mut o.fills, "Fills", FILLS),
    ] {
        checkbox(ui, value, label).on_hover_text(tip);
    }
    heading(ui, "Output");
    Grid::new("svg_output")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            let areas = [(Area::Page, "Page"), (Area::Drawing, "Drawing")];
            choice(ui, "Area", &mut o.area, areas, AREA);
            if o.area == Area::Drawing {
                ui.label("Margin").on_hover_text(MARGIN);
                length(ui, &mut o.margin_mm, unit).on_hover_text(MARGIN);
                o.margin_mm = o.margin_mm.max(0.0);
                ui.end_row();
            }
            let lines = [(false, "As drawn"), (true, "Hairline")];
            choice(ui, "Lines", &mut o.hairline, lines, LINES);
        });
}

/// An export that is shorter shows no progress bar (FR-023).
const BAR_DELAY: Duration = Duration::from_millis(500);

/// An export in progress.
struct Job {
    started: Instant,
    /// The completed part, 0.0 to 1.0, as the bits of an `f32`.
    part: Arc<AtomicU32>,
    result: Receiver<Result<(), FileError>>,
    file: String,
}

#[derive(Default)]
pub struct SvgExport {
    /// The options stay until the application closes (FR-020).
    options: SvgOptions,
    job: Option<Job>,
    /// The name of the last written file.
    pub done: Option<String>,
}

impl SvgExport {
    /// Starts the export of `page` as it is now (FR-025).
    pub fn start(
        &mut self,
        page: Page,
        path: PathBuf,
        ctx: &egui::Context,
    ) -> Result<(), FileError> {
        if self.job.is_some() {
            return Ok(());
        }
        self.done = None;
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (sender, result) = channel();
        let part = Arc::new(AtomicU32::new(0));
        let written_part = part.clone();
        let (options, ctx) = (self.options, ctx.clone());
        std::thread::Builder::new()
            .name("svg export".into())
            .spawn(move || {
                let written = svg::export_svg(&path, &page, &options, |p| {
                    written_part.store(p.to_bits(), Relaxed);
                });
                // The receiver is gone only if the application closes.
                let _ = sender.send(written);
                ctx.request_repaint();
            })?;
        self.job = Some(Job {
            started: Instant::now(),
            part,
            result,
            file,
        });
        Ok(())
    }

    /// Ends a completed export. The result is the cause of a failure.
    pub fn poll(&mut self, ctx: &egui::Context) -> Option<FileError> {
        let result = match self.job.as_ref()?.result.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                // The bar moves also when the user does nothing.
                ctx.request_repaint_after(Duration::from_millis(50));
                return None;
            }
            Err(TryRecvError::Disconnected) => {
                Err(FileError::Io("The export stopped before its end.".into()))
            }
        };
        let job = self.job.take()?;
        match result {
            Ok(()) => {
                self.done = Some(job.file);
                None
            }
            Err(e) => Some(e),
        }
    }

    /// Why the Export button is disabled, if it is (FR-021, FR-024).
    fn blocked(&self, page: &Page) -> Option<&'static str> {
        if self.job.is_some() {
            Some("An export is in progress.")
        } else if !svg::has_geometry(page, &self.options) {
            Some("The page has no geometry for these options.")
        } else {
            None
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, page: &Page, unit: Unit) -> Ask {
        heading(ui, "SVG export");
        ui.label(RichText::new("Export the current page as an SVG file.").color(T.text_dim));
        options(ui, &mut self.options, unit);
        ui.add_space(16.0);
        let why = self.blocked(page);
        let mut ask = Ask::Nothing;
        ui.horizontal(|ui| {
            let export = main_button(ui, why.is_none(), "Export…")
                .on_hover_text("Select the file name and the folder")
                .on_disabled_hover_text(why.unwrap_or_default());
            if export.clicked() {
                ask = Ask::ExportSvg;
            }
            let cancel = ui.button("Cancel").on_hover_text("Esc");
            theme::decorate(ui, &cancel, false);
            if cancel.clicked() {
                ask = Ask::StopTool;
            }
        });
        if let Some(job) = &self.job
            && job.started.elapsed() > BAR_DELAY
        {
            ui.add_space(6.0);
            let part = f32::from_bits(job.part.load(Relaxed));
            ui.add(
                egui::ProgressBar::new(part)
                    .show_percentage()
                    .fill(T.accent_soft),
            );
        }
        if let Some(file) = &self.done {
            ui.add_space(6.0);
            ui.label(format!("Exported: {file}"));
        }
        ask
    }
}

/// The proposed file name (FR-007). The page name follows if there are two or more pages.
fn file_name(project: &Project, page: &Page) -> String {
    let name = if project.pages.len() > 1 {
        format!("{} - {}.svg", project.name, page.name)
    } else {
        format!("{}.svg", project.name)
    };
    name.replace(|c: char| c.is_control() || "/\\:*?\"<>|".contains(c), "_")
}

/// Asks for the path of a new file. `complete` adds the extension. If it changes the name and that
/// file exists, the window opens again with the full name, so the system asks before it replaces
/// the file (FR-018). `window` gets that name, or `None` for the first window.
pub fn ask_new_path(
    complete: impl Fn(PathBuf) -> PathBuf,
    mut window: impl FnMut(Option<&Path>) -> Option<PathBuf>,
) -> Option<PathBuf> {
    let mut again: Option<PathBuf> = None;
    loop {
        let selected = window(again.as_deref())?;
        let path = complete(selected.clone());
        // A link to a missing file is also a file that the save replaces.
        let free = || {
            std::fs::symlink_metadata(&path)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        };
        if path == selected || free() {
            return Some(path);
        }
        again = Some(path);
    }
}

/// The system window to save a file. `again` selects the folder and the name.
pub fn save_window(mut window: rfd::FileDialog, again: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = again
        && let (Some(folder), Some(name)) = (path.parent(), path.file_name())
    {
        window = window
            .set_directory(folder)
            .set_file_name(name.to_string_lossy());
    }
    window.save_file()
}

pub fn ask_path(project: &Project, page: &Page) -> Option<PathBuf> {
    let window = rfd::FileDialog::new()
        .add_filter("SVG file", &["svg"])
        .set_file_name(file_name(project, page));
    ask_new_path(
        |p| with_extension(p, "svg"),
        |again| save_window(window.clone(), again),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Ids;

    #[test]
    fn file_name_uses_the_page_only_with_two_pages() {
        let mut p = Project::new("A/B: 1");
        assert_eq!(file_name(&p, &p.pages[0]), "A_B_ 1.svg");
        p.pages.push(Page::new(&mut Ids::default(), "Back"));
        assert_eq!(file_name(&p, &p.pages[1]), "A_B_ 1 - Back.svg");
    }

    fn wait(export: &mut SvgExport) -> Option<FileError> {
        let ctx = egui::Context::default();
        let start = std::time::Instant::now();
        while export.job.is_some() {
            if let Some(e) = export.poll(&ctx) {
                return Some(e);
            }
            assert!(start.elapsed().as_secs() < 10);
            std::thread::yield_now();
        }
        None
    }

    /// The texts of the panel.
    fn panel(export: &mut SvgExport, page: &Page) -> Vec<String> {
        let ctx = egui::Context::default();
        ctx.set_fonts(theme::fonts(&[]));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            export.show(ui, page, Unit::Mm);
        });
        out.textures_delta.clear();
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_tooltips_are_the_texts_of_the_specification() {
        let spec = include_str!("../../../specs/016-svg-export/spec.md");
        for tip in [CONSTRUCTION, HIDDEN, PROJECTED, FILLS, AREA, MARGIN, LINES] {
            assert!(spec.contains(&format!("| \"{tip}\" |")), "{tip}");
        }
    }

    #[test]
    fn the_margin_shows_only_for_the_drawing_and_is_not_negative() {
        let project = Project::sample("Mounting plate");
        let page = &project.pages[0];
        let mut export = SvgExport::default();
        let has = |texts: &[String]| texts.iter().any(|t| t == "Margin");
        assert!(!has(&panel(&mut export, page)));
        export.options.area = Area::Drawing;
        export.options.margin_mm = -3.0;
        assert!(has(&panel(&mut export, page)));
        assert_eq!(export.options.margin_mm, 0.0);
    }

    #[test]
    fn a_page_without_geometry_disables_export() {
        let mut export = SvgExport::default();
        let project = Project::sample("Mounting plate");
        assert_eq!(export.blocked(&project.pages[0]), None);
        let empty = Project::new("Empty");
        assert_eq!(
            export.blocked(&empty.pages[0]),
            Some("The page has no geometry for these options.")
        );
        let (_sender, result) = channel();
        export.job = Some(Job {
            started: Instant::now(),
            part: Arc::default(),
            result,
            file: String::new(),
        });
        assert_eq!(
            export.blocked(&project.pages[0]),
            Some("An export is in progress.")
        );
    }

    #[test]
    fn the_bar_shows_after_the_delay_with_the_completed_part() {
        let project = Project::sample("Mounting plate");
        let (_sender, result) = channel();
        let mut export = SvgExport {
            job: Some(Job {
                started: Instant::now(),
                part: Arc::new(AtomicU32::new(0.62_f32.to_bits())),
                result,
                file: String::new(),
            }),
            ..SvgExport::default()
        };
        let bar = |texts: Vec<String>| texts.iter().any(|t| t.trim() == "62%");
        assert!(!bar(panel(&mut export, &project.pages[0])));
        let job = export.job.as_mut().unwrap();
        job.started = Instant::now().checked_sub(BAR_DELAY * 2).unwrap();
        assert!(bar(panel(&mut export, &project.pages[0])));
    }

    #[test]
    fn a_job_writes_the_page_and_reports_a_failure() {
        let ctx = egui::Context::default();
        let dir = std::env::temp_dir().join(format!("sketchanova-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let project = Project::sample("Mounting plate");
        let page = &project.pages[0];
        let mut export = SvgExport::default();
        let path = dir.join("plate.svg");
        export.start(page.clone(), path.clone(), &ctx).unwrap();
        assert_eq!(wait(&mut export), None);
        assert_eq!(export.done.as_deref(), Some("plate.svg"));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            svg::to_svg(page, &SvgOptions::default(), |_| {})
        );
        let missing = dir.join("missing").join("plate.svg");
        export.start(page.clone(), missing, &ctx).unwrap();
        assert!(matches!(wait(&mut export), Some(FileError::Io(_))));
        assert_eq!(export.done, None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
