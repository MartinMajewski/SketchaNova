//! The SVG export in the properties panel (`specs/016-svg-export/contracts/export-panel.md`).
//! A worker thread writes a copy of the page, so the application continues to react.
use crate::properties::Ask;
use crate::{heading, theme, theme::DARK as T, with_extension};
use egui::RichText;
use sketchcraft_doc::{Page, Project};
use sketchcraft_geom::Unit;
use sketchcraft_io::FileError;
use sketchcraft_io::svg::{self, SvgOptions};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// The label of the ribbon command.
pub const SVG: &str = "SVG";

/// An export in progress.
struct Job {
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
        let (options, ctx) = (self.options, ctx.clone());
        std::thread::Builder::new()
            .name("svg export".into())
            .spawn(move || {
                let written = svg::export_svg(&path, &page, &options, |_| {});
                // The receiver is gone only if the application closes.
                let _ = sender.send(written);
                ctx.request_repaint();
            })?;
        self.job = Some(Job { result, file });
        Ok(())
    }

    /// Ends a completed export. The result is the cause of a failure.
    pub fn poll(&mut self, _ctx: &egui::Context) -> Option<FileError> {
        let result = match self.job.as_ref()?.result.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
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

    pub fn show(&mut self, ui: &mut egui::Ui, page: &Page, _unit: Unit) -> Ask {
        heading(ui, "SVG export");
        ui.label(RichText::new("Export the current page as an SVG file.").color(T.text_dim));
        ui.add_space(6.0);
        let why = if self.job.is_some() {
            Some("An export is in progress.")
        } else if !svg::has_geometry(page, &self.options) {
            Some("The page has no geometry for these options.")
        } else {
            None
        };
        let mut ask = Ask::Nothing;
        ui.horizontal(|ui| {
            let export = ui
                .add_enabled(why.is_none(), egui::Button::new("Export…"))
                .on_hover_text("Select the file name and the folder")
                .on_disabled_hover_text(why.unwrap_or_default());
            theme::decorate(ui, &export, false);
            if export.clicked() {
                ask = Ask::ExportSvg;
            }
            let cancel = ui.button("Cancel").on_hover_text("Esc");
            theme::decorate(ui, &cancel, false);
            if cancel.clicked() {
                ask = Ask::StopTool;
            }
        });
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

/// The file window. If the application adds the extension and that file exists, the window opens
/// again with the full name, so the system asks before it replaces the file (FR-018).
pub fn ask_path(project: &Project, page: &Page) -> Option<PathBuf> {
    let mut window = rfd::FileDialog::new()
        .add_filter("SVG file", &["svg"])
        .set_file_name(file_name(project, page));
    loop {
        let selected = window.clone().save_file()?;
        let path = with_extension(selected.clone(), "svg");
        if path == selected || !path.exists() {
            return Some(path);
        }
        if let (Some(folder), Some(name)) = (path.parent(), path.file_name()) {
            window = window
                .set_directory(folder)
                .set_file_name(name.to_string_lossy());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchcraft_doc::Ids;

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

    #[test]
    fn a_job_writes_the_page_and_reports_a_failure() {
        let ctx = egui::Context::default();
        let dir = std::env::temp_dir().join(format!("sketchcraft-export-{}", std::process::id()));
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
