//! L5: the egui desktop front end. Layout: the menu bar, the project tab bar, then the canvas with floating
//! cards: workspace button and ribbon (top), sketches (left), properties (right), view bar (bottom).
//! The page tabs are on the top edge of the sketches card.
mod canvas;
mod cards;
mod catalogue;
mod constrain_tool;
mod constraint_list;
mod constraint_marks;
mod control;
mod controls;
mod dimension_marks;
mod dimension_tool;
mod draw_tool;
mod export;
mod fill;
mod glossary;
mod hand_cursor;
mod input;
mod insert_tool;
mod interface_size;
mod layers;
#[cfg(target_os = "macos")]
mod macos_menu;
mod menu_bar;
mod page_tabs;
mod polygon;
mod project_tool;
mod properties;
mod ribbon;
mod scene_tree_icons;
mod search;
mod settings;
mod theme;
mod view_bar;

pub use scene_tree_icons::app_icon;

use draw_tool::{Access, DrawKind, DrawTarget, DrawTool};
use egui::{Frame, Margin, Panel, RichText};
use sketchanova_doc::{ElementRef, Geometry, Id, Page, Project, SketchError};
use sketchanova_engine::{History, same_content};
use sketchanova_geom::Point;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use theme::DARK as T;

const PREFS_KEY: &str = "ribbon";
const INTERFACE_SIZE_KEY: &str = "interface_size";
const SETTINGS_KEY: &str = "settings";
const LAYERS_WIDTH_KEY: &str = "layers_width";
/// The two embedded samples. Their files are the only source (spec 018, FR-021).
const FLANGE_SAMPLE: &str = include_str!("../../../assets/samples/Flange 01.sketchanova");
const MARK_SAMPLE: &str = include_str!("../../../assets/samples/Application mark.sketchanova");

/// Camera and grid settings of one project tab.
pub struct View {
    /// Model point (mm) at the centre of the canvas.
    pub center: egui::Pos2,
    /// Screen points per millimetre.
    pub zoom: f32,
    pub grid_mm: f32,
    pub show_grid: bool,
    pub snap_grid: bool,
    pub snap_points: bool,
    /// Set to fit the page on the next frame.
    pub fit_pending: bool,
    /// The canvas size, centre and zoom of the last fit. If the user did not pan or zoom after
    /// it, a new canvas size fits the page again.
    pub fitted: Option<(egui::Vec2, egui::Pos2, f32)>,
    pub cursor_mm: Option<Point>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            center: egui::Pos2::ZERO,
            zoom: 2.0,
            grid_mm: 5.0,
            show_grid: true,
            snap_grid: true,
            snap_points: true,
            fit_pending: true,
            fitted: None,
            cursor_mm: None,
        }
    }
}

static NEXT_TAB: AtomicU64 = AtomicU64::new(0);

/// Copies the source positions into the projections of all pages. True on a change.
fn refresh_all(project: &mut Project) -> bool {
    let mut any = false;
    for page in &mut project.pages {
        any |= page.refresh_projections();
    }
    any
}

/// What Undo and Redo show again: the page and the selection (spec 022, FR-016 and FR-017).
#[derive(Clone, Default)]
struct Shown {
    page: Option<Id>,
    selection: Vec<ElementRef>,
    nodes: BTreeSet<Id>,
}

struct SelectedDimension {
    sketch: Id,
    id: Id,
    visible: BTreeSet<Id>,
    fixing: Option<(Geometry, Vec<Id>)>,
}

fn dimension_in(selected: Option<&SelectedDimension>, g: &Geometry) -> bool {
    selected.is_some_and(|d| g.constraints.iter().any(|c| d.visible.contains(&c.id)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    List,
    Canvas,
}

pub struct Tab {
    constraint_glow: Option<(Id, Place)>,
    dimension: Option<SelectedDimension>,
    pub project: Project,
    /// A copy of the project at the last save or open (research D7).
    pub saved: Project,
    /// The steps for Undo and Redo (spec 022).
    history: History<Shown>,
    /// The page and the selection before the next change.
    shown: Shown,
    /// The name of the command that changes the project now. `None`: the difference gives it.
    step_name: Option<&'static str>,
    /// A text edit ended, and its step is not made yet.
    edit_ended: bool,
    /// Different for each open tab, also for two tabs with the same content.
    uid: u64,
    /// The file of the project. `None`: never saved.
    pub path: Option<PathBuf>,
    /// The format version of an older file that was opened. A save clears it.
    pub upgraded_from: Option<u32>,
    pub page: usize,
    /// The id of the selected page, if any (spec 027).
    selected_page: Option<Id>,
    /// The selected elements of the current page.
    pub selection: Vec<ElementRef>,
    /// The active sketch of each page: page id → sketch id. UI state, not saved (research D14).
    pub active_sketches: BTreeMap<Id, Id>,
    /// The sketches with an open child list in this tab.
    expanded_sketches: BTreeSet<Id>,
    /// The selected groups and sketches of the current page. If `selection` has an element, this
    /// set is empty (spec 021, FR-004).
    selected_nodes: BTreeSet<Id>,
    /// The start of a Shift range.
    anchor: Option<layers::Anchor>,
    /// The active edit of the name of an item.
    name_edit: Option<controls::NameEdit>,
    closed_groups: BTreeSet<Id>,
    tree_menu: Option<layers::TreeMenu>,
    pub(crate) tree_drag: Option<layers::TreeDrag>,
    /// A press on a control point of the canvas. UI state, not saved.
    pub(crate) control_drag: Option<control::ControlDrag>,
    /// True from a press on a control point until the primary button is up, also after a
    /// cancel. The canvas does not select during it (FR-015, FR-022).
    pub(crate) control_press: bool,
    /// The sketch of the reference geometry under the pointer, for the underline in the sketches
    /// panel (FR-065). UI state.
    pub hover_sketch: Option<Id>,
    /// The element under the pointer on the canvas, in each sketch (spec 028, FR-012).
    hover_element: Option<ElementRef>,
    constraint_hover: Vec<ElementRef>,
    /// The tree scrolls one time to the row of this element, sketch or group (spec 028).
    scroll_row: Option<Id>,
    /// The page, the polygon row, the start time and a request to scroll to the value lock.
    value_flash: Option<(Id, Id, f64, bool)>,
    /// The rows whose lock flashes, and the start time in seconds (spec 028, FR-008).
    lock_flash: Option<(Vec<Id>, f64)>,
    pub view: View,
}

impl Tab {
    fn new(mut project: Project) -> Self {
        // A file can have old positions in its projections. This update is not a change of the
        // user, so it occurs before the first copies.
        refresh_all(&mut project);
        Self {
            saved: project.clone(),
            history: History::new(project.clone()),
            shown: Shown::default(),
            step_name: None,
            edit_ended: false,
            uid: NEXT_TAB.fetch_add(1, Ordering::Relaxed),
            project,
            path: None,
            upgraded_from: None,
            page: 0,
            selected_page: None,
            dimension: None,
            selection: Vec::new(),
            active_sketches: BTreeMap::new(),
            expanded_sketches: BTreeSet::new(),
            selected_nodes: BTreeSet::new(),
            anchor: None,
            name_edit: None,
            closed_groups: BTreeSet::new(),
            tree_menu: None,
            tree_drag: None,
            control_drag: None,
            control_press: false,
            hover_sketch: None,
            hover_element: None,
            constraint_hover: Vec::new(),
            constraint_glow: None,
            scroll_row: None,
            value_flash: None,
            lock_flash: None,
            view: View::default(),
        }
    }

    /// True if the project has changes that are not saved. A compare of the full project is
    /// fast enough for each frame (research D7).
    pub fn changed(&self) -> bool {
        !same_content(&self.project, &self.saved)
    }

    fn page_id(&self) -> Option<Id> {
        self.project.pages.get(self.page).map(|p| p.id)
    }

    fn page_is_selected(&self) -> bool {
        self.selected_page.is_some() && self.selected_page == self.page_id()
    }

    fn check_dimension_selection(&mut self) {
        if let Some(d) = &self.dimension
            && (!self.selection.is_empty()
                || !self.selected_nodes.is_empty()
                || self.page_is_selected()
                || self
                    .project
                    .pages
                    .get(self.page)
                    .and_then(|p| {
                        p.sketches()
                            .into_iter()
                            .find(|v| v.visible && v.sketch.id == d.sketch)
                    })
                    .is_none_or(|v| !constraint_marks::dimension_visible(&v.sketch.geometry, d.id)))
        {
            self.dimension = None;
        }
    }

    fn shown_now(&self) -> Shown {
        Shown {
            page: self.page_id(),
            selection: self.selection.clone(),
            nodes: self.selected_nodes.clone(),
        }
    }

    /// Makes a step of the changes since the last one. If the result breaks a rule of the project
    /// file, the change goes away and the result is the reason.
    fn record(&mut self) -> Result<Option<String>, String> {
        let mut notice = None;
        self.edit_ended = false;
        let name = self.step_name.take();
        let now = self.shown_now();
        let before = std::mem::replace(&mut self.shown, now.clone());
        if self.history.is_open(&self.project) {
            if let Err(why) = self.project.validate() {
                self.restore(self.history.current().clone(), before);
                return Err(validation_notice(&why));
            }
            let changes = self.project.sort_dimensions(self.history.current());
            if !changes.is_empty() {
                notice = Some(
                    changes
                        .into_iter()
                        .map(|(name, derived)| {
                            if derived {
                                format!("{name} is now a derived dimension.")
                            } else {
                                format!("{name} is now an acting dimension.")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
            if polygon::replaced(self.history.current(), &self.project) {
                let text = "Normal constraints replaced the polygon constraint.";
                notice = Some(notice.map_or_else(|| text.into(), |n| format!("{text} {n}")));
            }
        }
        self.history.record(&self.project, name, before, now);
        Ok(notice)
    }

    /// Goes one step back, or forward with `redo`. The result is the project from before.
    fn step(&mut self, redo: bool) -> Option<Project> {
        self.end_name_edit();
        let _ = self.record();
        let (project, shown) = if redo {
            self.history.redo()
        } else {
            self.history.undo()
        }?;
        let (project, shown) = (project.clone(), shown.clone());
        Some(self.restore(project, shown))
    }

    /// Replaces the project and shows the page and the selection of `shown`.
    fn restore(&mut self, project: Project, shown: Shown) -> Project {
        self.value_flash = None;
        self.clear_constraint_hover();
        let removed = self.dimension.take().is_some_and(|d| {
            !project.pages.iter().any(|page| {
                page.sketch(d.sketch)
                    .is_some_and(|s| s.geometry.constraint(d.id).is_some())
            })
        });
        let current = self.page_id();
        let old = std::mem::replace(&mut self.project, project);
        self.tree_menu = None;
        self.anchor = None;
        // The user can change a page that is not on the screen, for example delete it.
        let changed = |p: &&Page| !old.pages.contains(p);
        let pages = &self.project.pages;
        let kept = pages.iter().find(|p| Some(p.id) == shown.page);
        let page = kept
            .filter(changed)
            .or_else(|| pages.iter().find(changed))
            .or(kept)
            .map(|p| p.id);
        let index = pages.iter().position(|p| Some(p.id) == page);
        let index = index.unwrap_or_else(|| self.page.min(pages.len().saturating_sub(1)));
        // The same page keeps its zoom and its position.
        if page == current {
            self.page = index;
        } else {
            self.show_page(index);
        }
        if !removed && page == shown.page {
            self.selection = shown.selection;
            self.selected_nodes = shown.nodes;
        } else {
            self.selection.clear();
            self.selected_nodes.clear();
        }
        // The canvas shows the control points only in the active sketch (spec 021, FR-006).
        if let (Some(page), Some(r)) = (page, self.selection.first()) {
            self.active_sketches.insert(page, r.sketch);
        }
        self.shown = self.shown_now();
        if !self.selection.is_empty() || !self.selected_nodes.is_empty() {
            self.selected_page = None;
        }
        old
    }

    /// Ends a control point drag and writes the page of the press back.
    pub(crate) fn cancel_control_drag(&mut self) {
        if let Some(drag) = self.control_drag.take()
            && let Some(page) = self.project.pages.get_mut(drag.page)
        {
            *page = drag.before;
        }
    }

    /// The active sketch of the current page. The default is the first sketch.
    pub fn active_sketch(&self) -> Option<Id> {
        let page = self.project.pages.get(self.page)?;
        self.active_sketches
            .get(&page.id)
            .copied()
            .filter(|&id| page.sketch(id).is_some())
            .or_else(|| page.sketches().first().map(|v| v.sketch.id))
    }

    /// Ends the edit of a name, for example if its field is not visible any more. An empty name
    /// thus cannot stay (spec 021, FR-021).
    fn end_name_edit(&mut self) {
        if let Some(edit) = self.name_edit.take() {
            end_name(&edit, &mut self.project);
        }
    }

    fn clear_constraint_hover(&mut self) {
        self.constraint_glow = None;
        self.constraint_hover.clear();
    }

    /// Shows a different page, with no selection.
    pub fn show_page(&mut self, index: usize) {
        self.clear_constraint_hover();
        self.dimension = None;
        self.page = index;
        self.selected_page = None;
        self.selection.clear();
        self.selected_nodes.clear();
        self.anchor = None;
        self.tree_menu = None;
        self.tree_drag = None;
        self.cancel_control_drag();
        self.view.fit_pending = true;
    }

    fn select_page(&mut self, index: usize) {
        self.dimension = None;
        if self.page != index {
            self.show_page(index);
        }
        self.selection.clear();
        self.selected_nodes.clear();
        self.anchor = None;
        self.tree_menu = None;
        self.selected_page = self.page_id();
    }
}

/// Applies the rules for the end of the edit to the name in `project`.
fn end_name(edit: &controls::NameEdit, project: &mut Project) {
    let page = project.pages.iter_mut().find(|p| p.id == edit.page);
    let name = page.and_then(|page| match edit.item {
        layers::Item::Node(id) if id == page.id => Some(&mut page.name),
        layers::Item::Node(id) => page.node_name_mut(id),
        layers::Item::Element { r, .. } => page
            .sketch_mut(r.sketch)
            .and_then(|l| l.geometry.element_mut(r.element))
            .map(|e| &mut e.name),
    });
    if let Some(name) = name {
        edit.end(name);
    }
}

/// A click on `r` replaces the selection. With `add`, it adds or removes `r`.
pub(crate) fn select(selection: &mut Vec<ElementRef>, r: Option<ElementRef>, add: bool) {
    match (r, add) {
        (Some(r), true) => {
            if let Some(i) = selection.iter().position(|&s| s == r) {
                selection.remove(i);
            } else {
                selection.push(r);
            }
        }
        (None, true) => {}
        (r, false) => *selection = r.into_iter().collect(),
    }
}

/// A tool that depends on the layer tree (research D18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolKind {
    Project,
    Insert,
}

/// The ribbon label of the Insert from Sketch tool.
const INSERT: &str = "Insert from Sketch";

/// The state of the active tree tool.
pub(crate) enum TreeTool {
    Project(project_tool::ProjectTool),
    Insert(insert_tool::InsertTool),
}

impl TreeTool {
    const fn kind(&self) -> ToolKind {
        match self {
            TreeTool::Project(_) => ToolKind::Project,
            TreeTool::Insert(_) => ToolKind::Insert,
        }
    }
}

/// A command that a lock rule can disable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Guarded {
    /// A Sketch tab command: it changes the active sketch.
    SketchTool,
    /// Add, delete, lock, unlock, rename or move a sketch or a group.
    TreeChange,
    /// Add or delete a page.
    PageChange,
    /// Go to a different page.
    OtherPage,
}

/// Why a command is disabled, if it is (FR-069, FR-070).
pub(crate) fn lock_reason(
    tool: Option<ToolKind>,
    active_locked: bool,
    what: Guarded,
) -> Option<&'static str> {
    const STOP: &str = "Stop the active tool first.";
    match what {
        Guarded::SketchTool => active_locked.then_some("The active sketch is locked."),
        Guarded::TreeChange | Guarded::PageChange => tool.map(|_| STOP),
        // A projection stays on one page (FR-018); Insert from Sketch goes to other pages.
        Guarded::OtherPage => (tool == Some(ToolKind::Project)).then_some(STOP),
    }
}

/// Why Delete This Page and Delete Current Page are disabled, if they are (FR-041, FR-070).
pub(crate) fn delete_page_lock(pages: usize, tool: Option<ToolKind>) -> Option<&'static str> {
    (pages < 2)
        .then_some("A project must have one or more pages.")
        .or_else(|| lock_reason(tool, false, Guarded::PageChange))
}

/// The current page after the delete of page `deleted` of `len` pages. If the current page is
/// deleted, the next page becomes current, else the previous one (US5 scenario 3).
fn page_after_delete(current: usize, deleted: usize, len: usize) -> usize {
    match current.cmp(&deleted) {
        std::cmp::Ordering::Less => current,
        std::cmp::Ordering::Greater => current - 1,
        std::cmp::Ordering::Equal if deleted + 1 < len => deleted,
        std::cmp::Ordering::Equal => deleted.saturating_sub(1),
    }
}

/// The one modal window that is open (contracts/ui-changes.md, Modal windows). Esc and a click
/// outside do the same as Cancel.
pub(crate) enum Modal {
    CloseProfile(Box<CloseProfile>),
    DeleteConstraint {
        tab: u64,
        page: Id,
        sketch: Id,
        id: Id,
        at: egui::Pos2,
    },
    Dissolve(Box<Dissolve>),
    ShowSketch(DrawTarget, DrawKind),
    /// Close the project of tab `tab`, which has changes that are not saved.
    ConfirmClose {
        tab: usize,
    },
    /// Delete a page (spec 025, FR-005b). Two projects can have the same page ids, so `tab` is
    /// the [`Tab::uid`] of its project.
    DeletePage {
        tab: u64,
        page: Id,
    },
    /// Quit with projects that have changes that are not saved (research D15).
    ConfirmQuit,
    /// Save over a file of an older format version (FR-054).
    ConfirmUpgrade {
        tab: usize,
    },
    /// A message with an OK button, for example after the open of an older file.
    Info(String),
    Error(String),
}

const FILE_EXTENSION: &str = "sketchanova";
/// The extension of the earlier application name. These files keep it.
const OLD_FILE_EXTENSION: &str = "sketchcraft";
const FILE_FILTER: (&str, &[&str]) = ("SketchaNova project", &[FILE_EXTENSION, OLD_FILE_EXTENSION]);

/// The same file always gives the same path, so an open file is found again (US6 scenario 6).
fn canonical(path: PathBuf) -> PathBuf {
    std::fs::canonicalize(&path).unwrap_or(path)
}

/// The file name that Save As proposes.
fn proposed_file_name(tab: &Tab) -> String {
    match tab.path.as_ref().and_then(|p| p.file_stem()) {
        Some(stem) => format!("{}.{FILE_EXTENSION}", stem.to_string_lossy()),
        None => format!("{}.{FILE_EXTENSION}", tab.project.name),
    }
}

/// The path of a project file from the name that the user typed.
fn project_path(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(OLD_FILE_EXTENSION))
    {
        path
    } else {
        with_extension(path, FILE_EXTENSION)
    }
}

/// Adds the extension `ext` if the file window did not add it.
fn with_extension(path: PathBuf, ext: &str) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        path
    } else {
        let mut s = path.into_os_string();
        s.push(".");
        s.push(ext);
        PathBuf::from(s)
    }
}

/// The sketch and the projection of the selected element, if it is alone and projected.
fn selected_projection(tab: &Tab) -> Option<(Id, Id)> {
    let [r] = tab.selection[..] else {
        return None;
    };
    let (_, e) = tab.project.pages.get(tab.page)?.element(r)?;
    Some((r.sketch, e.link?))
}

fn paste_lock(tool_active: bool) -> Option<&'static str> {
    tool_active.then_some("Stop the active tool first.")
}

fn copy_lock(page: &Page, selection: &[ElementRef], tool_active: bool) -> Option<&'static str> {
    paste_lock(tool_active).or_else(|| {
        if selection.is_empty() {
            Some("Select an element first.")
        } else if selection
            .iter()
            .any(|&r| page.element(r).is_some_and(|(_, e)| e.link.is_none()))
        {
            None
        } else {
            Some("You cannot copy projected elements.")
        }
    })
}

fn clipboard_buttons(
    ui: &mut egui::Ui,
    page: &Page,
    selection: &[ElementRef],
    element: bool,
    tool_active: bool,
) -> Option<canvas::Clip> {
    let mut entry = |label: &str, key, why: Option<&str>| {
        let button = egui::Button::new(label).shortcut_text(canvas::command_key(ui, key));
        ui.add_enabled(why.is_none(), button)
            .on_disabled_hover_text(why.unwrap_or_default())
            .clicked()
    };
    if element
        && entry(
            "Copy",
            egui::Key::C,
            copy_lock(page, selection, tool_active),
        )
    {
        Some(canvas::Clip::Copy)
    } else if entry("Paste", egui::Key::V, paste_lock(tool_active)) {
        Some(canvas::Clip::Paste)
    } else {
        None
    }
}

/// The Delete row of a context menu, with the number of items and the reason if it is disabled
/// (spec 021, FR-010 and FR-011). True after a click.
pub(crate) fn delete_button(
    ui: &mut egui::Ui,
    page: &Page,
    nodes: &BTreeSet<Id>,
    elements: &[ElementRef],
    lock: Option<&str>,
) -> bool {
    let why = lock.map(str::to_owned).or_else(|| {
        page.check_delete(nodes, elements)
            .err()
            .map(|e| e.to_string())
    });
    let label = match page.outermost(nodes).len() + elements.len() {
        0 | 1 => "Delete".to_owned(),
        n => format!("Delete {n} Items"),
    };
    delete_entry(ui, &label, Some("Del"), why.as_deref())
}

/// A Delete row of a context menu. `why` is the reason if it is disabled. True after a click.
pub(crate) fn delete_entry(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: Option<&str>,
    why: Option<&str>,
) -> bool {
    let icon = scene_tree_icons::Role::Delete.atom(ui, why.is_none().then_some(T.danger));
    let mut entry = egui::Button::new((icon, label));
    if let Some(shortcut) = shortcut {
        entry = entry.shortcut_text(shortcut);
    }
    let response = ui
        .scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            for state in [&mut widgets.hovered, &mut widgets.active] {
                state.bg_stroke.color = T.danger;
            }
            ui.add_enabled(why.is_none(), entry)
        })
        .inner
        .on_disabled_hover_text(why.unwrap_or_default());
    theme::decorate(ui, &response, false);
    response.clicked()
}

/// True during a click or a drag. A command must not become a part of it.
fn pointer_busy(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.pointer.any_down())
}

/// The start of the notice for a change that breaks a rule of the project file.
const REFUSED: &str = "The change is not possible";

/// The number of the validation rule has no meaning for the user.
fn validation_notice(why: &str) -> String {
    let text = why.split_once(": ").map_or(why, |(_, text)| text);
    format!("{REFUSED}: {text}")
}

/// The notice after a deletion that took the source of other projections (spec 022, FR-020).
fn lost_notice(before: &Page, after: &Page) -> Option<String> {
    let old = before.lost_projections();
    match after.lost_projections().difference(&old).count() {
        0 => None,
        1 => Some("1 projection lost its source.".to_owned()),
        n => Some(format!("{n} projections lost their source.")),
    }
}

enum RowChange {
    Move(sketchanova_doc::MoveRequest),
    Remove {
        sketch: Id,
        profile: Id,
        elements: Vec<Id>,
    },
}

pub(crate) struct CloseProfile {
    tab: u64,
    page: Id,
    sketch: Id,
    before: Project,
    join: bool,
    at: Option<egui::Pos2>,
    questions: Vec<(Id, Vec<Id>)>,
}

impl CloseProfile {
    fn ask(tab: &Tab, sketch: Id, join: bool, mut questions: Vec<(Id, Vec<Id>)>) -> Option<Modal> {
        questions.reverse();
        Some(Modal::CloseProfile(Box::new(Self {
            tab: tab.uid,
            page: tab.page_id()?,
            sketch,
            before: tab.project.clone(),
            join,
            at: None,
            questions,
        })))
    }

    fn text(&self, tab: &Tab) -> Option<String> {
        // The same project has the same elements, locks and connections as at the check.
        if self.tab != tab.uid || tab.page_id() != Some(self.page) || self.before != tab.project {
            return None;
        }
        let (profile, missing) = self.questions.last()?;
        let geometry = &tab
            .project
            .pages
            .get(tab.page)?
            .sketch(self.sketch)?
            .geometry;
        let index = geometry.index();
        if !index.can_close_profile(*profile, missing) {
            return None;
        }
        let name = &index.element(*profile)?.name;
        let is_arc = matches!(
            missing.as_slice(),
            [one] if matches!(
                index.element(*one).map(|e| &e.shape),
                Some(sketchanova_sketch::Shape::Arc { .. })
            )
        );
        let effect = match (self.join, missing.len(), is_arc) {
            (false, 1, true) => {
                "The new arc closes its outline. If you keep it separate, the arc stays outside the profile."
            }
            (false, 1, false) => {
                "The new line closes its outline. If you keep it separate, the line stays outside the profile."
            }
            (false, _, _) => {
                "The elements close its outline. If you keep them separate, they stay outside the profile."
            }
            (true, 1, _) => {
                "Join closes its outline. If you keep the element separate, it stays outside the profile."
            }
            (true, _, _) => {
                "Join closes its outline. If you keep the elements separate, they stay outside the profile."
            }
        };
        Some(format!("Close \"{name}\"? {effect}"))
    }
}

pub(crate) struct Dissolve {
    tab: u64,
    page: usize,
    before: Project,
    request: RowChange,
    names: Vec<String>,
}

impl Dissolve {
    fn current(&self, tab: &Tab) -> bool {
        self.tab == tab.uid && self.page == tab.page && self.before == tab.project
    }
}

/// Both the panel and the command calculate the change again after confirmation.
fn change_rows(
    tab: &mut Tab,
    request: RowChange,
    confirmed: bool,
    modal: &mut Option<Modal>,
    notice: &mut Option<String>,
) {
    let Some(page) = tab.project.pages.get(tab.page) else {
        return;
    };
    let result = match &request {
        RowChange::Move(drag) => page.moved(&tab.project.ids, drag),
        RowChange::Remove {
            sketch,
            profile,
            elements,
        } => {
            let mut page = page.clone();
            page.remove_from_profile(*sketch, *profile, elements)
                .map(|dissolved| {
                    let mut selection = tab.selection.clone();
                    selection.retain(|&r| page.element(r).is_some());
                    sketchanova_doc::Moved {
                        page,
                        ids: tab.project.ids.clone(),
                        selection,
                        dissolved,
                        removed: 0,
                    }
                })
        }
    };
    let change = match result {
        Ok(change) => change,
        Err(why) => {
            *notice = Some(why.to_string());
            return;
        }
    };
    if !confirmed && !change.dissolved.is_empty() {
        *modal = Some(Modal::Dissolve(Box::new(Dissolve {
            tab: tab.uid,
            page: tab.page,
            before: tab.project.clone(),
            request,
            names: change.dissolved,
        })));
        return;
    }
    if change.page == *page {
        return;
    }
    let lost = lost_notice(page, &change.page);
    let old_page = std::mem::replace(&mut tab.project.pages[tab.page], change.page);
    let old_ids = std::mem::replace(&mut tab.project.ids, change.ids);
    if let Err(why) = tab.project.validate() {
        tab.project.pages[tab.page] = old_page;
        tab.project.ids = old_ids;
        *notice = Some(validation_notice(&why));
        return;
    }
    let removed = match change.removed {
        0 => None,
        1 => Some("The move removed 1 constraint.".to_owned()),
        n => Some(format!("The move removed {n} constraints.")),
    };
    *notice = match (removed, lost) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (a, b) => a.or(b),
    };
    tab.selection = change.selection;
    tab.selected_nodes.clear();
    tab.anchor = None;
    tab.step_name = Some(match request {
        RowChange::Move(drag) => {
            tab.active_sketches.insert(old_page.id, drag.target.sketch);
            tab.expanded_sketches.insert(drag.target.sketch);
            "Move"
        }
        RowChange::Remove { .. } => catalogue::REMOVE_FROM_PROFILE,
    });
}

/// The selected elements in the sequence of the selection, with their sketch.
fn selected_elements(selection: &[ElementRef]) -> Option<(Id, Vec<Id>)> {
    let sketch = selection.first()?.sketch;
    let ids = selection.iter().filter(|r| r.sketch == sketch);
    Some((sketch, ids.map(|r| r.element).collect()))
}

/// The actions of the context menu for the selection (spec 019, command table), and the actions
/// that the selection does not permit, with the reason (contract commands.md).
#[derive(Default)]
pub(crate) struct Actions {
    pub menu: Vec<&'static str>,
    pub refused: Vec<(&'static str, &'static str)>,
}

pub(crate) fn actions(page: &sketchanova_doc::Page, selection: &[ElementRef]) -> Actions {
    let selected = Selected::new(page, selection);
    let ends = selected
        .elements
        .iter()
        .filter(|e| e.shape.ends().is_some());
    let ends = ends.count();
    let count = selected.elements.len();
    let index = selected.index.as_ref();
    let locked = |e: &&sketchanova_doc::Element| index.is_some_and(|s| s.is_locked(e));
    let all = || selected.elements.iter().chain(&selected.profiles);
    let common = if all().any(|e| e.link.is_some()) {
        Some("Projected geometry cannot change. Change its source.")
    } else if all().any(locked) {
        Some("The selection contains a locked element.")
    } else {
        None
    };
    let one_profile = selected.profiles.len() == 1;
    let target = selected.profile_of_all();
    let shared = selected.profiles.is_empty()
        && index.is_some_and(|s| {
            let mut elements = selected.elements.iter();
            elements.any(|e| s.profiles_of(e.id).count() > 1)
        });
    let in_a_profile = index.is_some_and(|s| {
        let mut elements = selected.elements.iter();
        elements.any(|e| s.profiles_of(e.id).next().is_some())
    });
    let can_add = one_profile
        && count > 0
        && !selected
            .elements
            .iter()
            .any(|e| selected.is_in(e, selected.profiles[0].id));
    let only_elements = selected.profiles.is_empty();
    // A point has no line, so it cannot be a part of an outline.
    let mut points = selected.elements.iter();
    let points = points.any(|e| e.shape.kind() == "Point");
    // One closed shape is a natural profile already (spec 031, FR-011).
    let closed = matches!(selected.elements[..], [e] if e.shape.is_closed());
    let can_create = only_elements && count > 0 && !points && !closed;
    let separate = index.is_some_and(|s| s.can_separate(&selected.ids()));
    let mut out = Actions::default();
    if selection
        .first()
        .is_some_and(|first| selection.iter().any(|r| r.sketch != first.sketch))
    {
        for label in [
            constrain_tool::PIN,
            constrain_tool::AXIS,
            constrain_tool::SAME,
            constrain_tool::RIGHT,
            constrain_tool::EQUAL,
            constrain_tool::TANGENT,
        ] {
            out.refused.push((label, "Select geometry in one sketch."));
        }
    }
    // The label, if the selection permits it, if the context menu shows it, and the reason.
    for (label, permitted, shown, why) in [
        (
            catalogue::CREATE_PROFILE,
            can_create,
            can_create,
            if only_elements && closed {
                "This shape is closed already. Select two or more elements for a composed profile."
            } else {
                "Select one edge of an outline, or all its edges."
            },
        ),
        (
            catalogue::ADD_TO_PROFILE,
            can_add && !points,
            one_profile && count > 0 && !points,
            "Select one profile and the elements to add. Hold Command or Ctrl to select more.",
        ),
        (
            catalogue::REMOVE_FROM_PROFILE,
            target.is_some(),
            count > 0 && in_a_profile && selected.profiles.len() < 2,
            if shared {
                sketchanova_doc::SHARED_PROFILE
            } else {
                "Select elements of a profile."
            },
        ),
        (
            catalogue::DISSOLVE_PROFILE,
            one_profile && count == 0,
            one_profile && count == 0,
            "Select one profile.",
        ),
        (
            catalogue::JOIN,
            only_elements && ends >= 2 && ends == count,
            only_elements && ends >= 1 && count >= 2,
            "Select two or more lines or arcs, and nothing else.",
        ),
        (
            catalogue::SEPARATE,
            only_elements && separate && ends == count,
            only_elements && ends >= 1,
            "Select only lines and arcs that are connected.",
        ),
    ] {
        if shown && !all().any(|e| e.link.is_some()) {
            out.menu.push(label);
        }
        if let Some(why) = common.or((!permitted).then_some(why)) {
            out.refused.push((label, why));
        }
    }
    out
}

/// The selection of one sketch, divided into elements and profiles. Point elements count as
/// elements; the sketch refuses them with its own reason.
#[derive(Default)]
struct Selected<'a> {
    sketch: Option<Id>,
    index: Option<sketchanova_doc::Index<'a>>,
    elements: Vec<&'a sketchanova_doc::Element>,
    profiles: Vec<&'a sketchanova_doc::Element>,
}

impl<'a> Selected<'a> {
    fn new(page: &'a sketchanova_doc::Page, selection: &[ElementRef]) -> Self {
        let Some((sketch, ids)) = selected_elements(selection) else {
            return Self::default();
        };
        let index = page.sketch(sketch).map(|l| l.geometry.index());
        let all = ids.iter().filter_map(|&id| index.as_ref()?.element(id));
        let (profiles, elements) = all.partition(|e| e.is_composed());
        Self {
            sketch: Some(sketch),
            index,
            elements,
            profiles,
        }
    }

    fn is_in(&self, e: &sketchanova_doc::Element, profile: Id) -> bool {
        let index = self.index.as_ref();
        index.is_some_and(|s| s.profiles_of(e.id).any(|p| p.id == profile))
    }

    fn ids(&self) -> Vec<Id> {
        self.elements.iter().map(|e| e.id).collect()
    }

    /// The profile that Remove from Profile changes: the selected one, or the only profile of all
    /// selected elements (FR-022).
    fn profile_of_all(&self) -> Option<Id> {
        let first = self.elements.first()?;
        let profile = match self.profiles[..] {
            [p] => p,
            [] => {
                let index = self.index.as_ref()?;
                let mut elements = self.elements.iter();
                let one = elements.all(|e| index.profiles_of(e.id).count() == 1);
                index.profiles_of(first.id).next().filter(|_| one)?
            }
            _ => return None,
        };
        let mut elements = self.elements.iter();
        elements
            .all(|e| self.is_in(e, profile.id))
            .then_some(profile.id)
    }
}

/// The clipboard text of the selection (FR-026). The selection is in one sketch (FR-064).
fn copy_text(tab: &Tab) -> Option<String> {
    let sketch = tab.selection.first()?.sketch;
    let ids: Vec<Id> = tab
        .selection
        .iter()
        .filter(|r| r.sketch == sketch)
        .map(|r| r.element)
        .collect();
    let geometry = &tab.project.pages.get(tab.page)?.sketch(sketch)?.geometry;
    let copy = geometry.extract(&ids);
    let implicit = copy
        .constraints
        .iter()
        .filter_map(|c| {
            let sketchanova_sketch::Ref::Element(circle) = *c.refs.first()? else {
                return None;
            };
            (copy.polygon_profile(c).is_some() && !ids.contains(&circle)).then_some(circle)
        })
        .collect();
    Some(sketchanova_io::selection_to_text(&copy, implicit))
}

/// The anchor is the position of the front selected row, back to front.
fn paste_target(tab: &Tab) -> Result<(Id, Option<usize>), SketchError> {
    if tab.selected_nodes.len() > 1 {
        return Err(SketchError::BadValue(
            "Select one sketch or a sketch element, and paste again.",
        ));
    }
    let page = tab
        .project
        .pages
        .get(tab.page)
        .ok_or(SketchError::LockedSketch)?;
    let (sketch, anchor) = if let Some(&id) = tab.selected_nodes.first() {
        if page.sketch(id).is_none() {
            return Err(SketchError::BadValue(
                "A group cannot contain sketch elements. Select a sketch or a sketch element, and paste again.",
            ));
        }
        (id, None)
    } else if let Some(first) = tab.selection.first() {
        let sketch = first.sketch;
        let g = &page
            .sketch(sketch)
            .ok_or(SketchError::NotFound(sketch))?
            .geometry;
        let index = g.index();
        let rows: BTreeSet<_> = tab
            .selection
            .iter()
            .map(|r| {
                index
                    .profiles_of(r.element)
                    .last()
                    .map_or(r.element, |p| p.id)
            })
            .collect();
        (
            sketch,
            g.elements.iter().rposition(|e| rows.contains(&e.id)),
        )
    } else {
        (tab.active_sketch().ok_or(SketchError::LockedSketch)?, None)
    };
    if page
        .sketches()
        .iter()
        .any(|v| v.sketch.id == sketch && v.locked)
    {
        return Err(SketchError::LockedSketch);
    }
    Ok((sketch, anchor))
}

#[cfg(test)]
fn paste_into(tab: &mut Tab, copy: &sketchanova_sketch::Geometry) -> Result<(), SketchError> {
    paste_selection(tab, copy, &BTreeSet::new())
}

fn paste_selection(
    tab: &mut Tab,
    copy: &sketchanova_sketch::Geometry,
    implicit: &BTreeSet<Id>,
) -> Result<(), SketchError> {
    let (sketch, anchor) = paste_target(tab)?;
    let Project { pages, ids, .. } = &mut tab.project;
    let page = pages
        .get_mut(tab.page)
        .ok_or(SketchError::NotFound(sketch))?;
    let used: BTreeSet<_> = page
        .sketches()
        .iter()
        .flat_map(|v| &v.sketch.geometry.elements)
        .map(|e| e.name.clone())
        .collect();
    let geometry = &mut page
        .sketch_mut(sketch)
        .ok_or(SketchError::NotFound(sketch))?
        .geometry;
    let old_len = geometry.elements.len();
    let mut made = geometry.insert(ids, copy)?;
    // The returned rows exclude the children of profiles.
    let new = &mut geometry.elements[old_len..];
    let mut next = BTreeMap::new();
    for (element, source) in new.iter_mut().zip(&copy.elements) {
        if implicit.contains(&source.id)
            && matches!(source.shape, sketchanova_sketch::Shape::Circle { .. })
        {
            made.retain(|id| *id != element.id);
        }
        let base = source
            .name
            .rsplit_once("-copy")
            .filter(|(_, suffix)| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
            .map_or(source.name.as_str(), |(base, _)| base);
        let number = next.entry(base).or_insert(1usize);
        loop {
            let name = format!("{base}-copy{number}");
            *number += 1;
            if !used.contains(&name) {
                element.name = name;
                break;
            }
        }
    }
    if let Some(at) = anchor {
        geometry.elements[at + 1..].rotate_right(copy.elements.len());
    }
    tab.selection = made
        .into_iter()
        .map(|element| ElementRef { sketch, element })
        .collect();
    tab.selected_nodes.clear();
    tab.active_sketches.insert(page.id, sketch);
    if let Some(row) = tab.selection.last() {
        project_tool::parents(page, sketch, row.element)
            .open(&mut tab.closed_groups, &mut tab.expanded_sketches);
        tab.scroll_row = Some(row.element);
    }
    tab.step_name = Some("Paste");
    Ok(())
}

pub struct SketchApp {
    /// The build label `VERSION-BUILD` (spec 034).
    build: &'static str,
    tabs: Vec<Tab>,
    active: usize,
    ribbon: ribbon::RibbonState,
    /// The interface size that the user selected. A small window can show a smaller one.
    interface_size: f32,
    /// The width of the Layers card that the user selected. A small window can show a smaller one.
    layers_width: f32,
    /// The interface size of the current minimum window size.
    min_window_size: Option<f32>,
    untitled: u32,
    /// The ribbon card height of the last frame.
    ribbon_height: f32,
    about_open: bool,
    settings_open: bool,
    glossary_open: bool,
    settings: settings::Settings,
    modal: Option<Modal>,
    /// Set after Save All or Discard All: the next close request quits.
    quit_confirmed: bool,
    /// The pointer colours of the system for the painted hand cursors.
    pointer_colours: hand_cursor::PointerColours,
    /// The active tree tool and the index of its tab.
    tree_tool: Option<(usize, TreeTool)>,
    draw_tool: Option<DrawTool>,
    /// The field for the value of a dimension (specification 039).
    dimension_field: Option<dimension_tool::Field>,
    /// The events for the next frames.
    input: input::InputQueue,
    /// The last refusal from the properties panel. Other notices can replace it.
    panel_refusal: Option<String>,
    /// Keep a refusal through the command or the complete click that ended the edit.
    edit_refusal: Option<String>,
    previous_notice: Option<String>,
    /// The text field with the focus at the end of the last frame.
    text_focus: Option<egui::Id>,
    /// The tab and the page of the last frame.
    text_view: Option<(u64, Option<Id>)>,
    /// The SVG export: its options and the export in progress (spec 016).
    export: export::SvgExport,
    /// The menu in the macOS menu bar (spec 038). Only the program start installs it.
    #[cfg(target_os = "macos")]
    active_menu: Option<macos_menu::NativeMenu>,
    /// Where the menus are now. A failure can keep the menus in the window.
    #[cfg(target_os = "macos")]
    effective_mode: settings::MainMenuMode,
}

impl SketchApp {
    /// `storage` holds the ribbon settings of the last session. If they are missing or damaged,
    /// the ribbon uses the defaults.
    /// The app for the program start: it also reads the system Arial font and the system
    /// pointer colours. `new` does not, so tests do not depend on the host.
    pub fn with_system(
        ctx: &egui::Context,
        storage: Option<&dyn eframe::Storage>,
        build: &'static str,
    ) -> Self {
        let mut app = Self::with_fonts(ctx, storage, &theme::ARIAL_PATHS);
        app.pointer_colours = hand_cursor::PointerColours::read();
        app.build = build;
        #[cfg(target_os = "macos")]
        app.install_menu(ctx);
        app
    }

    pub fn new(ctx: &egui::Context, storage: Option<&dyn eframe::Storage>) -> Self {
        Self::with_fonts(ctx, storage, &[])
    }

    fn with_fonts(
        ctx: &egui::Context,
        storage: Option<&dyn eframe::Storage>,
        paths: &[&str],
    ) -> Self {
        ctx.set_fonts(theme::fonts(paths));
        theme::apply(ctx, &T);
        // The View menu has these keys (spec 017, R8).
        ctx.options_mut(|o| {
            o.zoom_with_keyboard = false;
            // A text edit ends before the click or the drag that follows it (spec 022, FR-008).
            o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Presses;
        });
        let interface_size = interface_size::from_saved(
            storage.and_then(|s| eframe::get_value(s, INTERFACE_SIZE_KEY)),
        );
        let layers_width =
            cards::saved_layers_width(storage.and_then(|s| eframe::get_value(s, LAYERS_WIDTH_KEY)));
        let settings = storage
            .and_then(|s| eframe::get_value(s, SETTINGS_KEY))
            .unwrap_or_default();
        let prefs = storage
            .and_then(|s| eframe::get_value(s, PREFS_KEY))
            .unwrap_or_default();
        Self {
            // `with_system` sets the label of the real build.
            build: "0.0.0-0",
            tabs: start_tabs([FLANGE_SAMPLE, MARK_SAMPLE]),
            active: 0,
            ribbon: ribbon::RibbonState::from_prefs(prefs),
            interface_size,
            layers_width,
            min_window_size: None,
            untitled: 0,
            ribbon_height: 90.0,
            about_open: false,
            settings_open: false,
            glossary_open: false,
            settings,
            modal: None,
            pointer_colours: hand_cursor::PointerColours::default(),
            quit_confirmed: false,
            tree_tool: None,
            draw_tool: None,
            dimension_field: None,
            input: input::InputQueue::default(),
            panel_refusal: None,
            edit_refusal: None,
            previous_notice: None,
            text_focus: None,
            text_view: None,
            export: export::SvgExport::default(),
            #[cfg(target_os = "macos")]
            active_menu: None,
            #[cfg(target_os = "macos")]
            effective_mode: settings::MainMenuMode::Integrated,
        }
    }

    fn project_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            let mut close = None;
            let mut activate = None;
            for (i, tab) in self.tabs.iter().enumerate() {
                let selected = i == self.active;
                let frame = Frame::new()
                    .fill(if selected { T.panel } else { T.chrome })
                    .corner_radius(egui::CornerRadius {
                        nw: 6,
                        ne: 6,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(12, 4))
                    .show(ui, |ui| {
                        ui.set_height(scene_tree_icons::TARGET);
                        let slot = selected.then(|| ui.painter().add(egui::Shape::Noop));
                        let name = if tab.changed() {
                            format!("{} ●", tab.project.name)
                        } else {
                            tab.project.name.clone()
                        };
                        let text = RichText::new(name)
                            .font(theme::display(13.))
                            .color(if selected { T.text } else { T.text_dim });
                        ui.spacing_mut().interact_size.y = scene_tree_icons::TARGET;
                        let label = ui.add(egui::Button::new(text).frame_when_inactive(false));
                        let label = match &tab.path {
                            Some(p) => label.on_hover_text(p.display().to_string()),
                            None => label,
                        };
                        if !selected {
                            theme::decorate(ui, &label, false);
                        } else if label.has_focus() {
                            ui.painter().rect_stroke(
                                label.rect,
                                3,
                                egui::Stroke::new(1., T.text),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if label.clicked() {
                            activate = Some(i);
                        }
                        if scene_tree_icons::icon_button(
                            ui,
                            scene_tree_icons::Role::Close,
                            theme::DARK.text_dim,
                            "Close project",
                        )
                        .on_hover_text("Close project")
                        .clicked()
                        {
                            close = Some(i);
                        }
                        slot
                    });
                if let Some(slot) = frame.inner {
                    ui.painter().set(
                        slot,
                        egui::Shape::Vec(theme::glow(frame.response.rect, true)),
                    );
                }
            }
            if let Some(i) = activate {
                self.activate_project(i);
            }
            if scene_tree_icons::icon_button(
                ui,
                scene_tree_icons::Role::Add,
                theme::DARK.text,
                "New project",
            )
            .on_hover_text("New project")
            .clicked()
            {
                self.new_project();
            }
            if let Some(i) = close {
                self.request_close(i);
            }
        });
    }

    /// Opens an empty project in a new tab and makes it active (FR-008).
    fn new_project(&mut self) {
        self.untitled += 1;
        self.tabs.push(Tab::new(Project::new(format!(
            "Untitled {}",
            self.untitled
        ))));
        self.activate_project(self.tabs.len() - 1);
    }

    fn activate_project(&mut self, index: usize) {
        if index != self.active {
            self.dismiss_warning();
            self.stop_draw(None);
            self.dismiss_show_sketch();
            if let Some(tab) = self.tabs.get_mut(self.active) {
                tab.clear_constraint_hover();
                tab.selected_page = None;
                tab.dimension = None;
                tab.tree_menu = None;
                tab.tree_drag = None;
                tab.cancel_control_drag();
            }
            self.active = index;
        }
    }

    fn dismiss_show_sketch(&mut self) {
        if matches!(self.modal, Some(Modal::ShowSketch(..))) {
            self.modal = None;
        }
    }

    /// Closes the project in tab `i`. If no tab is left, open an empty project.
    fn close_project(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        if i == self.active {
            self.stop_draw(None);
            self.dismiss_show_sketch();
        } else if i < self.active {
            self.active -= 1;
            if let Some(line) = &mut self.draw_tool {
                line.target.tab -= 1;
            }
            if let Some(Modal::ShowSketch(target, _)) = &mut self.modal {
                target.tab -= 1;
            }
        }
        self.tabs.remove(i);
        if self.tabs.is_empty() {
            self.new_project();
        }
        self.active = self.active.min(self.tabs.len() - 1);
    }

    fn apply(&mut self, action: menu_bar::MenuAction, ctx: &egui::Context) {
        self.dismiss_warning();
        use menu_bar::MenuAction::*;
        match action {
            About => self.about_open = true,
            Glossary => self.glossary_open = true,
            Settings => self.settings_open = true,
            NewProject => self.new_project(),
            Open => self.open(),
            Save => {
                self.save_or_report(self.active, false);
            }
            SaveAs => {
                self.save_or_report(self.active, true);
            }
            DeletePage => {
                if let Some(t) = self.tabs.get(self.active) {
                    self.ask_delete_page(t.page);
                }
            }
            CloseProject => self.request_close(self.active),
            Copy => self.copy(ctx),
            Paste => {
                if self.ribbon.tool.is_none() && self.tree_tool.is_none() {
                    self.input.request_paste();
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                }
            }
            // A shortcut also comes here if the menu entry is disabled.
            Undo | Redo => {
                if self.step_lock(action).is_none() {
                    self.undo_or_redo(action == Redo);
                }
            }
            // A shortcut also comes here if the menu entry is disabled. Then nothing changes.
            LargerInterface | SmallerInterface | StandardInterface => {
                if let Some(Ok(size)) = self.next_interface_size(action, window_at_standard(ctx)) {
                    self.interface_size = size;
                    ctx.request_repaint();
                }
            }
            // The close request comes back in the next frame and asks for changes (research
            // D15). eframe saves the preferences when the window closes (FR-010).
            Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// Why a menu command is disabled now, if it is. The two menu locations use it.
    fn why_disabled(
        &self,
        action: menu_bar::MenuAction,
        window: egui::Vec2,
    ) -> Option<&'static str> {
        use menu_bar::MenuAction::*;
        match action {
            DeletePage => {
                let pages = self.tabs.get(self.active);
                let pages = pages.map_or(0, |t| t.project.pages.len());
                delete_page_lock(pages, self.blocked())
            }
            Undo | Redo => self.step_lock(action),
            Copy => self.copy_lock(),
            Paste => paste_lock(self.ribbon.tool.is_some() || self.tree_tool.is_some()),
            _ => self
                .next_interface_size(action, window)
                .and_then(Result::err),
        }
    }

    /// Why Undo or Redo is disabled, if it is (spec 022, FR-013).
    fn step_lock(&self, action: menu_bar::MenuAction) -> Option<&'static str> {
        if let Some(why) = lock_reason(self.blocked(), false, Guarded::TreeChange) {
            return Some(why);
        }
        let [undo, redo] = self.step_names();
        match action {
            menu_bar::MenuAction::Redo => redo.is_none().then_some("There is no step to redo."),
            _ => undo.is_none().then_some("There is no step to undo."),
        }
    }

    /// The names of the steps for the Edit menu.
    fn step_names(&self) -> [Option<&'static str>; 2] {
        let point = self
            .draw_tool
            .as_ref()
            .is_some_and(DrawTool::has_only_first);
        let history = self.tabs.get(self.active).map(|t| &t.history);
        [
            if point {
                Some(
                    if self.draw_tool.as_ref().is_some_and(|t| t.first.is_some()) {
                        "Choice"
                    } else {
                        "Point"
                    },
                )
            } else {
                history.and_then(History::undo_name)
            },
            history.and_then(History::redo_name),
        ]
    }

    /// The first point of the Line tool is not in the project. Undo removes only this point. The
    /// line that Redo restores is not a part of the present series (spec 029).
    fn undo_or_redo(&mut self, redo: bool) {
        let point = self
            .draw_tool
            .as_mut()
            .is_some_and(|t| (redo || t.has_only_first()) && t.end_series());
        if point && !redo {
            return;
        }
        // A notice about the undone action is not correct any more.
        self.ribbon.notice = None;
        if let Some(tab) = self.tabs.get_mut(self.active) {
            let old = tab.step(redo);
            // The deletion occurs again, so its effect shows again (spec 022, FR-020).
            if let Some(old) = old.filter(|_| redo) {
                let pages = &tab.project.pages;
                self.ribbon.notice = old.pages.iter().find_map(|before| {
                    let after = pages.iter().find(|p| p.id == before.id)?;
                    lost_notice(before, after)
                });
            }
        }
        // The Line tool continues on the page and the sketch that show now.
        if let Some(target) = self.draw_target()
            && let Some(tool) = self.draw_tool.as_ref().filter(|t| t.target != target)
            && self.draw_access(target) == Access::Editable
        {
            self.draw_tool = Some(DrawTool::new(tool.kind, target));
        }
    }

    /// The one place that makes steps, after all panels (spec 022, FR-008). An action is complete
    /// if no pointer button is down and no text field has the focus.
    fn record_steps(&mut self, ctx: &egui::Context, finishing: bool) {
        let focus = ctx
            .memory(egui::Memory::focused)
            .filter(|_| ctx.text_edit_focused());
        let left = self.text_focus.filter(|&id| Some(id) != focus);
        self.text_focus = focus;
        if let Some(id) = left {
            // The next edit in this field starts with an empty Undo of its own.
            ctx.data_mut(|d| d.remove::<egui::text_edit::TextEditState>(id));
            let cancelled = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            for tab in &mut self.tabs {
                tab.edit_ended = true;
                // The open change is only the text edit, because the last action is a step.
                if cancelled && tab.history.is_open(&tab.project) {
                    tab.project = tab.history.current().clone();
                }
            }
        }
        let down = pointer_busy(ctx);
        for tab in &mut self.tabs {
            if tab.control_drag.is_some() || tab.name_edit.is_some() {
                continue;
            }
            // During a press, `shown` stays as it was before it: a drag can clear the selection.
            if tab.edit_ended || (!down && focus.is_none()) {
                let open = tab.history.is_open(&tab.project);
                let result = tab.record();
                if open && self.ribbon.warning.is_some() && !matches!(result, Ok(Some(_))) {
                    self.ribbon.warning = None;
                    tab.lock_flash = None;
                }
                // A refusal from the same click has priority over the dimension notice.
                let old = self.ribbon.notice.as_ref().is_some_and(|n| {
                    n.starts_with(REFUSED) || self.panel_refusal.as_ref() == Some(n)
                });
                match result {
                    Err(why) => {
                        if finishing {
                            self.edit_refusal = Some(why.clone());
                        }
                        self.ribbon.notice = Some(why);
                        ctx.request_repaint();
                    }
                    Ok(change) => {
                        if open && old && self.edit_refusal.is_none() {
                            self.panel_refusal = None;
                            self.ribbon.notice = None;
                            ctx.request_repaint();
                        }
                        if change.is_some()
                            && self.ribbon.warning.is_none()
                            && (self.ribbon.notice.is_none()
                                || (!old && self.ribbon.notice == self.previous_notice))
                        {
                            self.ribbon.notice = change;
                            ctx.request_repaint();
                        }
                    }
                }
            } else if !down && !tab.history.is_open(&tab.project) {
                tab.shown = tab.shown_now();
            }
        }
    }

    /// The size after a View command, or why the command is disabled. `None`: a different command.
    fn next_interface_size(
        &self,
        action: menu_bar::MenuAction,
        window: egui::Vec2,
    ) -> Option<Result<f32, &'static str>> {
        use menu_bar::MenuAction::*;
        match action {
            LargerInterface => Some(interface_size::larger(self.interface_size, window)),
            SmallerInterface => Some(interface_size::smaller(self.interface_size, window)),
            StandardInterface => Some(interface_size::standard(self.interface_size)),
            _ => None,
        }
    }

    /// Shows the selected interface size, or the largest size that fits (spec 017, R8).
    fn sync_interface_size(&mut self, ctx: &egui::Context) {
        ctx.set_zoom_factor(interface_size::used(
            self.interface_size,
            window_at_standard(ctx),
        ));
        // The window library multiplies the minimum window size by the interface size. Without
        // this correction, a large size also makes the smallest window larger after a restart.
        let shown = ctx.zoom_factor();
        if self.min_window_size != Some(shown) {
            self.min_window_size = Some(shown);
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(
                interface_size::MIN_WINDOW / shown,
            ));
        }
    }

    /// Stops an active tool with no change, before a close or a quit (spec edge cases).
    fn stop_tool(&mut self) {
        self.ribbon.stop_tool();
        self.draw_tool = None;
        self.drop_tree_tool();
    }

    /// Stops the tree tool with no change. Insert from Sketch goes back to its target page.
    fn drop_tree_tool(&mut self) {
        if let Some((i, TreeTool::Insert(t))) = self.tree_tool.take()
            && let Some(tab) = self.tabs.get_mut(i)
            && let Some(index) = t.target_index(&tab.project)
            && index != tab.page
        {
            tab.show_page(index);
        }
    }

    /// Copy and paste with the shortcuts and the context menu (FR-026, FR-027). Only with no
    /// ribbon tool, as the context menu.
    fn clipboard(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.events.contains(&egui::Event::Copy)) {
            self.copy(ctx);
        }
        let paste = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });
        let (Some(text), Some(tab)) = (paste, self.tabs.get_mut(self.active)) else {
            return;
        };
        // A paste must not become a part of a drag.
        if pointer_busy(ctx) || tab.control_drag.is_some() {
            return;
        }
        let result = match sketchanova_io::selection_from_text(&text) {
            None => Ok(()),
            Some(Err(e)) => Err(e.to_string()),
            Some(Ok(copy)) => paste_selection(tab, &copy.geometry, &copy.implicit_circles)
                .map_err(|e| e.to_string()),
        };
        if let Err(e) = result {
            self.modal = Some(Modal::Error(e));
        }
    }

    fn copy_lock(&self) -> Option<&'static str> {
        let active = self.ribbon.tool.is_some() || self.tree_tool.is_some();
        let Some(tab) = self.tabs.get(self.active) else {
            return Some("Select an element first.");
        };
        let Some(page) = tab.project.pages.get(tab.page) else {
            return Some("Select an element first.");
        };
        copy_lock(page, &tab.selection, active)
    }

    fn copy(&self, ctx: &egui::Context) {
        if self.copy_lock().is_none()
            && let Some(text) = self.tabs.get(self.active).and_then(copy_text)
        {
            ctx.copy_text(text);
        }
    }

    /// Close Project and "×": asks first if the project has changes (FR-047).
    fn request_close(&mut self, i: usize) {
        if i == self.active || self.draw_tool.is_none() {
            self.stop_tool();
        }
        match self.tabs.get(i) {
            Some(t) if t.changed() => self.modal = Some(Modal::ConfirmClose { tab: i }),
            _ => self.close_project(i),
        }
    }

    /// Opens a project file in a new tab. If the file is open already, its tab becomes active.
    fn open(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(FILE_FILTER.0, FILE_FILTER.1)
            .pick_file()
        else {
            self.discard_menu_events();
            return;
        };
        self.discard_menu_events();
        self.open_path(path);
    }

    fn open_path(&mut self, path: PathBuf) {
        let path = canonical(path);
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.path.as_deref() == Some(&*path))
        {
            self.activate_project(i);
            return;
        }
        match sketchanova_io::open(&path) {
            Ok(mut o) => {
                // The update of old projections can change the geometry, so check it again.
                refresh_all(&mut o.project);
                if let Err(why) = o.project.validate() {
                    let error = sketchanova_io::FileError::Invalid(why);
                    self.modal = Some(Modal::Error(error.to_string()));
                    return;
                }
                if let Some(old) = o.upgraded_from {
                    self.modal = Some(Modal::Info(format!(
                        "This file has format version {old}. SketchaNova changed it to version {}. \
                         When you save, older SketchaNova versions cannot open the file.",
                        sketchanova_io::FORMAT_VERSION
                    )));
                }
                let mut tab = Tab::new(o.project);
                tab.path = Some(path);
                tab.upgraded_from = o.upgraded_from;
                self.tabs.push(tab);
                self.activate_project(self.tabs.len() - 1);
            }
            Err(e) => self.modal = Some(Modal::Error(e.to_string())),
        }
    }

    /// Saves tab `i`. `ask` or a project with no file opens the file window first. `Ok(false)`:
    /// the user cancelled the file window.
    fn save_tab(&mut self, i: usize, ask: bool) -> Result<bool, sketchanova_io::FileError> {
        let Some(tab) = self.tabs.get(i) else {
            return Ok(false);
        };
        let new_path = if ask || tab.path.is_none() {
            let window = rfd::FileDialog::new()
                .add_filter(FILE_FILTER.0, FILE_FILTER.1)
                .set_file_name(proposed_file_name(tab));
            let chosen = export::ask_new_path(project_path, |again| {
                export::save_window(window.clone(), again)
            });
            self.discard_menu_events();
            let Some(path) = chosen else {
                return Ok(false);
            };
            Some(path)
        } else {
            None
        };
        let Some(tab) = self.tabs.get_mut(i) else {
            return Ok(false);
        };
        // The file gets the open text edit, so the edit is a step. Esc cannot remove it later.
        tab.end_name_edit();
        let change = tab.record().map_err(sketchanova_io::FileError::Invalid)?;
        if self.ribbon.warning.is_none() && self.ribbon.notice.is_none() {
            self.ribbon.notice = change;
        }
        let Some(path) = new_path.or_else(|| tab.path.clone()) else {
            return Ok(false);
        };
        sketchanova_io::save(&path, &tab.project)?;
        tab.saved = tab.project.clone();
        tab.path = Some(canonical(path));
        tab.upgraded_from = None;
        Ok(true)
    }

    /// [`Self::save_tab`], with an error window if the save fails. True if the file is saved.
    /// A save over a file of an older format asks first (FR-054); Save As writes a new file.
    // shortcut: after this question, Close and Quit do not continue; the user selects them again.
    fn save_or_report(&mut self, i: usize, ask: bool) -> bool {
        if !ask && self.tabs.get(i).is_some_and(|t| t.upgraded_from.is_some()) {
            self.modal = Some(Modal::ConfirmUpgrade { tab: i });
            return false;
        }
        self.write_or_report(i, ask)
    }

    fn write_or_report(&mut self, i: usize, ask: bool) -> bool {
        // The file never contains an empty name from an edit that is not complete.
        if let Some(tab) = self.tabs.get_mut(i) {
            tab.end_name_edit();
        }
        match self.save_tab(i, ask) {
            Ok(saved) => saved,
            Err(e) => {
                self.modal = Some(Modal::Error(e.to_string()));
                false
            }
        }
    }

    /// Takes the result of an export. An error waits until no other window is open.
    fn poll_export(&mut self, ctx: &egui::Context) {
        if self.modal.is_none()
            && let Some(e) = self.export.poll(ctx)
        {
            self.modal = Some(Modal::Error(e.to_string()));
        }
        if self.ribbon.tool != Some(export::SVG) {
            self.export.done = None;
        }
    }

    /// Quit and the window close button: if a project has changes, stop the close and ask.
    fn check_quit(&mut self, ctx: &egui::Context) {
        let close = ctx.input(|i| i.viewport().close_requested());
        if self.quit_confirmed {
            return;
        }
        self.stop_tool();
        // A name that the user typed is a change too.
        for tab in &mut self.tabs {
            tab.end_name_edit();
        }
        if self.tabs.iter().any(Tab::changed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.modal = Some(Modal::ConfirmQuit);
        } else if !close {
            // The confirmation prevents a new wait if the pointer moves in the next frame.
            self.quit(ctx);
        }
    }
}

/// The window size in points at the standard interface size.
fn window_at_standard(ctx: &egui::Context) -> egui::Vec2 {
    ctx.content_rect().size() * ctx.zoom_factor()
}

impl eframe::App for SketchApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        #[cfg(target_os = "macos")]
        let commands = {
            let editing = ctx.text_edit_focused()
                || self
                    .tabs
                    .get(self.active)
                    .is_some_and(|t| t.name_edit.is_some());
            // The text field handles its own shortcuts. A later focus change cannot give them to the project.
            std::iter::from_fn(|| self.active_menu.as_mut()?.next())
                .filter(move |a| !(editing && a.edits_text()))
        };
        #[cfg(not(target_os = "macos"))]
        let commands = [];
        self.input.divide(
            raw_input,
            commands,
            pointer_busy(ctx),
            controls::focused_number(ctx).as_ref(),
        );
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, INTERFACE_SIZE_KEY, &self.interface_size);
        eframe::set_value(storage, SETTINGS_KEY, &self.settings);
        eframe::set_value(storage, LAYERS_WIDTH_KEY, &self.layers_width);
        eframe::set_value(storage, PREFS_KEY, &self.ribbon.to_prefs());
    }

    // A minimized window has no frame. A menu command shows the window, so that it can run.
    #[cfg(target_os = "macos")]
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if (self.input.has_menu() || self.active_menu.as_ref().is_some_and(|m| m.has_pending()))
            && ctx.input(|i| i.viewport().minimized) == Some(true)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // A press closes the warning. A dimension that was dark at the press takes no input.
        self.ribbon.dark_causes = self
            .ribbon
            .warning
            .as_ref()
            .filter(|w| {
                ctx.input(|i| i.pointer.any_pressed())
                    && w.start
                        .is_some_and(|s| layers::flash(&ctx, s) == Some(false))
            })
            .map(|w| w.constraints.clone())
            .unwrap_or_default();
        if self.edit_refusal.is_none()
            && self.panel_refusal.is_some()
            && ctx.input(|i| i.pointer.any_pressed())
        {
            self.dismiss_warning();
        }
        if let Some(w) = &self.ribbon.warning
            && (self.draw_target() != Some(w.target)
                || self
                    .tabs
                    .get(self.active)
                    .is_some_and(|t| t.history.is_open(&t.project))
                || ctx.input(|i| i.pointer.any_pressed() || i.key_pressed(egui::Key::Escape)))
        {
            self.dismiss_warning();
        }
        let tool_before = self.ribbon.tool;

        // An edit whose field was not visible in the last frame is complete.
        for tab in &mut self.tabs {
            match &mut tab.name_edit {
                Some(edit) if edit.seen => edit.seen = false,
                _ => tab.end_name_edit(),
            }
        }
        // The lock of a tool that started at the end of the last frame applies to the shortcuts.
        self.sync_tree_tool();
        let frame = self.input.read(&ctx);
        if self.input.needs_frame() {
            ctx.request_repaint();
        }
        if frame.close {
            self.check_quit(&ctx);
        } else if !self.quit_confirmed && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        self.sync_interface_size(&ctx);
        // The state at the frame start tells if a click or Esc was for a menu or About (R4).
        let menu_open = egui::Popup::is_any_open(&ctx) || self.window_open();
        // A text field has its own Undo (spec 022, FR-014). The field of a new name edit gets the
        // focus only after its first frame.
        let editing = ctx.text_edit_focused()
            || self
                .tabs
                .get(self.active)
                .is_some_and(|t| t.name_edit.is_some());
        // A command during a drag would become a part of the drag.
        let busy = pointer_busy(&ctx);
        if !busy
            && (!self.window_open() || matches!(self.modal, Some(Modal::CloseProfile(_))))
            && let Some(action) = menu_bar::shortcuts(&ctx, editing, &|a| self.menu_owns(a))
            && (!self.window_open() || action == menu_bar::MenuAction::Undo)
        {
            egui::Popup::close_all(&ctx);
            self.apply(action, &ctx);
        }
        #[cfg(target_os = "macos")]
        if let Some(action) = frame.menu {
            self.run_menu_command(&ctx, action);
        }
        let search_open = self.ribbon.search_open();
        // Esc cancels only the drag, not also the active tool (FR-010).
        let dragging = ctx.input(|i| i.pointer.primary_down());
        let drag_cancelled = self.tabs.get_mut(self.active).is_some_and(|tab| {
            let value = dragging && tab.history.is_open(&tab.project);
            let drag = tab.tree_drag.is_some() || tab.control_drag.is_some();
            if !(drag || value)
                || !ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
            {
                return false;
            }
            tab.tree_drag = None;
            if tab.control_drag.is_some() {
                tab.cancel_control_drag();
            } else if value {
                // A number or a colour.
                tab.project = tab.history.current().clone();
                ctx.stop_dragging();
            }
            ctx.request_repaint();
            true
        });
        if !drag_cancelled
            && !menu_open
            && !search_open
            && self.text_focus.is_none()
            && self.ribbon.draw_kind().is_none()
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.ribbon.stop_tool();
        }
        self.sync_tree_tool();
        self.poll_export(&ctx);
        let typing = ui.ctx().egui_wants_keyboard_input();
        if !menu_open && !typing && self.ribbon.tool.is_none() && self.tree_tool.is_none() {
            self.clipboard(&ctx);
        }
        // The search shortcuts (FR-012). `S` operates only when no text field has the focus.
        let window = self.window_open() || self.dimension_field.is_some();
        if !window
            && !busy
            && ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
                    || (!typing && i.consume_key(egui::Modifiers::NONE, egui::Key::S))
            })
        {
            self.ribbon.focus_search = true;
        }
        // The search behind a modal window must not start a command (spec 019, FR-039).
        if window {
            self.ribbon.query.clear();
            self.ribbon.focus_search = false;
        }
        let mut action = None;
        Panel::top("menu_bar")
            .frame(
                Frame::new()
                    .fill(T.chrome)
                    .inner_margin(Margin::symmetric(12, 0)),
            )
            .exact_size(MENU_HEIGHT)
            .show(ui, |ui| {
                let disabled = |a| self.why_disabled(a, window_at_standard(&ctx));
                action = menu_bar::show(
                    ui,
                    &disabled,
                    self.step_names(),
                    self.build,
                    self.system_mode(),
                );
            });
        if let Some(action) = action {
            self.apply(action, &ctx);
        }
        Panel::top("project_tabs")
            .frame(Frame::new().fill(T.chrome).inner_margin(Margin {
                left: 12,
                right: 12,
                top: 4,
                bottom: 0,
            }))
            .exact_size(TABS_HEIGHT)
            .show(ui, |ui| self.project_tabs(ui));

        menu_bar::about(&ctx, &mut self.about_open, self.build);
        self.settings_window(&ctx);
        glossary::window(&ctx, &mut self.glossary_open);
        // Only the question of a page keeps the selection of the page (spec 027, FR-016).
        let page_question = matches!(self.modal, Some(Modal::DeletePage { .. }));
        self.show_modal(&ctx);
        self.sync_draw_tool();
        self.update_sketch_access();
        let canvas_blocked = menu_open || search_open || self.window_open();
        // A tool change, an active sketch change or a blocked canvas cancels a control point
        // drag (FR-023). A page or tab change cancels it in `show_page` and `activate_project`.
        let tool_input = self.cursor_command().is_some();
        if let Some(tab) = self.tabs.get_mut(self.active)
            && tab.control_drag.as_ref().is_some_and(|d| {
                canvas_blocked
                    || tool_input
                    || d.tool != self.ribbon.tool
                    || tab.active_sketch() != Some(d.sketch)
            })
        {
            tab.cancel_control_drag();
        }
        // The same field shows a value of a different page or project now. Its text and its own
        // Undo belong to the old one (spec 022, FR-003).
        let view = self.tabs.get(self.active).map(|t| (t.uid, t.page_id()));
        if view != self.text_view {
            self.text_view = view;
            if self.text_focus.is_some() {
                ctx.memory_mut(egui::Memory::stop_text_input);
            }
        }
        // A drag of a row cannot continue behind a window.
        let window = self.window_open();
        if window {
            if let Some(tab) = self.tabs.get_mut(self.active) {
                tab.tree_drag = None;
            }
            // A text field behind the window must not get more text.
            if self.text_focus.is_some() {
                ctx.memory_mut(egui::Memory::stop_text_input);
            }
        }
        let index = self.active;
        let blocked = self.blocked();
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        // The field of a new name edit does not have the focus yet.
        let keys = !canvas_blocked
            && self.dimension_field.is_none()
            && !busy
            && !ctx.text_edit_focused()
            && tab.name_edit.is_none()
            && tab.tree_drag.is_none()
            && tab.control_drag.is_none();
        let mut delete_items = false;
        let mut delete_page = None;
        if keys {
            use egui::{Key, Modifiers};
            if !tab.page_is_selected() {
                delete_items =
                    ui.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace));
            } else if !editing {
                // A focused control gets Enter. The tab acts on it as a click.
                if !ctx.egui_wants_keyboard_input()
                    && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
                    && lock_reason(blocked, false, Guarded::PageChange).is_none()
                    && let Some(page) = tab.project.pages.get(tab.page)
                {
                    tab.name_edit = Some(page_tabs::rename(page));
                }
                if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Backspace))
                    && delete_page_lock(tab.project.pages.len(), blocked).is_none()
                {
                    delete_page = Some(page_tabs::PageAction::Delete(tab.page));
                }
            }
        }
        let screen = ui.available_rect_before_wrap();
        let layers_width = cards::used_layers_width(self.layers_width, screen.width());
        let c = cards::card_layout(
            screen,
            self.ribbon_height,
            STRIP_HEIGHT,
            WORKSPACE_WIDTH,
            [layers_width, cards::PROPERTIES_WIDTH],
            T.card_gap,
        );
        let draw_was_active = self.draw_tool.is_some();
        let selection = tab.selection.clone();
        if ctx.pointer_hover_pos().is_none() || canvas_blocked {
            tab.clear_constraint_hover();
        }
        let old_glow = tab.constraint_glow;
        let modal_before_canvas = self.modal.is_some();
        let (out, cursor) = egui::CentralPanel::no_frame()
            .show(ui, |ui| {
                let tool = match &mut self.tree_tool {
                    Some((i, TreeTool::Project(t))) if *i == index => Some(t),
                    _ => None,
                };
                let field = self
                    .dimension_field
                    .as_ref()
                    .and_then(|f| Some((f.target.sketch_id, f.constraint(&f.before)?)));
                canvas::show(
                    ui,
                    tab,
                    &mut self.ribbon,
                    c.clear,
                    canvas_blocked || self.dimension_field.is_some(),
                    tool,
                    self.draw_tool.as_mut(),
                    self.settings.connect_points,
                    field,
                )
            })
            .inner;
        let finish = out.finish;

        // The canvas or the layers panel can change the selection in this frame.
        if let Some(page) = tab.project.pages.get(tab.page) {
            self.ribbon.refused = actions(page, &tab.selection).refused;
        }

        // The ribbon height comes from the content. The next frame uses it for the layout.
        let ribbon = card(&ctx, "ribbon", c.ribbon, false, |ui| self.ribbon.show(ui));
        if (ribbon.height() - self.ribbon_height).abs() > 0.5 {
            self.ribbon_height = ribbon.height();
            ctx.request_repaint();
        }
        // The menu needs space for its own frame and a gap under it.
        self.ribbon.menu_top =
            ribbon.bottom() + 3.0 * T.card_gap + 2.0 * f32::from(cards::CARD_MARGIN);
        let workspace = card(&ctx, "workspace", c.workspace, true, |ui| {
            ui.centered_and_justified(|ui| self.ribbon.workspace_button(ui));
        });
        let tool = match &mut self.tree_tool {
            Some((i, t)) if *i == index => Some(t),
            _ => None,
        };
        let mut clip = out.clip;
        let (layers, page_action) = page_tabs::card(
            &ctx,
            c.layers,
            tab,
            blocked,
            keys && !editing,
            page_question,
            |ui, tab| {
                clip = layers::show(
                    ui,
                    tab,
                    tool,
                    blocked,
                    self.ribbon.tool.is_some(),
                    &mut self.modal,
                    &mut self.ribbon.notice,
                )
                .or(clip);
            },
        );
        delete_items |= clip == Some(canvas::Clip::Delete);
        if let Some(width) = cards::layers_edge(&ctx, layers) {
            self.layers_width = cards::used_layers_width(width, screen.width());
            ctx.request_repaint();
        }
        if self.ribbon.tool.is_some() || blocked.is_some() {
            tab.dimension = None;
        }
        tab.check_dimension_selection();
        let mut hover = constraint_list::Hover {
            blocked: canvas_blocked
                || ctx.pointer_hover_pos().is_none()
                || self.ribbon.search_open()
                || egui::Popup::is_any_open(&ctx)
                || self.dimension_field.is_some()
                || ctx.dragged_id().is_some()
                || ctx.input(|i| i.pointer.any_down()),
            ..Default::default()
        };
        if let Some((id, related)) = out.constraint_hit {
            hover.glow = Some((id, Place::Canvas));
            hover.reveal = old_glow != hover.glow;
            hover.related = related;
        }
        if let Some((page, row, start, _)) = tab.value_flash
            && (tab.page_id() != Some(page)
                || !matches!(tab.selection.as_slice(),[r] if r.element==row)
                || layers::flash(&ctx, start).is_none()
                || tab
                    .project
                    .pages
                    .get(tab.page)
                    .and_then(|p| p.element(tab.selection[0]))
                    .and_then(|(s, _)| polygon::of(&s.geometry, row))
                    .is_none())
        {
            tab.value_flash = None;
        }
        let mut ask = properties::Ask::Nothing;
        let analyse = self.ribbon.analyse_tool();
        let tool = match &mut self.tree_tool {
            Some((i, t)) if *i == index => Some(t),
            _ => None,
        };
        let properties = card(&ctx, "properties", c.properties, false, |ui| {
            ask = if self.ribbon.tool == Some(export::SVG) {
                properties::export(ui, tab, &mut self.export)
            } else {
                let kind = self
                    .draw_tool
                    .as_ref()
                    .filter(|t| t.command().is_none() && t.dimension_command().is_none())
                    .map(|t| t.kind.label());
                let draw = kind.map(|name| {
                    let mode = self
                        .ribbon
                        .ws()
                        .find(name)
                        .and_then(|cmd| self.ribbon.mode(cmd));
                    properties::DrawProperties {
                        name,
                        mode: mode.map(|m| m.name),
                        connect: &mut self.settings.connect_points,
                        sides: (name == draw_tool::POLYGON)
                            .then_some(&mut self.ribbon.prefs.polygon_sides),
                    }
                });
                properties::show(ui, tab, analyse, tool, draw, &mut hover)
            };
        });
        let painted_glow = old_glow.is_some() || hover.glow.is_some();
        tab.constraint_glow = hover.glow;
        if old_glow != tab.constraint_glow || hover.related != tab.constraint_hover {
            tab.constraint_hover = hover.related;
            ctx.request_repaint();
        }
        if delete_items && let Some(d) = &tab.dimension {
            delete_items = false;
            let (sketch, id) = (d.sketch, d.id);
            if let Some(page) = tab.project.pages.get(tab.page) {
                if page
                    .sketch(sketch)
                    .and_then(|s| s.geometry.constraint(id))
                    .is_some_and(|c| {
                        matches!(c.kind, sketchanova_sketch::ConstraintKind::Polygon { .. })
                    })
                {
                    self.ribbon.notice = Some(dimension_marks::KEEP.into());
                } else if canvas::dimension_locked(page, sketch, id) {
                    canvas::lock_dimension(ui, tab, sketch, id);
                } else if let Some(g) = page.sketch(sketch).map(|s| &s.geometry)
                    && let Some(layout) = g.constraint(id).and_then(|c| g.dimension_layout(c))
                {
                    ask = properties::Ask::DeleteConstraint(
                        sketch,
                        id,
                        canvas::screen_pos(&tab.view, c.clear, layout.text),
                    );
                }
            }
        }
        if let Some((sketch, id, at)) = out.delete_dimension {
            ask = properties::Ask::DeleteConstraint(sketch, id, at);
        }
        if let properties::Ask::DeleteConstraint(sketch, id, at) = ask
            && let Some(page) = tab.page_id()
        {
            self.modal = Some(Modal::DeleteConstraint {
                tab: tab.uid,
                page,
                sketch,
                id,
                at,
            });
            ctx.request_repaint();
        }
        if let properties::Ask::SetDimension(sketch, id, value) = ask
            && let Some(page) = tab.project.pages.get_mut(tab.page)
        {
            match page.set_dimension(sketch, id, value) {
                Ok(()) => {
                    tab.step_name = Some(dimension_tool::CHANGE_STEP);
                    self.ribbon.notice = None;
                }
                Err(error) => {
                    let target = DrawTarget {
                        tab: index,
                        page_id: page.id,
                        sketch_id: sketch,
                    };
                    let warning = constraint_marks::Warning::new(target, error);
                    if frame.finishing {
                        self.edit_refusal = Some(warning.text.clone());
                    }
                    self.ribbon.warning = Some(warning);
                }
            }
            ctx.request_repaint();
        }
        if let properties::Ask::Select(r) = ask
            && let Some(page) = tab.project.pages.get(tab.page)
        {
            select(&mut tab.selection, Some(r), false);
            tab.selected_nodes.clear();
            project_tool::parents(page, r.sketch, r.element)
                .open(&mut tab.closed_groups, &mut tab.expanded_sketches);
            tab.scroll_row = Some(r.element);
            ctx.request_repaint();
        }
        if ask == properties::Ask::RemoveProjection {
            delete_items = true;
        }
        if let properties::Ask::Refused(why) | properties::Ask::Notice(why) = &ask {
            self.panel_refusal = matches!(ask, properties::Ask::Refused(_)).then(|| why.clone());
            if frame.finishing {
                self.edit_refusal = self.panel_refusal.clone();
            }
            self.ribbon.notice = Some(why.clone());
        }
        if ask == properties::Ask::StopTool {
            self.ribbon.stop_tool();
        }
        if ask == properties::Ask::ExportSvg
            && let Some(page) = tab.project.pages.get(tab.page)
            && let Some(path) = export::ask_path(&tab.project, page)
            && let Err(e) = self.export.start(page.clone(), path, &ctx)
        {
            self.modal = Some(Modal::Error(e.to_string()));
        }
        if (finish || ask == properties::Ask::Project)
            && let Some((_, TreeTool::Project(t))) = &self.tree_tool
        {
            match tab
                .project
                .pages
                .get_mut(tab.page)
                .ok_or(SketchError::NotFound(t.target_page))
                .and_then(|page| t.finish(page, &mut tab.project.ids))
            {
                Ok(_) => {
                    tab.step_name = Some("Project");
                    self.ribbon.stop_tool();
                    self.tree_tool = None;
                }
                Err(e) => self.modal = Some(Modal::Error(e.to_string())),
            }
        }
        if ask == properties::Ask::Insert
            && let Some((_, TreeTool::Insert(t))) = &self.tree_tool
        {
            match t.take(&mut tab.project) {
                Ok((page, refs)) => {
                    tab.step_name = Some(INSERT);
                    tab.show_page(page);
                    tab.selection = refs;
                    self.ribbon.stop_tool();
                    self.tree_tool = None;
                }
                Err(e) => self.modal = Some(Modal::Error(e.to_string())),
            }
        }
        if tab.selection != selection {
            ctx.request_repaint();
        }
        match clip {
            Some(canvas::Clip::Copy) => self.apply(menu_bar::MenuAction::Copy, &ctx),
            Some(canvas::Clip::Paste) => self.apply(menu_bar::MenuAction::Paste, &ctx),
            Some(canvas::Clip::Delete) | None => {}
        }
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let strip = card(&ctx, "view_bar", c.strip, true, |ui| {
            view_bar::show(ui, tab)
        });
        let page_action = page_action.or(delete_page);
        match page_action {
            Some(page_tabs::PageAction::Show(page)) => tab.show_page(page),
            Some(page_tabs::PageAction::Select(page)) => tab.select_page(page),
            Some(page_tabs::PageAction::Add) => {
                let page = tab.project.add_page();
                tab.show_page(page);
            }
            Some(page_tabs::PageAction::Delete(page)) => self.ask_delete_page(page),
            None => {}
        }
        if page_action.is_some() {
            ctx.request_repaint();
        }
        if delete_items {
            self.request_delete();
            ctx.request_repaint();
        }
        if self.ribbon.action.is_some() {
            self.run_action();
            // The next frame shows the result.
            ctx.request_repaint();
        }
        self.sync_draw_tool();
        if out.cancel_draw
            && !(self.text_focus.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)))
        {
            // The first Escape ends the series, the second one stops the tool (spec 029, FR-003).
            if !self.draw_tool.as_mut().is_some_and(DrawTool::end_series) {
                self.stop_draw(None);
            }
        } else if let Some(part) = out.constraint_part {
            if let Some(tool) = self.draw_tool.as_mut()
                && let Some(parts) = tool.choose(part)
            {
                let (target, kind) = (tool.target, tool.kind);
                self.apply_constraint(target, kind, &parts);
            }
        } else if let Some((pick, at)) = out.dimension_click {
            self.dimension_click(pick, at);
        } else if let Some(point) = out.draw_point {
            self.place_draw_point(point);
        }
        if let Some(id) = out.edit_dimension
            && let Some(target) = self.draw_target()
        {
            self.open_dimension_field(target, dimension_tool::Edit::Change(id));
        }
        self.show_dimension_field(&ctx, c.clear);
        if let Some(Modal::CloseProfile(q)) = &mut self.modal
            && q.at.is_none()
        {
            q.at = ctx.pointer_latest_pos();
        }
        if out.constraint_part.is_some()
            || out.dimension_click.is_some()
            || out.draw_point.is_some()
            || out.cancel_draw
            || draw_was_active != self.draw_tool.is_some()
            || modal_before_canvas != self.modal.is_some()
        {
            ctx.request_repaint();
        }
        let control_open =
            egui::Popup::is_any_open(&ctx) || self.ribbon.search_open() || self.window_open();
        // The ribbon and the panels can open a control after the canvas paint.
        if !canvas_blocked && control_open && painted_glow {
            ctx.request_discard("A control covers the constraint");
        }
        if canvas_blocked && !control_open {
            ctx.request_repaint();
        }
        if !canvas_blocked
            && !control_open
            && let Some(cursor) = cursor
        {
            // With the row of the page tabs.
            let layers = egui::Rect::from_min_max(c.layers.min, layers.max);
            let cards = [ribbon, workspace, layers, properties, strip];
            if let Some(command) = self
                .cursor_command()
                .and_then(|command| self.ribbon.ws().find(command))
            {
                cursor.paint(command, &self.ribbon, &cards);
            } else if self.cursor_command().is_none() {
                // The lock badge of a non-editable control point (FR-014).
                cursor.paint_lock(&cards);
            }
        }
        let tab = &mut self.tabs[self.active];
        let tool = self.ribbon.tool;
        if tool.is_some() && tab.dimension.take().is_some() {
            ctx.request_repaint();
        }
        if (!tab.page_is_selected()
            || !tab.selection.is_empty()
            || !tab.selected_nodes.is_empty()
            || (tool.is_some() && tool != tool_before))
            && tab.selected_page.take().is_some()
        {
            ctx.request_repaint();
        }
        tab.check_dimension_selection();
        // After all panels: the next frame shows the source and its projections together
        // (FR-022, SC-010).
        if refresh_all(&mut tab.project) {
            ctx.request_repaint();
        }
        self.record_steps(&ctx, frame.finishing);
        if !frame.finishing
            && let Some(reason) = &self.edit_refusal
        {
            // The new page cannot show the constraint marks of the old page.
            if self
                .ribbon
                .warning
                .as_ref()
                .is_some_and(|w| Some(w.target) != self.draw_target())
            {
                self.ribbon.warning = None;
            }
            if self.ribbon.warning.is_none() {
                self.ribbon.notice = Some(reason.clone());
                self.panel_refusal = Some(reason.clone());
            }
            if !ctx.input(|i| i.pointer.any_down()) {
                self.edit_refusal = None;
            }
        }
        self.previous_notice.clone_from(&self.ribbon.notice);
        #[cfg(target_os = "macos")]
        self.sync_menu(&ctx);
        // A hand cursor is painted, not drawn by the system (FR-029).
        if let Some(hand) = hand_cursor::Hand::from_cursor(ctx.output(|o| o.cursor_icon))
            && let Some(pointer) = ctx.input(|i| i.pointer.hover_pos())
        {
            let layer = egui::LayerId::new(egui::Order::Debug, egui::Id::unique("hand cursor"));
            // Without a texture the system hand stays.
            if hand_cursor::paint_hand(
                &ctx.layer_painter(layer),
                pointer,
                hand,
                self.pointer_colours,
            ) {
                ctx.set_cursor_icon(egui::CursorIcon::None);
            }
        }
    }
}

impl SketchApp {
    fn cursor_command(&self) -> Option<&str> {
        match self.ribbon.tool {
            tool if self.ribbon.draw_kind().is_some() => tool.filter(|_| self.draw_tool.is_some()),
            Some("Project") => {
                let Some((index, TreeTool::Project(tool))) = &self.tree_tool else {
                    return None;
                };
                let tab = self.tabs.get(self.active)?;
                let page = tab.project.pages.get(tab.page)?;
                (*index == self.active && tool.target_page == page.id).then_some("Project")
            }
            _ => None,
        }
    }

    /// The kind of the active tree tool, for the lock rules (FR-070).
    fn blocked(&self) -> Option<ToolKind> {
        self.tree_tool.as_ref().map(|(_, t)| t.kind())
    }

    /// Keeps the tree tool and the locked state in step with the ribbon tool, the tab and the
    /// page (research D18). A different ribbon tool stops the tree tool with no change (FR-071).
    fn sync_tree_tool(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            self.tree_tool = None;
            return;
        };
        let page = tab.project.pages.get(tab.page);
        let active = tab.active_sketch();
        let wanted = match self.ribbon.tool {
            Some("Project") => Some(ToolKind::Project),
            Some(INSERT) => Some(ToolKind::Insert),
            _ => None,
        };
        // Insert from Sketch goes to other pages (FR-035); its target page must stay.
        let keep = matches!(&self.tree_tool, Some((i, t)) if *i == self.active
        && Some(t.kind()) == wanted
        && page.is_some_and(|p| match t {
            TreeTool::Project(pt) => pt.target_page == p.id,
            TreeTool::Insert(it) => it.target_index(&tab.project).is_some(),
        }));
        let started = match (&self.tree_tool, keep, wanted) {
            (_, true, _) | (_, false, None) => None,
            (_, false, Some(kind)) => Some(page.zip(active).map(|(p, a)| match kind {
                ToolKind::Project => project_tool::ProjectTool::start(p, a).map(TreeTool::Project),
                ToolKind::Insert => insert_tool::InsertTool::start(p, a).map(TreeTool::Insert),
            })),
        };
        if !keep {
            self.drop_tree_tool();
        }
        match started {
            Some(Some(Ok(t))) => self.tree_tool = Some((self.active, t)),
            Some(Some(Err(e))) => {
                self.ribbon.notice = Some(e.to_string());
                self.ribbon.stop_tool();
            }
            Some(None) => self.ribbon.stop_tool(),
            None => {}
        }
    }

    /// True if a modal window is open. It blocks the canvas and the shortcuts.
    const fn window_open(&self) -> bool {
        self.about_open || self.settings_open || self.glossary_open || self.modal.is_some()
    }

    /// Deletes the selected items as one change (spec 021, FR-012 to FR-017). One selected
    /// projected element loses its projection. Undo is the way back, so no question is necessary
    /// (spec 022, FR-019).
    fn request_delete(&mut self) {
        let blocked = self.blocked();
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        if tab.selection.is_empty() && tab.selected_nodes.is_empty() {
            return;
        }
        if let Some(why) = lock_reason(blocked, false, Guarded::TreeChange) {
            self.ribbon.notice = Some(why.to_owned());
            return;
        }
        tab.cancel_control_drag();
        let projection = selected_projection(tab);
        let Some(page) = tab.project.pages.get_mut(tab.page) else {
            return;
        };
        let result = match projection {
            Some((sketch, id)) => {
                let mut after = page.clone();
                after.remove_projection(sketch, id).map(|()| {
                    after.refresh_projections();
                    after
                })
            }
            None => page.without(&mut tab.project.ids, &tab.selected_nodes, &tab.selection),
        };
        match result {
            Ok(after) => {
                self.ribbon.notice = lost_notice(page, &after);
                *page = after;
                tab.step_name = Some(match projection {
                    Some(_) => "Remove Projection",
                    None => "Delete",
                });
                tab.selection.clear();
                tab.selected_nodes.clear();
                tab.anchor = None;
            }
            Err(why) => self.ribbon.notice = Some(why.to_string()),
        }
    }

    /// Deletes page `index` of the active project (spec 004, FR-040).
    fn ask_delete_page(&mut self, index: usize) {
        if let Some(tab) = self.tabs.get(self.active)
            && let Some(page) = tab.project.pages.get(index)
        {
            let (tab, page) = (tab.uid, page.id);
            self.modal = Some(Modal::DeletePage { tab, page });
        }
    }

    /// The index of a page of the question, if its project is still the active one.
    fn page_to_delete(&self, tab: u64, page: Id) -> Option<usize> {
        let tab = self.tabs.get(self.active).filter(|t| t.uid == tab)?;
        tab.project.pages.iter().position(|p| p.id == page)
    }

    fn delete_page(&mut self, index: usize) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        // The drag keeps the index of its page.
        tab.cancel_control_drag();
        let len = tab.project.pages.len();
        match tab.project.delete_page(index) {
            Ok(()) => tab.show_page(page_after_delete(tab.page, index, len)),
            Err(e) => self.modal = Some(Modal::Error(e.to_string())),
        }
    }

    /// Does the action that the user started in this frame, as one project change (spec 019,
    /// FR-025). It runs before the next shortcut can change the tab or the selection.
    fn run_action(&mut self) {
        let Some(action) = self.ribbon.action.take() else {
            return;
        };
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let Project { pages, ids, .. } = &mut tab.project;
        let Some(page) = pages.get_mut(tab.page) else {
            return;
        };
        let selected = Selected::new(page, &tab.selection);
        let Some(sketch) = selected.sketch else {
            return;
        };
        let elements = selected.ids();
        let profile = selected.profiles.first().map(|p| p.id);
        let target = selected.profile_of_all();
        let missing = || SketchError::BadValue("Select one profile.");
        if action == catalogue::REMOVE_FROM_PROFILE {
            if let Some(profile) = target {
                change_rows(
                    tab,
                    RowChange::Remove {
                        sketch,
                        profile,
                        elements,
                    },
                    false,
                    &mut self.modal,
                    &mut self.ribbon.notice,
                );
            } else {
                self.ribbon.notice = Some(missing().to_string());
            }
            return;
        }
        let mut questions = Vec::new();
        let mut open = false;
        let auto = self.settings.auto_profile;
        let result = match action {
            catalogue::JOIN => {
                let before = page.sketch(sketch).map(|l| l.geometry.clone());
                page.join(ids, sketch, &elements).inspect(|()| {
                    if let Some(before) = before {
                        questions = page.auto_profiles(ids, sketch, &before, &elements, auto);
                    }
                })
            }
            catalogue::SEPARATE => page.separate(ids, sketch, &elements),
            catalogue::CREATE_PROFILE => page.create_profile(ids, sketch, &elements).map(|id| {
                let r = ElementRef {
                    sketch,
                    element: id,
                };
                open = page
                    .element(r)
                    .is_some_and(|(l, e)| !l.geometry.loops(e.members()).is_closed());
                tab.selection = vec![r];
            }),
            catalogue::ADD_TO_PROFILE => profile
                .ok_or_else(missing)
                .and_then(|p| page.add_to_profile(sketch, p, &elements)),
            catalogue::DISSOLVE_PROFILE => profile
                .ok_or_else(missing)
                .and_then(|p| page.dissolve_profile(sketch, p)),
            _ => Ok(()),
        };
        // A removed profile cannot stay selected.
        let page = &*page;
        tab.selection.retain(|&r| page.element(r).is_some());
        if !questions.is_empty() {
            self.modal = CloseProfile::ask(tab, sketch, true, questions);
        }
        if open {
            let text = "The profile is open. The canvas marks its open ends.";
            self.ribbon.notice = Some(text.to_owned());
        }
        match result {
            Ok(()) => tab.step_name = Some(action),
            Err(e) => self.ribbon.notice = Some(e.to_string()),
        }
    }

    fn update_sketch_access(&mut self) {
        let sketch = self
            .draw_target()
            .and_then(|target| target.sketch_view(self.draw_page(target)?));
        let locked = sketch.is_some_and(|view| view.locked);
        let hidden = sketch.is_some_and(|view| !view.visible);
        self.ribbon.sketch_locked = locked;
        let notice = self.ribbon.notice.as_deref();
        let stale_lock = !locked && notice == Access::Locked.reason();
        let stale_hidden = !hidden && notice == Access::Hidden.reason();
        if stale_lock || stale_hidden {
            self.ribbon.notice = None;
        }
    }

    fn draw_target(&self) -> Option<DrawTarget> {
        DrawTarget::active(self.active, self.tabs.get(self.active)?)
    }

    fn draw_access(&self, target: DrawTarget) -> Access {
        self.draw_page(target)
            .map_or(Access::Missing, |page| target.access(page))
    }

    fn draw_page(&self, target: DrawTarget) -> Option<&sketchanova_doc::Page> {
        self.tabs
            .get(target.tab)?
            .project
            .pages
            .iter()
            .find(|page| page.id == target.page_id)
    }

    fn stop_draw(&mut self, reason: Option<&str>) {
        self.draw_tool = None;
        if self.ribbon.draw_kind().is_some() {
            self.ribbon.stop_tool();
        }
        if let Some(reason) = reason {
            self.ribbon.notice = Some(reason.to_owned());
        }
    }

    fn sync_draw_tool(&mut self) {
        let Some(kind) = self.ribbon.draw_kind() else {
            self.draw_tool = None;
            return;
        };
        if std::mem::take(&mut self.ribbon.restart_draw)
            || self.draw_tool.as_ref().is_some_and(|t| t.kind != kind)
        {
            self.draw_tool = None;
        }
        self.drop_tree_tool();
        let target = self.draw_target();
        if let Some(line) = &mut self.draw_tool {
            let access = self
                .tabs
                .get(line.target.tab)
                .and_then(|t| t.project.pages.iter().find(|p| p.id == line.target.page_id))
                .map_or(Access::Missing, |page| line.target.access(page));
            if Some(line.target) != target || access != Access::Editable {
                self.stop_draw(access.reason());
                return;
            }
            // An edit can move or remove a kept point (spec 019, FR-002; spec 040).
            let pages = self.tabs.get(line.target.tab).map(|t| &t.project.pages);
            let page = pages.and_then(|p| p.iter().find(|p| p.id == line.target.page_id));
            let first = page.and_then(|page| line.refresh(page));
            if first.is_none() {
                let why = match line.first {
                    Some(sketchanova_sketch::Ref::Element(_)) => {
                        "The first element is hidden or deleted."
                    }
                    Some(sketchanova_sketch::Ref::Point(_)) => {
                        "The first point is hidden or deleted."
                    }
                    None if line.kept_points_overlap() => {
                        "The two points are at the same position."
                    }
                    None if line.first_kept_exists() => "The second point does not exist any more.",
                    None => "The first point does not exist any more.",
                };
                self.stop_draw(Some(why));
            }
        } else if let Some(target) = target {
            let access = self.draw_access(target);
            match access {
                Access::Hidden => {
                    self.stop_draw(None);
                    self.modal = Some(Modal::ShowSketch(target, kind));
                }
                Access::Editable => {
                    if let DrawKind::Constrain(command) = kind
                        && let Some(parts) = constrain_tool::selection(
                            command,
                            &self.tabs[target.tab],
                            target.sketch_id,
                        )
                    {
                        self.stop_draw(None);
                        self.apply_constraint(target, kind, &parts);
                    } else {
                        let mut tool = DrawTool::new(kind, target);
                        if let DrawKind::Dimension(command) = kind {
                            let tab = &self.tabs[target.tab];
                            match dimension_tool::selected_parts(command, tab, target.sketch_id) {
                                Ok(parts) => {
                                    let mut parts = parts.into_iter();
                                    (tool.first, tool.second) = (parts.next(), parts.next());
                                    if let Some(g) = self.dimension_sketch(target) {
                                        tool.check_dimension(g);
                                    }
                                }
                                Err(why) => self.ribbon.notice = Some(why.to_owned()),
                            }
                        }
                        // One selected element is the first choice (spec 033, FR-013).
                        tool.first = tool.first.or(tool.command().and_then(|command| {
                            let tab = &self.tabs[target.tab];
                            constrain_tool::first_choice(command, tab, target.sketch_id)
                        }));
                        self.draw_tool = Some(tool);
                    }
                }
                _ => self.stop_draw(access.reason()),
            }
        } else {
            self.stop_draw(Access::Missing.reason());
        }
    }

    fn dismiss_warning(&mut self) {
        if self.edit_refusal.is_some() {
            return;
        }
        if self.panel_refusal.is_some() && self.panel_refusal == self.ribbon.notice {
            self.panel_refusal = None;
            self.ribbon.notice = None;
        }
        if let Some(w) = self.ribbon.warning.take()
            && !w.locked.is_empty()
            && let Some(tab) = self.tabs.get_mut(w.target.tab)
        {
            tab.lock_flash = None;
        }
    }

    fn apply_constraint(
        &mut self,
        target: DrawTarget,
        kind: DrawKind,
        parts: &[sketchanova_sketch::Ref],
    ) {
        let DrawKind::Constrain(command) = kind else {
            return;
        };
        if self.draw_target() != Some(target) || self.draw_access(target) != Access::Editable {
            return;
        }
        let Some(tab) = self.tabs.get_mut(target.tab) else {
            return;
        };
        let Project { pages, ids, .. } = &mut tab.project;
        let Some(page) = pages.get_mut(tab.page) else {
            return;
        };
        match page.constrain(ids, target.sketch_id, command, parts) {
            Ok(_) => {
                if self.draw_tool.is_some()
                    && let Some(sketch) = page.sketch(target.sketch_id)
                {
                    tab.selected_nodes.clear();
                    tab.selection = constrain_tool::completed_selection(sketch, parts);
                }
                tab.step_name = Some(kind.label());
                self.ribbon.notice = None;
            }
            Err(error) => {
                self.ribbon.notice = None;
                self.ribbon.warning = Some(constraint_marks::Warning::new(target, error));
            }
        }
    }

    fn place_draw_point(&mut self, point: impl Into<draw_tool::Spot>) {
        if self.draw_tool.is_none() {
            return;
        }
        self.sync_draw_tool();
        let mut point = point.into();
        let page = self
            .draw_tool
            .as_ref()
            .and_then(|t| self.draw_page(t.target));
        let tool = self.draw_tool.as_ref().zip(page);
        let closing = tool.and_then(|(tool, page)| tool.closing(point.at, page));
        // The lines of a series always connect to each other (spec 030, plan, decision 8).
        let connect = self.settings.connect_points;
        point.end = point.end.and_then(|id| closing.or(connect.then_some(id)));
        let Some(tool) = &mut self.draw_tool else {
            return;
        };
        let auto = self.settings.auto_profile;
        let tab = &mut self.tabs[tool.target.tab];
        let Project { pages, ids, .. } = &mut tab.project;
        let sketch = tool.target.sketch_id;
        let mut questions = Vec::new();
        let result = pages
            .get_mut(tab.page)
            .ok_or(SketchError::NotFound(sketch))
            .and_then(|page| {
                let target = page
                    .sketch_mut(sketch)
                    .ok_or(SketchError::NotFound(sketch))?;
                let g = &mut target.geometry;
                let placement = match tool.kind {
                    DrawKind::Arc(_) => tool
                        .place_arc(point)
                        .map(|arc| g.add_arc(ids, arc.center, arc.start, arc.end)),
                    DrawKind::Line => tool.place(point).map(|[a, b]| g.add_line(ids, a, b)),
                    DrawKind::Rectangle => {
                        tool.place(point).map(|[a, b]| g.add_rectangle(ids, a, b))
                    }
                    DrawKind::Polygon(circle) => tool.place(point).map(|[a, b]| {
                        g.add_polygon(ids, a, b, self.ribbon.prefs.polygon_sides as usize, circle)
                    }),
                    DrawKind::Circle => tool
                        .place(point)
                        .map(|[a, b]| g.add_circle(ids, a, a.at.distance(b.at))),
                    DrawKind::Constrain(_) | DrawKind::Dimension(_) => None,
                };
                let Some(new) = placement.transpose()? else {
                    return Ok(false);
                };
                tool.add(new, &target.geometry);
                if matches!(tool.kind, DrawKind::Line | DrawKind::Arc(_)) {
                    questions = page.auto_profiles(ids, sketch, &Geometry::default(), &[new], auto);
                }
                Ok(true)
            });
        if matches!(result, Ok(true)) {
            tab.step_name = Some(tool.kind.label());
            if !questions.is_empty() {
                tool.end_series();
                self.modal = CloseProfile::ask(tab, sketch, false, questions);
            }
        }
        self.ribbon.notice = result.err().map(|error| error.to_string());
    }

    fn show_draw_target(&mut self, target: DrawTarget, kind: DrawKind) {
        if self.draw_target() != Some(target) {
            self.stop_draw(Access::Missing.reason());
            return;
        }
        let tab = &mut self.tabs[target.tab];
        let result = tab
            .project
            .pages
            .get_mut(tab.page)
            .ok_or(SketchError::NotFound(target.page_id))
            .and_then(|page| page.reveal_sketch(target.sketch_id));
        match result {
            Ok(()) => {
                self.ribbon.sketch_locked = false;
                if let Some(mode) = kind.mode_name() {
                    self.ribbon.set_mode(kind.label(), mode);
                }
                self.ribbon.start_command(kind.label());
                self.sync_draw_tool();
            }
            Err(error) => self.stop_draw(Some(&error.to_string())),
        }
    }

    fn show_modal(&mut self, ctx: &egui::Context) {
        // A fast click can change the project before the question shows.
        if let Some(Modal::DeletePage { tab, page }) = self.modal
            && self.page_to_delete(tab, page).is_none()
        {
            self.modal = None;
        }
        if let Some(Modal::Dissolve(question)) = &self.modal
            && !self
                .tabs
                .get(self.active)
                .is_some_and(|tab| question.current(tab))
        {
            self.modal = None;
        }
        if let Some(Modal::CloseProfile(q)) = &mut self.modal {
            q.at.get_or_insert_with(|| {
                ctx.pointer_latest_pos()
                    .unwrap_or(ctx.content_rect().center())
            });
        }
        let Some(modal) = &self.modal else {
            return;
        };
        let name = |i: usize| self.tabs.get(i).map_or("", |t| t.project.name.as_str());
        let (text, buttons): (String, &[&str]) = match modal {
            Modal::CloseProfile(q) => {
                let Some(text) = self.tabs.get(self.active).and_then(|tab| q.text(tab)) else {
                    self.modal = None;
                    return;
                };
                (text, &["Close Profile", "Keep Separate"])
            }
            Modal::DeleteConstraint {
                tab,
                page,
                sketch,
                id,
                ..
            } => {
                let current = self
                    .tabs
                    .get(self.active)
                    .filter(|t| t.uid == *tab && t.page_id() == Some(*page));
                let geometry = current
                    .and_then(|t| t.project.pages.get(t.page)?.sketch(*sketch))
                    .map(|s| &s.geometry);
                let Some((g, c)) = geometry.and_then(|g| Some((g, g.constraint(*id)?))) else {
                    self.modal = None;
                    return;
                };
                let unit = current.map_or_else(Default::default, |t| t.project.unit);
                (constraint_list::warning(g, c, unit), &["Delete", "Cancel"])
            }
            Modal::Dissolve(question) => {
                let names = question.names.join("\n• ");
                let effect = if question.names.len() == 1 {
                    "This profile and its fill will go away."
                } else {
                    "These profiles and their fills will go away."
                };
                let text = format!("{effect} The other elements stay in the sketch.\n• {names}");
                let buttons: &[&str] = match question.request {
                    RowChange::Move(_) => &["Dissolve and Move", "Cancel"],
                    RowChange::Remove { .. } => &["Dissolve and Remove", "Cancel"],
                };
                (text, buttons)
            }
            Modal::ShowSketch(target, _) => {
                let mut text = "Show the active sketch and its hidden parent groups?".to_owned();
                if let Some(groups) = self
                    .draw_page(*target)
                    .and_then(|page| draw_tool::hidden_groups(&page.layers, target.sketch_id))
                {
                    for group in groups.into_iter().rev() {
                        text.push_str("\n• ");
                        text.push_str(group);
                    }
                }
                (text, &["Cancel", "Show"])
            }

            Modal::ConfirmClose { tab } => (
                format!("Save the changes to \"{}\"?", name(*tab)),
                &["Save", "Discard", "Cancel"],
            ),
            Modal::DeletePage { tab, page } => {
                let index = self.page_to_delete(*tab, *page);
                let tab = self.tabs.get(self.active);
                let name = tab.zip(index).map(|(t, i)| page_tabs::title(t, i));
                (
                    format!(
                        "Delete the page \"{}\" with all its sketches?\nUndo brings it back.",
                        name.unwrap_or_default()
                    ),
                    &["Delete", "Cancel"],
                )
            }
            Modal::ConfirmQuit => (
                std::iter::once("These projects have changes that are not saved:".to_owned())
                    .chain(
                        self.tabs
                            .iter()
                            .filter(|t| t.changed())
                            .map(|t| format!("  • {}", t.project.name)),
                    )
                    .collect::<Vec<_>>()
                    .join("\n"),
                &["Save All", "Discard All", "Cancel"],
            ),
            Modal::ConfirmUpgrade { tab } => (
                format!(
                    "This file has format version {}. The save changes it to version {}. \
                     Older SketchaNova versions cannot open it after that.",
                    self.tabs
                        .get(*tab)
                        .and_then(|t| t.upgraded_from)
                        .unwrap_or(0),
                    sketchanova_io::FORMAT_VERSION
                ),
                &["Cancel", "Save"],
            ),
            Modal::Info(text) | Modal::Error(text) => (text.clone(), &["OK"]),
        };
        let mut dialog = egui::Modal::new(egui::Id::unique("modal"));
        let at = match modal {
            Modal::DeleteConstraint { at, .. } => Some(*at),
            Modal::CloseProfile(q) => q.at,
            _ => None,
        };
        if let Some(at) = at {
            dialog = dialog.area(
                egui::Area::new(egui::Id::unique("pointer dialog"))
                    .kind(egui::UiKind::Modal)
                    .sense(egui::Sense::hover())
                    .order(egui::Order::Foreground)
                    .fixed_pos(at)
                    .constrain_to(ctx.content_rect()),
            );
        }
        let response = dialog.show(ctx, |ui| {
            ui.set_max_width(360.0);
            // The buttons stay in the window also with a very long name.
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.5)
                .show(ui, |ui| ui.label(text));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let mut choice = None;
                for &b in buttons {
                    let response = match b {
                        "Delete" | "Discard" | "Discard All" => controls::danger_button(ui, b),
                        "Cancel" | "Keep Separate" => {
                            let response = ui.button(b);
                            theme::decorate(ui, &response, false);
                            response
                        }
                        _ => controls::main_button(ui, true, b),
                    };
                    if response.clicked() {
                        choice = Some(b);
                    }
                }
                choice
            })
            .inner
        });
        // Esc and a click outside do the same as Cancel.
        let Some(choice) = response
            .inner
            .or_else(|| response.should_close().then_some("Cancel"))
        else {
            return;
        };
        let Some(modal) = self.modal.take() else {
            return;
        };
        match (modal, choice) {
            (Modal::CloseProfile(mut q), answer) => {
                let Some(tab) = self.tabs.get_mut(self.active) else {
                    return;
                };
                let Some((profile, missing)) = q.questions.pop() else {
                    return;
                };
                if answer == "Close Profile"
                    && let Some(page) = tab.project.pages.get_mut(tab.page)
                {
                    match page.add_to_profile(q.sketch, profile, &missing) {
                        Ok(()) => tab.step_name = Some("Close Profile"),
                        Err(error) => self.ribbon.notice = Some(error.to_string()),
                    }
                }
                if !q.questions.is_empty() {
                    q.before = tab.project.clone();
                    self.modal = Some(Modal::CloseProfile(q));
                }
            }
            (Modal::DeleteConstraint { sketch, id, .. }, "Delete") => {
                if let Some(tab) = self.tabs.get_mut(self.active)
                    && let Some(page) = tab.project.pages.get_mut(tab.page)
                {
                    match page.delete_constraint(&mut tab.project.ids, sketch, id) {
                        Ok(()) => {
                            tab.step_name = Some("Delete Constraint");
                            self.ribbon.notice = None;
                        }
                        Err(error) => self.ribbon.notice = Some(error.to_string()),
                    }
                }
            }
            (Modal::Dissolve(question), "Dissolve and Move" | "Dissolve and Remove") => {
                if let Some(tab) = self
                    .tabs
                    .get_mut(self.active)
                    .filter(|tab| question.current(tab))
                {
                    change_rows(
                        tab,
                        question.request,
                        true,
                        &mut self.modal,
                        &mut self.ribbon.notice,
                    );
                }
            }
            (Modal::ShowSketch(target, kind), "Show") => self.show_draw_target(target, kind),
            (Modal::ConfirmClose { tab }, "Save") => {
                if self.save_or_report(tab, false) {
                    self.close_project(tab);
                }
            }
            (Modal::ConfirmClose { tab }, "Discard") => self.close_project(tab),
            (Modal::DeletePage { tab, page }, "Delete") => {
                if let Some(index) = self.page_to_delete(tab, page) {
                    self.delete_page(index);
                }
            }
            (Modal::ConfirmQuit, "Save All") => {
                let changed: Vec<usize> = (0..self.tabs.len())
                    .filter(|&i| self.tabs[i].changed())
                    .collect();
                // A cancelled or failed save stops the quit.
                if changed.into_iter().all(|i| self.save_or_report(i, false)) {
                    self.quit(ctx);
                }
            }
            (Modal::ConfirmQuit, "Discard All") => self.quit(ctx),
            (Modal::ConfirmUpgrade { tab }, "Save") => {
                self.write_or_report(tab, false);
            }
            _ => {}
        }
    }

    /// Forgets the menu commands that wait. A command from the time of a file window must not run.
    fn discard_menu_events(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(menu) = &mut self.active_menu {
            menu.discard();
        }
    }

    /// True if the system menu handles the shortcut of the command (spec 038, FR-008).
    fn menu_owns(&self, action: menu_bar::MenuAction) -> bool {
        #[cfg(target_os = "macos")]
        return self.active_menu.as_ref().is_some_and(|m| m.owns(action));
        #[cfg(not(target_os = "macos"))]
        {
            let _ = action;
            false
        }
    }

    /// True if the macOS menu bar has the main menu.
    fn system_mode(&self) -> bool {
        #[cfg(target_os = "macos")]
        return self.effective_mode == settings::MainMenuMode::System;
        #[cfg(not(target_os = "macos"))]
        false
    }

    #[cfg(not(target_os = "macos"))]
    fn settings_window(&mut self, ctx: &egui::Context) {
        settings::window(ctx, &mut self.settings_open, &mut self.settings, |_| {});
    }

    fn quit(&mut self, ctx: &egui::Context) {
        self.quit_confirmed = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// The menu bar row (spec 017, size table; it replaces SC-004 of spec 003).
const MENU_HEIGHT: f32 = 32.0;
const TABS_HEIGHT: f32 = 40.0;
const STRIP_HEIGHT: f32 = 48.0;
const WORKSPACE_WIDTH: f32 = 120.0;

/// One card at the position and the width of `outer`. If `fixed_height` is false, the content
/// sets the height, with the height of `outer` as the maximum. The result is the outer rectangle.
fn card(
    ctx: &egui::Context,
    id: &str,
    outer: egui::Rect,
    fixed_height: bool,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Rect {
    let inner = outer.shrink(f32::from(cards::CARD_MARGIN));
    egui::Area::new(egui::Id::unique(id))
        .fixed_pos(outer.min)
        .constrain(false)
        .show(ctx, |ui| {
            cards::card_frame().show(ui, |ui| {
                ui.set_width(inner.width());
                if fixed_height {
                    ui.set_height(inner.height());
                } else {
                    ui.set_max_height(inner.height());
                }
                add(ui);
            })
        })
        .response
        .rect
}

/// The start projects (spec 018, FR-022): each build opens them until the first public release.
/// An embedded sample that cannot open is left out.
fn start_tabs(samples: [&str; 2]) -> Vec<Tab> {
    samples
        .iter()
        .filter_map(|text| sketchanova_io::from_json(text).ok())
        .map(|opened| opened.project)
        .chain([
            Project::sample("Mounting plate"),
            Project::showcase("Structure sample"),
        ])
        .map(Tab::new)
        .collect()
}

/// A section of a side panel: a separator, 16 points of space and a small heading.
pub(crate) fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Separator::default().spacing(16.0));
    ui.label(
        RichText::new(text.to_uppercase())
            .font(theme::display(
                egui::TextStyle::Small.resolve(ui.style()).size,
            ))
            .color(T.text_dim),
    );
    ui.add_space(2.0);
}

#[cfg(test)]
mod tests {
    mod arc;
    mod dimension;
    mod polygon;

    use crate::draw_tool::{ARC, ArcMode, CIRCLE, LINE, RECTANGLE};

    /// An app with Mounting plate in the first two tabs, for the tests that need that content.
    fn plate_app(ctx: &egui::Context, storage: Option<&dyn eframe::Storage>) -> SketchApp {
        let mut app = SketchApp::new(ctx, storage);
        app.tabs = vec![
            Tab::new(Project::sample("Mounting plate")),
            Tab::new(Project::sample("Logo study")),
            Tab::new(Project::showcase("Structure sample")),
        ];
        app
    }

    #[test]
    fn the_start_opens_the_samples_as_unchanged_projects_without_a_path() {
        let app = SketchApp::new(&egui::Context::default(), None);
        let names: Vec<_> = app.tabs.iter().map(|t| t.project.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Flange 01",
                "Application mark",
                "Mounting plate",
                "Structure sample"
            ]
        );
        assert_eq!(app.active, 0);
        assert!(app.tabs.iter().all(|t| t.path.is_none() && !t.changed()));
        let samples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/samples");
        for (tab, file) in app.tabs.iter().zip(["Flange 01", "Application mark"]) {
            let path = samples.join(format!("{file}.sketchanova"));
            assert_eq!(tab.project, sketchanova_io::open(&path).unwrap().project);
        }
    }

    #[test]
    fn an_invalid_sample_leaves_the_other_tabs() {
        let names = |samples| {
            start_tabs(samples)
                .into_iter()
                .map(|t| t.project.name)
                .collect::<Vec<_>>()
        };
        let rest = ["Mounting plate", "Structure sample"];
        assert_eq!(
            names(["{", MARK_SAMPLE]),
            [&["Application mark"][..], &rest].concat()
        );
        assert_eq!(
            names([FLANGE_SAMPLE, ""]),
            [&["Flange 01"][..], &rest].concat()
        );
        assert_eq!(names(["", "{}"]), rest);
    }

    #[test]
    fn sketch_selection_belongs_to_the_current_page_and_tab() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let outline = sketch_id(&app.tabs[0], 0, "Outline");
        assert_eq!(outline, sketch_id(&app.tabs[1], 0, "Outline"));
        app.tabs[0].selected_nodes.insert(outline);
        app.activate_project(1);
        assert!(app.tabs[1].selected_nodes.is_empty());
        app.activate_project(0);
        assert_eq!(app.tabs[0].selected_nodes, BTreeSet::from([outline]));
        assert!(
            Tab::new(app.tabs[0].project.clone())
                .selected_nodes
                .is_empty()
        );
        app.tabs[0].show_page(1);
        app.tabs[0].show_page(0);
        assert!(app.tabs[0].selected_nodes.is_empty());
        assert!(!app.tabs[0].changed());
    }

    #[test]
    fn disclosure_belongs_to_the_open_tab() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let outline = sketch_id(&app.tabs[0], 0, "Outline");
        assert_eq!(outline, sketch_id(&app.tabs[1], 0, "Outline"));
        assert!(app.tabs.iter().all(|tab| tab.expanded_sketches.is_empty()));
        app.tabs[0].expanded_sketches.insert(outline);
        app.activate_project(1);
        assert!(app.tabs[app.active].expanded_sketches.is_empty());
        app.activate_project(0);
        app.tabs[0].show_page(1);
        assert!(app.tabs[0].project.pages[1].sketch(outline).is_none());
        app.tabs[0].show_page(0);
        assert!(app.tabs[0].expanded_sketches.contains(&outline));
        assert!(!app.tabs[0].changed());

        let path = std::env::temp_dir().join(format!(
            "sketchanova-disclosure-{}.sketchanova",
            std::process::id()
        ));
        app.tabs[0].path = Some(path.clone());
        assert!(app.save_tab(0, false).unwrap());
        app.activate_project(1);
        app.open_path(path.clone());
        assert_eq!(app.active, 0);
        assert!(app.tabs[0].expanded_sketches.contains(&outline));
        app.request_close(0);
        app.open_path(path.clone());
        std::fs::remove_file(path).unwrap();
        let reopened = &app.tabs[app.active];
        assert_eq!(outline, sketch_id(reopened, 0, "Outline"));
        assert!(reopened.expanded_sketches.is_empty());
        assert!(!reopened.changed());
    }

    #[test]
    fn line_placement_only_adds_elements_to_the_active_sketch() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let target = sketch_id(&app.tabs[0], 0, "Outline");
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let order = |tab: &Tab| {
            tab.project.pages[0]
                .sketches()
                .iter()
                .map(|view| view.sketch.id)
                .collect::<Vec<_>>()
        };
        let tab = &mut app.tabs[0];
        let before = tab.project.clone();
        let sketch_order = order(tab);
        let base = before.pages[0]
            .sketch(target)
            .unwrap()
            .geometry
            .elements
            .len();
        let element = before.pages[0].sketch(target).unwrap().geometry.elements[0].id;
        tab.expanded_sketches.insert(holes);
        let selected = ElementRef {
            sketch: target,
            element,
        };
        tab.selection.push(selected);
        let check = |app: &SketchApp, added, selection: &[ElementRef]| {
            let tab = &app.tabs[0];
            assert_eq!(tab.active_sketch(), Some(target));
            assert_eq!(order(tab), sketch_order);
            assert_eq!(tab.expanded_sketches, BTreeSet::from([holes]));
            assert_eq!(tab.selection, selection);
            for &id in &sketch_order {
                let sketch = tab.project.pages[0].sketch(id).unwrap();
                if id == target {
                    assert_eq!(sketch.geometry.elements.len(), base + added);
                } else {
                    assert_eq!(Some(sketch), before.pages[0].sketch(id));
                }
            }
        };
        for index in 0..3 {
            let y = index as f64 + 40.0;
            app.ribbon.start_command(LINE);
            app.sync_draw_tool();
            app.place_draw_point(Point::new(0.0, y));
            check(&app, index, &[selected]);
            app.place_draw_point(Point::new(10.0, y));
            check(&app, index + 1, &[selected]);
            // The next line is not a part of this series.
            assert!(app.draw_tool.as_mut().unwrap().end_series());
        }
        let before_cancel = app.tabs[0].project.clone();
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        app.place_draw_point(Point::new(0.0, 60.0));
        app.stop_tool();
        assert_eq!(app.tabs[0].project, before_cancel);
        check(&app, 3, &[selected]);

        select(&mut app.tabs[0].selection, None, false);
        check(&app, 3, &[]);
    }

    #[test]
    fn join_and_separate_change_the_selected_elements() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let target = app.tabs[0].active_sketch().unwrap();
        let lines: Vec<ElementRef> = [(0.0, 10.0), (10.0, 20.0)]
            .map(|(a, b)| {
                let Project { pages, ids, .. } = &mut app.tabs[0].project;
                let geometry = &mut pages[0].sketch_mut(target).unwrap().geometry;
                let element = geometry
                    .add_line(ids, Point::new(a, 300.0), Point::new(b, 300.0))
                    .unwrap();
                ElementRef {
                    sketch: target,
                    element,
                }
            })
            .to_vec();
        let shared = |app: &SketchApp| {
            let geometry = &app.tabs[0].project.pages[0]
                .sketch(target)
                .unwrap()
                .geometry;
            let [a, b] = [0, 1].map(|i: usize| {
                let e = geometry.element(lines[i].element).unwrap();
                e.shape.ends().unwrap()
            });
            a[1] == b[0]
        };
        let refused = |app: &SketchApp| -> Vec<_> {
            let all = app.ribbon.refused.iter().map(|(label, _)| *label);
            all.filter(|l| [catalogue::JOIN, catalogue::SEPARATE].contains(l))
                .collect()
        };
        app_frame(&mut app, &ctx, None);
        assert_eq!(refused(&app), [catalogue::JOIN, catalogue::SEPARATE]);
        // A refused action gives its reason and does nothing.
        let before = app.tabs[0].project.clone();
        app.ribbon.start_command(catalogue::JOIN);
        app_frame(&mut app, &ctx, None);
        assert_eq!(
            app.ribbon.notice.as_deref(),
            Some("Select two or more lines or arcs, and nothing else.")
        );
        assert_eq!(app.tabs[0].project, before);

        app.tabs[0].selection = lines.clone();
        app_frame(&mut app, &ctx, None);
        assert_eq!(refused(&app), [catalogue::SEPARATE]);
        app.ribbon.start_command(catalogue::JOIN);
        app_frame(&mut app, &ctx, None);
        assert!(shared(&app));
        assert_eq!(app.tabs[0].selection, lines);
        app_frame(&mut app, &ctx, None);
        assert_eq!(refused(&app), Vec::<&str>::new());
        app.ribbon.start_command(catalogue::SEPARATE);
        app_frame(&mut app, &ctx, None);
        assert!(!shared(&app));

        // A lock has priority over the selection.
        set_sketch_locked(&mut app, target);
        app_frame(&mut app, &ctx, None);
        let before = app.tabs[0].project.clone();
        app.ribbon.start_command(catalogue::JOIN);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.ribbon.notice.as_deref(), Access::Locked.reason());
        assert_eq!(app.tabs[0].project, before);
    }

    /// Two lines with a gap in the active sketch of tab `i`, selected.
    fn select_two_lines(app: &mut SketchApp, i: usize) -> Id {
        let tab = &mut app.tabs[i];
        let sketch = tab.active_sketch().unwrap();
        let Project { pages, ids, .. } = &mut tab.project;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        tab.selection = [(0.0, 10.0), (13.0, 20.0)]
            .map(|(a, b)| ElementRef {
                sketch,
                element: geometry
                    .add_line(ids, Point::new(a, 300.0), Point::new(b, 300.0))
                    .unwrap(),
            })
            .to_vec();
        sketch
    }

    #[test]
    fn an_action_changes_only_the_project_of_the_click() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.new_project();
        let other = app.active;
        select_two_lines(&mut app, 0);
        select_two_lines(&mut app, other);
        app.active = 0;
        app_frame(&mut app, &ctx, None);
        let before = app.tabs[other].project.clone();
        app.ribbon.start_command(catalogue::JOIN);
        app_frame(&mut app, &ctx, None);
        // The action is complete at the end of its frame, so no later frame can redirect it.
        assert_eq!(app.ribbon.action, None);
        app.active = other;
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[other].project, before);
    }

    #[test]
    fn a_locked_or_projected_element_refuses_the_actions() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let sketch = select_two_lines(&mut app, 0);
        let of = |app: &SketchApp| actions(&app.tabs[0].project.pages[0], &app.tabs[0].selection);
        let found = of(&app);
        let create = catalogue::CREATE_PROFILE;
        assert_eq!(found.menu, [create, catalogue::JOIN, catalogue::SEPARATE]);
        assert!(!found.refused.iter().any(|(label, _)| *label == create));
        let one = app.tabs[0].selection[0];
        let geometry = &mut app.tabs[0].project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry;
        geometry.element_mut(one.element).unwrap().locked = true;
        let found = of(&app);
        assert_eq!(found.refused.len(), 6);
        assert!(found.refused.iter().all(|(_, why)| why.contains("locked")));
        // One free line: Separate shows with its reason, Join does not show.
        let geometry = &mut app.tabs[0].project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry;
        geometry.element_mut(one.element).unwrap().locked = false;
        app.tabs[0].selection.truncate(1);
        assert_eq!(of(&app).menu, [create, catalogue::SEPARATE]);
        // Projected geometry has none of the commands.
        let (view_sketch, element) = app.tabs[0].project.pages[0]
            .sketches()
            .iter()
            .find_map(|v| {
                let e = v
                    .sketch
                    .geometry
                    .elements
                    .iter()
                    .find(|e| e.link.is_some())?;
                Some((v.sketch.id, e.id))
            })
            .unwrap();
        app.tabs[0].selection = vec![ElementRef {
            sketch: view_sketch,
            element,
        }];
        let found = of(&app);
        assert!(found.menu.is_empty() && found.refused.len() == 6);
    }

    #[test]
    fn a_join_stops_a_line_that_starts_at_a_removed_point() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let sketch = select_two_lines(&mut app, 0);
        let second = app.tabs[0].selection[1].element;
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        let geometry = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        let id = geometry.element(second).unwrap().shape.ends().unwrap()[0];
        app.place_draw_point(draw_tool::Spot {
            at: Point::new(13.0, 300.0),
            end: Some(id),
        });
        // A move of the point moves the preview.
        let geometry = &mut app.tabs[0].project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry;
        geometry.move_point(id, Point::new(14.0, 301.0)).unwrap();
        app_frame(&mut app, &ctx, None);
        let end = Point::new(30.0, 10.0);
        let preview = app.draw_tool.as_ref().unwrap().preview(end);
        assert_eq!(preview, Some([Point::new(14.0, 301.0), end]));
        app.ribbon.start_command(catalogue::JOIN);
        app_frame(&mut app, &ctx, None);
        assert!(app.draw_tool.is_none());
        assert_eq!(app.ribbon.tool, None);
    }

    /// The app with the Mounting plate: the sketch Outline and its elements.
    fn outline_app(ctx: &egui::Context) -> (SketchApp, Id, Vec<ElementRef>) {
        let mut app = plate_app(ctx, None);
        let sketch = sketch_id(&app.tabs[0], 0, "Outline");
        let id = app.tabs[0].project.pages[0].id;
        app.tabs[0].active_sketches.insert(id, sketch);
        let geometry = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        let refs = geometry.elements.iter().map(|e| ElementRef {
            sketch,
            element: e.id,
        });
        let refs = refs.collect();
        (app, sketch, refs)
    }

    fn act(app: &mut SketchApp, ctx: &egui::Context, action: &'static str) {
        app_frame(app, ctx, None);
        app.ribbon.start_command(action);
        app_frame(app, ctx, None);
    }

    fn choose_dialog(app: &mut SketchApp, ctx: &egui::Context, button: &str) {
        frame_events(app, ctx, vec![]);
        let out = frame_events(app, ctx, vec![]);
        let pos = text_pos(&out, button).unwrap();
        click_at(app, ctx, pos);
        assert!(app.modal.is_none());
    }

    #[test]
    fn both_questions_wait_for_confirmation_and_make_one_step() {
        for command in [true, false] {
            let ctx = egui::Context::default();
            let (mut app, sketch, edges) = outline_app(&ctx);
            app.tabs[0].selection = vec![edges[0]];
            act(&mut app, &ctx, catalogue::CREATE_PROFILE);
            let profile = app.tabs[0].selection[0].element;
            let tab = &mut app.tabs[0];
            tab.project.pages[0]
                .sketch_mut(sketch)
                .unwrap()
                .geometry
                .element_mut(profile)
                .unwrap()
                .fill = Some([9; 4]);
            tab.selection = vec![edges[0]];
            let before = tab.project.clone();
            let target = sketch_id(tab, 0, "Holes");
            let ask = |app: &mut SketchApp| {
                app_frame(app, &ctx, None);
                if command {
                    act(app, &ctx, catalogue::REMOVE_FROM_PROFILE);
                } else {
                    let tab = &mut app.tabs[0];
                    let to = sketchanova_doc::MoveTarget {
                        sketch: target,
                        profile: None,
                        index: 0,
                    };
                    let drag = tab.project.pages[0]
                        .move_request(edges[0], Some(profile), &tab.selection, to)
                        .unwrap();
                    change_rows(
                        tab,
                        RowChange::Move(drag),
                        false,
                        &mut app.modal,
                        &mut app.ribbon.notice,
                    );
                }
                assert!(matches!(&app.modal,Some(Modal::Dissolve(q)) if q.names.len()==1));
                assert_eq!(app.tabs[0].project, before);
            };
            ask(&mut app);
            choose_dialog(&mut app, &ctx, "Cancel");
            ask(&mut app);
            frame_events(&mut app, &ctx, vec![]);
            tap_key(&mut app, &ctx, egui::Key::Escape);
            assert!(app.modal.is_none());
            assert_eq!(app.tabs[0].selection, [edges[0]]);
            assert_eq!(app.tabs[0].project, before);
            ask(&mut app);
            let button = if command {
                "Dissolve and Remove"
            } else {
                "Dissolve and Move"
            };
            choose_dialog(&mut app, &ctx, button);
            assert_eq!(
                name_of_step(&app),
                Some(if command {
                    catalogue::REMOVE_FROM_PROFILE
                } else {
                    "Move"
                })
            );
            let tab = &app.tabs[0];
            assert!(
                tab.project.pages[0]
                    .sketch(sketch)
                    .unwrap()
                    .geometry
                    .element(profile)
                    .is_none()
            );
            assert_eq!(
                tab.selection[0].sketch,
                if command { sketch } else { target }
            );
            let after = tab.project.clone();
            undo_key(&mut app, &ctx);
            assert!(same_content(&app.tabs[0].project, &before));
            assert_eq!(app.tabs[0].selection, [edges[0]]);
            redo_key(&mut app, &ctx);
            assert_eq!(app.tabs[0].project, after);
        }
    }

    #[test]
    fn a_change_of_project_page_or_tab_cancels_the_question() {
        for case in 0..3 {
            let ctx = egui::Context::default();
            let (mut app, _, edges) = outline_app(&ctx);
            app.tabs[0].selection = vec![edges[0]];
            act(&mut app, &ctx, catalogue::CREATE_PROFILE);
            app.tabs[0].selection = vec![edges[0]];
            act(&mut app, &ctx, catalogue::REMOVE_FROM_PROFILE);
            assert!(matches!(app.modal, Some(Modal::Dissolve(_))));
            match case {
                0 => app.tabs[0].project.name.push('x'),
                1 => app.tabs[0].show_page(1),
                _ => app.active = 1,
            }
            let before = app.tabs[0].project.clone();
            app_frame(&mut app, &ctx, None);
            assert!(app.modal.is_none());
            assert_eq!(app.tabs[0].project, before);
        }
    }

    #[test]
    fn a_profile_from_one_edge_opens_closes_and_goes_away() {
        let ctx = egui::Context::default();
        let (mut app, sketch, edges) = outline_app(&ctx);
        let geometry = |app: &SketchApp| {
            let page = &app.tabs[0].project.pages[0];
            page.sketch(sketch).unwrap().geometry.clone()
        };
        app.tabs[0].selection = vec![edges[0]];
        act(&mut app, &ctx, catalogue::CREATE_PROFILE);
        assert_eq!(app.ribbon.notice, None);
        let [profile] = app.tabs[0].selection[..] else {
            panic!("the profile is not the selection");
        };
        let members = |app: &SketchApp| {
            let s = geometry(app);
            s.element(profile.element).map(|p| p.members().len())
        };
        assert_eq!(members(&app), Some(5));

        app.tabs[0].selection = vec![edges[1]];
        act(&mut app, &ctx, catalogue::REMOVE_FROM_PROFILE);
        assert_eq!(members(&app), Some(5));
        choose_dialog(&mut app, &ctx, "Dissolve and Remove");
        assert_eq!(members(&app), None);
        assert_eq!(geometry(&app).rows().len(), 5);
        // Add to Profile can still close an open chain.
        app.tabs[0].selection = edges.iter().copied().filter(|e| *e != edges[1]).collect();
        act(&mut app, &ctx, catalogue::CREATE_PROFILE);
        let profile = app.tabs[0].selection[0];
        app.tabs[0].selection = vec![profile, edges[1]];
        act(&mut app, &ctx, catalogue::ADD_TO_PROFILE);
        let s = geometry(&app);
        assert_eq!(s.element(profile.element).unwrap().members().len(), 5);
        assert!(s.rings(s.element(profile.element).unwrap(), 96).is_some());

        app.tabs[0].selection = vec![profile];
        act(&mut app, &ctx, catalogue::DISSOLVE_PROFILE);
        assert!(geometry(&app).element(profile.element).is_none());
        assert!(app.tabs[0].selection.is_empty());
        assert_eq!(geometry(&app).rows().len(), 5);
    }

    #[test]
    fn a_pasted_profile_is_the_only_selection_and_is_ready_for_commands() {
        let ctx = egui::Context::default();
        let (mut app, _, edges) = outline_app(&ctx);
        app.tabs[0].selection = vec![edges[0]];
        act(&mut app, &ctx, catalogue::CREATE_PROFILE);
        let text = copy_text(&app.tabs[0]).unwrap();
        let copy = sketchanova_io::geometry_from_text(&text).unwrap().unwrap();
        paste_into(&mut app.tabs[0], &copy).unwrap();
        let [pasted] = app.tabs[0].selection[..] else {
            panic!("more than the profile is selected");
        };
        let page = &app.tabs[0].project.pages[0];
        assert_eq!(page.element(pasted).unwrap().1.members().len(), 5);
        // The first frame after a new selection has the correct state (FR-025).
        app_frame(&mut app, &ctx, None);
        let refused = |app: &SketchApp, label| app.ribbon.refused.iter().any(|r| r.0 == label);
        assert!(!refused(&app, catalogue::DISSOLVE_PROFILE));
        assert!(refused(&app, catalogue::CREATE_PROFILE));
        app.tabs[0].project.validate().unwrap();
    }

    #[test]
    fn a_point_is_not_a_part_of_a_profile() {
        let mut project = Project::new("t");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let p = geometry.add_point(ids, Point::new(1.0, 1.0)).unwrap();
        let shape = sketchanova_sketch::Shape::Point { p };
        let element = geometry.add_element(ids, "P", shape).unwrap();
        let found = actions(&pages[0], &[ElementRef { sketch, element }]);
        assert!(found.menu.is_empty());
        assert_eq!(found.refused.len(), 6);
    }

    fn open_angle(ctx: &egui::Context, auto: bool) -> (SketchApp, ElementRef, [Point; 3]) {
        let mut app = SketchApp::new(ctx, None);
        let mut project = Project::new("Open profile");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let corners = [(100., 70.), (180., 70.), (180., 140.)].map(|(x, y)| Point::new(x, y));
        let edges = [0, 1].map(|i| {
            g.add_line(&mut project.ids, corners[i], corners[i + 1])
                .unwrap()
        });
        g.join(&mut sketchanova_sketch::Ids::default(), &edges)
            .unwrap();
        app.tabs[0] = Tab::new(project);
        app.tabs[0].selection = edges.map(|element| ElementRef { sketch, element }).to_vec();
        act(&mut app, ctx, catalogue::CREATE_PROFILE);
        let profile = app.tabs[0].selection[0];
        app.settings.auto_profile = auto;
        app.settings.connect_points = true;
        act(&mut app, ctx, LINE);
        (app, profile, corners)
    }

    fn draw_to(app: &mut SketchApp, ctx: &egui::Context, sketch: Id, at: Point) {
        let end = app.tabs[0].project.pages[0]
            .snap_end(at, 0.001, sketch, false)
            .and_then(|s| s.1);
        app.place_draw_point(draw_tool::Spot { at, end });
        app_frame(app, ctx, None);
    }

    #[test]
    fn a_third_line_asks_to_close_the_open_profile() {
        for auto in [true, false] {
            let ctx = egui::Context::default();
            let (mut app, profile, [a, _, c]) = open_angle(&ctx, auto);
            for at in [c, a] {
                draw_to(&mut app, &ctx, profile.sketch, at);
            }
            let (s, p) = app.tabs[0].project.pages[0].element(profile).unwrap();
            assert_eq!(p.members().len(), 2);
            assert_eq!(
                s.geometry
                    .elements
                    .iter()
                    .filter(|e| e.is_composed())
                    .count(),
                1
            );
            assert!(matches!(app.modal, Some(Modal::CloseProfile(_))));
        }
    }

    #[test]
    fn close_profile_keeps_the_profile_and_makes_one_step() {
        for series in [false, true] {
            let ctx = egui::Context::default();
            let (mut app, profile, [a, _, c]) = open_angle(&ctx, true);
            let g = &mut app.tabs[0].project.pages[0]
                .sketch_mut(profile.sketch)
                .unwrap()
                .geometry;
            let p = g.element_mut(profile.element).unwrap();
            p.name = "Plate".into();
            p.fill = Some([10, 20, 30, 255]);
            draw_to(&mut app, &ctx, profile.sketch, c);
            if series {
                draw_to(&mut app, &ctx, profile.sketch, Point::new(a.x, c.y));
                assert!(app.modal.is_none());
            }
            draw_to(&mut app, &ctx, profile.sketch, a);
            let before = app.tabs[0].project.clone();
            assert_eq!(name_of_step(&app), Some(LINE));
            choose_dialog(&mut app, &ctx, "Close Profile");
            let (s, p) = app.tabs[0].project.pages[0].element(profile).unwrap();
            assert_eq!(p.name, "Plate");
            assert_eq!(p.fill, Some([10, 20, 30, 255]));
            assert_eq!(p.members().len(), if series { 4 } else { 3 });
            assert!(s.geometry.loops(p.members()).is_closed());
            assert_eq!(name_of_step(&app), Some("Close Profile"));
            assert!(!app.draw_tool.as_mut().unwrap().end_series());
            undo_key(&mut app, &ctx);
            assert!(same_content(&before, &app.tabs[0].project));
            assert_eq!(name_of_step(&app), Some(LINE));
        }
    }

    #[test]
    fn close_profile_cancels_without_a_step() {
        for case in 0..7 {
            let ctx = egui::Context::default();
            let (mut app, profile, [a, _, c]) = open_angle(&ctx, true);
            for at in [c, a] {
                draw_to(&mut app, &ctx, profile.sketch, at);
            }
            let before = app.tabs[0].project.clone();
            let output = frame_events(&mut app, &ctx, vec![]);
            assert!(text_pos(&output, r#"Close "Profile 1"? The new line closes its outline. If you keep it separate, the line stays outside the profile."#).is_some());
            match case {
                0 => choose_dialog(&mut app, &ctx, "Keep Separate"),
                1 => tap_key(&mut app, &ctx, egui::Key::Escape),
                2 => {
                    click_at(&mut app, &ctx, egui::pos2(32., 32.));
                }
                3 => undo_key(&mut app, &ctx),
                4 => app.tabs[0].project.name.push('x'),
                5 => app.tabs[0].uid += 1,
                _ => app.tabs[0].show_page(1),
            }
            app_frame(&mut app, &ctx, None);
            assert!(app.modal.is_none(), "case {case}");
            if case < 3 {
                assert_eq!(before, app.tabs[0].project);
                assert_eq!(name_of_step(&app), Some(LINE));
                assert!(!app.draw_tool.as_mut().unwrap().end_series());
            } else if case == 3 {
                assert_eq!(name_of_step(&app), Some(catalogue::CREATE_PROFILE));
            }
        }
    }

    #[test]
    fn join_can_close_an_open_profile() {
        let ctx = egui::Context::default();
        let (mut app, profile, [a, _, c]) = open_angle(&ctx, false);
        app.settings.connect_points = false;
        for at in [c, a] {
            draw_to(&mut app, &ctx, profile.sketch, at);
        }
        assert!(app.modal.is_none());
        let tab = &mut app.tabs[0];
        let g = &tab.project.pages[0]
            .sketch(profile.sketch)
            .unwrap()
            .geometry;
        tab.selection = g
            .elements
            .iter()
            .filter(|e| !e.is_composed())
            .map(|e| ElementRef {
                sketch: profile.sketch,
                element: e.id,
            })
            .collect();
        act(&mut app, &ctx, catalogue::JOIN);
        assert_eq!(name_of_step(&app), Some(catalogue::JOIN));
        choose_dialog(&mut app, &ctx, "Close Profile");
        assert_eq!(name_of_step(&app), Some("Close Profile"));
        let (s, p) = app.tabs[0].project.pages[0].element(profile).unwrap();
        assert!(s.geometry.loops(p.members()).is_closed());
    }

    /// Draws a triangle with three connected lines. Returns the number of profiles after each.
    fn draw_triangle(app: &mut SketchApp, x: f64) -> [usize; 3] {
        let corners = [(x, 0.0), (x + 20.0, 0.0), (x, 20.0)].map(|(x, y)| Point::new(x, y));
        [0, 1, 2].map(|i| {
            for at in [corners[i], corners[(i + 1) % 3]] {
                let page = &app.tabs[0].project.pages[0];
                let sketch = page.sketches()[0].sketch.id;
                let snap = page.snap_end(at, 0.001, sketch, false);
                let end = snap.and_then(|(_, id)| id);
                app.place_draw_point(draw_tool::Spot { at, end });
            }
            let geometry = &app.tabs[0].project.pages[0].sketches()[0].sketch.geometry;
            geometry.elements.iter().filter(|e| e.is_composed()).count()
        })
    }

    #[test]
    fn the_setting_creates_profiles_for_new_outlines_only() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        assert!(!app.settings.auto_profile, "off by default");
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        assert_eq!(draw_triangle(&mut app, 0.0), [0, 0, 0]);
        app.settings.auto_profile = true;
        assert_eq!(draw_triangle(&mut app, 50.0), [0, 0, 1]);
        assert!(app.modal.is_none());
        // The tool stays active, and the first triangle did not change.
        assert!(app.draw_tool.is_some());
        app.tabs[0].project.validate().unwrap();
    }

    #[test]
    fn the_settings_window_opens_blocks_the_canvas_and_its_value_stays() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app_frame(&mut app, &ctx, None);
        let comma = egui::Event::Key {
            key: egui::Key::Comma,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        frame_events(&mut app, &ctx, vec![comma]);
        assert!(app.settings_open && app.window_open());
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        app_frame(&mut app, &ctx, None);
        assert!(!app.settings_open);

        app.settings.auto_profile = true;
        let mut storage = MemoryStorage::default();
        eframe::App::save(&mut app, &mut storage);
        let again = SketchApp::new(&ctx, Some(&storage));
        assert!(again.settings.auto_profile && again.settings.connect_points);
        app.settings.connect_points = false;
        eframe::App::save(&mut app, &mut storage);
        assert!(!SketchApp::new(&ctx, Some(&storage)).settings.connect_points);
        // Preferences from before spec 030 switch the connection on.
        let old = "(auto_profile:true)".to_owned();
        eframe::Storage::set_string(&mut storage, SETTINGS_KEY, old);
        let again = SketchApp::new(&ctx, Some(&storage));
        assert!(again.settings.auto_profile && again.settings.connect_points);
        // A damaged value gives the default.
        eframe::Storage::set_string(&mut storage, SETTINGS_KEY, "(((".to_owned());
        let again = SketchApp::new(&ctx, Some(&storage));
        assert!(!again.settings.auto_profile);
    }

    /// Spec 023, Story 3.
    #[test]
    fn the_glossary_opens_from_the_help_menu_and_changes_nothing() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Help").unwrap());
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Glossary").unwrap());
        assert!(app.glossary_open && app.window_open());
        let output = frame_events(&mut app, &ctx, vec![]);
        assert_eq!(text_count(&output, "View bar"), 1);
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        app_frame(&mut app, &ctx, None);
        assert!(!app.glossary_open);
        // The tool stays active, because Esc was for the window.
        assert_eq!(app.ribbon.tool, Some(LINE));
        assert!(!app.tabs[0].changed());
    }

    #[test]
    fn no_command_starts_behind_the_settings_window() {
        let press = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let enter = press(egui::Key::Enter, egui::Modifiers::NONE);
        let search = press(egui::Key::K, egui::Modifiers::COMMAND);
        let comma = press(egui::Key::Comma, egui::Modifiers::COMMAND);
        for together in [true, false] {
            let ctx = egui::Context::default();
            let (mut app, _, edges) = outline_app(&ctx);
            app.tabs[0].selection = vec![edges[0]];
            act(&mut app, &ctx, catalogue::CREATE_PROFILE);
            app_frame(&mut app, &ctx, None);
            let before = app.tabs[0].project.clone();
            frame_events(&mut app, &ctx, vec![search.clone()]);
            app.ribbon.query = catalogue::DISSOLVE_PROFILE.to_owned();
            app_frame(&mut app, &ctx, None);
            if together {
                frame_events(&mut app, &ctx, vec![comma.clone(), enter.clone()]);
            } else {
                frame_events(&mut app, &ctx, vec![comma.clone()]);
            }
            frame_events(&mut app, &ctx, vec![search.clone()]);
            frame_events(&mut app, &ctx, vec![enter.clone()]);
            app_frame(&mut app, &ctx, None);
            assert_eq!(app.tabs[0].project, before);
        }
    }

    #[test]
    fn join_and_separate_refuse_a_circle_in_the_selection() {
        let mut project = Project::sample("t");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let edges = geometry.rows();
        let center = geometry.add_point(ids, Point::new(1.0, 1.0)).unwrap();
        let circle = sketchanova_sketch::Shape::Circle {
            center,
            radius: 1.0,
        };
        let circle = geometry.add_element(ids, "C", circle).unwrap();
        let refused = |elements: &[Id]| {
            let refs = elements
                .iter()
                .map(|&element| ElementRef { sketch, element });
            let found = actions(&pages[0], &refs.collect::<Vec<_>>()).refused;
            [catalogue::JOIN, catalogue::SEPARATE].map(|l| found.iter().any(|r| r.0 == l))
        };
        assert_eq!(refused(&edges[..2]), [false, false]);
        assert_eq!(refused(&[edges[0], edges[1], circle]), [true, true]);
    }

    #[test]
    fn a_shared_edge_needs_the_profile_for_a_removal() {
        let ctx = egui::Context::default();
        let (mut app, sketch, edges) = outline_app(&ctx);
        let Project { pages, ids, .. } = &mut app.tabs[0].project;
        let all: Vec<Id> = edges.iter().map(|r| r.element).collect();
        let first = pages[0].create_profile(ids, sketch, &all).unwrap();
        pages[0].create_profile(ids, sketch, &all[..2]).unwrap();
        let reason = |app: &SketchApp| {
            let tab = &app.tabs[0];
            let found = actions(&tab.project.pages[0], &tab.selection).refused;
            let remove = catalogue::REMOVE_FROM_PROFILE;
            found.iter().find(|r| r.0 == remove).map(|r| r.1)
        };
        app.tabs[0].selection = vec![edges[0]];
        assert!(reason(&app).unwrap().contains("more than one profile"));
        // A second element in only one profile does not make the target clear.
        app.tabs[0].selection = vec![edges[0], edges[3]];
        assert!(reason(&app).is_some());
        app.tabs[0].selection = vec![
            edges[0],
            ElementRef {
                sketch,
                element: first,
            },
        ];
        assert_eq!(reason(&app), None);
        act(&mut app, &ctx, catalogue::REMOVE_FROM_PROFILE);
        choose_dialog(&mut app, &ctx, "Dissolve and Remove");
        let geometry = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        assert!(geometry.element(first).is_none());
        assert_eq!(geometry.profiles_of(all[0]).count(), 1);
    }

    /// SC-007: one drag step with 1 000 elements in 100 filled profiles.
    /// `cargo test --release -p sketchanova-ui-egui profile_drag_time -- --ignored --nocapture`
    #[test]
    #[ignore = "timing, only useful in a release build"]
    fn profile_drag_time() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Time");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        for i in 0..100 {
            let (x, y) = (
                f64::from(i % 10) * 28.0 + 15.0,
                f64::from(i / 10) * 20.0 + 12.0,
            );
            let corner = |k: u32| {
                let t = f64::from(k) / 10.0 * std::f64::consts::TAU;
                Point::new(x + 8.0 * t.cos(), y + 8.0 * t.sin())
            };
            let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
            let edges: Vec<Id> = (0..10)
                .map(|k| geometry.add_line(ids, corner(k), corner(k + 1)).unwrap())
                .collect();
            let profile = pages[0].create_profile(ids, sketch, &edges).unwrap();
            let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
            geometry.element_mut(profile).unwrap().fill = Some([50, 139, 211, 64]);
        }
        app.tabs[0] = Tab::new(project);
        app_frame(&mut app, &ctx, None);
        let geometry = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        let edge = geometry.shapes().next().unwrap().id;
        let r = ElementRef {
            sketch,
            element: edge,
        };
        let key = geometry.control_points(edge)[0].key;
        // First one edge, then everything (100 profiles and their elements).
        let geometry = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        let all = geometry.elements.iter().map(|e| ElementRef {
            sketch,
            element: e.id,
        });
        for selection in [vec![r], all.collect()] {
            let count = selection.len();
            app.tabs[0].selection = selection;
            let mut times = Vec::new();
            for i in 0..60 {
                let start = std::time::Instant::now();
                let to = Point::new(23.0 + f64::from(i) * 0.1, 12.0);
                app.tabs[0].project.pages[0]
                    .drag_control(r, key, to)
                    .unwrap();
                app_frame(&mut app, &ctx, None);
                times.push(start.elapsed().as_secs_f64() * 1e3);
            }
            times.sort_by(f64::total_cmp);
            println!(
                "{count} selected, drag step: median {:.1} ms, largest {:.1} ms",
                times[30], times[59]
            );
            assert!(times[30] < 16.0);
        }
    }

    fn set_sketch_locked(app: &mut SketchApp, sketch: Id) {
        app.tabs[0].project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .locked = true;
    }

    fn line_on_reference(ctx: &egui::Context) -> SketchApp {
        let mut app = plate_app(ctx, None);
        app.activate_project(2);
        let tab = &mut app.tabs[2];
        let sketch = sketch_id(tab, 0, "Centre lines");
        let page = &tab.project.pages[0];
        tab.active_sketches.insert(page.id, sketch);
        set_reference_access(&mut app, true, false);
        app_frame(&mut app, ctx, None);
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        app.place_draw_point(Point::default());
        assert!(app.draw_tool.is_some());
        app
    }

    fn set_reference_access(app: &mut SketchApp, visible: bool, locked: bool) {
        use sketchanova_doc::TreeNode;

        let reference = app.tabs[2].project.pages[0]
            .layers
            .iter_mut()
            .find_map(|node| match node {
                TreeNode::Group(group) if group.name == "Reference" => Some(group),
                _ => None,
            })
            .unwrap();
        reference.visible = visible;
        reference.locked = locked;
    }

    #[test]
    fn line_hidden_notice_clears_after_the_parent_group_becomes_visible() {
        let ctx = egui::Context::default();
        let mut app = line_on_reference(&ctx);
        set_reference_access(&mut app, false, false);
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, None);
        assert!(app.draw_tool.is_none());
        assert_eq!(
            app.ribbon.notice.as_deref(),
            Some("The active sketch is hidden.")
        );

        set_reference_access(&mut app, true, false);
        app_frame(&mut app, &ctx, None);
        assert!(app.draw_tool.is_none());
        assert_eq!(app.ribbon.notice, None);
    }

    #[test]
    fn line_lock_notice_clears_after_the_parent_group_unlocks() {
        let ctx = egui::Context::default();
        let mut app = line_on_reference(&ctx);

        set_reference_access(&mut app, true, true);
        app_frame(&mut app, &ctx, None);
        assert!(app.draw_tool.is_none());
        assert!(app.ribbon.sketch_locked);
        assert_eq!(
            app.ribbon.notice.as_deref(),
            Some("The active sketch is locked.")
        );

        set_reference_access(&mut app, true, false);
        app_frame(&mut app, &ctx, None);
        assert!(!app.ribbon.sketch_locked);
        assert!(app.draw_tool.is_none());
        assert_eq!(app.ribbon.notice, None);

        app.ribbon.notice = Some("The position is invalid.".into());
        app_frame(&mut app, &ctx, None);
        assert_eq!(
            app.ribbon.notice.as_deref(),
            Some("The position is invalid.")
        );
    }

    #[test]
    fn search_enter_obeys_access_and_escape_reaches_search_before_line() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let target = app.draw_target().unwrap();
        let sketch = app.tabs[0].project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap();
        sketch.locked = true;
        sketch.visible = false;
        app.ribbon.query = "line".into();
        app.ribbon.focus_search = true;
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
        assert!(app.draw_tool.is_none());
        assert!(app.modal.is_none());
        app_frame(&mut app, &ctx, Some((egui::Key::Enter, false)));

        let sketch = app.tabs[0].project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap();
        sketch.locked = false;
        sketch.visible = true;
        app.ribbon.query = "segment".into();
        app.ribbon.focus_search = true;
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
        assert_eq!(app.ribbon.tool, Some(LINE));
        assert!(app.draw_tool.is_some());

        app.ribbon.query = "segment".into();
        app.ribbon.focus_search = true;
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        assert!(!app.ribbon.search_open());
        assert!(app.draw_tool.is_some());
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, false)));
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        assert!(app.draw_tool.is_none());
    }

    fn app_frame(app: &mut SketchApp, ctx: &egui::Context, key: Option<(egui::Key, bool)>) {
        frame_events(
            app,
            ctx,
            key.into_iter()
                .map(|(key, pressed)| key_event(key, pressed))
                .collect(),
        );
    }

    fn tap_key(app: &mut SketchApp, ctx: &egui::Context, key: egui::Key) {
        for pressed in [true, false] {
            app_frame(app, ctx, Some((key, pressed)));
        }
        app_frame(app, ctx, None);
    }

    fn key_event(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            pressed,
            physical_key: None,
            modifiers: egui::Modifiers::NONE,
            repeat: false,
        }
    }

    fn frame_events(
        app: &mut SketchApp,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let mut events = events;
        loop {
            let output = single_frame(app, ctx, std::mem::take(&mut events));
            if app.input.is_empty() {
                return output;
            }
        }
    }

    fn single_frame(
        app: &mut SketchApp,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        use eframe::App;
        let mut input = egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            ..egui::RawInput::default()
        };
        app.raw_input_hook(ctx, &mut input);
        let mut frame = eframe::Frame::_new_kittest();
        let mut output = ctx.run_ui(input, |ui| app.ui(ui, &mut frame));
        output.textures_delta.clear();
        output
    }

    /// The centre of the first text `label` in the output.
    fn text_pos(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
        output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
    }

    fn click_events(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    fn click_at(app: &mut SketchApp, ctx: &egui::Context, pos: egui::Pos2) -> egui::FullOutput {
        frame_events(app, ctx, click_events(pos, true));
        frame_events(app, ctx, click_events(pos, false));
        frame_events(app, ctx, vec![])
    }

    /// The number of texts with this content. The tree and the properties panel each have one.
    fn text_count(output: &egui::FullOutput, label: &str) -> usize {
        let is = |entry: &&egui::epaint::ClippedShape| {
            matches!(&entry.shape,
            egui::Shape::Text(text) if text.galley.text() == label)
        };
        output.shapes.iter().filter(is).count()
    }

    /// Opens the context menu of a row and selects Rename. The field then has the focus.
    fn start_rename(app: &mut SketchApp, ctx: &egui::Context, row: &str) {
        // The first frame only measures the cards.
        frame_events(app, ctx, vec![]);
        let output = frame_events(app, ctx, vec![]);
        // The properties panel can show the same name, so use the text at the left side.
        let tree = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.galley.text() == row && t.pos.x < 280.0 => {
                Some(t.pos + t.galley.size() / 2.0)
            }
            _ => None,
        });
        let pos = tree.unwrap();
        for pressed in [true, false] {
            let button = egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_events(app, ctx, vec![egui::Event::PointerMoved(pos), button]);
        }
        let output = frame_events(app, ctx, vec![]);
        let rename = text_pos(&output, "Rename").expect("The menu has Rename");
        click_at(app, ctx, rename);
        frame_events(app, ctx, vec![]);
        assert!(ctx.text_edit_focused());
    }

    fn type_text(app: &mut SketchApp, ctx: &egui::Context, text: &str) -> egui::FullOutput {
        frame_events(app, ctx, vec![egui::Event::Text(text.to_owned())]);
        frame_events(app, ctx, vec![])
    }

    fn command_key(key: egui::Key, shift: bool) -> egui::Event {
        let mut modifiers = egui::Modifiers::COMMAND;
        modifiers.shift = shift;
        egui::Event::Key {
            key,
            pressed: true,
            physical_key: None,
            modifiers,
            repeat: false,
        }
    }

    fn undo_key(app: &mut SketchApp, ctx: &egui::Context) {
        frame_events(app, ctx, vec![command_key(egui::Key::Z, false)]);
    }

    fn redo_key(app: &mut SketchApp, ctx: &egui::Context) {
        frame_events(app, ctx, vec![command_key(egui::Key::Z, true)]);
    }

    /// Spec 022, Story 1: the keys, the menu, the unsaved mark and separate projects.
    #[test]
    fn undo_and_redo_restore_a_deleted_sketch() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app_frame(&mut app, &ctx, None);
        let start = app.tabs[0].project.clone();
        let other = app.tabs[1].project.clone();
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project, start);

        let sketch = start.pages[0].sketches()[1].sketch.id;
        delete(&mut app, &BTreeSet::from([sketch]), &[]);
        app_frame(&mut app, &ctx, None);
        let deleted = app.tabs[0].project.clone();
        assert!(app.tabs[0].changed());
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project, start);
        assert!(!app.tabs[0].changed());
        redo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project, deleted);

        // The menu entry does the same.
        app_frame(&mut app, &ctx, None);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Edit").unwrap());
        let output = frame_events(&mut app, &ctx, vec![]);
        let name = format!("Undo {}", app.tabs[0].history.undo_name().unwrap());
        assert_eq!(text_count(&output, "Redo"), 1);
        click_at(&mut app, &ctx, text_pos(&output, &name).unwrap());
        assert_eq!(app.tabs[0].project, start);
        assert_eq!(app.tabs[1].project, other);

        // A new change removes the step for Redo.
        assert!(app.tabs[0].history.redo_name().is_some());
        app.tabs[0].project.unit = sketchanova_geom::Unit::In;
        app_frame(&mut app, &ctx, None);
        assert!(app.tabs[0].history.redo_name().is_none());
    }

    /// Spec 022, FR-008 and FR-014.
    #[test]
    fn a_rename_is_one_step_and_its_field_keeps_the_undo_key() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let start = app.tabs[0].project.clone();
        let row = start.pages[0].sketches()[0].sketch.name.clone();
        start_rename(&mut app, &ctx, &row);
        for text in ["A", "B", "C"] {
            type_text(&mut app, &ctx, text);
        }
        assert!(app.tabs[0].history.undo_name().is_none());
        undo_key(&mut app, &ctx);
        assert!(app.tabs[0].name_edit.is_some() && ctx.text_edit_focused());
        assert!(app.tabs[0].history.redo_name().is_none());
        type_text(&mut app, &ctx, "D");
        app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, None);
        assert!(app.tabs[0].changed());
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start.pages);
        assert!(app.tabs[0].history.undo_name().is_none());
    }

    fn name_of_step(app: &SketchApp) -> Option<&'static str> {
        app.tabs[0].history.undo_name()
    }

    /// Spec 022, FR-008: the click that ends the edit also does its own change.
    #[test]
    fn a_text_edit_and_the_click_that_ends_it_are_two_steps() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let start = app.tabs[0].project.clone();
        let row = start.pages[0].sketches()[0].sketch.name.clone();
        start_rename(&mut app, &ctx, &row);
        type_text(&mut app, &ctx, " New ");
        let pages = app.tabs[0].project.pages.len();
        // The Add page button ends the edit and adds a page.
        let add = add_page_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, add);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project.pages.len(), pages + 1);
        assert_eq!(name_of_step(&app), Some("Add Page"));
        undo_key(&mut app, &ctx);
        assert_eq!(name_of_step(&app), Some("Rename"));
        assert_eq!(
            app.tabs[0].project.pages[0].sketches()[0].sketch.name,
            "New"
        );
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start.pages);
        assert_eq!(name_of_step(&app), None);
    }

    /// Spec 022, FR-008: Tab goes to the next field. FR-010: Esc makes no step.
    #[test]
    fn each_field_is_one_step_and_a_cancelled_rename_is_none() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let start = app.tabs[0].project.clone();
        let row = start.pages[0].sketches()[0].sketch.name.clone();
        start_rename(&mut app, &ctx, &row);
        type_text(&mut app, &ctx, "New");
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, false)));
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project, start);
        assert_eq!(name_of_step(&app), None);

        app.tabs[0].selected_nodes.clear();
        app.tabs[0].selection.clear();
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        // The name of the page is in the properties panel and on its page tab.
        let name = &start.pages[0].name;
        let field = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.galley.text() == name && t.pos.x > 900.0 => {
                Some(t.pos + t.galley.size() / 2.0)
            }
            _ => None,
        });
        click_at(&mut app, &ctx, field.unwrap());
        type_text(&mut app, &ctx, "x");
        app_frame(&mut app, &ctx, Some((egui::Key::Tab, true)));
        app_frame(&mut app, &ctx, Some((egui::Key::Tab, false)));
        app_frame(&mut app, &ctx, None);
        assert!(ctx.text_edit_focused());
        assert_eq!(name_of_step(&app), Some("Rename"));
        type_text(&mut app, &ctx, "123");
        app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project.pages[0].width_mm, 123.0);
        assert_eq!(name_of_step(&app), Some("Change Page Size"));
        undo_key(&mut app, &ctx);
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start.pages);
    }

    /// Spec 022, FR-009 and FR-011a: commands give their name, and automatic results belong to
    /// the step.
    #[test]
    fn commands_and_their_automatic_results_are_one_step() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        app.settings.auto_profile = true;
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        let elements = |app: &SketchApp| {
            let geometry = &app.tabs[0].project.pages[0].sketches()[0].sketch.geometry;
            let profiles = geometry.elements.iter().filter(|e| e.is_composed()).count();
            (geometry.elements.len() - profiles, profiles)
        };
        let corners = [(0.0, 0.0), (20.0, 0.0), (0.0, 20.0), (0.0, 0.0)];
        for ends in corners.windows(2) {
            for (x, y) in [ends[0], ends[1]] {
                let at = Point::new(x, y);
                let page = &app.tabs[0].project.pages[0];
                let snap = page.snap_end(at, 0.001, page.sketches()[0].sketch.id, false);
                let end = snap.and_then(|(_, id)| id);
                app.place_draw_point(draw_tool::Spot { at, end });
            }
            app_frame(&mut app, &ctx, None);
        }
        assert_eq!(elements(&app), (3, 1));
        assert_eq!(name_of_step(&app), Some(LINE));
        for left in [(2, 0), (1, 0), (0, 0)] {
            undo_key(&mut app, &ctx);
            assert_eq!(elements(&app), left);
        }
        assert_eq!(name_of_step(&app), None);

        let (mut app, _, edges) = outline_app(&ctx);
        app_frame(&mut app, &ctx, None);
        app.tabs[0].selection = vec![edges[0]];
        act(&mut app, &ctx, catalogue::CREATE_PROFILE);
        assert_eq!(name_of_step(&app), Some("Create Profile"));
        // A refused command makes no step, and its name does not stay.
        app.tabs[0].selection = vec![edges[0]];
        act(&mut app, &ctx, catalogue::ADD_TO_PROFILE);
        app.tabs[0].project.unit = sketchanova_geom::Unit::In;
        app_frame(&mut app, &ctx, None);
        assert_eq!(name_of_step(&app), Some("Change Unit"));
    }

    fn drag(app: &mut SketchApp, ctx: &egui::Context, from: egui::Pos2, by: egui::Vec2) {
        frame_events(app, ctx, vec![egui::Event::PointerMoved(from)]);
        frame_events(app, ctx, click_events(from, true));
        for i in 1..=8 {
            let at = from + by * (i as f32 / 8.0);
            frame_events(app, ctx, vec![egui::Event::PointerMoved(at)]);
        }
        frame_events(app, ctx, click_events(from + by, false));
        frame_events(app, ctx, vec![]);
    }

    /// Spec 022, FR-008: a drag is one step.
    #[test]
    fn a_drag_of_a_point_or_a_number_is_one_step() {
        let ctx = egui::Context::default();
        let (mut app, _, edges) = outline_app(&ctx);
        for _ in 0..3 {
            app_frame(&mut app, &ctx, None);
        }
        let start = app.tabs[0].project.pages.clone();
        // The page settings show without a selection.
        let output = frame_events(&mut app, &ctx, vec![]);
        let unit = app.tabs[0].project.unit;
        let width = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(t)
                if t.pos.x > 900.0 && t.galley.text().ends_with(&format!(" {}", unit.suffix())) =>
            {
                Some(t.pos + t.galley.size() / 2.0)
            }
            _ => None,
        });
        drag(&mut app, &ctx, width.unwrap(), egui::vec2(40.0, 0.0));
        assert_ne!(app.tabs[0].project.pages, start);
        assert_eq!(name_of_step(&app), Some("Change Page Size"));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start);
        assert_eq!(name_of_step(&app), None);

        app.tabs[0].selection = vec![edges[0]];
        // An editable control point is a circle with the colour of the sheet.
        let output = frame_events(&mut app, &ctx, vec![]);
        let at = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Circle(c) if c.radius == control::DOT / 2.0 && c.fill == T.sheet => {
                Some(c.center)
            }
            _ => None,
        });
        let at = at.unwrap();
        drag(&mut app, &ctx, at, egui::vec2(15.0, -25.0));
        assert_ne!(app.tabs[0].project.pages, start);
        assert_eq!(name_of_step(&app), Some("Move Point"));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start);
        assert_eq!(name_of_step(&app), None);
    }

    /// Spec 022, FR-016 and FR-017.
    #[test]
    fn undo_and_redo_show_the_page_and_the_selection_of_the_change() {
        let ctx = egui::Context::default();
        let (mut app, sketch, edges) = outline_app(&ctx);
        app.tabs[0].project.add_page();
        app.tabs[0] = Tab::new(app.tabs[0].project.clone());
        let ids = app.tabs[0].project.pages.iter().map(|p| p.id);
        let ids: Vec<Id> = ids.collect();
        let last = ids.len() - 1;
        app.tabs[0].active_sketches.insert(ids[0], sketch);
        app.tabs[0].selection = edges[..3].to_vec();
        app_frame(&mut app, &ctx, None);
        delete(&mut app, &BTreeSet::new(), &edges[..3]);
        app_frame(&mut app, &ctx, None);

        // The same page keeps the view.
        app.tabs[0].view.zoom = 3.5;
        app.tabs[0].view.fit_pending = false;
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].selection, edges[..3]);
        assert_eq!(app.tabs[0].view.zoom, 3.5);
        redo_key(&mut app, &ctx);
        assert!(app.tabs[0].selection.is_empty());

        // A different page and a different active sketch.
        let other = app.tabs[0].project.pages[0].sketches();
        let other = other.iter().map(|v| v.sketch.id).find(|&id| id != sketch);
        app.tabs[0].active_sketches.insert(ids[0], other.unwrap());
        app.tabs[0].show_page(last);
        app_frame(&mut app, &ctx, None);
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].page, 0);
        assert_eq!(app.tabs[0].selection, edges[..3]);
        assert_eq!(app.tabs[0].active_sketch(), Some(sketch));

        // Groups and sketches are also a selection.
        app.tabs[0].selection.clear();
        app.tabs[0].selected_nodes = BTreeSet::from([sketch]);
        app_frame(&mut app, &ctx, None);
        delete(&mut app, &BTreeSet::from([sketch]), &[]);
        app_frame(&mut app, &ctx, None);
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].selected_nodes, BTreeSet::from([sketch]));
    }

    #[test]
    fn undo_shows_a_page_that_was_deleted_from_a_different_page() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        project.add_page();
        project.add_page();
        app.tabs[0] = Tab::new(project);
        app.tabs[0].page = 2;
        app_frame(&mut app, &ctx, None);
        // Page 3 stays on the screen, but its index changes.
        app.tabs[0].project.delete_page(0).unwrap();
        app.tabs[0].page = 1;
        app_frame(&mut app, &ctx, None);
        undo_key(&mut app, &ctx);
        assert_eq!((app.tabs[0].page, app.tabs[0].project.pages.len()), (0, 3));
        redo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].page, 1);
        assert_eq!(app.tabs[0].project.pages[1].name, "Page 3");

        // Undo of a new page goes back to the page from before.
        app.tabs[0].project.add_page();
        app.tabs[0].show_page(2);
        app_frame(&mut app, &ctx, None);
        undo_key(&mut app, &ctx);
        assert_eq!((app.tabs[0].page, app.tabs[0].project.pages.len()), (1, 2));
    }

    #[test]
    fn the_line_tool_continues_on_the_page_that_undo_shows() {
        let ctx = egui::Context::default();
        let (mut app, sketch, edges) = outline_app(&ctx);
        app.tabs[0].selection = vec![edges[0]];
        app_frame(&mut app, &ctx, None);
        delete(&mut app, &BTreeSet::new(), &edges[..1]);
        app_frame(&mut app, &ctx, None);
        let new = app.tabs[0].project.add_page();
        app.tabs[0].show_page(new);
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        assert!(app.draw_tool.is_some());
        undo_key(&mut app, &ctx);
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].selection, edges[..1]);
        assert_eq!(app.ribbon.tool, Some(LINE));
        assert_eq!(app.draw_tool.as_ref().unwrap().target.sketch_id, sketch);
    }

    // The tests below are from the independent review of specification 022.

    fn text_at_right(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
        let found = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.pos.x > 900.0 && t.galley.text() == label => {
                Some(t.pos + t.galley.size() / 2.0)
            }
            _ => None,
        });
        found.unwrap_or_else(|| panic!("no {label}"))
    }

    /// The centre of the field Width of the page.
    fn width_pos(app: &mut SketchApp, ctx: &egui::Context) -> egui::Pos2 {
        frame_events(app, ctx, vec![]);
        let output = frame_events(app, ctx, vec![]);
        text_at_right(&output, "Width") + egui::vec2(60.0, 0.0)
    }

    fn width(app: &SketchApp) -> f64 {
        let tab = &app.tabs[app.active];
        tab.project.pages[tab.page].width_mm
    }

    fn complete_width(app: &mut SketchApp, ctx: &egui::Context, value: &str) {
        let pos = width_pos(app, ctx);
        click_at(app, ctx, pos);
        type_text(app, ctx, value);
        app_frame(app, ctx, Some((egui::Key::Enter, true)));
        app_frame(app, ctx, Some((egui::Key::Enter, false)));
        app_frame(app, ctx, None);
    }

    fn flange(ctx: &egui::Context) -> SketchApp {
        let mut app = SketchApp::new(ctx, None);
        for _ in 0..3 {
            app_frame(&mut app, ctx, None);
        }
        app
    }

    /// Finding 1.
    #[test]
    fn an_old_projection_in_a_file_makes_no_step_and_does_not_block_undo() {
        let ctx = egui::Context::default();
        let mut project = Project::sample("Stale");
        let outline = sketch_id(&Tab::new(project.clone()), 0, "Outline");
        let geometry = &mut project.pages[0].sketch_mut(outline).unwrap().geometry;
        geometry.points[0].pos.x += 1.0;
        project.pages.swap(0, 1);
        project.validate().unwrap();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(project);
        app_frame(&mut app, &ctx, None);
        assert!(!app.tabs[0].changed());
        let start = app.tabs[0].project.pages.clone();
        let r = {
            let sketch = &start[0].sketches()[0].sketch;
            let element = sketch.geometry.elements[0].id;
            ElementRef {
                sketch: sketch.id,
                element,
            }
        };
        delete(&mut app, &BTreeSet::new(), &[r]);
        app_frame(&mut app, &ctx, None);
        app.tabs[0].show_page(1);
        app_frame(&mut app, &ctx, None);
        assert_eq!(name_of_step(&app), Some("Delete"));
        undo_key(&mut app, &ctx);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project.pages, start);
        assert_eq!(name_of_step(&app), None);
        assert_eq!(app.tabs[0].history.redo_name(), Some("Delete"));
    }

    /// Finding 2: the text of a field and its own Undo do not go to a different project.
    #[test]
    fn a_text_edit_stays_in_its_project() {
        let ctx = egui::Context::default();
        for by_click in [true, false] {
            let mut app = flange(&ctx);
            app.tabs[1] = Tab::new(Project::sample("Mounting plate"));
            let pos = width_pos(&mut app, &ctx);
            click_at(&mut app, &ctx, pos);
            type_text(&mut app, &ctx, "123");
            for _ in 0..50 {
                app_frame(&mut app, &ctx, None);
            }
            if by_click {
                let output = frame_events(&mut app, &ctx, vec![]);
                let tab = text_pos(&output, "Mounting plate").unwrap();
                click_at(&mut app, &ctx, tab);
            } else {
                frame_events(&mut app, &ctx, vec![command_key(egui::Key::N, false)]);
                app_frame(&mut app, &ctx, None);
            }
            assert!(app.active > 0);
            assert!(!ctx.text_edit_focused());
            // The edit is a step of its own project.
            assert_eq!(app.tabs[0].project.pages[0].width_mm, 123.0);
            assert_eq!(name_of_step(&app), Some("Change Page Size"));
            let before = width(&app);
            assert_eq!(before, 297.0);
            let pos = width_pos(&mut app, &ctx);
            click_at(&mut app, &ctx, pos);
            assert!(ctx.text_edit_focused());
            undo_key(&mut app, &ctx);
            app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
            app_frame(&mut app, &ctx, None);
            assert_eq!(width(&app), before, "{by_click}");
            assert!(app.tabs[app.active].history.undo_name().is_none());
        }
    }

    /// Finding 3: the last text and the key that ends the edit come in one frame.
    #[test]
    fn a_text_edit_with_fast_input_is_one_step() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        complete_width(&mut app, &ctx, "123");
        undo_key(&mut app, &ctx);
        let pos = width_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, pos);
        type_text(&mut app, &ctx, "18");
        let enter = key_event(egui::Key::Enter, true);
        frame_events(
            &mut app,
            &ctx,
            vec![egui::Event::Text("0".into()), enter.clone()],
        );
        app_frame(&mut app, &ctx, None);
        // The value is the same as before the edit, so Redo stays.
        assert_eq!(width(&app), 180.0);
        assert_eq!(app.tabs[0].history.redo_name(), Some("Change Page Size"));

        for end in [egui::Key::Enter, egui::Key::Tab] {
            let mut app = flange(&ctx);
            start_rename(&mut app, &ctx, "Holes");
            type_text(&mut app, &ctx, "ABC");
            let events = vec![egui::Event::Text("D".into()), key_event(end, true)];
            frame_events(&mut app, &ctx, events);
            app_frame(&mut app, &ctx, None);
            let holes = |app: &SketchApp, name| {
                let sketches = app.tabs[0].project.pages[0].sketches();
                sketches.iter().any(|v| v.sketch.name == name)
            };
            assert!(holes(&app, "ABCD"));
            ctx.memory_mut(egui::Memory::stop_text_input);
            app_frame(&mut app, &ctx, None);
            undo_key(&mut app, &ctx);
            assert!(holes(&app, "Holes"), "{end:?}");
        }
    }

    /// Findings 4 and 7: Undo waits for the drop, and restores the selection from before a drag.
    #[test]
    fn a_tree_drag_keeps_its_selection_and_blocks_undo() {
        let ctx = egui::Context::default();
        for undo_at_release in [true, false] {
            let mut app = plate_app(&ctx, None);
            complete_width(&mut app, &ctx, "298");
            let outline = sketch_id(&app.tabs[0], 0, "Outline");
            app.tabs[0].selected_nodes = BTreeSet::from([outline]);
            app_frame(&mut app, &ctx, None);
            let start = app.tabs[0].project.pages.clone();
            let output = frame_events(&mut app, &ctx, vec![]);
            // Outline is the lowest row.
            let from = grab_pos(&mut app, &ctx);
            let grips = role_images(&output, &ctx, scene_tree_icons::Role::Grip);
            let top = grips.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            let to = egui::pos2(from.x, top - 14.0);
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(from)]);
            frame_events(&mut app, &ctx, click_events(from, true));
            for i in 1..=6 {
                let at = from.lerp(to, i as f32 / 6.0);
                frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
            }
            assert!(app.tabs[0].tree_drag.is_some());
            let mut events = click_events(to, false);
            if undo_at_release {
                events.insert(0, command_key(egui::Key::Z, false));
            }
            frame_events(&mut app, &ctx, events);
            app_frame(&mut app, &ctx, None);
            assert_eq!(width(&app), 298.0);
            assert_eq!(name_of_step(&app), Some("Move"));
            undo_key(&mut app, &ctx);
            assert_eq!(app.tabs[0].project.pages, start);
            assert_eq!(app.tabs[0].selected_nodes, BTreeSet::from([outline]));
        }
    }

    /// Findings 5, 8 and 14: no command becomes a part of a drag.
    #[test]
    fn commands_wait_for_the_end_of_a_drag() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let pos = width_pos(&mut app, &ctx);
        let elements = app.tabs[0].project.pages[0].sketches()[0]
            .sketch
            .geometry
            .clone();
        frame_events(&mut app, &ctx, click_events(pos, true));
        for i in 1..=4 {
            let at = pos + egui::vec2(i as f32 * 10.0, 0.0);
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
        }
        assert!(width(&app) > 297.0);
        let sketch = app.tabs[0].project.pages[0].sketches()[0].sketch.id;
        let element = elements.elements[0].id;
        app.tabs[0].selection = vec![ElementRef { sketch, element }];
        let copy = sketchanova_io::geometry_to_text(&elements.extract(&[element]));
        let tabs = app.tabs.len();
        let events = vec![
            key_event(egui::Key::Delete, true),
            egui::Event::Paste(copy),
            command_key(egui::Key::N, false),
            command_key(egui::Key::S, false),
        ];
        app.tabs[0].path = Some(PathBuf::from("/not/a/folder/x.sketchanova"));
        frame_events(&mut app, &ctx, events);
        assert_eq!(app.tabs.len(), tabs);
        assert!(app.modal.is_none(), "the save did not start");
        let at = pos + egui::vec2(40.0, 0.0);
        frame_events(&mut app, &ctx, click_events(at, false));
        app_frame(&mut app, &ctx, None);
        assert_eq!(
            app.tabs[0].project.pages[0].sketches()[0].sketch.geometry,
            elements
        );
        assert_eq!(name_of_step(&app), Some("Change Page Size"));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages[0].width_mm, 297.0);
        assert_eq!(name_of_step(&app), None);
    }

    /// Finding 5: a refused command does not give its name to a different change.
    #[test]
    fn a_refused_paste_gives_no_name() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app_frame(&mut app, &ctx, None);
        let geometry = app.tabs[0].project.pages[0].sketches()[0]
            .sketch
            .geometry
            .clone();
        let copy = geometry.extract(&[geometry.elements[0].id]);
        let sketch = app.tabs[0].active_sketch().unwrap();
        app.tabs[0].project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .locked = true;
        let events = vec![egui::Event::Paste(sketchanova_io::geometry_to_text(&copy))];
        frame_events(&mut app, &ctx, events);
        assert!(app.modal.is_some());
        assert_eq!(name_of_step(&app), Some("Lock"));
    }

    /// Finding 6.
    #[test]
    fn a_new_tree_tool_locks_undo_from_its_first_frame() {
        let ctx = egui::Context::default();
        for tool in ["Project", INSERT] {
            let mut app = plate_app(&ctx, None);
            complete_width(&mut app, &ctx, "298");
            app.ribbon.start_command(tool);
            undo_key(&mut app, &ctx);
            assert!(app.blocked().is_some());
            assert_eq!(width(&app), 298.0, "{tool}");
        }
    }

    /// Finding 9.
    #[test]
    fn redo_of_a_deletion_reports_the_lost_projections_again() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.tabs[0] = Tab::new(Project::showcase("Lost"));
        let base = sketch_id(&app.tabs[0], 0, "Base");
        app_frame(&mut app, &ctx, None);
        delete(&mut app, &BTreeSet::from([base]), &[]);
        let notice = app.ribbon.notice.clone();
        assert!(notice.is_some());
        app_frame(&mut app, &ctx, None);
        undo_key(&mut app, &ctx);
        assert_eq!(app.ribbon.notice, None);
        redo_key(&mut app, &ctx);
        assert_eq!(app.ribbon.notice, notice);
    }

    /// Finding 10: Esc cancels the edit of each field.
    #[test]
    fn esc_restores_the_page_name_and_the_width() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let start = app.tabs[0].project.clone();
        let output = frame_events(&mut app, &ctx, vec![]);
        let name = text_at_right(&output, &start.pages[0].name);
        let width = width_pos(&mut app, &ctx);
        for pos in [name, width] {
            click_at(&mut app, &ctx, pos);
            assert!(ctx.text_edit_focused());
            type_text(&mut app, &ctx, "123");
            // The name changes immediately. Width waits for the end of the edit.
            assert_eq!(app.tabs[0].project == start, pos == width);
            app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
            app_frame(&mut app, &ctx, Some((egui::Key::Escape, false)));
            app_frame(&mut app, &ctx, None);
            assert_eq!(app.tabs[0].project, start);
            assert_eq!(name_of_step(&app), None);
        }
    }

    /// Findings 11 and 13: a change that breaks a rule of the project file goes away.
    #[test]
    fn a_pin_and_its_derived_dimension_share_one_step() {
        use sketchanova_sketch::{ConstraintCommand, ConstraintKind as K, Ref};
        let mut project = Project::new("Pin");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        g.add_line(&mut project.ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        let a = Ref::Point(g.points[0].id);
        let b = Ref::Point(g.points[1].id);
        g.constrain(&mut project.ids, ConstraintCommand::Pin, &[a])
            .unwrap();
        g.add_dimension(&mut project.ids, K::Distance(4.), vec![a, b], None)
            .unwrap();
        let mut tab = Tab::new(project.clone());
        tab.project.pages[0]
            .constrain(&mut tab.project.ids, sketch, ConstraintCommand::Pin, &[b])
            .unwrap();
        assert!(
            tab.record()
                .unwrap()
                .unwrap()
                .contains("is now a derived dimension.")
        );
        let after = tab.project.clone();
        assert!(after.pages[0].sketch(sketch).unwrap().geometry.constraints[1].derived);
        tab.step(false).unwrap();
        assert_eq!(tab.project.pages, project.pages);
        tab.step(true).unwrap();
        assert_eq!(tab.project.pages, after.pages);
    }

    #[test]
    fn an_invalid_change_makes_no_step() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let start = app.tabs[0].project.clone();
        for value in ["0", "-1", "1e999"] {
            complete_width(&mut app, &ctx, value);
            assert_eq!(app.tabs[0].project, start, "{value}");
            assert_eq!(name_of_step(&app), None);
            let notice = app.ribbon.notice.clone().unwrap_or_default();
            assert!(
                notice.starts_with("The change is not possible: the page"),
                "{notice}"
            );
        }
        // A value that is only invalid during the edit is permitted.
        complete_width(&mut app, &ctx, "0.5");
        assert_eq!(width(&app), 0.5);
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start.pages);

        let mut project = start;
        project.ids.next = 18_446_744_069_414_584_319;
        project.validate().unwrap();
        app.tabs[0] = Tab::new(project.clone());
        app_frame(&mut app, &ctx, None);
        app.tabs[0].project.add_page();
        app.tabs[0].show_page(1);
        app_frame(&mut app, &ctx, None);
        assert_eq!((&app.tabs[0].project, app.tabs[0].page), (&project, 0));
        app.tabs[0].project.validate().unwrap();
    }

    /// Findings 12 and F: only the projection can use a projected point.
    #[test]
    fn a_file_with_geometry_on_a_projected_point_is_not_valid() {
        let mut project = Project::sample("Shared");
        let holes = sketch_id(&Tab::new(project.clone()), 0, "Holes");
        let geometry = &mut project.pages[0].sketch_mut(holes).unwrap().geometry;
        let line = geometry.elements.iter().find(|e| e.link.is_some()).unwrap();
        let point = line.shape.points()[0];
        let hole = geometry
            .elements
            .iter_mut()
            .find(|e| e.link.is_none())
            .unwrap();
        hole.shape = sketchanova_sketch::Shape::Circle {
            center: point,
            radius: 4.0,
        };
        assert!(project.validate().is_err());
    }

    /// A click on Add page, which has no text.
    fn add_page_pos(app: &mut SketchApp, ctx: &egui::Context) -> egui::Pos2 {
        let output = frame_events(app, ctx, vec![]);
        page_button(&output, ctx)
    }

    fn page_button(output: &egui::FullOutput, ctx: &egui::Context) -> egui::Pos2 {
        let adds = role_images(output, ctx, scene_tree_icons::Role::Add);
        let title = text_pos(output, "LAYERS").unwrap();
        adds.into_iter()
            .filter(|p| p.y < title.y)
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap()
    }

    /// Spec 025, stories 1 and 2: the tabs, the list and the menu change the page.
    #[test]
    fn page_tabs_show_add_and_delete_pages() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::showcase("Pages"))];
        let settle = |app: &mut SketchApp, ctx: &egui::Context| {
            (0..90)
                .map(|_| frame_events(app, ctx, vec![]))
                .last()
                .unwrap()
        };
        let name = |app: &SketchApp, i: usize| app.tabs[0].project.pages[i].name.clone();
        // The name of the page is also in the properties panel, at the right side.
        let in_panel = |out: &egui::FullOutput, text: &str| {
            let shapes = out.shapes.iter().filter_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == text => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            });
            let mut tabs = shapes.filter(|p| p.y < 320.0);
            tabs.find(|p| p.x > 12.0 && p.x < T.card_gap + cards::LAYERS_WIDTH)
        };
        let out = settle(&mut app, &ctx);
        assert_eq!(
            role_images(&out, &ctx, scene_tree_icons::Role::List).len(),
            1
        );
        let second = in_panel(&out, &name(&app, 1)).unwrap();
        // The tabs are above the title of the panel.
        assert!(second.y < text_pos(&out, "LAYERS").unwrap().y);
        click_at(&mut app, &ctx, second);
        let out = settle(&mut app, &ctx);
        assert_eq!(app.tabs[0].page, 1);
        let sketch = app.tabs[0].project.pages[1].sketches()[0]
            .sketch
            .name
            .clone();
        assert!(text_pos(&out, &sketch).is_some());

        for count in 4..=20 {
            let pos = add_page_pos(&mut app, &ctx);
            click_at(&mut app, &ctx, pos);
            assert_eq!(app.tabs[0].project.pages.len(), count);
            assert_eq!(app.tabs[0].page, count - 1);
        }
        let out = settle(&mut app, &ctx);
        assert!(
            in_panel(&out, &name(&app, 19)).is_some(),
            "the new tab is visible"
        );
        assert!(in_panel(&out, &name(&app, 0)).is_none());

        // The list shows all pages and goes to the first one.
        let list = role_images(&out, &ctx, scene_tree_icons::Role::List);
        let y = second.y;
        let list = list
            .into_iter()
            .find(|p| (p.y - y).abs() < 6.0 && p.x < 300.0);
        click_at(&mut app, &ctx, list.unwrap());
        let out = settle(&mut app, &ctx);
        let first = name(&app, 0);
        let entry = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == first && t.pos.x < 600.0 => {
                Some(t.pos + t.galley.size() / 2.0).filter(|p| p.y > y + 10.0)
            }
            _ => None,
        });
        let entry = entry.unwrap();
        click_at(&mut app, &ctx, entry);
        let out = settle(&mut app, &ctx);
        assert_eq!(app.tabs[0].page, 0);
        let tab = in_panel(&out, &first).unwrap();

        // The menu deletes the page of its tab, and Undo brings it back.
        for pressed in [true, false] {
            let click = egui::Event::PointerButton {
                pos: tab,
                pressed,
                button: egui::PointerButton::Secondary,
                modifiers: egui::Modifiers::NONE,
            };
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(tab), click]);
        }
        let out = settle(&mut app, &ctx);
        click_at(&mut app, &ctx, text_pos(&out, "Delete").unwrap());
        let out = settle(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages.len(), 20);
        click_at(&mut app, &ctx, text_pos(&out, "Delete").unwrap());
        settle(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages.len(), 19);
        assert_ne!(name(&app, 0), first);
        undo_key(&mut app, &ctx);
        assert_eq!(name(&app, 0), first);
    }

    fn page_tab_pos(app: &mut SketchApp, ctx: &egui::Context, index: usize) -> egui::Pos2 {
        let name = page_tabs::title(&app.tabs[app.active], index);
        let out = frame_events(app, ctx, vec![]);
        let layers = text_pos(&out, "LAYERS").unwrap();
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t)
                    if t.galley.text() == name
                        && t.pos.x < 340.0
                        && (layers.y - 65.0..layers.y).contains(&t.pos.y) =>
                {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("No visible tab for {name}"))
    }

    fn page_key_app(ctx: &egui::Context) -> SketchApp {
        let mut app = SketchApp::new(ctx, None);
        app.tabs = vec![
            Tab::new(Project::showcase("Pages")),
            Tab::new(Project::showcase("Other")),
        ];
        app.layers_width = 340.0;
        for _ in 0..20 {
            app_frame(&mut app, ctx, None);
        }
        app
    }

    fn command_backspace(app: &mut SketchApp, ctx: &egui::Context) {
        frame_events(app, ctx, vec![command_key(egui::Key::Backspace, false)]);
        app_frame(app, ctx, Some((egui::Key::Backspace, false)));
        app_frame(app, ctx, None);
    }

    #[test]
    fn a_page_click_selects_and_enter_renames_only_once() {
        use egui::Key;
        let ctx = egui::Context::default();
        let mut app = page_key_app(&ctx);
        let start = app.tabs[0].project.clone();
        let sketch = start.pages[0].sketches()[0].sketch;
        app.tabs[0].selection = vec![ElementRef {
            sketch: sketch.id,
            element: sketch.geometry.elements[0].id,
        }];
        let first = page_tab_pos(&mut app, &ctx, 0);
        let selected_frame = |out: &egui::FullOutput, pos: egui::Pos2| {
            out.shapes.iter().any(|s| {
                matches!(&s.shape,
                egui::Shape::Rect(r) if r.fill == T.accent_soft && r.rect.contains(pos))
            })
        };
        assert!(!selected_frame(
            &frame_events(&mut app, &ctx, vec![]),
            first
        ));
        frame_events(&mut app, &ctx, click_events(first, true));
        assert_eq!(app.tabs[0].selected_page, None);
        frame_events(&mut app, &ctx, click_events(first, false));
        let out = frame_events(&mut app, &ctx, vec![]);
        assert_eq!(app.tabs[0].selected_page, Some(start.pages[0].id));
        assert!(app.tabs[0].selection.is_empty() && app.tabs[0].name_edit.is_none());
        assert!(selected_frame(&out, first));
        // The selected fill covers the tab from the upper line down to the card (FR-015).
        assert!(out.shapes.iter().any(|s| {
            matches!(&s.shape,
            egui::Shape::Rect(r) if r.fill == T.accent_soft && r.rect.contains(first)
                && r.rect.top() <= first.y - 14.5 && r.rect.bottom() >= first.y + 17.0)
        }));
        assert!(text_pos(&out, "PAGE").is_some());
        assert_eq!(name_of_step(&app), None);

        tap_key(&mut app, &ctx, Key::Enter);
        assert!(ctx.text_edit_focused());
        assert!(app.tabs[0].name_edit.as_ref().unwrap().in_tree);
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none());
        type_text(&mut app, &ctx, " Cover ");
        tap_key(&mut app, &ctx, Key::Enter);
        assert_eq!(app.tabs[0].project.pages[0].name, "Cover");
        assert!(app.tabs[0].name_edit.is_none());
        assert!(app.tabs[0].page_is_selected());
        assert_eq!(name_of_step(&app), Some("Rename"));

        // The first click on the other tab selects it. The next click starts Rename.
        let second = page_tab_pos(&mut app, &ctx, 1);
        click_at(&mut app, &ctx, second);
        assert_eq!(app.tabs[0].selected_page, Some(start.pages[1].id));
        assert_eq!(app.tabs[0].page, 1);
        assert!(app.tabs[0].name_edit.is_none());
        click_at(&mut app, &ctx, second);
        assert!(ctx.text_edit_focused());
        tap_key(&mut app, &ctx, Key::Escape);
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());

        // A click in the layer tree replaces the page selection with a sketch.
        let out = frame_events(&mut app, &ctx, vec![]);
        let sketch = &start.pages[1].sketches()[0].sketch;
        click_at(&mut app, &ctx, text_pos(&out, &sketch.name).unwrap());
        assert_eq!(app.tabs[0].selected_nodes, BTreeSet::from([sketch.id]));
        assert_eq!(app.tabs[0].selected_page, None);
        tap_key(&mut app, &ctx, Key::Enter);
        assert!(app.tabs[0].name_edit.is_none());
        // The first click on the active tab also clears a sketch selection.
        click_at(&mut app, &ctx, second);
        assert!(app.tabs[0].selected_nodes.is_empty());
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());

        click_at(&mut app, &ctx, egui::pos2(670.0, 770.0));
        tap_key(&mut app, &ctx, Key::Enter);
        command_backspace(&mut app, &ctx);
        assert_eq!(app.tabs[0].selected_page, None);
        assert!(app.tabs[0].name_edit.is_none() && app.modal.is_none());

        let out = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&out, &sketch.name).unwrap());
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none());
        assert!(app.tabs[0].project.pages[1].sketch(sketch.id).is_none());
    }

    #[test]
    fn page_keys_follow_the_focus_of_the_tab_menu_and_properties() {
        use egui::Key;
        let ctx = egui::Context::default();
        let mut app = page_key_app(&ctx);
        let first = page_tab_pos(&mut app, &ctx, 0);
        let out = frame_events(&mut app, &ctx, vec![]);
        let arrow = role_images(&out, &ctx, scene_tree_icons::Role::Caret)
            .into_iter()
            .filter(|p| (p.y - first.y).abs() < 4.0)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .unwrap();
        let tab = &app.tabs[0];
        let tab_id = egui::Id::unique(("page_tab", tab.uid, tab.page_id().unwrap()));
        let focus = |app: &mut SketchApp, target: egui::Pos2| {
            for _ in 0..100 {
                if ctx
                    .memory(|m| m.focused())
                    .and_then(|id| ctx.read_response(id))
                    .is_some_and(|r| r.interact_rect.contains(target) && r.rect.height() <= 34.0)
                {
                    return;
                }
                tap_key(app, &ctx, Key::Tab);
            }
            panic!("No focus at {target:?}");
        };
        focus(&mut app, first);
        assert!(ctx.memory(|m| m.has_focus(tab_id)));
        tap_key(&mut app, &ctx, Key::Enter);
        assert!(app.tabs[0].page_is_selected());
        assert!(app.tabs[0].name_edit.is_none());
        tap_key(&mut app, &ctx, Key::Enter);
        assert!(app.tabs[0].name_edit.as_ref().unwrap().in_tree);
        tap_key(&mut app, &ctx, Key::Enter);
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());

        focus(&mut app, arrow);
        tap_key(&mut app, &ctx, Key::Enter);
        let out = frame_events(&mut app, &ctx, vec![]);
        let shortcut = theme::shortcut_label(
            &ctx,
            &egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, Key::Backspace),
        );
        assert!(text_pos(&out, "Enter").is_some() && text_pos(&out, &shortcut).is_some());
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none() && egui::Popup::is_any_open(&ctx));
        click_at(&mut app, &ctx, text_pos(&out, "Rename").unwrap());
        assert!(app.tabs[0].name_edit.as_ref().unwrap().in_tree);
        tap_key(&mut app, &ctx, Key::Enter);
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());

        let name = app.tabs[0].project.pages[0].name.clone();
        // Give the Name field the focus without a click outside the selected tab.
        let item = layers::Item::Node(app.tabs[0].page_id().unwrap());
        let field = egui::Id::unique(("name_field", false, format!("{item:?}")));
        ctx.memory_mut(|m| m.request_focus(field));
        app_frame(&mut app, &ctx, None);
        assert!(!app.tabs[0].name_edit.as_ref().unwrap().in_tree);
        type_text(&mut app, &ctx, "x");
        tap_key(&mut app, &ctx, Key::Enter);
        assert_ne!(app.tabs[0].project.pages[0].name, name);
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());

        // The context menu gives the selected page the same question as its arrow menu.
        let first = page_tab_pos(&mut app, &ctx, 0);
        for pressed in [true, false] {
            let click = egui::Event::PointerButton {
                pos: first,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame_events(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(first), click],
            );
        }
        let out = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&out, "Delete").unwrap());
        assert!(app.modal.is_some() && app.tabs[0].page_is_selected());
    }

    #[test]
    fn page_delete_asks_and_selection_does_not_return_after_undo_or_a_project_change() {
        use egui::Key;
        let ctx = egui::Context::default();
        let mut app = page_key_app(&ctx);
        let start = app.tabs[0].project.clone();
        let second = page_tab_pos(&mut app, &ctx, 1);
        click_at(&mut app, &ctx, second);
        for key in [Key::Backspace, Key::Delete] {
            tap_key(&mut app, &ctx, key);
            assert!(app.modal.is_none() && app.tabs[0].page_is_selected());
        }
        command_backspace(&mut app, &ctx);
        assert!(matches!(app.modal, Some(Modal::DeletePage { tab, page })
            if tab == app.tabs[0].uid && page == start.pages[1].id));
        assert_eq!(app.tabs[0].project, start);
        tap_key(&mut app, &ctx, Key::Enter);
        assert!(app.modal.is_some() && app.tabs[0].name_edit.is_none());
        let out = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&out, "Cancel").unwrap());
        assert!(app.modal.is_none() && app.tabs[0].page_is_selected());

        command_backspace(&mut app, &ctx);
        let out = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&out, "Delete").unwrap());
        assert_eq!(app.tabs[0].project.pages.len(), 2);
        assert_eq!(app.tabs[0].selected_page, None);
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none());
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project, start);
        assert_eq!(app.tabs[0].selected_page, None);
        for _ in 0..30 {
            app_frame(&mut app, &ctx, None);
        }
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none());

        let second = page_tab_pos(&mut app, &ctx, 1);
        click_at(&mut app, &ctx, second);
        assert_eq!(app.tabs[0].selected_page, Some(start.pages[1].id));
        let out = frame_events(&mut app, &ctx, vec![]);
        let other = text_pos(&out, "Other").unwrap();
        let main = text_pos(&out, "Pages").unwrap();
        click_at(&mut app, &ctx, other);
        assert_eq!(app.active, 1);
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none());
        click_at(&mut app, &ctx, main);
        assert_eq!(app.active, 0);
        assert_eq!(app.tabs[0].selected_page, None);
        assert_eq!(app.tabs[0].page_id(), Some(start.pages[1].id));
    }

    #[test]
    fn a_single_page_and_locked_tools_refuse_page_keys() {
        use egui::Key;
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let page_id = app.tabs[0].page_id().unwrap();
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        app.tabs[0].active_sketches.insert(page_id, holes);
        app.layers_width = 340.0;
        for _ in 0..20 {
            app_frame(&mut app, &ctx, None);
        }
        let page = page_tab_pos(&mut app, &ctx, 0);
        for tool in ["Project", INSERT] {
            click_at(&mut app, &ctx, page);
            assert!(app.tabs[0].page_is_selected());
            frame_events(&mut app, &ctx, vec![command_key(Key::K, false)]);
            type_text(&mut app, &ctx, tool);
            tap_key(&mut app, &ctx, Key::Enter);
            assert_eq!(app.ribbon.tool, Some(tool));
            assert!(!app.tabs[0].page_is_selected());

            if tool == "Project" {
                let out = frame_events(&mut app, &ctx, vec![]);
                click_at(&mut app, &ctx, text_pos(&out, "Construction").unwrap());
                assert!(
                    matches!(&app.tree_tool, Some((_, TreeTool::Project(p))) if !p.picked.is_empty())
                );
            }

            let page = page_tab_pos(&mut app, &ctx, 0);
            click_at(&mut app, &ctx, page);
            assert!(app.tabs[0].page_is_selected());
            let project = app.tabs[0].project.clone();
            tap_key(&mut app, &ctx, Key::Enter);
            click_at(&mut app, &ctx, page);
            command_backspace(&mut app, &ctx);
            assert_eq!(app.ribbon.tool, Some(tool));
            assert_eq!(app.tabs[0].project, project);
            assert!(app.tabs[0].name_edit.is_none() && app.modal.is_none());
            assert!(app.tabs[0].page_is_selected());
            tap_key(&mut app, &ctx, Key::Escape);
            assert!(app.ribbon.tool.is_none());
            click_at(&mut app, &ctx, egui::pos2(670.0, 770.0));
        }

        app.tabs[0] = Tab::new(Project::new("One Page"));
        let page = page_tab_pos(&mut app, &ctx, 0);
        click_at(&mut app, &ctx, page);
        assert!(app.tabs[0].page_is_selected());
        command_backspace(&mut app, &ctx);
        assert!(app.modal.is_none());
        assert_eq!(app.tabs[0].project.pages.len(), 1);
    }

    /// Spec 025, FR-005a, FR-005c, FR-009a and FR-009b.
    #[test]
    fn the_menu_of_a_page_tab_renames_and_deletes_and_the_title_row_adds_a_group() {
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::showcase("Pages"))];
        app.layers_width = 340.0;
        let right = T.card_gap + app.layers_width;
        let icons = |app: &mut SketchApp, role| {
            frame_events(app, &ctx, vec![]);
            let out = frame_events(app, &ctx, vec![]);
            let mut found = role_images(&out, &ctx, role);
            // Not the project tabs and the view bar.
            found.retain(|p| p.x < right && (250.0..400.0).contains(&p.y));
            found.sort_by(|a, b| a.x.total_cmp(&b.x));
            found
        };
        let menus = icons(&mut app, Role::Caret);
        assert_eq!(menus.len(), 3);
        assert!(icons(&mut app, Role::Close).is_empty());
        let add = icons(&mut app, Role::Add);
        assert_eq!(add.len(), 1);
        let list = icons(&mut app, Role::List);
        assert_eq!(list.len(), 1);
        assert!(menus[2].x < list[0].x);
        assert!((20.0..36.0).contains(&(add[0].x - list[0].x)));
        assert_eq!(add[0].x + scene_tree_icons::TARGET / 2.0, right);

        // The menu of a page that is not active.
        let choose = |app: &mut SketchApp, entry: &str| {
            let menus = icons(app, Role::Caret);
            click_at(app, &ctx, menus[2]);
            frame_events(app, &ctx, vec![]);
            let out = frame_events(app, &ctx, vec![]);
            click_at(app, &ctx, text_pos(&out, entry).unwrap());
            frame_events(app, &ctx, vec![]);
            assert_eq!(app.tabs[0].page, 0, "the page does not change");
        };
        let last = app.tabs[0].project.pages[2].id;
        let old = app.tabs[0].project.pages[2].name.clone();
        choose(&mut app, "Delete");
        assert!(matches!(app.modal, Some(Modal::DeletePage { page, .. }) if page == last));
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        assert!(app.modal.is_none());
        assert_eq!(app.tabs[0].project.pages.len(), 3);

        // Esc restores the name, an empty name also, and Enter accepts a new one.
        for (text, key, name, step) in [
            ("Other", egui::Key::Escape, old.as_str(), None),
            (" ", egui::Key::Enter, old.as_str(), None),
            (" Cover ", egui::Key::Enter, "Cover", Some("Rename")),
        ] {
            choose(&mut app, "Rename");
            assert!(ctx.text_edit_focused());
            // The field has its own space, and the menu button of its tab stays.
            for _ in 0..60 {
                frame_events(&mut app, &ctx, vec![]);
            }
            let menus = icons(&mut app, Role::Caret);
            let field = ctx
                .memory(|m| m.focused())
                .and_then(|id| ctx.read_response(id));
            let field = field.unwrap().interact_rect;
            assert!(field.width() > 100.0, "{field}");
            assert!(
                (10.0..=24.0).contains(&(menus[2].x - field.right())),
                "{field} {menus:?}"
            );
            type_text(&mut app, &ctx, text);
            assert_eq!(app.tabs[0].project.pages[2].name, text);
            for pressed in [true, false] {
                app_frame(&mut app, &ctx, Some((key, pressed)));
            }
            app_frame(&mut app, &ctx, None);
            assert_eq!(app.tabs[0].project.pages[2].name, name);
            assert!(app.tabs[0].name_edit.is_none());
            assert_eq!(name_of_step(&app), step);
        }
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages[2].name, old);
        app.tabs[0].show_page(0);

        let group = icons(&mut app, Role::AddGroup)[0];
        click_at(&mut app, &ctx, group);
        app_frame(&mut app, &ctx, None);
        assert!(matches!(
            app.tabs[0].project.pages[0].layers.last(),
            Some(sketchanova_doc::TreeNode::Group(g)) if g.children.is_empty()
        ));
        assert_eq!(name_of_step(&app), Some("Add Group"));
        let sketch = icons(&mut app, Role::AddSketch)[0];
        assert!(sketch.x > group.x && (sketch.y - group.y).abs() < 1.0);

        // The last page keeps its menu, because Rename is possible.
        app.delete_page(2);
        app.delete_page(1);
        assert_eq!(icons(&mut app, Role::Caret).len(), 1);
    }

    /// Spec 027, FR-011 and FR-012: the buttons stay in place, and the sole page has its mark.
    #[test]
    fn the_page_list_and_add_page_keep_their_positions() {
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::new("Pages"))];
        let positions = |app: &mut SketchApp, overflow| {
            let add = add_page_pos(app, &ctx);
            let out = frame_events(app, &ctx, vec![]);
            for role in [Role::ScrollBack, Role::ScrollForward] {
                assert_eq!(role_images(&out, &ctx, role).len(), usize::from(overflow));
            }
            let list = role_images(&out, &ctx, Role::List);
            assert_eq!(list.len(), 1);
            assert!(list[0].x < add.x && list[0].y == add.y);
            [list[0], add]
        };
        frame_events(&mut app, &ctx, vec![]);
        let first = positions(&mut app, false);
        click_at(&mut app, &ctx, first[0]);
        let out = frame_events(&mut app, &ctx, vec![]);
        let marks = role_images(&out, &ctx, Role::Current);
        assert_eq!(marks.len(), 1);
        let name = page_tabs::title(&app.tabs[0], 0);
        assert!(out.shapes.iter().any(|entry| {
            matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text() == name
                && ((t.pos + t.galley.size() / 2.0).y - marks[0].y).abs() < 1.0
                && t.pos.x > marks[0].x)
        }));
        egui::Popup::close_all(&ctx);
        for (pages, overflow) in [(3, false), (10, true)] {
            while app.tabs[0].project.pages.len() < pages {
                let i = app.tabs[0].project.add_page();
                if let Some(name) = ["B", "C"].get(i - 1) {
                    app.tabs[0].project.pages[i].name = (*name).into();
                }
            }
            assert_eq!(positions(&mut app, overflow), first);
        }
    }

    /// Review of spec 025, finding 1: two projects can have the same page ids.
    #[test]
    fn a_fast_change_of_the_project_cancels_the_deletion_of_a_page() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![
            Tab::new(Project::showcase("A")),
            Tab::new(Project::showcase("B")),
        ];
        app_frame(&mut app, &ctx, None);
        app.ask_delete_page(0);
        app.activate_project(1);
        frame_events(&mut app, &ctx, vec![]);
        assert!(app.modal.is_none());
        // Also if the project changes while the question is open.
        app.ask_delete_page(0);
        let mut output = frame_events(&mut app, &ctx, vec![]);
        for _ in 0..3 {
            output = frame_events(&mut app, &ctx, vec![]);
        }
        app.activate_project(0);
        click_at(&mut app, &ctx, text_pos(&output, "Delete").unwrap());
        assert!(app.modal.is_none());
        assert!(app.tabs.iter().all(|t| t.project.pages.len() == 3));
    }

    /// Review of spec 025, findings 2, 3, 5 and 7.
    #[test]
    fn the_menu_button_of_a_page_tab_is_safe_and_visible() {
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::showcase("Pages"))];
        let menus = |app: &mut SketchApp| {
            let mut out = frame_events(app, &ctx, vec![]);
            for _ in 0..70 {
                out = frame_events(app, &ctx, vec![]);
            }
            let mut found = role_images(&out, &ctx, Role::Caret);
            found.retain(|p| (250.0..290.0).contains(&p.y));
            found.sort_by(|a, b| a.x.total_cmp(&b.x));
            found
        };
        let right = T.card_gap + cards::LAYERS_WIDTH;

        // While a tool is active, the menu opens, but its entries do nothing.
        app.ribbon.start_command(INSERT);
        let second = menus(&mut app)[1];
        assert!(app.tree_tool.is_some());
        let before = app.tabs[0].project.clone();
        for entry in ["Rename", "Delete"] {
            click_at(&mut app, &ctx, second);
            menus(&mut app);
            let output = frame_events(&mut app, &ctx, vec![]);
            click_at(&mut app, &ctx, text_pos(&output, entry).unwrap());
            assert!(app.modal.is_none() && app.tabs[0].name_edit.is_none());
            assert_eq!((app.tabs[0].page, &app.tabs[0].project), (0, &before));
            egui::Popup::close_all(&ctx);
            menus(&mut app);
        }
        click_at(&mut app, &ctx, second - egui::vec2(40.0, 0.0));
        assert_eq!(app.tabs[0].page, 1);
        app.ribbon.stop_tool();
        app.tabs[0].show_page(0);

        // The buttons of the question stay in the window with a very long name.
        app.tabs[0].project.pages[0].name = "W".repeat(3000);
        menus(&mut app);
        app.ask_delete_page(0);
        menus(&mut app);
        let output = frame_events(&mut app, &ctx, vec![]);
        for button in ["Delete", "Cancel"] {
            let at = text_pos(&output, button).unwrap();
            assert!((0.0..800.0).contains(&at.y), "{button} at {at}");
        }
        app.modal = None;

        // A longer name of the active tab, and the focus on the menu button of a tab that is not visible.
        app.tabs[0].project.pages[0].name = "First".into();
        while app.tabs[0].project.pages.len() < 30 {
            app.tabs[0].project.add_page();
        }
        app.tabs[0].show_page(10);
        menus(&mut app);
        app.tabs[0].project.pages[10].name = "A much longer name".into();
        let x = menus(&mut app)[10].x;
        assert!((12.0..right - 60.0).contains(&x), "{x}");
        // A short name also has a sufficient part to click.
        app.tabs[0].project.pages[0].name = "i".into();
        app.tabs[0].show_page(0);
        let before = menus(&mut app);
        assert!(before[29].x > 1000.0);
        let name = before[0].x - scene_tree_icons::TARGET / 2.0 - T.card_gap;
        assert!(name >= scene_tree_icons::TARGET - 0.1, "{name}");
        // Shift+Tab from Add page: the page list button, Scroll forward, then the menu button of
        // the last tab.
        let add = add_page_pos(&mut app, &ctx);
        let id = ctx.viewport(|v| {
            let widgets = v.prev_pass.widgets.layers();
            let mut all = widgets.flat_map(|(_, w)| w.iter());
            all.find(|w| {
                w.interact_rect.contains(add) && w.sense.senses_click() && w.rect.width() < 30.0
            })
            .map(|w| w.id)
        });
        ctx.memory_mut(|m| m.request_focus(id.unwrap()));
        for _ in 0..3 {
            for pressed in [true, false] {
                let mut tab = key_event(egui::Key::Tab, pressed);
                if let egui::Event::Key { modifiers, .. } = &mut tab {
                    *modifiers = egui::Modifiers::SHIFT;
                }
                frame_events(&mut app, &ctx, vec![tab]);
            }
        }
        assert!(menus(&mut app)[29].x < right);
    }

    /// Spec 027: the two buttons scroll the tabs and change nothing else.
    #[test]
    fn the_scroll_buttons_move_the_page_tabs_one_by_one() {
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::showcase("Pages"))];
        let idle = |app: &mut SketchApp, frames: usize| {
            let mut out = frame_events(app, &ctx, vec![]);
            for _ in 1..frames {
                out = frame_events(app, &ctx, vec![]);
            }
            out
        };
        let icon = |out: &egui::FullOutput, role| role_images(out, &ctx, role).first().copied();
        app.layers_width = 340.0;
        let out = idle(&mut app, 30);
        assert!(
            icon(&out, Role::ScrollBack).is_none() && icon(&out, Role::ScrollForward).is_none()
        );
        app.layers_width = cards::LAYERS_WIDTH;

        while app.tabs[0].project.pages.len() < 10 {
            app.tabs[0].project.add_page();
        }
        app.tabs[0].show_page(9);
        let before = app.tabs[0].project.clone();
        let out = idle(&mut app, 60);
        let back = icon(&out, Role::ScrollBack).unwrap();
        let forward = icon(&out, Role::ScrollForward).unwrap();
        let list = icon(&out, Role::List).unwrap();
        let add = add_page_pos(&mut app, &ctx);
        assert!(back.x < forward.x && forward.x < list.x && list.x < add.x);
        // The tabs that are fully visible, from the positions of their menu buttons.
        let first_name = page_tabs::title(&app.tabs[0], 0);
        let visible = |out: &egui::FullOutput| -> Vec<usize> {
            // The left edge of the first tab comes from its name, which has 8 points before it.
            let first_left = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t)
                    if t.galley.text() == first_name && (t.pos.y - back.y).abs() < 14.0 =>
                {
                    Some(t.pos.x - 8.0)
                }
                _ => None,
            });
            let mut menus = role_images(out, &ctx, Role::Caret);
            menus.retain(|p| (p.y - back.y).abs() < 6.0);
            menus.sort_by(|a, b| a.x.total_cmp(&b.x));
            assert_eq!(menus.len(), 10);
            let half = scene_tree_icons::TARGET / 2.0;
            let (from, to) = (back.x + half, forward.x - half);
            (0..10)
                .filter(|&i| {
                    // The end of the tab before it is the start of a tab.
                    let start = if i == 0 {
                        first_left.unwrap_or(f32::NEG_INFINITY)
                    } else {
                        menus[i - 1].x + half
                    };
                    start >= from - 0.5 && menus[i].x + half <= to + 0.5
                })
                .collect()
        };
        let enabled = |pos: egui::Pos2| {
            ctx.viewport(|v| {
                let widgets = v.prev_pass.widgets.layers();
                let mut all = widgets.flat_map(|(_, w)| w.iter());
                all.any(|w| {
                    w.enabled
                        && w.sense.senses_click()
                        && w.rect.width() < 30.0
                        && w.interact_rect.contains(pos)
                })
            })
        };
        assert_eq!(visible(&out).last(), Some(&9));
        assert!(enabled(back) && !enabled(forward));

        // One tab for each click, to the first tab and back to the last one.
        let mut first = visible(&out)[0];
        while first > 0 {
            click_at(&mut app, &ctx, back);
            let out = idle(&mut app, 60);
            assert_eq!(visible(&out)[0], first - 1);
            first -= 1;
        }
        let out = idle(&mut app, 2);
        assert!(!enabled(back) && enabled(forward));
        assert_eq!(icon(&out, Role::ScrollBack), Some(back));
        assert_eq!(icon(&out, Role::ScrollForward), Some(forward));
        let last = *visible(&out).last().unwrap();
        click_at(&mut app, &ctx, forward);
        assert_eq!(visible(&idle(&mut app, 60)).last(), Some(&(last + 1)));

        // Two fast clicks are two steps.
        click_at(&mut app, &ctx, forward);
        click_at(&mut app, &ctx, forward);
        assert_eq!(visible(&idle(&mut app, 60)).last(), Some(&(last + 3)));

        // A held button continues, and its release adds no step. The release comes after the end
        // of the animation of a step and before the next step.
        let start = visible(&idle(&mut app, 2))[0];
        frame_events(&mut app, &ctx, click_events(back, true));
        let held = visible(&idle(&mut app, 44))[0];
        assert!(held + 1 < start, "{held} {start}");
        frame_events(&mut app, &ctx, click_events(back, false));
        assert_eq!(visible(&idle(&mut app, 60))[0], held);
        frame_events(&mut app, &ctx, click_events(back, true));
        idle(&mut app, 180);
        frame_events(&mut app, &ctx, click_events(back, false));
        assert_eq!(visible(&idle(&mut app, 60))[0], 0, "from {held}");
        assert!(!enabled(back));

        // Enter makes one step.
        let id = ctx.viewport(|v| {
            let widgets = v.prev_pass.widgets.layers();
            let mut all = widgets.flat_map(|(_, w)| w.iter());
            all.find(|w| {
                w.interact_rect.contains(forward) && w.sense.senses_click() && w.rect.width() < 30.0
            })
            .map(|w| w.id)
        });
        ctx.memory_mut(|m| m.request_focus(id.unwrap()));
        for pressed in [true, false] {
            frame_events(&mut app, &ctx, vec![key_event(egui::Key::Enter, pressed)]);
        }
        assert_eq!(visible(&idle(&mut app, 60)).last(), Some(&(last + 1)));

        assert_eq!(app.tabs[0].page, 9);
        assert_eq!(app.tabs[0].project, before);
    }

    /// Spec 027, FR-004: a scroll button with the focus keeps it at its end, so that one more
    /// Enter does not rename the selected page.
    #[test]
    fn a_scroll_button_keeps_the_focus_at_its_end() {
        use egui::Key;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = page_key_app(&ctx);
        while app.tabs[0].project.pages.len() < 10 {
            app.tabs[0].project.add_page();
        }
        app.layers_width = cards::LAYERS_WIDTH;
        for _ in 0..30 {
            frame_events(&mut app, &ctx, vec![]);
        }
        let first = page_tab_pos(&mut app, &ctx, 0);
        click_at(&mut app, &ctx, first);
        assert!(app.tabs[0].page_is_selected());
        let out = frame_events(&mut app, &ctx, vec![]);
        let forward = role_images(&out, &ctx, scene_tree_icons::Role::ScrollForward)[0];
        let id = ctx.viewport(|v| {
            let widgets = v.prev_pass.widgets.layers();
            let mut all = widgets.flat_map(|(_, w)| w.iter());
            all.find(|w| {
                w.interact_rect.contains(forward) && w.sense.senses_click() && w.rect.width() < 30.0
            })
            .map(|w| w.id)
        });
        let id = id.unwrap();
        ctx.memory_mut(|m| m.request_focus(id));
        for _ in 0..15 {
            tap_key(&mut app, &ctx, Key::Enter);
            for _ in 0..30 {
                frame_events(&mut app, &ctx, vec![]);
            }
        }
        let out = frame_events(&mut app, &ctx, vec![]);
        assert!(app.tabs[0].name_edit.is_none() && app.tabs[0].page_is_selected());
        assert_eq!(ctx.memory(|m| m.focused()), Some(id));
        let disabled = |out: &egui::FullOutput| {
            let update = out.platform_output.accesskit_update.as_ref().unwrap();
            let node = update.nodes.iter().find(|n| n.0 == id.accesskit_id());
            node.unwrap().1.is_disabled()
        };
        assert!(disabled(&out));

        // Without the focus, the button is disabled.
        ctx.memory_mut(|m| m.surrender_focus(id));
        frame_events(&mut app, &ctx, vec![]);
        let out = frame_events(&mut app, &ctx, vec![]);
        assert!(disabled(&out));
    }

    /// Spec 027, FR-016: a drag at a different place ends the selection of a page.
    #[test]
    fn a_drag_outside_the_tab_ends_the_page_selection() {
        for button in [egui::PointerButton::Primary, egui::PointerButton::Secondary] {
            let ctx = egui::Context::default();
            let mut app = page_key_app(&ctx);
            let first = page_tab_pos(&mut app, &ctx, 0);
            click_at(&mut app, &ctx, first);
            assert!(app.tabs[0].page_is_selected());
            let (from, to) = (egui::pos2(650.0, 600.0), egui::pos2(720.0, 650.0));
            for (pos, pressed) in [(from, Some(true)), (to, None), (to, Some(false))] {
                let mut events = vec![egui::Event::PointerMoved(pos)];
                events.extend(pressed.map(|pressed| egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }));
                frame_events(&mut app, &ctx, events);
            }
            assert_eq!(app.tabs[0].selected_page, None, "{button:?}");
            command_backspace(&mut app, &ctx);
            assert!(app.modal.is_none(), "{button:?}");
        }
    }

    /// Spec 027, FR-002: after a deletion of pages, the first click on Scroll back makes one step.
    #[test]
    fn scroll_back_makes_a_step_after_a_deletion_of_pages() {
        use scene_tree_icons::Role;
        // The position of the menu button of the first tab from the left edge of the tabs.
        let after_click = |delete: bool| {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            app.tabs = vec![Tab::new(Project::showcase("Pages"))];
            let pages = if delete { 15 } else { 6 };
            while app.tabs[0].project.pages.len() < pages {
                app.tabs[0].project.add_page();
            }
            app.tabs[0].show_page(pages - 1);
            let mut out = frame_events(&mut app, &ctx, vec![]);
            for _ in 0..60 {
                out = frame_events(&mut app, &ctx, vec![]);
            }
            let back = role_images(&out, &ctx, Role::ScrollBack)[0];
            if delete {
                app.tabs[0].project.pages.truncate(6);
                app.tabs[0].show_page(5);
            }
            click_at(&mut app, &ctx, back);
            for _ in 0..60 {
                out = frame_events(&mut app, &ctx, vec![]);
            }
            let mut menus = role_images(&out, &ctx, Role::Caret);
            menus.retain(|p| (p.y - back.y).abs() < 6.0);
            menus.iter().map(|p| p.x.round()).collect::<Vec<_>>()
        };
        assert_eq!(after_click(true), after_click(false));
    }

    /// Spec 027, FR-016: only the question and the menu of the page keep its selection.
    #[test]
    fn only_the_page_question_and_menu_keep_the_page_selection() {
        let ctx = egui::Context::default();
        let mut app = page_key_app(&ctx);
        let settle = |app: &mut SketchApp, ctx: &egui::Context| {
            frame_events(app, ctx, vec![]);
            frame_events(app, ctx, vec![])
        };
        let first = page_tab_pos(&mut app, &ctx, 0);
        click_at(&mut app, &ctx, first);
        let page = app.tabs[0].selected_page;
        assert!(page.is_some());

        command_backspace(&mut app, &ctx);
        let out = settle(&mut app, &ctx);
        click_at(&mut app, &ctx, text_pos(&out, "Cancel").unwrap());
        settle(&mut app, &ctx);
        assert!(app.modal.is_none());
        assert_eq!(app.tabs[0].selected_page, page);

        app.modal = Some(Modal::Error("A different window".into()));
        let out = settle(&mut app, &ctx);
        click_at(&mut app, &ctx, text_pos(&out, "OK").unwrap());
        settle(&mut app, &ctx);
        assert!(app.modal.is_none());
        assert_eq!(app.tabs[0].selected_page, None);
    }

    /// Scrolls the long canvas context menu to its last entries.
    fn scroll_menu_down(app: &mut SketchApp, ctx: &egui::Context) {
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -2000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Trackpad,
            modifiers: egui::Modifiers::NONE,
        };
        let inside = egui::Event::PointerMoved(egui::pos2(720.0, 400.0));
        frame_events(app, ctx, vec![inside, wheel]);
        for _ in 0..60 {
            frame_events(app, ctx, vec![]);
        }
    }

    /// Spec 027, FR-013: a text has space to the edge of its control, also in each menu.
    #[test]
    fn each_text_has_space_to_the_edge_of_its_control() {
        use eframe::App;
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs = vec![Tab::new(Project::showcase("Pages"))];
        ctx.global_style_mut(|s| s.interaction.selectable_labels = false);
        let check = |app: &mut SketchApp, view: &str, expect_menu: bool| {
            for _ in 0..30 {
                frame_events(app, &ctx, vec![]);
            }
            let caret = Role::Caret.texture(&ctx).unwrap().id();
            let screen = ctx.content_rect();
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let mut found = [0; 2];
            let mut bad = Vec::new();
            let out = ctx.run_ui(input, |ui| {
                app.ui(ui, &mut eframe::Frame::_new_kittest());
                let widgets = ctx.viewport(|v| v.this_pass.widgets.clone());
                for (layer, widgets) in widgets.layers() {
                    // The search results are a menu, but egui does not know it as a popup.
                    let popup = egui::Popup::is_id_open(&ctx, layer.id)
                        || layer.id == egui::Id::unique("search_results");
                    let menu = popup.then(|| ctx.memory(|m| m.area_rect(layer.id).unwrap()));
                    let space = if popup {
                        egui::vec2(12.0, 6.0)
                    } else {
                        egui::vec2(8.0, 4.0)
                    };
                    ctx.graphics(|graphics| {
                        let Some(paint) = graphics.get(*layer) else {
                            return;
                        };
                        let arrows: Vec<_> = paint
                            .all_entries()
                            .filter_map(|s| match &s.shape {
                                egui::Shape::Mesh(mesh) if mesh.texture_id == caret => {
                                    Some(mesh.calc_bounds().center())
                                }
                                _ => None,
                            })
                            .collect();
                        for shape in paint.all_entries() {
                            let egui::Shape::Text(t) = &shape.shape else {
                                continue;
                            };
                            let text = egui::Rect::from_min_size(t.pos, t.galley.size());
                            if !shape.clip_rect.contains(text.center()) {
                                continue;
                            }
                            // The canvas can receive clicks across most of the window.
                            let controls = widgets.iter().filter(|w| {
                                w.sense.senses_click()
                                    && w.visible
                                    && w.id != layer.id.with("move")
                                    && w.rect.height() < screen.height() / 2.0
                                    && w.interact_rect.contains(text.center())
                            });
                            let Some(widget) =
                                controls.min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
                            else {
                                continue;
                            };
                            let edge = widget.rect;
                            found[usize::from(popup)] += 1;
                            // The arrow is next to the name. The tab edge is after the arrow.
                            let tab = arrows.iter().any(|p| {
                                (p.x - edge.right() - scene_tree_icons::TARGET / 2.0).abs() < 0.1
                                    && (p.y - edge.center().y).abs() < 0.1
                            });
                            let left = text.left() - edge.left();
                            let side = if tab {
                                left
                            } else {
                                left.min(edge.right() - text.right())
                            };
                            let end = (text.top() - edge.top()).min(edge.bottom() - text.bottom());
                            if side < space.x - 0.6 || end < space.y - 0.6 {
                                bad.push(format!("{} {side} {end}", t.galley.text()));
                            }
                            if let Some(menu) = menu
                                && !menu.shrink(8.0 - 0.6).contains_rect(widget.interact_rect)
                            {
                                bad.push(format!("{}: menu margin", t.galley.text()));
                            }
                        }
                    });
                }
            });
            assert!(bad.is_empty(), "{view}: {bad:#?}");
            assert!(found[0] > 20, "{view}: {found:?}");
            if expect_menu {
                assert!(found[1] > 0, "{view}: {found:?}");
            }
            out
        };
        let out = check(&mut app, "window", false);
        let list = role_images(&out, &ctx, Role::List)[0];
        let tab = role_images(&out, &ctx, Role::Caret);
        let tab = tab
            .into_iter()
            .find(|p| (p.y - list.y).abs() < 6.0)
            .unwrap();
        let mut menus: Vec<(String, egui::Pos2)> =
            vec![("page list".into(), list), ("page menu".into(), tab)];
        for name in [
            "SketchaNova",
            "Project",
            "Edit",
            "View",
            "Window",
            "Help",
            "Sketching",
            "Draw",
            "Modify",
            "Constrain",
            "Arrange",
            "Insert",
            "5 mm",
            "mm",
        ] {
            menus.push((name.into(), text_pos(&out, name).expect(name)));
        }
        for (name, pos) in menus {
            click_at(&mut app, &ctx, pos);
            assert!(egui::Popup::is_any_open(&ctx), "{name}");
            let menu = check(&mut app, &name, true);
            if name == "Project" {
                let recent = text_pos(&menu, "Open Recent").unwrap();
                hover_at(&mut app, &ctx, recent);
                let submenu = check(&mut app, "Open Recent", true);
                assert!(text_pos(&submenu, "No recent projects").is_some());
            }
            egui::Popup::close_all(&ctx);
            frame_events(&mut app, &ctx, vec![]);
        }
        for (name, pos) in [
            ("layer context menu", text_pos(&out, "Features").unwrap()),
            ("canvas context menu", egui::pos2(650.0, 700.0)),
        ] {
            for pressed in [true, false] {
                let mut events = click_events(pos, pressed);
                if let egui::Event::PointerButton { button, .. } = &mut events[1] {
                    *button = egui::PointerButton::Secondary;
                }
                frame_events(&mut app, &ctx, events);
            }
            assert!(egui::Popup::is_any_open(&ctx), "{name}");
            check(&mut app, name, true);
            egui::Popup::close_all(&ctx);
            frame_events(&mut app, &ctx, vec![]);
        }
        app.ribbon.query = "line".into();
        app.ribbon.focus_search = true;
        let search = check(&mut app, "search results", false);
        assert!(text_count(&search, "Line") > text_count(&out, "Line"));
        app.ribbon.query.clear();
        app.settings_open = true;
        check(&mut app, "settings", false);
        app.settings_open = false;
        app.about_open = true;
        check(&mut app, "about", false);
        app.about_open = false;
        app.glossary_open = true;
        check(&mut app, "glossary", false);
        app.glossary_open = false;
        app.ask_delete_page(0);
        assert!(app.modal.is_some());
        check(&mut app, "question for the deletion of a page", false);
        app.modal = None;
        app.ribbon.tool = Some(export::SVG);
        let out = check(&mut app, "SVG export", false);
        assert!(text_pos(&out, "SVG EXPORT").is_some());
        app.ribbon.stop_tool();
        let sketch = app.tabs[0].project.pages[0].sketches()[0].sketch.clone();
        for pressed in [true, false] {
            let mut events = click_events(egui::pos2(650.0, 700.0), pressed);
            if let egui::Event::PointerButton { button, .. } = &mut events[1] {
                *button = egui::PointerButton::Secondary;
            }
            frame_events(&mut app, &ctx, events);
        }
        // A right-click on an empty place clears the selection. The open menu reads it again.
        app.tabs[0].selection = vec![ElementRef {
            sketch: sketch.id,
            element: sketch.geometry.elements[0].id,
        }];
        check(&mut app, "canvas context menu with a selection", true);
        scroll_menu_down(&mut app, &ctx);
        let out = check(&mut app, "the end of the canvas context menu", true);
        assert_eq!(text_count(&out, "Copy"), 1);
    }

    /// Spec 027, FR-021: each shortcut text of the application has space between its parts.
    // The embedded fonts do not have the symbols for Control and Option. The running app gets
    // them from the system fonts. Without them, egui writes names and the test sees no symbol.
    #[cfg(target_os = "macos")]
    #[test]
    fn each_shown_shortcut_has_space_between_its_parts() {
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        ctx.set_os(egui::os::OperatingSystem::Mac);
        let mut app = SketchApp::new(&ctx, None);
        let font = std::fs::read("/System/Library/Fonts/Apple Symbols.ttf").unwrap();
        ctx.add_font(egui::epaint::text::FontInsert::new(
            "Apple Symbols",
            egui::FontData::from_owned(font),
            vec![egui::epaint::text::InsertFontFamily {
                family: egui::FontFamily::Proportional,
                priority: egui::epaint::text::FontPriority::Lowest,
            }],
        ));
        app.tabs = vec![Tab::new(Project::showcase("Pages"))];
        // The number of key symbols in all texts of the next frame.
        let check = |app: &mut SketchApp, view: &str| {
            let mut out = frame_events(app, &ctx, vec![]);
            for _ in 0..10 {
                out = frame_events(app, &ctx, vec![]);
            }
            let mut symbols = 0;
            for shape in &out.shapes {
                let egui::Shape::Text(t) = &shape.shape else {
                    continue;
                };
                let text = t.galley.text();
                let mut chars = text.chars().peekable();
                while let Some(c) = chars.next() {
                    if "⌃⌥⇧⌘".contains(c) {
                        symbols += 1;
                        let next = chars.peek();
                        assert!(matches!(next, Some(' ' | '+' | '-')), "{view}: {text}");
                    }
                }
            }
            symbols
        };
        let secondary = |app: &mut SketchApp, pos: egui::Pos2| {
            for pressed in [true, false] {
                let mut events = click_events(pos, pressed);
                if let egui::Event::PointerButton { button, .. } = &mut events[1] {
                    *button = egui::PointerButton::Secondary;
                }
                frame_events(app, &ctx, events);
            }
        };
        let window = check(&mut app, "window");
        assert!(window >= 1, "the search hint: {window}");
        let out = frame_events(&mut app, &ctx, vec![]);
        let mut in_menus = 0;
        for name in ["SketchaNova", "Project", "Edit", "View", "Window", "Help"] {
            click_at(&mut app, &ctx, text_pos(&out, name).expect(name));
            assert!(egui::Popup::is_any_open(&ctx), "{name}");
            in_menus += check(&mut app, name) - window;
            egui::Popup::close_all(&ctx);
            frame_events(&mut app, &ctx, vec![]);
        }
        assert!(in_menus >= 10, "main menus: {in_menus}");
        let list = role_images(&out, &ctx, Role::List)[0];
        let arrow = role_images(&out, &ctx, Role::Caret);
        let arrow = arrow.into_iter().find(|p| (p.y - list.y).abs() < 6.0);
        click_at(&mut app, &ctx, arrow.unwrap());
        assert!(check(&mut app, "page menu") > window, "page menu");
        egui::Popup::close_all(&ctx);
        frame_events(&mut app, &ctx, vec![]);
        let sketch = app.tabs[0].project.pages[0].sketches()[0].sketch.clone();
        let element = ElementRef {
            sketch: sketch.id,
            element: sketch.geometry.elements[0].id,
        };
        for (view, selection) in [("Paste", vec![]), ("Copy", vec![element])] {
            secondary(&mut app, egui::pos2(650.0, 700.0));
            // A right-click on an empty place clears the selection.
            app.tabs[0].selection = selection;
            assert!(egui::Popup::is_any_open(&ctx), "{view}");
            if view == "Copy" {
                scroll_menu_down(&mut app, &ctx);
            }
            assert!(check(&mut app, view) > window, "{view}");
            let out = frame_events(&mut app, &ctx, vec![]);
            assert!(text_pos(&out, view).is_some(), "{view}");
            egui::Popup::close_all(&ctx);
            frame_events(&mut app, &ctx, vec![]);
        }
    }

    /// Spec 025: a long name becomes shorter, and an empty name stays clickable.
    #[test]
    fn page_tabs_keep_their_space_with_long_and_empty_names() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::showcase("Names");
        project.pages[0].name = "A very long name for one page of this project".into();
        project.pages[1].name = String::new();
        app.tabs = vec![Tab::new(project)];
        for _ in 0..3 {
            app_frame(&mut app, &ctx, None);
        }
        let out = frame_events(&mut app, &ctx, vec![]);
        // The menu button ends the tab.
        let close = role_images(&out, &ctx, scene_tree_icons::Role::Caret);
        let close = close.into_iter().filter(|p| p.y > 250.0).map(|p| p.x);
        let right = close.fold(f32::MAX, f32::min) + scene_tree_icons::TARGET / 2.0;
        // The tabs do not fit, so Scroll back is before them.
        let back = role_images(&out, &ctx, scene_tree_icons::Role::ScrollBack)[0];
        let left = back.x + scene_tree_icons::TARGET / 2.0;
        assert!((100.0..=160.0).contains(&(right - left)), "{right}");
        let forward = role_images(&out, &ctx, scene_tree_icons::Role::ScrollForward)[0];
        click_at(&mut app, &ctx, forward);
        for _ in 0..60 {
            app_frame(&mut app, &ctx, None);
        }
        let out = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&out, "Page 2").unwrap());
        assert_eq!(app.tabs[0].page, 1);
    }

    /// Finding A: Esc in the search does not touch a completed drag.
    #[test]
    fn esc_in_the_search_keeps_a_completed_drag() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let pos = width_pos(&mut app, &ctx);
        frame_events(&mut app, &ctx, click_events(pos, true));
        let at = pos + egui::vec2(60.0, 0.0);
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
        let dragged = width(&app);
        assert!(dragged > 180.0);
        frame_events(&mut app, &ctx, vec![command_key(egui::Key::K, false)]);
        frame_events(&mut app, &ctx, click_events(at, false));
        frame_events(&mut app, &ctx, vec![command_key(egui::Key::K, false)]);
        app_frame(&mut app, &ctx, None);
        assert!(ctx.text_edit_focused());
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        app_frame(&mut app, &ctx, None);
        assert_eq!(width(&app), dragged);
        assert_eq!(name_of_step(&app), Some("Change Page Size"));
    }

    /// Finding B: a click in the active field moves only the cursor.
    #[test]
    fn a_click_in_the_active_field_continues_the_edit() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        complete_width(&mut app, &ctx, "185");
        undo_key(&mut app, &ctx);
        let pos = width_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, pos);
        type_text(&mut app, &ctx, "123");
        let click = [click_events(pos, true), click_events(pos, false)].concat();
        frame_events(&mut app, &ctx, click);
        assert!(ctx.text_edit_focused());
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        app_frame(&mut app, &ctx, None);
        assert_eq!(width(&app), 180.0);
        assert_eq!(app.tabs[0].history.redo_name(), Some("Change Page Size"));
    }

    /// Findings C, D and E: the end of an edit and a click arrive together.
    #[test]
    fn an_edit_and_a_fast_click_keep_their_sequence() {
        let ctx = egui::Context::default();
        let text = |t: &str| egui::Event::Text(t.into());
        let esc = key_event(egui::Key::Escape, true);
        for (typed, last, left, steps) in [
            ("123", esc, 180.0, 1),
            ("123", text("4"), 1234.0, 2),
            ("", text("0"), 180.0, 1),
        ] {
            let mut app = flange(&ctx);
            let add = add_page_pos(&mut app, &ctx);
            let pos = width_pos(&mut app, &ctx);
            click_at(&mut app, &ctx, pos);
            if !typed.is_empty() {
                type_text(&mut app, &ctx, typed);
            }
            let mut events = vec![last];
            events.extend(click_events(add, true));
            events.extend(click_events(add, false));
            frame_events(&mut app, &ctx, events);
            app_frame(&mut app, &ctx, None);
            let tab = &app.tabs[0];
            assert_eq!((tab.project.pages.len(), tab.page), (2, 1), "{left}");
            assert_eq!(tab.project.pages[0].width_mm, left);
            assert_eq!(name_of_step(&app), Some("Add Page"));
            for _ in 0..steps {
                assert!(name_of_step(&app).is_some());
                undo_key(&mut app, &ctx);
            }
            assert_eq!(name_of_step(&app), None);
            assert_eq!(width(&app), 180.0);
        }
    }

    /// Finding F: the file check sees the geometry after the update of the projections.
    #[test]
    fn a_file_that_is_not_valid_after_the_update_does_not_open() {
        let ctx = egui::Context::default();
        let mut project = Project::sample("Broken");
        let holes = sketch_id(&Tab::new(project.clone()), 0, "Holes");
        let geometry = &mut project.pages[0].sketch_mut(holes).unwrap().geometry;
        let line = geometry.elements.iter().find(|e| e.link.is_some()).unwrap();
        let point = line.shape.points()[0];
        let hole = geometry
            .elements
            .iter_mut()
            .find(|e| e.link.is_none())
            .unwrap();
        hole.shape = sketchanova_sketch::Shape::Circle {
            center: point,
            radius: 4.0,
        };
        let folder = std::env::temp_dir().join(format!("sketchanova-022-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("broken.sketchanova");
        std::fs::write(&path, sketchanova_io::to_json(&project).unwrap()).unwrap();
        let mut app = SketchApp::new(&ctx, None);
        let tabs = app.tabs.len();
        app.open_path(path);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(app.tabs.len(), tabs);
        assert!(matches!(app.modal, Some(Modal::Error(_))));
    }

    /// Finding G: a shortcut directly after a click.
    #[test]
    fn a_shortcut_directly_after_a_click_operates() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        complete_width(&mut app, &ctx, "185");
        let mut events = click_events(egui::pos2(640.0, 720.0), true);
        events.extend(click_events(egui::pos2(640.0, 720.0), false));
        events.push(command_key(egui::Key::Z, false));
        frame_events(&mut app, &ctx, events);
        assert_eq!(width(&app), 180.0);
    }

    /// Finding H: Esc cancels a number drag and the zoom field.
    #[test]
    fn esc_cancels_a_number_drag_and_the_zoom() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let pos = width_pos(&mut app, &ctx);
        frame_events(&mut app, &ctx, click_events(pos, true));
        let to = |x: f32| vec![egui::Event::PointerMoved(pos + egui::vec2(x, 0.0))];
        frame_events(&mut app, &ctx, to(60.0));
        assert_ne!(width(&app), 180.0);
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        frame_events(&mut app, &ctx, to(90.0));
        assert_eq!(width(&app), 180.0);
        frame_events(&mut app, &ctx, click_events(pos, false));
        app_frame(&mut app, &ctx, None);
        assert_eq!((width(&app), name_of_step(&app)), (180.0, None));

        let zoom = app.tabs[0].view.zoom;
        let output = frame_events(&mut app, &ctx, vec![]);
        let field = text_pos(&output, " %").unwrap() - egui::vec2(12.0, 0.0);
        click_at(&mut app, &ctx, field);
        assert!(ctx.text_edit_focused());
        type_text(&mut app, &ctx, "275");
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].view.zoom, zoom);
        click_at(&mut app, &ctx, field);
        type_text(&mut app, &ctx, "275");
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Enter, true)]);
        app_frame(&mut app, &ctx, None);
        assert!((app.tabs[0].view.zoom / zoom - 1.0).abs() > 0.5);
    }

    /// Finding N1: a save makes a step of the open edit.
    #[test]
    fn esc_after_a_save_keeps_the_saved_value() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let folder = std::env::temp_dir().join(format!("sketchanova-n1-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("n1.sketchanova");
        app.tabs[0].path = Some(path.clone());
        let pos = width_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, pos);
        type_text(&mut app, &ctx, "123");
        frame_events(&mut app, &ctx, vec![command_key(egui::Key::S, false)]);
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        app_frame(&mut app, &ctx, None);
        let file = sketchanova_io::open(&path).unwrap().project;
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((width(&app), file.pages[0].width_mm), (123.0, 123.0));
        assert!(!app.tabs[0].changed());
        assert_eq!(name_of_step(&app), Some("Change Page Size"));
    }

    #[test]
    fn text_commands_stay_in_the_number_field() {
        use egui::{Event, Key};
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let at = width_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, at);
        type_text(&mut app, &ctx, "123");
        click_at(&mut app, &ctx, at);
        for event in [
            key_event(Key::ArrowLeft, true),
            key_event(Key::ArrowRight, true),
            command_key(Key::A, false),
            Event::Copy,
            Event::Cut,
            command_key(Key::Z, false),
            command_key(Key::A, false),
            Event::Paste("125".into()),
        ] {
            frame_events(&mut app, &ctx, vec![event]);
            assert!(ctx.text_edit_focused());
            assert_eq!(width(&app), 180.);
            assert_eq!(name_of_step(&app), None);
        }
        tap_key(&mut app, &ctx, Key::Enter);
        assert_eq!(width(&app), 125.);
        undo_key(&mut app, &ctx);
        assert_eq!(width(&app), 180.);
        assert_eq!(name_of_step(&app), None);
    }

    /// Finding N4: a click stays a click if the next frame is late.
    #[test]
    fn a_click_operates_with_slow_frames() {
        use eframe::App;
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let add = add_page_pos(&mut app, &ctx);
        let mut events = click_events(add, true);
        events.extend(click_events(add, false));
        let mut frame = eframe::Frame::_new_kittest();
        for (time, events) in [(5.0, vec![]), (6.0, events), (8.0, vec![]), (10.0, vec![])] {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            };
            app.raw_input_hook(&ctx, &mut input);
            let mut output = ctx.run_ui(input, |ui| app.ui(ui, &mut frame));
            output.textures_delta.clear();
        }
        assert_eq!(app.tabs[0].project.pages.len(), 2);
    }

    /// Finding N5.
    #[test]
    fn esc_cancels_a_zoom_drag() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let zoom = app.tabs[0].view.zoom;
        let output = frame_events(&mut app, &ctx, vec![]);
        let pos = text_pos(&output, " %").unwrap() - egui::vec2(12.0, 0.0);
        let to = |x: f32| vec![egui::Event::PointerMoved(pos + egui::vec2(x, 0.0))];
        frame_events(&mut app, &ctx, click_events(pos, true));
        frame_events(&mut app, &ctx, to(60.0));
        assert_ne!(app.tabs[0].view.zoom, zoom);
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        frame_events(&mut app, &ctx, to(90.0));
        assert_eq!(app.tabs[0].view.zoom, zoom);
    }

    /// Finding N9: Esc stops the drag of the number, but not the Line tool.
    #[test]
    fn esc_in_a_number_drag_keeps_the_tool() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.ribbon.start_command(LINE);
        let pos = width_pos(&mut app, &ctx);
        frame_events(&mut app, &ctx, click_events(pos, true));
        let at = pos + egui::vec2(60.0, 0.0);
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
        assert_ne!(width(&app), 297.0);
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        frame_events(&mut app, &ctx, click_events(at, false));
        assert_eq!((width(&app), app.ribbon.tool), (297.0, Some(LINE)));
        assert_eq!(name_of_step(&app), None);
    }

    /// Finding N10: the notice stays visible after the click that caused it.
    #[test]
    fn the_notice_of_a_refused_change_stays_until_the_next_step() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let add = add_page_pos(&mut app, &ctx);
        let pos = width_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, pos);
        type_text(&mut app, &ctx, "0");
        click_at(&mut app, &ctx, add);
        assert_eq!(name_of_step(&app), Some("Add Page"));
        assert!(app.ribbon.notice.as_ref().unwrap().starts_with(REFUSED));
        let add = add_page_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, add);
        assert_eq!(app.tabs[0].project.pages.len(), 3);
        assert_eq!(app.ribbon.notice, None);
    }

    /// The text literals of `code` without comments, up to its test module.
    fn texts(code: &str) -> Vec<&str> {
        let mut rest = code.split("#[cfg(test)]\nmod tests").next().unwrap();
        let mut out = Vec::new();
        // The part of `s` before `end`, and the part after it.
        fn cut<'a>(s: &'a str, end: &str) -> (&'a str, &'a str) {
            s.split_once(end).unwrap_or((s, ""))
        }
        while let Some(i) = rest.find(['/', '"', '\'', 'r']) {
            rest = &rest[i..];
            let hashes = rest[1..].bytes().take_while(|&b| b == b'#').count();
            if rest.starts_with("//") {
                rest = cut(rest, "\n").1;
            } else if rest.starts_with("/*") {
                rest = cut(rest, "*/").1;
            } else if rest.starts_with("'\"'") {
                // The character '"' does not start a text.
                rest = &rest[3..];
            } else if rest.starts_with('r') && rest[1 + hashes..].starts_with('"') {
                let end = format!("\"{}", "#".repeat(hashes));
                let (text, after) = cut(&rest[hashes + 2..], &end);
                out.push(text);
                rest = after;
            } else if rest.starts_with('"') {
                let mut escaped = false;
                let end = rest[1..].find(|c| {
                    let end = c == '"' && !escaped;
                    escaped = c == '\\' && !escaped;
                    end
                });
                let end = end.map_or(rest.len(), |e| e + 1);
                out.push(&rest[1..end]);
                rest = rest.get(end + 1..).unwrap_or_default();
            } else {
                rest = &rest[1..];
            }
        }
        out
    }

    /// The texts of all Rust files in `folder`, without the steps for old files.
    fn all_texts(folder: &std::path::Path, found: &mut Vec<String>) {
        for file in std::fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                // The migration steps need the old names.
                if !path.ends_with("io/src/migrate") {
                    all_texts(&path, found);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                let code = std::fs::read_to_string(&path).unwrap();
                found.extend(texts(&code).into_iter().map(str::to_owned));
            }
        }
    }

    fn uses_old_name(text: &str) -> bool {
        let permitted = [
            "Layers",
            // The keys of the panel do not show.
            "layers",
            "layers_width",
            "layers_edge",
            // The notes of the glossary about the names.
            "Other names: layers panel, sketch layers, layers.",
            "Earlier name: layer.",
        ];
        let rest = text
            .replace("layers panel", "")
            .replace("layer tree", "")
            .replace("Layer tree", "")
            .replace("groupmode=\\\"layer", "");
        !permitted.contains(&text) && rest.to_lowercase().contains("layer")
    }

    /// Spec 023, SC-001: "layer" is only a part of the name of the panel.
    #[test]
    fn no_text_uses_the_old_name_of_a_sketch() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut found = Vec::new();
        for folder in ["crates", "apps"] {
            for part in std::fs::read_dir(root.join(folder)).unwrap() {
                let source = part.unwrap().path().join("src");
                if source.is_dir() {
                    all_texts(&source, &mut found);
                }
            }
        }
        assert!(found.len() > 500, "{}", found.len());
        let old: Vec<_> = found.iter().filter(|t| uses_old_name(t)).collect();
        assert!(old.is_empty(), "{old:?}");

        let code = "a(\"b\\\"c\"); // \"d\"\n'\"' /* \" */ \"e\\\\\" r#\"f \"g\" \"# r\"h\"";
        assert_eq!(texts(code), ["b\\\"c", "e\\\\", "f \"g\" ", "h"]);
        for text in ["Group Layers", "Other names: layers panel, bad layer."] {
            assert!(uses_old_name(text), "{text}");
        }
    }

    /// Spec 023, Story 2: an old file opens as unchanged, and the user confirms the new format.
    #[test]
    fn an_old_file_changes_only_after_the_question() {
        let ctx = egui::Context::default();
        let folder = std::env::temp_dir().join(format!("sketchanova-023-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("old.sketchanova");
        let old = include_str!("../../io/tests/fixtures/format-2-sample.json");
        std::fs::write(&path, old).unwrap();
        let mut app = SketchApp::new(&ctx, None);
        app.open_path(path.clone());
        assert!(matches!(app.modal, Some(Modal::Info(_))));
        app.modal = None;
        let i = app.active;
        app_frame(&mut app, &ctx, None);
        assert!(!app.tabs[i].changed() && app.step_names() == [None, None]);

        let pos = width_pos(&mut app, &ctx);
        click_at(&mut app, &ctx, pos);
        type_text(&mut app, &ctx, "123");
        let save = |app: &mut SketchApp| {
            frame_events(app, &ctx, vec![command_key(egui::Key::S, false)]);
            assert!(matches!(app.modal, Some(Modal::ConfirmUpgrade { .. })));
        };
        save(&mut app);
        // The field behind the window gets no more text.
        type_text(&mut app, &ctx, "9");
        assert_eq!(width(&app), 123.0);
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        app_frame(&mut app, &ctx, None);
        assert!(app.modal.is_none());
        assert_eq!(width(&app), 123.0);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), old);

        save(&mut app);
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Save").unwrap());
        assert!(app.tabs[i].upgraded_from.is_none() && !app.tabs[i].changed());
        let opened = sketchanova_io::open(&path).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(opened.upgraded_from, None);
        assert_eq!(opened.project, app.tabs[i].project);
    }

    /// Spec 024, FR-020 to FR-022: the pointer on the canvas opens the tree, and the pointer in
    /// the tree shows a hidden element on the canvas.
    #[test]
    fn the_tree_and_the_canvas_show_the_candidate_under_the_pointer() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let outline = sketch_id(&app.tabs[0], 0, "Outline");
        let page = app.tabs[0].project.pages[0].id;
        app.tabs[0].active_sketches.insert(page, holes);
        app.tabs[0].expanded_sketches.clear();
        app.ribbon.start_command("Project");
        for _ in 0..3 {
            app_frame(&mut app, &ctx, None);
        }
        let output = frame_events(&mut app, &ctx, vec![]);
        let sheet = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Rect(r) if r.fill == T.sheet => Some(r.rect.left_bottom()),
            _ => None,
        });
        let zoom = app.tabs[0].view.zoom;
        let at = |x: f32, y: f32| sheet.unwrap() + egui::vec2(x, -y) * zoom;
        let bottom_edge = at(100.0, 45.0);
        assert_eq!(text_count(&output, "Bottom edge"), 0);

        let before_layers = app.tabs[0].project.pages[0].layers.len();
        let highlights = |output: &egui::FullOutput| {
            let glow = T.selection.gamma_multiply(0.45);
            let is = |entry: &&egui::epaint::ClippedShape| match &entry.shape {
                egui::Shape::LineSegment { stroke, .. } => stroke.color == glow,
                egui::Shape::Path(p) => p.stroke.color == egui::epaint::ColorMode::Solid(glow),
                _ => false,
            };
            output.shapes.iter().filter(is).count()
        };
        let output = hover_at(&mut app, &ctx, bottom_edge);
        assert_eq!(text_count(&output, "Bottom edge"), 1);
        assert_eq!(highlights(&output), 1);
        let output = hover_at(&mut app, &ctx, at(100.0, 80.0));
        assert_eq!(text_count(&output, "Bottom edge"), 0);
        assert_eq!(highlights(&output), 0);
        assert!(app.tabs[0].expanded_sketches.is_empty());

        // A long tree scrolls to the element and then back.
        let Project { pages, ids, .. } = &mut app.tabs[0].project;
        for i in 0..40 {
            let sketch = sketchanova_doc::Sketch::new(ids, format!("Filler {i}"));
            pages[0]
                .layers
                .push(sketchanova_doc::TreeNode::Sketch(sketch));
        }
        let before = frame_events(&mut app, &ctx, vec![]);
        let first = text_pos(&before, "Filler 39");
        assert_eq!(text_count(&before, "Outline"), 0);
        let output = hover_at(&mut app, &ctx, bottom_edge);
        assert_eq!(text_count(&output, "Bottom edge"), 1);
        assert_ne!(text_pos(&output, "Filler 39"), first);
        let output = hover_at(&mut app, &ctx, at(100.0, 80.0));
        assert_eq!(text_pos(&output, "Filler 39"), first);
        // F-06: it also scrolls back if the tool stops or the tab changes in this time.
        for stop in ["esc", "tab"] {
            hover_at(&mut app, &ctx, bottom_edge);
            if stop == "esc" {
                app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
            } else {
                app.active = 2;
                app_frame(&mut app, &ctx, None);
                app.active = 0;
            }
            for _ in 0..2 {
                app_frame(&mut app, &ctx, None);
            }
            let output = hover_at(&mut app, &ctx, at(100.0, 80.0));
            assert_eq!(text_pos(&output, "Filler 39"), first, "{stop}");
            app.ribbon.start_command("Project");
            app_frame(&mut app, &ctx, None);
        }
        // After a fast click, the tree stays at the selected element.
        click_at(&mut app, &ctx, bottom_edge);
        let output = hover_at(&mut app, &ctx, at(100.0, 80.0));
        assert_eq!(text_count(&output, "Bottom edge"), 1);
        click_at(&mut app, &ctx, bottom_edge);
        app.tabs[0].expanded_sketches.clear();
        app.tabs[0].project.pages[0].layers.truncate(before_layers);

        // A selection keeps the tree open.
        click_at(&mut app, &ctx, bottom_edge);
        let output = hover_at(&mut app, &ctx, at(100.0, 80.0));
        assert_eq!(text_count(&output, "Bottom edge"), 1);
        assert!(app.tabs[0].expanded_sketches.contains(&outline));

        // A hidden element shows while the pointer is on its row, or if it is in the choice.
        let sketch = app.tabs[0].project.pages[0].sketch_mut(outline).unwrap();
        let edge = |e: &&mut sketchanova_sketch::Element| e.name == "Top edge";
        sketch
            .geometry
            .elements
            .iter_mut()
            .find(edge)
            .unwrap()
            .visible = false;
        let output = frame_events(&mut app, &ctx, vec![]);
        let row = text_pos(&output, "Top edge").unwrap();
        let shown = |app: &SketchApp| {
            let Some((_, TreeTool::Project(tool))) = &app.tree_tool else {
                unreachable!()
            };
            let shown = tool.shown(&app.tabs[0].project.pages[0]);
            shown.iter().any(|s| s.element.name == "Top edge")
        };
        assert!(!shown(&app));
        hover_at(&mut app, &ctx, row);
        let output = frame_events(&mut app, &ctx, vec![]);
        assert!(shown(&app));
        assert_eq!(highlights(&output), 1);
        hover_at(&mut app, &ctx, at(100.0, 80.0));
        assert!(!shown(&app));
        click_at(&mut app, &ctx, row);
        hover_at(&mut app, &ctx, at(100.0, 80.0));
        assert!(shown(&app));
    }

    /// Spec 024, SC-005: run with `--release --ignored --nocapture`.
    #[test]
    #[ignore = "prints times"]
    fn project_tool_time() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Time");
        let Project { pages, ids, .. } = &mut project;
        let source = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(source).unwrap().geometry;
        for i in 0..10_000 {
            let (x, y) = (f64::from(i % 100) * 2.0, f64::from(i / 100) * 2.0);
            geometry
                .add_line(ids, Point::new(x, y), Point::new(x + 1.0, y + 1.0))
                .unwrap();
        }
        let sketch = sketchanova_doc::Sketch::new(ids, "Target");
        let target = sketch.id;
        pages[0]
            .layers
            .push(sketchanova_doc::TreeNode::Sketch(sketch));
        app.tabs = vec![Tab::new(project)];
        let page = app.tabs[0].project.pages[0].id;
        app.tabs[0].active_sketches.insert(page, target);
        let name = app.tabs[0].project.pages[0]
            .sketch(source)
            .unwrap()
            .name
            .clone();
        for open in [false, true] {
            if open {
                app.tabs[0].expanded_sketches.insert(source);
            }
            for _ in 0..3 {
                app_frame(&mut app, &ctx, None);
            }
            let start = std::time::Instant::now();
            app_frame(&mut app, &ctx, None);
            println!(
                "open: {open}, no tool: {:.1} ms",
                start.elapsed().as_secs_f64() * 1e3
            );
            app.ribbon.start_command("Project");
            app_frame(&mut app, &ctx, None);
            let output = frame_events(&mut app, &ctx, vec![]);
            let sheet = output.shapes.iter().find_map(|entry| match &entry.shape {
                egui::Shape::Rect(r) if r.fill == T.sheet => Some(r.rect.left_bottom()),
                _ => None,
            });
            // The middle of a line. The canvas can select its line or an end point.
            let line = sheet.unwrap() + egui::vec2(100.5, -100.5) * app.tabs[0].view.zoom;
            let row = text_pos(&output, &name).unwrap();
            for (place, pos) in [("tree", row), ("canvas", line), ("canvas", line)] {
                frame_events(&mut app, &ctx, click_events(pos, true));
                // The release changes the choice, and the next frame shows it in the tree.
                let start = std::time::Instant::now();
                frame_events(&mut app, &ctx, click_events(pos, false));
                frame_events(&mut app, &ctx, vec![]);
                let ms = start.elapsed().as_secs_f64() * 1e3;
                let Some((_, TreeTool::Project(t))) = &app.tree_tool else {
                    unreachable!()
                };
                let parts = t.picked.len();
                println!("open: {open}, click in the {place}, {parts} parts: {ms:.1} ms");
            }
            // The click on the sketch opened it.
            app.tabs[0].expanded_sketches.clear();
        }
    }

    /// Spec 022, SC-003: run with `--release --ignored --nocapture`.
    #[test]
    #[ignore = "prints times"]
    fn undo_time() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Time");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..10_000 {
            let (x, y) = (f64::from(i % 100) * 2.0, f64::from(i / 100) * 2.0);
            geometry
                .add_line(ids, Point::new(x, y), Point::new(x + 1.0, y + 1.0))
                .unwrap();
        }
        app.tabs = vec![Tab::new(project)];
        for i in 0..100 {
            app.tabs[0].project.pages[0].width_mm += f64::from(i + 1);
            app_frame(&mut app, &ctx, None);
        }
        let mut time = |name: &str, key: Option<bool>| {
            let mut longest = 0.0_f64;
            for _ in 0..100 {
                let events = key.map(|shift| command_key(egui::Key::Z, shift));
                let start = std::time::Instant::now();
                frame_events(&mut app, &ctx, events.into_iter().collect());
                longest = longest.max(start.elapsed().as_secs_f64() * 1e3);
            }
            println!("{name}: {longest:.1} ms is the longest of 100");
        };
        time("frame", None);
        time("undo", Some(false));
        time("redo", Some(true));
    }

    /// Spec 022, FR-010, FR-013 and FR-015.
    #[test]
    fn undo_waits_for_drags_windows_and_tools() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app_frame(&mut app, &ctx, None);
        app.tabs[0].project.name = "New".into();
        app_frame(&mut app, &ctx, None);
        let kept = |app: &SketchApp| assert_eq!(app.tabs[0].project.name, "New");

        let pos = egui::pos2(640.0, 400.0);
        frame_events(&mut app, &ctx, click_events(pos, true));
        // A change during the press is not a step before the release.
        app.tabs[0].project.unit = sketchanova_geom::Unit::In;
        undo_key(&mut app, &ctx);
        kept(&app);
        app.tabs[0].project.unit = sketchanova_geom::Unit::Mm;
        frame_events(&mut app, &ctx, click_events(pos, false));

        app.about_open = true;
        undo_key(&mut app, &ctx);
        kept(&app);
        app.about_open = false;
        app.ribbon.start_command("Project");
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.blocked(), Some(ToolKind::Project));
        undo_key(&mut app, &ctx);
        kept(&app);
        app.stop_tool();
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.name, "Mounting plate");
        assert!(app.tabs[0].history.undo_name().is_none());
    }

    #[test]
    fn paste_and_draw_keep_unique_names_after_delete_and_undo() {
        use sketchanova_sketch::{Geometry, Ids};
        let mut tab = Tab::new(Project::new("Test"));
        let sketch = tab.active_sketch().unwrap();
        let mut copy = Geometry::default();
        let mut ids = Ids::default();
        copy.add_circle(&mut ids, Point::default(), 1.).unwrap();
        paste_into(&mut tab, &copy).unwrap();
        copy.add_circle(&mut ids, Point::default(), 2.).unwrap();
        paste_into(&mut tab, &copy).unwrap();
        let geometry = |t: &Tab| t.project.pages[0].sketch(sketch).unwrap().geometry.clone();
        assert_eq!(
            geometry(&tab)
                .elements
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            ["Circle 1-copy1", "Circle 1-copy2", "Circle 2-copy1"]
        );
        let mut seed = 37u32;
        assert!(tab.record().is_ok());
        for _ in 0..1000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
            match seed >> 30 {
                0 => {
                    g.add_circle(&mut tab.project.ids, Point::default(), 1.)
                        .unwrap();
                }
                1 if !g.elements.is_empty() => {
                    g.delete_element(
                        &mut sketchanova_sketch::Ids::default(),
                        g.elements[seed as usize % g.elements.len()].id,
                    )
                    .unwrap();
                }
                2 => {
                    tab.step(false);
                }
                _ => paste_into(&mut tab, &copy).unwrap(),
            }
            assert!(tab.record().is_ok());
            let g = geometry(&tab);
            let names: std::collections::BTreeSet<_> = g.elements.iter().map(|e| &e.name).collect();
            assert_eq!(names.len(), g.elements.len());
        }
    }

    #[test]
    fn constraint_dialog_stays_inside_each_corner_and_cancels_without_a_step() {
        use sketchanova_sketch::{ConstraintKind, Ref};
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        let page = project.pages[0].id;
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let line = project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .add_line(&mut project.ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        app.tabs = vec![Tab::new(project)];
        let tab = &mut app.tabs[0];
        let uid = tab.uid;
        let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let id = g
            .add_constraint(
                &mut tab.project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(line)],
            )
            .unwrap();
        tab.step_name = Some("Horizontal");
        tab.record().unwrap();
        let before = tab.project.clone();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.));
        for (i, at) in [
            screen.left_top(),
            screen.right_top(),
            screen.left_bottom(),
            screen.right_bottom(),
        ]
        .into_iter()
        .enumerate()
        {
            app.modal = Some(Modal::DeleteConstraint {
                tab: uid,
                page,
                sketch,
                id,
                at,
            });
            for _ in 0..3 {
                app_frame(&mut app, &ctx, None);
            }
            let output = frame_events(&mut app, &ctx, vec![]);
            let cancel = text_pos(&output, "Cancel").unwrap();
            assert!(
                screen.contains(cancel) && screen.contains(text_pos(&output, "Delete").unwrap())
            );
            assert!(
                text_pos(
                    &output,
                    "Delete Horizontal? This element loses the constraint: Line 1."
                )
                .is_some()
            );
            match i {
                0 => {
                    click_at(&mut app, &ctx, cancel);
                }
                1 => tap_key(&mut app, &ctx, egui::Key::Escape),
                2 => {
                    click_at(&mut app, &ctx, screen.center());
                }
                _ => {
                    app.undo_or_redo(false);
                    app_frame(&mut app, &ctx, None);
                }
            }
            assert!(app.modal.is_none(), "{i}");
            if i < 3 {
                assert_eq!(app.tabs[0].project, before);
                assert_eq!(app.step_names()[0], Some("Horizontal"));
            } else {
                assert!(
                    app.tabs[0].project.pages[0]
                        .sketch(sketch)
                        .unwrap()
                        .geometry
                        .constraints
                        .is_empty()
                );
            }
        }
    }

    #[test]
    fn related_buttons_select_hidden_locked_and_projected_elements() {
        use sketchanova_sketch::{ConstraintKind, Ref};
        for mode in 0..4 {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let sketch = project.pages[0].sketches()[0].sketch.id;
            let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
            let a = g
                .add_line(&mut project.ids, Point::default(), Point::new(4., 0.))
                .unwrap();
            let b = if mode == 3 {
                let mut source = sketchanova_doc::Sketch::new(&mut project.ids, "Source");
                let id = source.id;
                let original = source
                    .geometry
                    .add_line(&mut project.ids, Point::default(), Point::new(0., 3.))
                    .unwrap();
                source.geometry.element_mut(original).unwrap().name = "Line 2".into();
                let page = &mut project.pages[0];
                page.layers.push(sketchanova_doc::TreeNode::Sketch(source));
                page.project(&mut project.ids, sketch, id, Ref::Element(original))
                    .unwrap();
                page.sketch(sketch).unwrap().geometry.elements[1].id
            } else {
                g.add_line(&mut project.ids, Point::default(), Point::new(0., 3.))
                    .unwrap()
            };
            let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
            g.add_constraint(
                &mut project.ids,
                ConstraintKind::Perpendicular,
                vec![Ref::Element(a), Ref::Element(b)],
            )
            .unwrap();
            let other = g.element_mut(b).unwrap();
            other.visible = mode != 1;
            other.locked = mode == 2;
            project.validate().unwrap();
            app.tabs = vec![Tab::new(project)];
            app.tabs[0].selection = vec![ElementRef { sketch, element: a }];
            for _ in 0..3 {
                app_frame(&mut app, &ctx, None);
            }
            let pos = text_pos(&frame_events(&mut app, &ctx, vec![]), "Line 2").unwrap();
            click_at(&mut app, &ctx, pos);
            assert_eq!(app.tabs[0].selection, [ElementRef { sketch, element: b }]);
            assert!(app.tabs[0].expanded_sketches.contains(&sketch));
            assert_eq!(
                app.tabs[0].project.pages[0]
                    .sketch(sketch)
                    .unwrap()
                    .geometry
                    .element(b)
                    .unwrap()
                    .visible,
                mode != 1
            );
        }
    }

    #[test]
    fn a_constraint_row_highlights_the_other_line_and_deletes_one_rule() {
        use sketchanova_sketch::{ConstraintKind, Ref};
        for locked in [false, true] {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let page = &mut project.pages[0];
            let sketch = page.sketches()[0].sketch.id;
            let g = &mut page.sketch_mut(sketch).unwrap().geometry;
            let a = g
                .add_line(&mut project.ids, Point::default(), Point::new(4., 0.))
                .unwrap();
            let b = g
                .add_line(&mut project.ids, Point::default(), Point::new(0., 3.))
                .unwrap();
            g.add_constraint(
                &mut project.ids,
                ConstraintKind::Perpendicular,
                vec![Ref::Element(a), Ref::Element(b)],
            )
            .unwrap();
            g.element_mut(a).unwrap().locked = locked;
            app.tabs = vec![Tab::new(project)];
            app.tabs[0].selection = vec![ElementRef { sketch, element: a }];
            for _ in 0..3 {
                app_frame(&mut app, &ctx, None);
            }
            if locked {
                // The lock explanation puts the constraints below the bottom of the card.
                let wheel = egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., -200.),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Trackpad,
                    modifiers: egui::Modifiers::NONE,
                };
                frame_events(
                    &mut app,
                    &ctx,
                    vec![egui::Event::PointerMoved(egui::pos2(1160., 500.)), wheel],
                );
                for _ in 0..5 {
                    frame_events(&mut app, &ctx, vec![]);
                }
            }
            let output = frame_events(&mut app, &ctx, vec![]);
            let pos = text_pos(&output, "Line 2").unwrap();
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
            assert_eq!(
                app.tabs[0].constraint_hover,
                [ElementRef { sketch, element: b }]
            );
            let highlighted = frame_events(&mut app, &ctx, vec![]);
            assert!(highlighted.shapes.iter().any(|entry|matches!(&entry.shape,egui::Shape::Path(path) if path.stroke.color == egui::epaint::ColorMode::Solid(T.axis.gamma_multiply(0.45)) && path.points.len()==2 && path.points[0].x==path.points[1].x)));
            let x = egui::pos2(1240., pos.y);
            let focus = |app: &mut SketchApp, target: egui::Pos2, reverse: bool| {
                for _ in 0..50 {
                    if ctx
                        .memory(|m| m.focused())
                        .and_then(|id| ctx.read_response(id))
                        .is_some_and(|r| r.interact_rect.contains(target) && r.rect.height() <= 34.)
                    {
                        return;
                    }
                    for pressed in [true, false] {
                        let mut key = key_event(egui::Key::Tab, pressed);
                        if let egui::Event::Key { modifiers, .. } = &mut key {
                            modifiers.shift = reverse;
                        }
                        frame_events(app, &ctx, vec![key]);
                    }
                }
                panic!("No keyboard focus at {target:?}");
            };
            if !locked {
                frame_events(&mut app, &ctx, vec![egui::Event::PointerGone]);
                focus(&mut app, pos, true);
                focus(&mut app, x, false);
                assert!(app.tabs[0].constraint_glow.is_none());
            }
            click_at(&mut app, &ctx, x);
            assert_eq!(app.modal.is_some(), !locked);
            if !locked {
                let output = frame_events(&mut app, &ctx, vec![]);
                let delete = text_pos(&output, "Delete").unwrap();
                focus(&mut app, delete, false);
                focus(&mut app, text_pos(&output, "Cancel").unwrap(), false);
                click_at(&mut app, &ctx, delete);
            }
            assert_eq!(
                app.tabs[0].project.pages[0]
                    .sketch(sketch)
                    .unwrap()
                    .geometry
                    .constraints
                    .len(),
                usize::from(locked)
            );
            if !locked {
                assert_eq!(app.step_names()[0], Some("Delete Constraint"));
            }
        }
    }

    #[test]
    fn review_typed_radius_shows_the_refusal() {
        use sketchanova_sketch::{ConstraintKind, Ref, Shape};
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let [center, p] =
            [0., 5.].map(|x| g.add_point(&mut project.ids, Point::new(x, 0.)).unwrap());
        let element = g
            .add_element(
                &mut project.ids,
                "Circle",
                Shape::Circle { center, radius: 5. },
            )
            .unwrap();
        for p in [center, p] {
            let id = g
                .add_element(&mut project.ids, "P", Shape::Point { p })
                .unwrap();
            g.element_mut(id).unwrap().locked = true;
        }
        g.add_constraint(
            &mut project.ids,
            ConstraintKind::Coincident,
            vec![Ref::Point(p), Ref::Element(element)],
        )
        .unwrap();
        app.tabs = vec![Tab::new(project)];
        app.tabs[0].selection = vec![ElementRef { sketch, element }];
        for _ in 0..3 {
            app_frame(&mut app, &ctx, None);
        }
        let out = frame_events(&mut app, &ctx, vec![]);
        let at = text_pos(&out, "Radius").unwrap() + egui::vec2(80., 0.);
        click_at(&mut app, &ctx, at);
        assert!(ctx.text_edit_focused());
        type_text(&mut app, &ctx, "10");
        app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
        app_frame(&mut app, &ctx, None);
        assert!(
            app.ribbon
                .notice
                .as_ref()
                .is_some_and(|s| s.contains("cannot satisfy"))
        );
        let g = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        assert_eq!(
            g.element(element).unwrap().shape,
            Shape::Circle { center, radius: 5. }
        );
    }

    #[test]
    fn a_constraint_refusal_uses_the_canvas() {
        use sketchanova_sketch::{ConstraintKind, Ref};
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let edges = [70., 130.].map(|y| {
            g.add_line(&mut project.ids, Point::new(70., y), Point::new(200., y))
                .unwrap()
        });
        for e in edges {
            g.add_constraint(
                &mut project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(e)],
            )
            .unwrap();
        }
        app.tabs = vec![Tab::new(project)];
        app.tabs[0].selection = edges.map(|element| ElementRef { sketch, element }).to_vec();
        app.ribbon.start_command("Perpendicular");
        app_frame(&mut app, &ctx, None);
        assert!(app.ribbon.notice.is_none());
        let output = frame_events(&mut app, &ctx, vec![]);
        let visible = |out: &egui::FullOutput| {
            out.shapes.iter().any(|s|{
            matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains("Perpendicular cannot apply"))
        })
        };
        assert!(visible(&output));
        assert_eq!(app.ribbon.warning.as_ref().unwrap().constraints.len(), 2);
        app.tabs[0].selection.clear();
        let count = |out: &egui::FullOutput| {
            out.shapes.iter().filter(|s|{
            matches!(&s.shape,egui::Shape::Rect(r) if r.rect.size()==egui::vec2(20.,20.) && r.fill==theme::DARK.panel)
        }).count()
        };
        let first = frame_events(&mut app, &ctx, vec![]);
        assert_eq!(count(&first), 2);
        let start = ctx.input(|i| i.time);
        app.ribbon.warning.as_mut().unwrap().start = Some(start - 0.32);
        assert_eq!(count(&frame_events(&mut app, &ctx, vec![])), 0);
        app.ribbon.warning.as_mut().unwrap().start = Some(start - 2.);
        let after = frame_events(&mut app, &ctx, vec![]);
        assert!(visible(&after));
        assert_eq!(count(&after), 2);
        app.ribbon.start_command("Horizontal / Vertical");
        assert!(app.ribbon.warning.is_none());
        app.tabs[0].selection = vec![ElementRef {
            sketch,
            element: edges[0],
        }];
        app_frame(&mut app, &ctx, None);
        let w = app.ribbon.warning.as_ref().unwrap();
        assert!(w.text.contains("no new rule") && w.constraints.is_empty());
        click_at(&mut app, &ctx, egui::pos2(640., 400.));
        assert!(app.ribbon.warning.is_none());
    }

    #[test]
    fn a_refusal_flashes_the_lock_and_escape_also_stops_the_tool() {
        use sketchanova_sketch::{ConstraintKind, Ref};
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let [a, b] = [70., 130.].map(|y| {
            g.add_line(&mut project.ids, Point::new(70., y), Point::new(200., y))
                .unwrap()
        });
        g.add_constraint(
            &mut project.ids,
            ConstraintKind::Horizontal,
            vec![Ref::Element(a)],
        )
        .unwrap();
        g.element_mut(b).unwrap().locked = true;
        app.tabs = vec![Tab::new(project.clone())];
        app.tabs[0].expanded_sketches.insert(sketch);
        app.tabs[0].view.fit_pending = false;
        app.tabs[0].view.zoom = 2.;
        app.tabs[0].view.center = egui::pos2(135., 100.);
        app.ribbon.start_command("Perpendicular");
        app_frame(&mut app, &ctx, None);
        let at = egui::pos2(640., 480.);
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
        let p = app.tabs[0].view.cursor_mm.unwrap();
        for y in [70., 130.] {
            click_at(
                &mut app,
                &ctx,
                at + egui::vec2(135. - p.x as f32, p.y as f32 - y) * 2.,
            );
        }
        assert!(app.draw_tool.as_ref().unwrap().first.is_none());
        assert_eq!(app.ribbon.warning.as_ref().unwrap().locked, [b]);
        assert_eq!(app.tabs[0].lock_flash.as_ref().unwrap().0, [b]);
        assert_eq!(app.tabs[0].project, project);
        tap_key(&mut app, &ctx, egui::Key::Escape);
        assert!(app.ribbon.warning.is_none() && app.draw_tool.is_none());
        assert!(app.tabs[0].lock_flash.is_none());
    }

    #[test]
    fn pin_uses_point_elements_in_one_step_or_waits_for_a_point() {
        use sketchanova_sketch::{Ref, Shape};
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Pin");
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let points = [1., 2.].map(|x| {
            let p = g.add_point(&mut project.ids, Point::new(x, 0.)).unwrap();
            let element = g
                .add_element(&mut project.ids, "Point", Shape::Point { p })
                .unwrap();
            ElementRef { sketch, element }
        });
        let line = g
            .add_line(&mut project.ids, Point::default(), Point::new(5., 0.))
            .unwrap();
        let end = g.element(line).unwrap().shape.ends().unwrap()[0];
        app.tabs = vec![Tab::new(project.clone())];
        for word in ["fix", "lock", "anchor"] {
            assert!(
                crate::search::search(word, app.ribbon.ws())
                    .iter()
                    .any(|hit| hit.command.label == "Pin")
            );
        }
        app.tabs[0].selection = points.to_vec();
        app.ribbon.start_command("Pin");
        app_frame(&mut app, &ctx, None);
        assert!(app.draw_tool.is_none());
        assert_eq!(
            app.tabs[0].project.pages[0]
                .sketch(sketch)
                .unwrap()
                .geometry
                .constraints
                .len(),
            2
        );
        app.undo_or_redo(false);
        assert_eq!(app.tabs[0].project.pages, project.pages);
        app.tabs[0].selection = vec![ElementRef {
            sketch,
            element: line,
        }];
        app.ribbon.start_command("Pin");
        app_frame(&mut app, &ctx, None);
        let tool = app.draw_tool.as_mut().unwrap();
        assert_eq!(tool.first, None);
        assert_eq!(tool.choose(Ref::Point(end)), Some(vec![Ref::Point(end)]));
        assert!(tool.constraint_prompt().is_some());
    }

    #[test]
    fn each_constraint_tool_adds_one_step_and_stays_active() {
        use crate::constrain_tool::{AXIS, EQUAL, PIN, RIGHT, SAME, TANGENT};
        for label in [AXIS, PIN, RIGHT, SAME, EQUAL, TANGENT] {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let sketch = project.pages[0].sketches()[0].sketch.id;
            let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
            g.add_line(
                &mut project.ids,
                Point::new(80., 100.),
                Point::new(120., 100.),
            )
            .unwrap();
            if label == TANGENT {
                g.add_circle(&mut project.ids, Point::new(130., 110.), 10.)
                    .unwrap();
            } else {
                g.add_line(
                    &mut project.ids,
                    Point::new(130., 90.),
                    Point::new(130., 110.),
                )
                .unwrap();
            }
            let expected: Vec<_> = g
                .elements
                .iter()
                .take(if matches!(label, AXIS | PIN) { 1 } else { 2 })
                .map(|e| ElementRef {
                    sketch,
                    element: e.id,
                })
                .collect();
            app.tabs = vec![Tab::new(project)];
            app.tabs[0].view.fit_pending = false;
            app.tabs[0].view.center = egui::pos2(100., 100.);
            app.tabs[0].view.zoom = 5.;
            app.tabs[0].selected_nodes.insert(sketch);
            app.ribbon.start_command(label);
            app_frame(&mut app, &ctx, None);
            let at = egui::pos2(640., 480.);
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
            let p = app.tabs[0].view.cursor_mm.unwrap();
            let origin = at + egui::vec2(100. - p.x as f32, p.y as f32 - 100.) * 5.;
            let first = if matches!(label, SAME | PIN) {
                origin + egui::vec2(100., 0.)
            } else {
                origin
            };
            click_at(&mut app, &ctx, first);
            if !matches!(label, AXIS | PIN) {
                assert!(app.tabs[0].selection.is_empty());
                assert!(app.draw_tool.as_ref().unwrap().first.is_some());
                let frame = frame_events(&mut app, &ctx, vec![]);
                assert!(
                    frame.shapes.iter().any(|s| match &s.shape {
                        egui::Shape::Circle(c) => c.stroke.color == theme::DARK.selection,
                        egui::Shape::Path(p) =>
                            p.stroke.color
                                == egui::epaint::ColorMode::Solid(
                                    theme::DARK.selection.gamma_multiply(0.45)
                                ),
                        _ => false,
                    }),
                    "{label}"
                );
                click_at(&mut app, &ctx, origin + egui::vec2(150., 0.));
            }
            assert!(app.tabs[0].selected_nodes.is_empty());
            assert_eq!(
                app.step_names()[0],
                Some(label),
                "{label} {:?}",
                app.ribbon.notice
            );
            let frame = frame_events(
                &mut app,
                &ctx,
                vec![egui::Event::PointerMoved(egui::pos2(350., 350.))],
            );
            assert_eq!(app.tabs[0].selection, expected, "{label}");
            assert!(frame.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Rect(r) if r.rect.size()==egui::vec2(20.,20.) && r.fill==theme::DARK.panel)), "{label}");
            assert_eq!(app.ribbon.tool, Some(label));
            assert!(app.draw_tool.as_ref().unwrap().first.is_none());
            let tab = &mut app.tabs[0];
            tab.step(false).unwrap();
            assert!(tab.selected_nodes.contains(&sketch));
            tab.step(true).unwrap();
            assert_eq!(tab.selection, expected);
            assert!(tab.selected_nodes.is_empty());
        }
    }

    /// docs/defects/constraint-first-element.md
    #[test]
    fn one_selected_element_is_the_first_choice_of_a_constraint_tool() {
        use crate::constrain_tool::{AXIS, EQUAL, RIGHT, SAME, TANGENT};
        use sketchanova_sketch::{ConstraintKind, Ref, Shape};
        let ctx = egui::Context::default();
        let mut project = Project::new("Test");
        let ids = &mut project.ids;
        let page = &mut project.pages[0];
        let sketch = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        let line = g
            .add_line(ids, Point::default(), Point::new(50., 0.))
            .unwrap();
        let other = g
            .add_line(ids, Point::new(10., 20.), Point::new(40., 30.))
            .unwrap();
        let circle = g.add_circle(ids, Point::new(0., 60.), 9.).unwrap();
        let p = g.add_point(ids, Point::new(80., 80.)).unwrap();
        let dot = g.add_element(ids, "Dot", Shape::Point { p }).unwrap();
        let end = g.element(other).unwrap().shape.ends().unwrap()[0];
        let start = |label: &str, element: Id, visible: bool| {
            let mut app = SketchApp::new(&ctx, None);
            let mut project = project.clone();
            let layer = project.pages[0].sketch_mut(sketch).unwrap();
            layer.geometry.element_mut(element).unwrap().visible = visible;
            app.tabs = vec![Tab::new(project)];
            app.tabs[0].selection = vec![ElementRef { sketch, element }];
            app.ribbon.start_command(label);
            app_frame(&mut app, &ctx, None);
            app
        };
        for (label, element, first) in [
            (EQUAL, line, Some(Ref::Element(line))),
            (EQUAL, circle, Some(Ref::Element(circle))),
            (TANGENT, line, Some(Ref::Element(line))),
            (TANGENT, circle, Some(Ref::Element(circle))),
            (RIGHT, line, Some(Ref::Element(line))),
            (SAME, circle, Some(Ref::Element(circle))),
            (SAME, line, Some(Ref::Element(line))),
            (SAME, dot, Some(Ref::Point(p))),
            (AXIS, dot, Some(Ref::Point(p))),
            (RIGHT, circle, None),
        ] {
            let app = start(label, element, true);
            assert_eq!(app.draw_tool.as_ref().unwrap().first, first, "{label}");
            assert_eq!(app.ribbon.tool, Some(label));
            let hidden = start(label, element, false);
            assert_eq!(hidden.draw_tool.as_ref().unwrap().first, None);
        }

        // Two selected points are a complete selection.
        let mut app = start(AXIS, dot, true);
        let tab = &mut app.tabs[0];
        let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let q = g
            .add_point(&mut tab.project.ids, Point::new(90., 81.))
            .unwrap();
        let second = g
            .add_element(&mut tab.project.ids, "Dot 2", Shape::Point { p: q })
            .unwrap();
        tab.selection.push(ElementRef {
            sketch,
            element: second,
        });
        app.ribbon.stop_tool();
        app_frame(&mut app, &ctx, None);
        app.ribbon.start_command(AXIS);
        app_frame(&mut app, &ctx, None);
        let g = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        assert_eq!(g.constraints[0].kind, ConstraintKind::Horizontal);
        assert!(app.draw_tool.is_none());

        // The first line stays, and the second click gives the line that turns.
        let mut app = start(RIGHT, line, true);
        let tool = app.draw_tool.as_mut().unwrap();
        let parts = tool.choose(Ref::Element(other)).unwrap();
        assert_eq!(parts, [Ref::Element(line), Ref::Element(other)]);
        assert_eq!(tool.first, None);

        // The point moves onto the selected circle. The own points of a curve are no picks.
        let mut app = start(SAME, circle, true);
        let geometry = app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry
            .clone();
        let tool = app.draw_tool.as_mut().unwrap();
        assert!(tool.prompt().contains("point to move"));
        assert_eq!(tool.pick(&geometry, Point::new(0., 60.), 1.), None);
        assert_eq!(tool.pick(&geometry, Point::new(25., 0.), 1.), None);
        let part = tool.pick(&geometry, Point::new(10., 20.), 1.).unwrap();
        assert_eq!(part, Ref::Point(end));
        let (target, kind) = (tool.target, tool.kind);
        let parts = tool.choose(part).unwrap();
        app.apply_constraint(target, kind, &parts);
        let g = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        assert_eq!(g.constraints[0].kind, ConstraintKind::Coincident);
        assert_eq!(
            g.constraints[0].refs,
            [Ref::Point(end), Ref::Element(circle)]
        );
        assert_eq!(g.element(circle), geometry.element(circle));

        // The first Escape removes the choice, and the second one stops the tool.
        for label in [RIGHT, EQUAL, TANGENT] {
            let mut app = start(label, line, true);
            tap_key(&mut app, &ctx, egui::Key::Escape);
            assert_eq!(app.draw_tool.as_ref().unwrap().first, None);
            tap_key(&mut app, &ctx, egui::Key::Escape);
            assert!(app.draw_tool.is_none());
        }
    }

    #[test]
    fn constraint_search_uses_the_selection_and_one_named_step() {
        use crate::constrain_tool::{AXIS, EQUAL, RIGHT, SAME, TANGENT};
        for label in [AXIS, SAME, RIGHT, EQUAL, TANGENT] {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let page = &mut project.pages[0];
            let sketch = page.sketches()[0].sketch.id;
            let g = &mut page.sketch_mut(sketch).unwrap().geometry;
            let a = g
                .add_line(&mut project.ids, Point::default(), Point::new(5., 1.))
                .unwrap();
            let b = if label == TANGENT {
                g.add_circle(&mut project.ids, Point::new(2., 6.), 2.)
                    .unwrap()
            } else if label == SAME {
                let p = g.add_point(&mut project.ids, Point::new(2., 2.)).unwrap();
                g.add_element(
                    &mut project.ids,
                    "Point",
                    sketchanova_sketch::Shape::Point { p },
                )
                .unwrap()
            } else {
                g.add_line(&mut project.ids, Point::new(2., 2.), Point::new(3., 7.))
                    .unwrap()
            };
            app.tabs = vec![Tab::new(project.clone())];
            app.tabs[0].selection = [a, b]
                .map(|element| ElementRef { sketch, element })
                .to_vec();
            let hits = crate::search::search(label, app.ribbon.ws());
            app.ribbon.start_command(hits[0].command.label);
            app_frame(&mut app, &ctx, None);
            assert_eq!(app.ribbon.tool, None);
            assert!(app.draw_tool.is_none());
            assert_eq!(app.step_names()[0], Some(label), "{:?}", app.ribbon.notice);
            assert_eq!(
                app.tabs[0].project.pages[0]
                    .sketch(sketch)
                    .unwrap()
                    .geometry
                    .constraints
                    .len(),
                if label == AXIS { 2 } else { 1 }
            );
            app.undo_or_redo(false);
            assert_eq!(app.tabs[0].project.pages, project.pages);
        }
    }

    #[test]
    fn rectangle_uses_only_the_permitted_ends_and_makes_one_step() {
        use sketchanova_doc::{Sketch, TreeNode};
        for (connect, projected) in [(true, false), (false, false), (true, true)] {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let page = &mut project.pages[0];
            let sketch = page.sketches()[0].sketch.id;
            let source = if projected {
                let other = Sketch::new(&mut project.ids, "Source");
                let id = other.id;
                page.layers.push(TreeNode::Sketch(other));
                id
            } else {
                sketch
            };
            let a = Point::new(10., 10.);
            let c = Point::new(50., 30.);
            let line = page
                .sketch_mut(source)
                .unwrap()
                .geometry
                .add_line(&mut project.ids, a, c)
                .unwrap();
            if projected {
                page.project(
                    &mut project.ids,
                    sketch,
                    source,
                    sketchanova_sketch::Ref::Element(line),
                )
                .unwrap();
            }
            app.tabs[0] = Tab::new(project);
            app.settings.connect_points = connect;
            app.settings.auto_profile = false;
            app.ribbon.start_command(RECTANGLE);
            app_frame(&mut app, &ctx, None);
            let before = app.tabs[0].project.clone();
            for point in [a, c] {
                let (at, end) = before.pages[0]
                    .snap_end(point, 0.001, sketch, false)
                    .unwrap();
                assert_eq!(end.is_some(), !projected);
                app.place_draw_point(draw_tool::Spot { at, end });
                app_frame(&mut app, &ctx, None);
            }
            assert_eq!(app.step_names()[0], Some(RECTANGLE));
            assert_eq!(app.ribbon.tool, Some(RECTANGLE));
            assert_eq!(app.draw_tool.as_ref().unwrap().preview(a), None);
            let after = &app.tabs[0].project;
            let g = &after.pages[0].sketch(sketch).unwrap().geometry;
            assert_eq!(g.points.len(), if connect && !projected { 4 } else { 6 });
            assert_eq!(g.elements.iter().filter(|e| e.is_composed()).count(), 1);
            let json = sketchanova_io::to_json(after).unwrap();
            assert_eq!(sketchanova_io::from_json(&json).unwrap().project, *after);
            undo_key(&mut app, &ctx);
            assert_eq!(app.tabs[0].project.pages, before.pages);
        }
    }

    #[test]
    fn rectangle_preview_shows_both_lengths_without_a_project_change() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        app.ribbon.start_command(RECTANGLE);
        app_frame(&mut app, &ctx, None);
        let before = app.tabs[0].project.clone();
        let pos = egui::pos2(640., 400.);
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
        let at = app.tabs[0].view.cursor_mm.unwrap();
        for (x, y) in [(40., 20.), (0.01, 0.02)] {
            app.place_draw_point(Point::new(at.x - x, at.y - y));
            let out = frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
            let [w, h] = [x, y].map(|mm| {
                let label = format!("{mm:.2} mm");
                out.shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => Some(
                            egui::Rect::from_min_size(t.pos, t.galley.size())
                                .expand2(egui::vec2(5., 2.)),
                        ),
                        _ => None,
                    })
                    .unwrap()
            });
            assert!(!w.intersects(h));
            let badge = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r)
                        if r.fill == theme::DARK.panel && r.rect.center().distance(pos) < 45.0 =>
                    {
                        Some(r.rect)
                    }
                    _ => None,
                })
                .unwrap();
            assert!(!w.intersects(badge) && !h.intersects(badge));
            assert_eq!(app.tabs[0].project, before);
            app.draw_tool.as_mut().unwrap().end_series();
        }
    }

    #[test]
    fn rectangle_cancellation_keeps_the_project() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        app.ribbon.start_command(RECTANGLE);
        app_frame(&mut app, &ctx, None);
        let before = app.tabs[0].project.clone();
        for action in 0..3 {
            app.place_draw_point(Point::default());
            assert_eq!(app.step_names()[0], Some("Point"));
            match action {
                0 => undo_key(&mut app, &ctx),
                1 => {
                    let pos = egui::pos2(640., 400.);
                    for pressed in [true, false] {
                        let event = egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Secondary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        };
                        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos), event]);
                    }
                }
                _ => app_frame(&mut app, &ctx, Some((egui::Key::Escape, true))),
            }
            assert_eq!(app.ribbon.tool, Some(RECTANGLE));
            assert!(!app.draw_tool.as_ref().unwrap().has_only_first());
        }
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, false)));
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        assert_eq!(app.ribbon.tool, None);
        assert_eq!(app.tabs[0].project, before);
    }

    #[test]
    fn undo_removes_the_last_line_then_the_first_point() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        let start = app.tabs[0].project.clone();
        let [a, b, c] = [(0.0, 0.0), (5.0, 5.0), (9.0, 0.0)].map(|(x, y)| Point::new(x, y));
        let from = |app: &SketchApp| {
            let line = app.draw_tool.as_ref().unwrap();
            line.preview(Point::default()).map(|p| p[0])
        };
        app.place_draw_point(a);
        assert_eq!(app.step_names()[0], Some("Point"));
        app.place_draw_point(b);
        app_frame(&mut app, &ctx, None);
        let line = app.tabs[0].project.clone();
        app.place_draw_point(c);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.step_names()[0], Some(LINE));
        assert_eq!(from(&app), Some(c));
        // The series continues after each Undo (spec 029, FR-005).
        undo_key(&mut app, &ctx);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project.pages, line.pages);
        assert_eq!(from(&app), Some(b));
        undo_key(&mut app, &ctx);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project.pages, start.pages);
        assert_eq!(from(&app), Some(a));
        assert_eq!(app.step_names()[0], Some("Point"));
        undo_key(&mut app, &ctx);
        app_frame(&mut app, &ctx, None);
        assert_eq!(from(&app), None);
        assert_eq!(app.ribbon.tool, Some(LINE));
        // A restored line is not a part of a series.
        app.undo_or_redo(true);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs[0].project.pages, line.pages);
        assert_eq!(from(&app), None);
    }

    /// Spec 030, stories 1, 3 and 4.
    #[test]
    fn a_circle_needs_two_points_and_connects_only_with_the_setting() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        let sketch = app.tabs[0].active_sketch().unwrap();
        let geometry = |app: &SketchApp| {
            let page = &app.tabs[0].project.pages[0];
            page.sketch(sketch).unwrap().geometry.clone()
        };
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        for (x, y) in [(0.0, 0.0), (50.0, 50.0)] {
            app.place_draw_point(Point::new(x, y));
        }
        // The change of the tool removes the line series.
        app.ribbon.start_command(CIRCLE);
        app_frame(&mut app, &ctx, None);
        let line = geometry(&app).elements[0].shape.ends().unwrap();
        let end = Some(line[1]);
        let center = draw_tool::Spot {
            at: Point::new(50.0, 50.0),
            end,
        };
        let before = app.tabs[0].project.clone();
        app.place_draw_point(center);
        assert_eq!(app.tabs[0].project, before);
        assert_eq!(app.step_names()[0], Some("Point"));
        app.place_draw_point(center);
        assert_eq!(app.tabs[0].project, before, "a radius of 0");
        app.place_draw_point(Point::new(53.0, 54.0));
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.step_names()[0], Some(CIRCLE));
        assert_eq!(app.ribbon.tool, Some(CIRCLE));
        let tool = app.draw_tool.as_ref().unwrap();
        assert_eq!(tool.preview(Point::default()), None);
        let g = geometry(&app);
        let sketchanova_sketch::Shape::Circle { center: c, radius } = g.elements[1].shape else {
            panic!("a circle")
        };
        assert_eq!((radius, g.point(c).unwrap().pos), (5.0, center.at));
        assert!(c != line[1] && g.constraints.len() == 1);

        // Off: only the position, for Circle and Line. The start of the series is an exception.
        app.settings.connect_points = false;
        app.place_draw_point(center);
        app.place_draw_point(Point::new(60.0, 50.0));
        assert_eq!(geometry(&app).constraints.len(), 1);
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        app.place_draw_point(center);
        app.place_draw_point(Point::new(70.0, 50.0));
        app.place_draw_point(Point::new(70.0, 80.0));
        let g = geometry(&app);
        let start = g.elements[3].shape.ends().unwrap()[0];
        assert_ne!(start, line[1]);
        // The snap gives the older point at this position (review finding 7).
        app.place_draw_point(center);
        assert_eq!(geometry(&app).elements[5].shape.ends().unwrap()[1], start);
        assert!(!app.draw_tool.as_mut().unwrap().end_series());
    }

    /// Spec 030, second review, findings 4 and 6: a position beside the start is a different one.
    #[test]
    fn a_series_continues_at_a_point_beside_its_start() {
        let ctx = egui::Context::default();
        for connect in [true, false] {
            let mut app = SketchApp::new(&ctx, None);
            let mut project = Project::new("Test");
            let sketch = project.pages[0].sketches()[0].sketch.id;
            let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
            let (start, beside) = (Point::default(), Point::new(0.0007, 0.0));
            for (a, b) in [
                (start, Point::new(-20.0, 0.0)),
                (beside, Point::new(0.0, -20.0)),
            ] {
                g.add_line(&mut project.ids, a, b).unwrap();
            }
            app.tabs[0] = Tab::new(project);
            app.settings.connect_points = connect;
            app.ribbon.start_command(LINE);
            app_frame(&mut app, &ctx, None);
            for at in [start, Point::new(20.0, 0.0), Point::new(20.0, 20.0), beside] {
                let snap = app.tabs[0].project.pages[0].snap_end(at, 0.2, sketch, false);
                let end = snap.and_then(|s| s.1);
                app.place_draw_point(draw_tool::Spot { at, end });
                app_frame(&mut app, &ctx, None);
            }
            let g = &app.tabs[0].project.pages[0]
                .sketch(sketch)
                .unwrap()
                .geometry;
            let last = g.elements[4].shape.ends().unwrap()[1];
            assert_eq!(g.point(last).unwrap().pos, beside);
            let shared = g.elements[1].shape.ends().unwrap()[0];
            assert_eq!(last == shared, connect);
            assert!(app.draw_tool.as_mut().unwrap().end_series());

            app.ribbon.start_command(CIRCLE);
            app_frame(&mut app, &ctx, None);
            app.place_draw_point(start);
            app.place_draw_point(beside);
            let g = &app.tabs[0].project.pages[0]
                .sketch(sketch)
                .unwrap()
                .geometry;
            assert_eq!(g.elements.len(), 6);
        }
    }

    /// Spec 030, FR-008: review finding 8. The stored end of this arc is beside its visible end.
    #[test]
    fn two_clicks_on_a_visible_arc_end_make_no_circle() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Test");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let at = [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0005)];
        let [center, start, end] =
            at.map(|(x, y)| g.add_point(&mut project.ids, Point::new(x, y)).unwrap());
        let arc = sketchanova_sketch::Shape::Arc { center, start, end };
        g.add_element(&mut project.ids, "Arc", arc).unwrap();
        app.tabs[0] = Tab::new(project.clone());
        app.ribbon.start_command(CIRCLE);
        app_frame(&mut app, &ctx, None);
        let page = &app.tabs[0].project.pages[0];
        let (at, end) = page
            .snap_end(Point::new(0.0, 10.0), 0.2, sketch, true)
            .unwrap();
        for _ in 0..2 {
            app.place_draw_point(draw_tool::Spot { at, end });
            app_frame(&mut app, &ctx, None);
        }
        assert_eq!(app.tabs[0].project, project);
    }

    /// Spec 030, FR-002, FR-004, FR-006 and FR-011.
    #[test]
    fn the_canvas_previews_the_circle_and_the_panel_has_the_setting() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        app_frame(&mut app, &ctx, None);
        let sketch = app.tabs[0].active_sketch().unwrap();
        let at = egui::pos2(640.0, 400.0);
        app.tabs[0].view.snap_grid = false;
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(at)]);
        let middle = app.tabs[0].view.cursor_mm.unwrap();
        let Project { pages, ids, .. } = &mut app.tabs[0].project;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        geometry.add_circle(ids, middle, 40.0).unwrap();
        let has = |output: &egui::FullOutput, text: &str| {
            let mut shapes = output.shapes.iter();
            shapes
                .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains(text)))
        };
        assert!(!has(
            &frame_events(&mut app, &ctx, vec![]),
            properties::CONNECT
        ));
        for tool in [LINE, RECTANGLE, CIRCLE, ARC] {
            app.ribbon.start_command(tool);
            frame_events(&mut app, &ctx, vec![]);
            assert!(has(
                &frame_events(&mut app, &ctx, vec![]),
                properties::CONNECT
            ));
        }
        app.ribbon.start_command(CIRCLE);
        frame_events(&mut app, &ctx, vec![]);
        let before = app.tabs[0].project.clone();
        // The pointer is 3 points beside the old centre.
        let near = at + egui::vec2(3.0, 0.0);
        for pressed in [true, false] {
            let events = vec![egui::Event::PointerMoved(near), click(near, pressed)];
            frame_events(&mut app, &ctx, events);
        }
        let to = at + egui::vec2(60.0, 0.0);
        let output = frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(to)]);
        assert!(has(&output, "Ø "));
        let stroke = egui::epaint::PathStroke::new(1.5, theme::DARK.accent);
        assert!(output.shapes.iter().any(|s| {
            matches!(&s.shape, egui::Shape::Path(p) if p.closed && p.stroke == stroke
                && p.points.iter().all(|q| (q.distance(at) - 60.0).abs() < 0.1))
        }));
        assert_eq!(app.tabs[0].project, before);
        for tool in [Some(CIRCLE), None] {
            let escape = egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            frame_events(&mut app, &ctx, vec![escape]);
            assert_eq!(app.ribbon.tool, tool);
        }
        assert_eq!(app.tabs[0].project, before);
    }

    /// Spec 029, FR-002, FR-003 and FR-006.
    #[test]
    fn a_line_series_is_connected_and_escape_ends_it_before_the_tool() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.tabs[0].view.snap_points = false;
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        let at = [(0.0, 0.0), (5.0, 5.0), (9.0, 0.0), (3.0, -4.0)].map(|(x, y)| Point::new(x, y));
        for p in at {
            app.place_draw_point(p);
        }
        app_frame(&mut app, &ctx, None);
        let sketch = app.tabs[0].active_sketch().unwrap();
        let ends = |app: &SketchApp| -> Vec<[Id; 2]> {
            let geometry = &app.tabs[0].project.pages[0]
                .sketch(sketch)
                .unwrap()
                .geometry;
            let new = &geometry.elements[geometry.elements.len() - 3..];
            new.iter().map(|e| e.shape.ends().unwrap()).collect()
        };
        let lines = ends(&app);
        assert!(lines[0][1] == lines[1][0] && lines[1][1] == lines[2][0]);
        // The same two end points again: no line, and the series keeps its last point.
        let project = app.tabs[0].project.clone();
        app.place_draw_point(draw_tool::Spot {
            at: at[2],
            end: Some(lines[1][1]),
        });
        assert_eq!(app.tabs[0].project, project);
        assert!(app.ribbon.notice.is_some());
        let preview = app.draw_tool.as_ref().unwrap().preview(at[0]);
        assert_eq!(preview, Some([at[3], at[0]]));

        let escape = || egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame_events(&mut app, &ctx, vec![escape()]);
        assert_eq!(app.ribbon.tool, Some(LINE));
        assert_eq!(app.draw_tool.as_ref().unwrap().preview(at[0]), None);
        frame_events(&mut app, &ctx, vec![escape()]);
        assert_eq!(app.ribbon.tool, None);
        assert_eq!(app.tabs[0].project, project);
    }

    /// Spec 038, T002: the two menu locations have the same availability and shortcut rules.
    #[test]
    fn the_six_menus_share_their_rules() {
        use menu_bar::MenuAction::*;
        assert_eq!(menu_bar::MENUS.len(), 6);
        let ctx = egui::Context::default();
        let app = plate_app(&ctx, None);
        let window = egui::vec2(1440.0, 900.0);
        assert!(app.why_disabled(Undo, window).is_some());
        assert!(app.why_disabled(StandardInterface, window).is_some());
        assert!(app.why_disabled(Save, window).is_none());
        assert_eq!(
            menu_bar::label("Undo", Undo, [Some("Line"), None]),
            "Undo Line"
        );
        assert_eq!(menu_bar::label("Save", Save, [Some("Line"), None]), "Save");
        let shortcut = |key, editing, owned: menu_bar::MenuAction| {
            let input = egui::RawInput {
                events: vec![command_key(key, false)],
                ..Default::default()
            };
            let mut got = None;
            let mut output = ctx.run_ui(input, |ui| {
                got = got.or(menu_bar::shortcuts(ui.ctx(), editing, &|a| a == owned));
            });
            output.textures_delta.clear();
            got
        };
        assert_eq!(shortcut(egui::Key::Z, false, Quit), Some(Undo));
        // A text field keeps Undo. The system menu keeps its own shortcuts.
        assert_eq!(shortcut(egui::Key::Z, true, Quit), None);
        assert_eq!(shortcut(egui::Key::Q, false, Quit), None);
        assert_eq!(shortcut(egui::Key::S, false, Quit), Some(Save));
    }

    fn copied_text(out: &egui::FullOutput) -> Option<&str> {
        out.platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.as_str()),
                _ => None,
            })
    }

    fn requested_paste(out: &egui::FullOutput) -> bool {
        out.viewport_output
            .values()
            .any(|v| v.commands.contains(&egui::ViewportCommand::RequestPaste))
    }

    #[test]
    fn plain_text_on_a_group_gives_no_message() {
        let ctx = egui::Context::default();
        let mut app = flange(&ctx);
        let out = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&out, "Flange").unwrap());
        let nodes = app.tabs[0].selected_nodes.clone();
        assert_eq!(nodes.len(), 1);
        let before = app.tabs[0].project.clone();
        frame_events(
            &mut app,
            &ctx,
            vec![egui::Event::Paste("plain text".into())],
        );
        assert!(app.modal.is_none());
        assert_eq!(app.tabs[0].selected_nodes, nodes);
        assert_eq!(app.tabs[0].project, before);
    }

    #[test]
    fn tree_and_canvas_shortcuts_put_the_copy_above_the_hole() {
        for tree in [true, false] {
            let ctx = egui::Context::default();
            let mut app = flange(&ctx);
            let tab = &mut app.tabs[0];
            let sketch = sketch_id(tab, 0, "Holes");
            tab.active_sketches.insert(tab.project.pages[0].id, sketch);
            tab.expanded_sketches.insert(sketch);
            let out = frame_events(&mut app, &ctx, vec![]);
            let pos = if tree {
                text_pos(&out, "Hole 6").unwrap()
            } else {
                let origin = out
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Rect(r) if r.fill == T.sheet => Some(r.rect.left_bottom()),
                        _ => None,
                    })
                    .unwrap();
                origin + egui::vec2(115.0, -34.493) * app.tabs[0].view.zoom
            };
            click_at(&mut app, &ctx, pos);
            let out = frame_events(&mut app, &ctx, vec![egui::Event::Copy]);
            let text = copied_text(&out).unwrap().to_owned();
            frame_events(&mut app, &ctx, vec![egui::Event::Paste(text)]);
            let tab = &app.tabs[0];
            let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
            assert_eq!(g.elements[0].name, "Hole 6");
            assert_eq!(g.elements[1].name, "Hole 6-copy1");
            assert_eq!(tab.selection[0].element, g.elements[1].id);
            let source = g.extract(&[g.elements[0].id]);
            let copy = g.extract(&[g.elements[1].id]);
            assert_ne!(source.points[0].id, copy.points[0].id);
            assert_eq!(source.points[0].pos, copy.points[0].pos);
        }
    }

    #[test]
    fn clipboard_commands_give_equal_pages() {
        let mut expected = None;
        for location in ["Shortcut", "Edit", "Tree", "Canvas"] {
            let ctx = egui::Context::default();
            let (mut app, sketch, refs) = outline_app(&ctx);
            app.tabs[0].expanded_sketches.insert(sketch);
            app.tabs[0].selection = vec![refs[0]];
            for _ in 0..3 {
                app_frame(&mut app, &ctx, None);
            }
            let before = app.tabs[0].project.pages.clone();
            let command = |app: &mut SketchApp, label: &str| {
                let out = frame_events(app, &ctx, vec![]);
                if location == "Edit" {
                    click_at(app, &ctx, text_pos(&out, "Edit").unwrap());
                } else {
                    let pos = if location == "Tree" {
                        out.shapes
                            .iter()
                            .find_map(|entry| match &entry.shape {
                                egui::Shape::Text(t)
                                    if t.galley.text() == "Bottom edge" && t.pos.x < 280.0 =>
                                {
                                    Some(t.pos + t.galley.size() / 2.0)
                                }
                                _ => None,
                            })
                            .expect("tree row")
                    } else {
                        let origin = out.shapes.iter().find_map(|entry| match &entry.shape {
                            egui::Shape::Rect(r) if r.fill == T.sheet => Some(r.rect.left_bottom()),
                            _ => None,
                        });
                        origin.unwrap() + egui::vec2(160.0, -45.0) * app.tabs[0].view.zoom
                    };
                    for pressed in [true, false] {
                        let mut events = click_events(pos, pressed);
                        if let egui::Event::PointerButton { button, .. } = &mut events[1] {
                            *button = egui::PointerButton::Secondary;
                        }
                        frame_events(app, &ctx, events);
                    }
                    if location == "Canvas" {
                        for _ in 0..4 {
                            app_frame(app, &ctx, None);
                        }
                        scroll_menu_down(app, &ctx);
                    }
                }
                let out = frame_events(app, &ctx, vec![]);
                assert_eq!(text_count(&out, "Copy"), 1, "{location}");
                let pos = text_pos(&out, label).unwrap();
                frame_events(app, &ctx, click_events(pos, true));
                frame_events(app, &ctx, click_events(pos, false))
            };
            let out = if location == "Shortcut" {
                frame_events(&mut app, &ctx, vec![egui::Event::Copy])
            } else {
                command(&mut app, "Copy")
            };
            let text = copied_text(&out).expect(location).to_owned();
            if location != "Shortcut" {
                assert!(requested_paste(&command(&mut app, "Paste")), "{location}");
            }
            assert_eq!(app.tabs[0].project.pages, before);
            frame_events(&mut app, &ctx, vec![egui::Event::Paste(text)]);
            let pages = &app.tabs[0].project.pages;
            assert_ne!(pages, &before, "{location}");
            assert_eq!(
                pages,
                expected.get_or_insert_with(|| pages.clone()),
                "{location}"
            );
        }
    }

    #[test]
    fn clipboard_refusals_keep_the_clipboard() {
        use menu_bar::MenuAction::{Copy, Paste};
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let geometry = &app.tabs[0].project.pages[0].sketch(holes).unwrap().geometry;
        let mut all: Vec<_> = geometry
            .elements
            .iter()
            .map(|e| ElementRef {
                sketch: holes,
                element: e.id,
            })
            .collect();
        let projected = all.remove(
            geometry
                .elements
                .iter()
                .position(|e| e.link.is_some())
                .unwrap(),
        );
        let check = |app: &mut SketchApp, why, paste| {
            assert_eq!(app.why_disabled(Copy, egui::Vec2::ZERO), Some(why));
            assert_eq!(app.why_disabled(Paste, egui::Vec2::ZERO), paste);
            assert!(copied_text(&frame_events(app, &ctx, vec![egui::Event::Copy])).is_none());
        };
        check(&mut app, "Select an element first.", None);
        app.tabs[0].selection = vec![projected];
        check(&mut app, "You cannot copy projected elements.", None);
        app.tabs[0].selection.push(all[0]);
        let out = frame_events(&mut app, &ctx, vec![egui::Event::Copy]);
        let copy = sketchanova_io::geometry_from_text(copied_text(&out).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(copy.elements.len(), 1);
        for tool in ["Line", "Project"] {
            app.ribbon.start_command(tool);
            app.sync_tree_tool();
            check(
                &mut app,
                "Stop the active tool first.",
                Some("Stop the active tool first."),
            );
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn clipboard_system_undo_waits_for_paste() {
        use menu_bar::MenuAction::{Copy, Paste, Undo};
        let ctx = egui::Context::default();
        let (mut app, _) = menu_app(&ctx);
        app.set_main_menu(&ctx, settings::MainMenuMode::System);
        let before = app.tabs[0].project.clone();
        let sketch = before.pages[0].sketches()[0].sketch;
        app.tabs[0].selection = vec![ElementRef {
            sketch: sketch.id,
            element: sketch
                .geometry
                .elements
                .iter()
                .find(|e| e.link.is_none())
                .unwrap()
                .id,
        }];
        app_frame(&mut app, &ctx, None);
        let menu = app.active_menu.as_ref().unwrap();
        assert!(menu.owns(Copy) && menu.owns(Paste));
        menu.pending
            .lock()
            .unwrap()
            .extend([menu.id(Copy), menu.id(Paste), menu.id(Undo)]);
        let out = single_frame(&mut app, &ctx, vec![]);
        let text = copied_text(&out).unwrap().to_owned();
        assert!(requested_paste(&single_frame(&mut app, &ctx, vec![])));
        single_frame(&mut app, &ctx, vec![egui::Event::Paste(text)]);
        assert_ne!(app.tabs[0].project.pages, before.pages);
        single_frame(&mut app, &ctx, vec![]);
        assert_eq!(app.tabs[0].project.pages, before.pages);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn clipboard_shortcuts_stay_in_the_name_field_in_both_modes() {
        use settings::MainMenuMode::{Integrated, System};
        for mode in [Integrated, System] {
            let ctx = egui::Context::default();
            let (mut app, _) = menu_app(&ctx);
            app.set_main_menu(&ctx, mode);
            app.tabs[0].name_edit = app.tabs[0].project.pages.first().map(page_tabs::rename);
            app_frame(&mut app, &ctx, None);
            app_frame(&mut app, &ctx, None);
            assert!(ctx.text_edit_focused());
            for action in [menu_bar::MenuAction::Copy, menu_bar::MenuAction::Paste] {
                assert!(!app.menu_owns(action));
                if mode == System {
                    select_item(&mut app, &ctx, action);
                    assert!(ctx.text_edit_focused());
                }
            }
            let out = frame_events(&mut app, &ctx, vec![egui::Event::Copy]);
            assert_eq!(
                copied_text(&out),
                Some(app.tabs[0].project.pages[0].name.as_str())
            );
            frame_events(&mut app, &ctx, vec![egui::Event::Paste("New name".into())]);
            assert_eq!(app.tabs[0].project.pages[0].name, "New name");
        }
    }

    /// An app with a system menu that does not use `AppKit`.
    #[cfg(target_os = "macos")]
    fn menu_app(ctx: &egui::Context) -> (SketchApp, macos_menu::tests::Fake) {
        let mut app = plate_app(ctx, None);
        let fake = macos_menu::tests::Fake::default();
        let queue = macos_menu::Queue::default();
        app.active_menu = Some(macos_menu::NativeMenu::new(Box::new(fake.clone()), queue));
        app_frame(&mut app, ctx, None);
        (app, fake)
    }

    /// Selects a command in the installed system menu and runs the frame.
    #[cfg(target_os = "macos")]
    fn select_item(app: &mut SketchApp, ctx: &egui::Context, action: menu_bar::MenuAction) {
        let menu = app.active_menu.as_ref().unwrap();
        menu.pending.lock().unwrap().push_back(menu.id(action));
        app_frame(app, ctx, None);
    }

    /// Spec 038, FR-009: Quit in the system menu asks for a decision, and Cancel keeps all changes.
    #[cfg(target_os = "macos")]
    #[test]
    fn quit_from_the_system_menu_asks_first_and_cancel_keeps_the_changes() {
        use menu_bar::MenuAction::{About, Quit, Settings};
        let ctx = egui::Context::default();
        let (mut app, _) = menu_app(&ctx);
        for tab in &mut app.tabs[..2] {
            tab.project.name.push('!');
        }
        let changed = app.tabs[0].project.clone();
        select_item(&mut app, &ctx, Quit);
        // eframe reports the close request of the Quit command in the next frame.
        let close = || egui::RawInput {
            viewports: std::iter::once((
                egui::ViewportId::ROOT,
                egui::ViewportInfo {
                    events: vec![egui::ViewportEvent::Close],
                    ..Default::default()
                },
            ))
            .collect(),
            ..Default::default()
        };
        let mut output = ctx.run_ui(close(), |ui| app.check_quit(ui.ctx()));
        output.textures_delta.clear();
        assert!(matches!(app.modal, Some(Modal::ConfirmQuit)));
        // The question blocks a second Quit and the other commands.
        for action in [About, Settings, Quit] {
            select_item(&mut app, &ctx, action);
        }
        assert!(matches!(app.modal, Some(Modal::ConfirmQuit)));
        assert!(!app.settings_open && !app.about_open && !app.quit_confirmed);
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Cancel").unwrap());
        app_frame(&mut app, &ctx, None);
        assert!(app.modal.is_none() && !app.quit_confirmed);
        assert_eq!(app.tabs[0].project, changed);
    }

    /// Spec 038, FR-009: a save that fails stops the exit.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_failed_save_all_keeps_the_application_open() {
        let ctx = egui::Context::default();
        let (mut app, _) = menu_app(&ctx);
        app.tabs[0].project.name.push('!');
        let missing = std::env::temp_dir().join("sketchanova-038-missing/a.sketchanova");
        app.tabs[0].path = Some(missing);
        app.modal = Some(Modal::ConfirmQuit);
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Save All").unwrap());
        assert!(matches!(app.modal, Some(Modal::Error(_))));
        assert!(!app.quit_confirmed && app.tabs[0].changed());
    }

    /// Spec 038, FR-009: a successful Save All writes each changed file and then quits.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_successful_save_all_writes_each_file_and_quits() {
        let ctx = egui::Context::default();
        let (mut app, _) = menu_app(&ctx);
        let folder = std::env::temp_dir().join(format!("sketchanova-038-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let paths = ["a", "b"].map(|n| folder.join(format!("{n}.sketchanova")));
        for (tab, path) in app.tabs.iter_mut().zip(&paths) {
            tab.project.name.push('!');
            tab.path = Some(path.clone());
        }
        app.modal = Some(Modal::ConfirmQuit);
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Save All").unwrap());
        assert!(app.quit_confirmed);
        for (tab, path) in app.tabs.iter().zip(&paths) {
            assert!(!tab.changed());
            assert_eq!(sketchanova_io::open(path).unwrap().project, tab.project);
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Spec 038, FR-002 and FR-008.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_system_menu_runs_each_command_one_time_and_owns_its_keys() {
        let ctx = egui::Context::default();
        let (mut app, fake) = menu_app(&ctx);
        assert_eq!(fake.0.borrow().titles, ["SketchaNova"]);
        assert!(app.menu_owns(menu_bar::MenuAction::Settings));
        // The window ignores the key, so the menu is the only way.
        frame_events(&mut app, &ctx, vec![command_key(egui::Key::Comma, false)]);
        assert!(!app.settings_open);
        select_item(&mut app, &ctx, menu_bar::MenuAction::Settings);
        assert!(app.settings_open);
    }

    /// Spec 038, US2: the Settings choice moves all menus, and the setting stays.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_system_choice_installs_all_menus_and_stays() {
        use settings::MainMenuMode::{Integrated, System};
        let ctx = egui::Context::default();
        let (mut app, fake) = menu_app(&ctx);
        assert_eq!(app.settings.main_menu, Integrated);
        app.settings_open = true;
        frame_events(&mut app, &ctx, vec![]);
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "System").unwrap());
        app_frame(&mut app, &ctx, None);
        assert!(app.system_mode() && app.settings_open);
        let titles = ["SketchaNova", "Project", "Edit", "View", "Window", "Help"];
        assert_eq!(fake.0.borrow().titles, titles);
        let output = frame_events(&mut app, &ctx, vec![]);
        assert!(text_pos(&output, "Project").is_none());

        let mut storage = MemoryStorage::default();
        eframe::App::save(&mut app, &mut storage);
        let again = SketchApp::new(&ctx, Some(&storage));
        assert_eq!(again.settings.main_menu, System);
        // A choice that is not in the storage, or not known, gives Integrated.
        for old in ["(auto_profile:true)", "(main_menu:Other)"] {
            eframe::Storage::set_string(&mut storage, SETTINGS_KEY, old.to_owned());
            let again = SketchApp::new(&ctx, Some(&storage));
            assert_eq!(again.settings.main_menu, Integrated, "{old}");
        }
    }

    /// Spec 038, FR-008: text Undo stays in the field, and one selection reverses one step.
    #[cfg(target_os = "macos")]
    #[test]
    fn system_mode_keeps_text_undo_and_blocks_commands_in_the_wrong_state() {
        use menu_bar::MenuAction::{NewProject, Redo, Save, StandardInterface, Undo};
        let ctx = egui::Context::default();
        let (mut app, _) = menu_app(&ctx);
        app.set_main_menu(&ctx, settings::MainMenuMode::System);
        app_frame(&mut app, &ctx, None);
        assert!([Undo, Redo, Save].iter().all(|a| app.menu_owns(*a)));
        let first = app.tabs[0].project.clone();
        app.tabs[0].project.name.push('1');
        app_frame(&mut app, &ctx, None);
        let second = app.tabs[0].project.clone();
        app.tabs[0].project.name.push('2');
        app_frame(&mut app, &ctx, None);
        let third = app.tabs[0].project.clone();
        // The key alone does nothing: the menu has it.
        frame_events(&mut app, &ctx, vec![command_key(egui::Key::Z, false)]);
        assert_eq!(app.tabs[0].project, third);
        select_item(&mut app, &ctx, Undo);
        assert_eq!(app.tabs[0].project, second);
        // Two fast selections are two steps, one in each frame.
        let menu = app.active_menu.as_ref().unwrap();
        let ids = [menu.id(Undo), menu.id(Redo)];
        menu.pending.lock().unwrap().extend(ids);
        single_frame(&mut app, &ctx, vec![]);
        assert_eq!(app.tabs[0].project, first);
        single_frame(&mut app, &ctx, vec![]);
        assert_eq!(app.tabs[0].project, second);

        // A question and a disabled command do not run, and do not run later.
        let tabs = app.tabs.len();
        app.modal = Some(Modal::Info("Question".to_owned()));
        for action in [Undo, NewProject, Save] {
            select_item(&mut app, &ctx, action);
        }
        app.modal = None;
        app_frame(&mut app, &ctx, None);
        assert_eq!((app.tabs.len(), &app.tabs[0].project), (tabs, &second));
        app.interface_size = 1.0;
        select_item(&mut app, &ctx, StandardInterface);
        assert!((app.interface_size - 1.0).abs() < f32::EPSILON);

        // A name field: the menu has no Undo key, and the project history does not change.
        app.tabs[0].name_edit = app.tabs[0].project.pages.first().map(page_tabs::rename);
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, None);
        assert!(ctx.text_edit_focused());
        assert!(!app.menu_owns(Undo) && !app.menu_owns(Redo) && app.menu_owns(Save));
        select_item(&mut app, &ctx, Undo);
        assert_eq!(app.tabs[0].project, second);
    }

    /// Spec 038, FR-010: a failed switch keeps the menus and the saved choice, and permits a retry.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_failed_switch_keeps_the_window_menus_and_the_choice() {
        use settings::MainMenuMode::{Integrated, System};
        for build in [true, false] {
            let ctx = egui::Context::default();
            let (mut app, fake) = menu_app(&ctx);
            fake.0.borrow_mut().fail_build = build;
            fake.0.borrow_mut().fail_titles = !build;
            app.set_main_menu(&ctx, System);
            app_frame(&mut app, &ctx, None);
            assert!(!app.system_mode());
            assert_eq!(app.settings.main_menu, Integrated);
            assert_eq!(fake.0.borrow().titles, ["SketchaNova"]);
            assert!(matches!(&app.modal, Some(Modal::Error(e)) if e.contains("menu bar")));
            // The message comes one time.
            app.modal = None;
            app_frame(&mut app, &ctx, None);
            assert!(app.modal.is_none());
            fake.0.borrow_mut().fail_build = false;
            fake.0.borrow_mut().fail_titles = false;
            app.set_main_menu(&ctx, System);
            app_frame(&mut app, &ctx, None);
            assert!(app.system_mode() && app.modal.is_none());
            assert_eq!(app.settings.main_menu, System);
        }
    }

    /// Spec 038, FR-010: a saved System choice stays if macOS refuses the menus, also after a
    /// failure of an update.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_failed_full_menu_shows_the_window_menus_and_keeps_the_saved_choice() {
        use settings::MainMenuMode::System;
        let ctx = egui::Context::default();
        let (mut app, fake) = menu_app(&ctx);
        // At the start.
        app.settings.main_menu = System;
        fake.0.borrow_mut().fail_build = true;
        app.set_main_menu(&ctx, System);
        app_frame(&mut app, &ctx, None);
        assert!(!app.system_mode() && app.settings.main_menu == System);
        assert!(matches!(app.modal.take(), Some(Modal::Error(_))));
        // Later: a text field needs a new menu, and macOS refuses it.
        fake.0.borrow_mut().fail_build = false;
        app.set_main_menu(&ctx, System);
        app_frame(&mut app, &ctx, None);
        fake.0.borrow_mut().fail_build = true;
        app.tabs[0].name_edit = app.tabs[0].project.pages.first().map(page_tabs::rename);
        app_frame(&mut app, &ctx, None);
        assert!(!app.system_mode() && app.settings.main_menu == System);
    }

    /// Spec 038, US3: the return to Integrated keeps the tabs, the selection and the history.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_return_to_integrated_keeps_the_work_and_stays() {
        use menu_bar::MenuAction::{Quit, Undo};
        use settings::MainMenuMode::{Integrated, System};
        let ctx = egui::Context::default();
        let (mut app, fake) = menu_app(&ctx);
        app.tabs[0].project.name.push('!');
        app_frame(&mut app, &ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let element = app.tabs[0].project.pages[0].sketch(holes).unwrap();
        let element = element.geometry.elements[0].id;
        app.tabs[0].selection = vec![ElementRef {
            sketch: holes,
            element,
        }];
        let before = (app.tabs.len(), app.active, app.tabs[0].selection.clone());
        let project = app.tabs[0].project.clone();
        for _ in 0..5 {
            app.set_main_menu(&ctx, System);
            app_frame(&mut app, &ctx, None);
            let old = app.active_menu.as_ref().unwrap().id(Undo);
            app.set_main_menu(&ctx, Integrated);
            app_frame(&mut app, &ctx, None);
            // A selection in the menu before does nothing.
            let menu = app.active_menu.as_ref().unwrap();
            menu.pending.lock().unwrap().push_back(old);
            app_frame(&mut app, &ctx, None);
        }
        assert_eq!(fake.0.borrow().titles, ["SketchaNova"]);
        assert!(app.menu_owns(Quit) && !app.menu_owns(Undo));
        assert_eq!(
            (app.tabs.len(), app.active, app.tabs[0].selection.clone()),
            before
        );
        assert_eq!(app.tabs[0].project, project);
        assert!(app.tabs[0].history.undo_name().is_some());
        let output = frame_events(&mut app, &ctx, vec![]);
        assert!(text_pos(&output, "Project").is_some());
        let mut storage = MemoryStorage::default();
        eframe::App::save(&mut app, &mut storage);
        let again = SketchApp::new(&ctx, Some(&storage));
        assert_eq!(again.settings.main_menu, Integrated);
    }

    #[test]
    fn ctrl_y_is_redo_except_on_macos() {
        use egui::os::OperatingSystem::{Mac, Nix, Windows};
        let redo = Some(menu_bar::MenuAction::Redo);
        for (os, expected) in [(Mac, None), (Windows, redo), (Nix, redo)] {
            for editing in [false, true] {
                let ctx = egui::Context::default();
                ctx.set_os(os);
                let input = egui::RawInput {
                    events: vec![command_key(egui::Key::Y, false)],
                    ..Default::default()
                };
                let mut got = None;
                let mut output = ctx.run_ui(input, |ui| {
                    got = got.or(menu_bar::shortcuts(ui.ctx(), editing, &|_| false));
                });
                output.textures_delta.clear();
                assert_eq!(got, expected.filter(|_| !editing), "{os:?}");
            }
        }
    }

    /// Spec 021, FR-022 to FR-024.
    #[test]
    fn a_drag_of_the_card_edge_sets_the_width_and_leaves_the_canvas() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        for _ in 0..3 {
            frame_events(&mut app, &ctx, vec![]);
        }
        let before = app.tabs[0].project.clone();
        let center = app.tabs[0].view.center;
        // The gap of 12 points is at the left side. The title row is in the card.
        let edge = |app: &SketchApp| 12.0 + app.layers_width;
        let y = 314.0;
        // Also after a click in the card, which brings the card to the front.
        click_at(&mut app, &ctx, egui::pos2(60.0, 296.0));
        let start = egui::pos2(edge(&app) + 1.0, y);
        let output = frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(start)]);
        let output2 = frame_events(&mut app, &ctx, vec![]);
        let cursor = egui::CursorIcon::ResizeHorizontal;
        assert!(
            [output, output2]
                .iter()
                .any(|o| o.platform_output.cursor_icon == cursor)
        );
        frame_events(&mut app, &ctx, click_events(start, true));
        for (to, width) in [
            (100.0, 372.0),
            (2_000.0, 560.0),
            (-900.0, 240.0),
            (50.0, 322.0),
        ] {
            let to = start + egui::vec2(to, 30.0);
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(to)]);
            frame_events(&mut app, &ctx, vec![]);
            assert!(
                (app.layers_width - width).abs() < 0.5,
                "{}",
                app.layers_width
            );
        }
        let end = start + egui::vec2(50.0, 30.0);
        frame_events(&mut app, &ctx, click_events(end, false));
        frame_events(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(end + egui::vec2(90.0, 0.0))],
        );
        assert!((app.layers_width - 322.0).abs() < 0.5);
        assert_eq!(app.tabs[0].project, before);
        assert_eq!(app.tabs[0].view.center, center);
        assert!(app.tabs[0].selection.is_empty());
        // The width returns after a restart.
        let mut storage = MemoryStorage::default();
        eframe::App::save(&mut app, &mut storage);
        let again = plate_app(&egui::Context::default(), Some(&storage));
        assert_eq!(again.layers_width, app.layers_width);
        storage.0.insert(LAYERS_WIDTH_KEY.into(), "\"wide\"".into());
        let broken = plate_app(&egui::Context::default(), Some(&storage));
        assert_eq!(broken.layers_width, cards::LAYERS_WIDTH);
    }

    /// Spec 021, FR-018, FR-020 and FR-021.
    #[test]
    fn rename_in_the_tree_changes_both_places_and_esc_restores() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let name = |app: &SketchApp| {
            let page = &app.tabs[0].project.pages[0];
            page.sketch(holes).unwrap().name.clone()
        };
        let key = |app: &mut SketchApp, key| {
            frame_events(app, &ctx, vec![key_event(key, true)]);
            frame_events(app, &ctx, vec![key_event(key, false)]);
            frame_events(app, &ctx, vec![])
        };
        // The full name is selected, so the first text replaces it.
        start_rename(&mut app, &ctx, "Holes");
        let output = type_text(&mut app, &ctx, " Bores");
        assert_eq!(name(&app), " Bores");
        assert_eq!(text_count(&output, " Bores"), 2);
        // The frame of the field does not cover the count and the eye of its row.
        // The name is also in the properties panel.
        let row = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.galley.text() == " Bores" && t.pos.x < 280.0 => {
                Some(t.pos.y + t.galley.size().y / 2.0)
            }
            _ => None,
        });
        let y = row.unwrap();
        let count = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Text(t)
                if t.galley.text() == "4" && (t.pos.y - y).abs() < 20.0 && t.pos.x < 300.0 =>
            {
                Some(t.pos.x)
            }
            _ => None,
        });
        let field = output.shapes.iter().filter_map(|entry| match &entry.shape {
            egui::Shape::Rect(r)
                if r.fill == T.chrome
                    && r.rect.width() < 240.0
                    && r.rect.contains(egui::pos2(150.0, y)) =>
            {
                Some(r.rect.right())
            }
            _ => None,
        });
        let right = field.fold(f32::MIN, f32::max);
        let gap = count.unwrap() - right;
        assert!((4.0..20.0).contains(&gap), "{gap}");
        // Delete and Backspace change the text and not the selection.
        key(&mut app, egui::Key::Backspace);
        assert_eq!(name(&app), " Bore");
        assert!(app.modal.is_none());
        let output = key(&mut app, egui::Key::Enter);
        assert_eq!(name(&app), "Bore");
        assert_eq!(text_count(&output, "Bore"), 2);
        assert!(app.tabs[0].name_edit.is_none());
        assert!(!ctx.text_edit_focused());

        // Esc restores the name. An empty name does the same with Enter.
        let before = app.tabs[0].project.clone();
        for (text, end) in [("Wrong", egui::Key::Escape), ("  ", egui::Key::Enter)] {
            start_rename(&mut app, &ctx, "Bore");
            type_text(&mut app, &ctx, text);
            assert_eq!(name(&app), text);
            key(&mut app, end);
            assert_eq!(app.tabs[0].project, before, "{text:?}");
        }
        assert_eq!(app.tabs[0].selected_nodes, BTreeSet::from([holes]));
    }

    #[test]
    fn an_edit_ends_if_its_field_goes_away() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let before = app.tabs[0].project.clone();
        // A page change, a tab change, a lost item and a click on a different row.
        for case in 0..4 {
            app.tabs[0].project = before.clone();
            app.activate_project(0);
            app.tabs[0].show_page(0);
            start_rename(&mut app, &ctx, "Holes");
            type_text(&mut app, &ctx, " ");
            let mut expected = before.clone();
            match case {
                0 => app.tabs[0].show_page(1),
                1 => app.activate_project(1),
                2 => {
                    delete_now(&mut app);
                    let holes = sketch_id(&Tab::new(before.clone()), 0, "Holes");
                    expected.pages[0].delete_sketch(holes).unwrap();
                }
                _ => {
                    let output = frame_events(&mut app, &ctx, vec![]);
                    let other = text_pos(&output, "Construction").unwrap();
                    click_at(&mut app, &ctx, other);
                }
            }
            for _ in 0..3 {
                frame_events(&mut app, &ctx, vec![]);
            }
            assert!(app.tabs[0].name_edit.is_none(), "case {case}");
            assert_eq!(app.tabs[0].project, expected, "case {case}");
        }
        // A save during the edit writes the old name in place of the empty one.
        app.tabs[0].project = before.clone();
        app.tabs[0].show_page(0);
        start_rename(&mut app, &ctx, "Holes");
        type_text(&mut app, &ctx, " ");
        let path = std::env::temp_dir().join(format!(
            "sketchanova-name-{}.sketchanova",
            std::process::id()
        ));
        app.tabs[0].path = Some(path.clone());
        assert!(app.write_or_report(0, false));
        let saved = sketchanova_io::open(&path).unwrap().project;
        std::fs::remove_file(path).unwrap();
        assert_eq!(saved.pages, before.pages);
    }

    /// Spec 021, FR-019: the panel shows a group and a sketch, and its field changes the tree.
    #[test]
    fn the_properties_panel_renames_a_group_a_sketch_and_an_element() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app.activate_project(2);
        frame_events(&mut app, &ctx, vec![]);
        for (row, title) in [("Features", "GROUP"), ("Base", "SKETCH"), ("Left", "")] {
            let output = frame_events(&mut app, &ctx, vec![]);
            let output = click_at(&mut app, &ctx, text_pos(&output, row).unwrap());
            assert_eq!(text_count(&output, row), 2, "{row}");
            let upper = |entry: &egui::epaint::ClippedShape| {
                matches!(&entry.shape,
                egui::Shape::Text(t) if t.galley.text().to_uppercase() == title)
            };
            assert!(
                title.is_empty() || output.shapes.iter().any(upper),
                "{title}"
            );
            // The field is the text at the right side of the window.
            let field = output.shapes.iter().find_map(|entry| match &entry.shape {
                egui::Shape::Text(t) if t.galley.text() == row && t.pos.x > 900.0 => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            });
            click_at(&mut app, &ctx, field.unwrap());
            frame_events(&mut app, &ctx, vec![key_event(egui::Key::End, true)]);
            let output = type_text(&mut app, &ctx, " new");
            let text = format!("{row} new");
            assert_eq!(text_count(&output, &text), 2, "{text}");
            frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
            let output = frame_events(&mut app, &ctx, vec![]);
            assert_eq!(text_count(&output, row), 2, "{row} after Esc");
        }
        assert!(!app.tabs[2].changed());
        // Two items show their number and no name field.
        let page = &app.tabs[2].project.pages[0];
        let ids: BTreeSet<Id> = page
            .sketches()
            .iter()
            .take(2)
            .map(|v| v.sketch.id)
            .collect();
        app.tabs[2].selection.clear();
        app.tabs[2].selected_nodes = ids;
        let output = frame_events(&mut app, &ctx, vec![]);
        assert_eq!(text_count(&output, "2 items selected"), 1);
    }

    /// Deletes the selection of the first tab. No question opens (spec 022, FR-019).
    fn delete_now(app: &mut SketchApp) {
        app.request_delete();
        assert!(app.modal.is_none());
    }

    /// Selects the items and deletes them.
    fn delete(app: &mut SketchApp, nodes: &BTreeSet<Id>, elements: &[ElementRef]) {
        app.tabs[0].selected_nodes = nodes.clone();
        app.tabs[0].selection = elements.to_vec();
        delete_now(app);
    }

    #[test]
    fn the_delete_key_waits_for_other_input() {
        for case in ["rename", "search", "settings", "drag"] {
            let ctx = egui::Context::default();
            let mut app = plate_app(&ctx, None);
            for _ in 0..2 {
                frame_events(&mut app, &ctx, vec![]);
            }
            let holes = sketch_id(&app.tabs[0], 0, "Holes");
            let page = app.tabs[0].project.pages[0].id;
            let element = app.tabs[0].project.pages[0]
                .sketch(holes)
                .unwrap()
                .geometry
                .elements[0]
                .id;
            let r = ElementRef {
                sketch: holes,
                element,
            };
            app.tabs[0].selection = vec![r];
            let before = app.tabs[0].project.clone();
            let mut events = vec![key_event(egui::Key::Backspace, true)];
            match case {
                "rename" => {
                    app.tabs[0].name_edit = Some(controls::NameEdit {
                        page,
                        item: layers::Item::Element { r, profile: None },
                        before: "Hole A".into(),
                        in_tree: true,
                        start: true,
                        seen: true,
                    });
                }
                "search" => app.ribbon.query = "line".into(),
                "settings" => app.settings_open = true,
                _ => {
                    app.tabs[0].tree_drag = Some(layers::TreeDrag {
                        page,
                        item: layers::DragItem::Sketch(holes),
                        depth: 0,
                        start: egui::Pos2::ZERO,
                        target: None,
                    });
                    events.insert(0, egui::Event::PointerMoved(egui::pos2(24.0, 364.0)));
                }
            }
            if case == "search" {
                assert!(app.ribbon.search_open());
            }
            frame_events(&mut app, &ctx, events);
            assert_eq!(app.tabs[0].project, before, "{case}");
            assert!(app.modal.is_none(), "{case}");
        }
    }

    /// The times with 10 000 selected elements (review of specification 021): 0.5 ms for the
    /// check and 3 ms for the deletion.
    #[test]
    #[ignore = "timing, only useful in a release build"]
    fn large_selection_time() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Time");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..10_000 {
            let (x, y) = (f64::from(i % 100) * 2.0, f64::from(i / 100) * 2.0);
            geometry
                .add_line(ids, Point::new(x, y), Point::new(x + 1.0, y + 1.0))
                .unwrap();
        }
        let all: Vec<ElementRef> = geometry
            .elements
            .iter()
            .map(|e| ElementRef {
                sketch,
                element: e.id,
            })
            .collect();
        app.tabs = vec![Tab::new(project)];
        let time = |name: &str, run: &mut dyn FnMut()| {
            let start = std::time::Instant::now();
            run();
            println!("{name}: {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
        };
        let none = BTreeSet::new();
        for (name, selection) in [("1 selected", vec![all[0]]), ("all selected", all.clone())] {
            app.tabs[0].selection = selection;
            app_frame(&mut app, &ctx, None);
            time(&format!("frame, {name}"), &mut || {
                app_frame(&mut app, &ctx, None)
            });
            app.tabs[0].expanded_sketches.insert(sketch);
            app_frame(&mut app, &ctx, None);
            time(&format!("frame, open sketch, {name}"), &mut || {
                app_frame(&mut app, &ctx, None)
            });
            app.tabs[0].expanded_sketches.clear();
        }
        let page = &app.tabs[0].project.pages[0];
        time("check_delete", &mut || {
            page.check_delete(&none, &all).unwrap()
        });
        time("without", &mut || {
            drop(
                page.without(&mut sketchanova_sketch::Ids::default(), &none, &all)
                    .unwrap(),
            )
        });
        time("actions", &mut || drop(actions(page, &all)));

        // One profile with all edges of a large outline.
        let mut project = Project::new("Time");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let points: Vec<Id> = (0..10_000)
            .map(|i| {
                let t = f64::from(i) / 10_000.0 * std::f64::consts::TAU;
                let at = Point::new(100.0 + 90.0 * t.cos(), 100.0 + 90.0 * t.sin());
                geometry.add_point(ids, at).unwrap()
            })
            .collect();
        let edges: Vec<Id> = (0..points.len())
            .map(|i| {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                let shape = sketchanova_sketch::Shape::Line { a, b };
                geometry.add_element(ids, "Edge", shape).unwrap()
            })
            .collect();
        let element = pages[0].create_profile(ids, sketch, &edges).unwrap();
        app.tabs = vec![Tab::new(project)];
        app.tabs[0].selection = vec![ElementRef { sketch, element }];
        app_frame(&mut app, &ctx, None);
        time("frame, profile with 10 000 edges", &mut || {
            app_frame(&mut app, &ctx, None)
        });
    }

    #[test]
    fn a_large_sketch_with_axis_constraints_has_a_bounded_symbol_count() {
        use sketchanova_sketch::{Constraint, ConstraintKind, Ref};
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Dense");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let g = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..10_000 {
            let (x, y) = (f64::from(i % 100) * 2., f64::from(i / 100) * 2.);
            let id = g
                .add_line(ids, Point::new(x, y), Point::new(x + 1., y))
                .unwrap();
            g.constraints.push(Constraint {
                derived: false,
                id: ids.fresh(),
                kind: ConstraintKind::Horizontal,
                refs: vec![Ref::Element(id)],
                place: None,
            });
        }
        assert_eq!(g.index().constraint_counts().len(), 10000);
        app.tabs = vec![Tab::new(project)];
        app.tabs[0].selected_nodes.insert(sketch);
        app.tabs[0].expanded_sketches.insert(sketch);
        app_frame(&mut app, &ctx, None);
        let start = std::time::Instant::now();
        let out = frame_events(&mut app, &ctx, vec![]);
        let elapsed = start.elapsed();
        let n = out
            .shapes
            .iter()
            .filter(|s| {
                let egui::Shape::Rect(r) = &s.shape else {
                    return false;
                };
                r.rect.size() == egui::vec2(20., 20.) && r.fill == T.panel
            })
            .count();
        assert!((1..=59 * 37).contains(&n));
        assert!(elapsed.as_secs_f64() < 3.0, "one frame: {elapsed:?}");
        println!("10 000 constraints, {n} symbols, {elapsed:?}");
    }

    /// Defect large-selection. One frame took more than 5 s in a release build. The limit is wide,
    /// so that a debug build on a busy computer passes.
    #[test]
    fn a_large_selection_does_not_stop_the_window() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Large");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..10_000 {
            let (x, y) = (f64::from(i % 100) * 2.0, f64::from(i / 100) * 2.0);
            geometry
                .add_line(ids, Point::new(x, y), Point::new(x + 1.0, y + 1.0))
                .unwrap();
        }
        let elements = geometry.elements.iter().map(|e| e.id);
        let all = elements.map(|element| ElementRef { sketch, element });
        let all: Vec<ElementRef> = all.collect();
        app.tabs = vec![Tab::new(project)];
        app.tabs[0].selection = all;
        app.tabs[0].expanded_sketches.insert(sketch);
        app_frame(&mut app, &ctx, None);
        let start = std::time::Instant::now();
        app_frame(&mut app, &ctx, None);
        let time = start.elapsed();
        assert!(time.as_secs_f64() < 3.0, "one frame: {time:?}");
    }

    /// Defect slow-join. Join with automatic profiles on 2 500 separate squares. The limit is wide,
    /// so that a debug build on a busy computer passes.
    #[test]
    fn a_join_of_many_elements_does_not_stop_the_window() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::new("Join");
        let Project { pages, ids, .. } = &mut project;
        let sketch = pages[0].sketches()[0].sketch.id;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..2500 {
            let (x, y) = (f64::from(i % 50) * 3.0, f64::from(i / 50) * 3.0);
            let q = [(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)];
            for k in 0..4 {
                let [a, b] = [q[k], q[(k + 1) % 4]].map(|(x, y)| Point::new(x, y));
                geometry.add_line(ids, a, b).unwrap();
            }
        }
        let elements = geometry.elements.iter().map(|e| e.id);
        let all = elements.map(|element| ElementRef { sketch, element });
        let all: Vec<ElementRef> = all.collect();
        app.tabs = vec![Tab::new(project)];
        app.tabs[0].selection = all;
        app.settings.auto_profile = true;
        app_frame(&mut app, &ctx, None);
        app.ribbon.start_command(catalogue::JOIN);
        let start = std::time::Instant::now();
        app_frame(&mut app, &ctx, None);
        let time = start.elapsed();
        println!("join: {:.1} ms", time.as_secs_f64() * 1e3);
        let geometry = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        assert_eq!(geometry.points.len(), 10_000);
        assert_eq!(geometry.elements.len(), 12_500);
        assert!(time.as_secs_f64() < 5.0, "one frame: {time:?}");
    }

    #[test]
    fn a_drag_of_a_row_stops_behind_a_window() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let page = app.tabs[0].project.pages[0].id;
        // The button stays down, so the drag does not end by itself.
        let canvas = egui::pos2(640.0, 700.0);
        frame_events(&mut app, &ctx, click_events(canvas, true));
        app.modal = Some(Modal::Info("Test".into()));
        app.tabs[0].tree_drag = Some(layers::TreeDrag {
            page,
            item: layers::DragItem::Sketch(holes),
            depth: 0,
            start: egui::Pos2::ZERO,
            target: None,
        });
        frame_events(&mut app, &ctx, vec![]);
        assert!(app.tabs[0].tree_drag.is_none());
    }

    #[test]
    fn a_lock_protects_a_projection_from_the_delete_key() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let page = &mut app.tabs[0].project.pages[0];
        let found = page.sketches().iter().find_map(|v| {
            let e = v
                .sketch
                .geometry
                .elements
                .iter()
                .find(|e| e.link.is_some())?;
            Some(ElementRef {
                sketch: v.sketch.id,
                element: e.id,
            })
        });
        let r = found.expect("The sample has a projection");
        page.sketch_mut(r.sketch).unwrap().locked = true;
        app.tabs[0].selection = vec![r];
        app.request_delete();
        assert!(app.modal.is_none());
        assert!(app.ribbon.notice.as_deref().unwrap().contains("is locked"));
        // Without the lock, the projection goes away and Undo brings it back.
        let page = &mut app.tabs[0].project.pages[0];
        page.sketch_mut(r.sketch).unwrap().locked = false;
        app.tabs[0] = Tab::new(app.tabs[0].project.clone());
        let start = app.tabs[0].project.pages.clone();
        app.tabs[0].selection = vec![r];
        app_frame(&mut app, &ctx, None);
        delete_now(&mut app);
        app_frame(&mut app, &ctx, None);
        assert!(app.tabs[0].project.pages[0].element(r).is_none());
        assert_eq!(name_of_step(&app), Some("Remove Projection"));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start);
        assert_eq!(app.tabs[0].selection, [r]);
    }

    /// Spec 022, FR-009, FR-019 and FR-020: the lost projections are a part of the step.
    #[test]
    fn a_deletion_reports_lost_projections_and_undo_restores_them() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let project = Project::showcase("Lost");
        let page = &project.pages[0];
        // The sample already has a lost projection. The notice counts only the new ones.
        let old = page.lost_projections();
        app.tabs[0] = Tab::new(project.clone());
        let base = sketch_id(&app.tabs[0], 0, "Base");
        app_frame(&mut app, &ctx, None);
        delete(&mut app, &BTreeSet::from([base]), &[]);
        app_frame(&mut app, &ctx, None);
        let lost = app.tabs[0].project.pages[0].lost_projections();
        let lost = lost.difference(&old).count();
        assert!(lost > 0);
        let text = match lost {
            1 => "1 projection lost its source.".to_owned(),
            n => format!("{n} projections lost their source."),
        };
        assert_eq!(app.ribbon.notice, Some(text));
        assert_eq!(name_of_step(&app), Some("Delete"));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, project.pages);
        assert_eq!(app.ribbon.notice, None);
        assert_eq!(name_of_step(&app), None);

        // A deletion without lost projections gives no notice.
        let page = &project.pages[0];
        let free = page.sketches().iter().find_map(|v| {
            let sketch = v.sketch.id;
            v.sketch.geometry.elements.iter().find_map(|e| {
                let r = ElementRef {
                    sketch,
                    element: e.id,
                };
                let after = page
                    .without(
                        &mut sketchanova_sketch::Ids::default(),
                        &BTreeSet::new(),
                        &[r],
                    )
                    .ok()?;
                (after.lost_projections() == old).then_some(r)
            })
        });
        delete(&mut app, &BTreeSet::new(), &[free.unwrap()]);
        assert_eq!(app.ribbon.notice, None);
    }

    /// The user makes a projection in Flange 01 with clicks only, then deletes its source.
    #[test]
    fn a_projection_from_the_ribbon_can_lose_its_source_and_come_back() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        for _ in 0..3 {
            app_frame(&mut app, &ctx, None);
        }
        let press = |app: &mut SketchApp, label: &str| {
            let output = frame_events(app, &ctx, vec![]);
            let mut texts = output.shapes.iter().filter_map(|entry| match &entry.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            });
            // The button in the properties panel is the last text with this label.
            let pos = texts.next_back().expect(label);
            click_at(app, &ctx, pos);
            app_frame(app, &ctx, None);
        };
        let page = |app: &SketchApp| app.tabs[0].project.pages[0].clone();
        let (target, source) = (
            sketch_id(&app.tabs[0], 0, "Holes"),
            sketch_id(&app.tabs[0], 0, "Profile"),
        );
        press(&mut app, "Holes");
        assert_eq!(app.tabs[0].active_sketch(), Some(target));
        // The category is closed at this window width.
        press(&mut app, "Insert");
        press(&mut app, "Project");
        assert_eq!(app.blocked(), Some(ToolKind::Project));
        // The last text is the row in the tree.
        press(&mut app, "Profile");
        press(&mut app, "Project");
        assert_eq!(app.blocked(), None);
        let made = page(&app)
            .sketch(target)
            .unwrap()
            .geometry
            .projections
            .len();
        assert!(made > 0);
        assert_eq!(name_of_step(&app), Some("Project"));

        let before = page(&app);
        delete(&mut app, &BTreeSet::from([source]), &[]);
        app_frame(&mut app, &ctx, None);
        assert_eq!(page(&app).lost_projections().len(), made);
        let notice = app.ribbon.notice.clone().unwrap();
        assert!(notice.starts_with(&made.to_string()), "{notice}");
        undo_key(&mut app, &ctx);
        assert_eq!(page(&app), before);
        undo_key(&mut app, &ctx);
        assert!(!app.tabs[0].changed());
    }

    /// Spec 024, Stories 1 and 2: the tree and the canvas change one choice, and one Undo removes
    /// the projections of two sketches.
    #[test]
    fn the_project_tool_takes_geometry_from_the_tree_and_the_canvas() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let page = app.tabs[0].project.pages[0].id;
        app.tabs[0].active_sketches.insert(page, holes);
        for _ in 0..3 {
            app_frame(&mut app, &ctx, None);
        }
        let start = app.tabs[0].project.clone();
        app.ribbon.start_command("Project");
        app_frame(&mut app, &ctx, None);
        let picked = |app: &SketchApp| match &app.tree_tool {
            Some((_, TreeTool::Project(tool))) => tool.picked.clone(),
            _ => panic!("no tool"),
        };
        // The click in the tree is the first click after the start.
        let output = frame_events(&mut app, &ctx, vec![]);
        click_at(&mut app, &ctx, text_pos(&output, "Construction").unwrap());
        assert_eq!(picked(&app).len(), 2);

        // A click on the canvas adds an edge, and a second click removes it.
        let zoom = app.tabs[0].view.zoom;
        let origin = output.shapes.iter().find_map(|entry| match &entry.shape {
            egui::Shape::Rect(r) if r.fill == T.sheet => Some(r.rect.left_bottom()),
            _ => None,
        });
        let at = |x: f32, y: f32| origin.unwrap() + egui::vec2(x, -y) * zoom;
        for left in [3, 2, 3] {
            click_at(&mut app, &ctx, at(100.0, 45.0));
            assert_eq!(picked(&app).len(), left);
        }
        // A click on an empty place changes nothing.
        click_at(&mut app, &ctx, at(100.0, 80.0));
        assert_eq!(picked(&app).len(), 3);
        assert_eq!(app.tabs[0].project, start);

        app_frame(&mut app, &ctx, Some((egui::Key::Enter, true)));
        app_frame(&mut app, &ctx, None);
        assert!(app.tree_tool.is_none());
        let page = &app.tabs[0].project.pages[0];
        let made = page.sketch(holes).unwrap().geometry.projections.len();
        assert_eq!(made, 1 + 3);
        assert_eq!(name_of_step(&app), Some("Project"));
        assert_eq!(app.tabs[0].active_sketch(), Some(holes));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, start.pages);

        // Esc drops the choice.
        app.ribbon.start_command("Project");
        app_frame(&mut app, &ctx, None);
        click_at(&mut app, &ctx, at(100.0, 45.0));
        assert_eq!(picked(&app).len(), 1);
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        app_frame(&mut app, &ctx, None);
        assert!(app.tree_tool.is_none());
        assert_eq!(app.tabs[0].project.pages, start.pages);
    }

    /// Spec 025, FR-005b. Undo is the way back (spec 022, Story 4).
    #[test]
    fn a_page_goes_away_after_a_question_and_comes_back() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let mut project = Project::sample("Test");
        project.add_page();
        let len = project.pages.len();
        app.tabs[0] = Tab::new(project.clone());
        app_frame(&mut app, &ctx, None);
        for (button, pages) in [("Cancel", len), ("Delete", len - 1)] {
            app.apply(menu_bar::MenuAction::DeletePage, &ctx);
            assert!(matches!(app.modal, Some(Modal::DeletePage { .. })));
            frame_events(&mut app, &ctx, vec![]);
            let output = frame_events(&mut app, &ctx, vec![]);
            assert_eq!(app.tabs[0].project.pages.len(), len);
            click_at(&mut app, &ctx, text_pos(&output, button).unwrap());
            app_frame(&mut app, &ctx, None);
            assert!(app.modal.is_none());
            assert_eq!(app.tabs[0].project.pages.len(), pages);
        }
        assert_eq!(name_of_step(&app), Some("Delete Page"));
        undo_key(&mut app, &ctx);
        assert_eq!(app.tabs[0].project.pages, project.pages);
        assert_eq!(app.tabs[0].page, 0);
    }

    #[test]
    fn paste_refusals_keep_the_target_and_allow_a_retry() {
        use sketchanova_doc::TreeNode;
        let mut tab = Tab::new(Project::sample("Paste"));
        let holes = sketch_id(&tab, 0, "Holes");
        let outline = sketch_id(&tab, 0, "Outline");
        let page = &mut tab.project.pages[0];
        let group = page
            .group_sketches(&[holes, outline], &mut tab.project.ids)
            .unwrap();
        let g = &page.sketch(holes).unwrap().geometry;
        let copy = g.extract(&[g.elements[0].id, g.elements[1].id]);
        tab.closed_groups.insert(group);
        tab.expanded_sketches.clear();
        let refused = |tab: &mut Tab, data: &sketchanova_sketch::Geometry, reason: &str| {
            let before = tab.project.clone();
            let nodes = tab.selected_nodes.clone();
            let selection = tab.selection.clone();
            let active = tab.active_sketch();
            assert_eq!(paste_into(tab, data).unwrap_err().to_string(), reason);
            assert_eq!(tab.project, before);
            assert_eq!(tab.selected_nodes, nodes);
            assert_eq!(tab.selection, selection);
            assert_eq!(tab.active_sketch(), active);
            assert!(tab.closed_groups.contains(&group));
            assert!(tab.expanded_sketches.is_empty());
            assert_eq!(tab.scroll_row, None);
            assert_eq!(tab.step_name, None);
        };
        tab.selected_nodes.insert(group);
        refused(
            &mut tab,
            &copy,
            "A group cannot contain sketch elements. Select a sketch or a sketch element, and paste again.",
        );
        tab.selected_nodes.insert(holes);
        refused(
            &mut tab,
            &copy,
            "Select one sketch or a sketch element, and paste again.",
        );
        tab.selected_nodes.remove(&group);
        let lock = |tab: &mut Tab, locked| {
            for node in &mut tab.project.pages[0].layers {
                if let TreeNode::Group(g) = node
                    && g.id == group
                {
                    g.locked = locked;
                }
            }
        };
        lock(&mut tab, true);
        refused(&mut tab, &copy, &SketchError::LockedSketch.to_string());
        lock(&mut tab, false);
        tab.project.pages[0].sketch_mut(holes).unwrap().locked = true;
        refused(&mut tab, &copy, &SketchError::LockedSketch.to_string());
        tab.project.pages[0].sketch_mut(holes).unwrap().locked = false;
        let mut damaged = copy.clone();
        damaged.elements[1].id = damaged.elements[0].id;
        refused(&mut tab, &damaged, "The copied geometry is damaged.");
        paste_into(&mut tab, &copy).unwrap();
        assert_eq!(tab.active_sketch(), Some(holes));
        assert!(!tab.closed_groups.contains(&group));
        assert!(tab.expanded_sketches.contains(&holes));
        let g = &tab.project.pages[0].sketch(holes).unwrap().geometry;
        assert_eq!(tab.scroll_row, Some(g.elements.last().unwrap().id));
        assert_eq!(tab.scroll_row, Some(tab.selection[1].element));
    }

    #[test]
    fn paste_uses_the_front_selected_row_even_in_another_sketch() {
        let mut tab = Tab::new(Project::sample("Paste"));
        let sketch = sketch_id(&tab, 0, "Holes");
        let outline = sketch_id(&tab, 0, "Outline");
        let page = &mut tab.project.pages[0];
        tab.active_sketches.insert(page.id, outline);
        let source = &page.sketch(outline).unwrap().geometry;
        let copy = source.extract(&[source.elements[0].id]);
        let g = &mut page.sketch_mut(sketch).unwrap().geometry;
        g.elements[2].locked = true;
        let projected = g.elements.iter().find(|e| e.link.is_some()).unwrap().id;
        tab.selection = [2, 0]
            .map(|i| ElementRef {
                sketch,
                element: g.elements[i].id,
            })
            .to_vec();
        let mut expected: Vec<_> = g.elements.iter().map(|e| e.id).collect();
        for anchor in [expected[2], projected] {
            paste_into(&mut tab, &copy).unwrap();
            let at = expected.iter().position(|&id| id == anchor).unwrap() + 1;
            expected.insert(at, tab.selection[0].element);
            let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
            assert!(g.elements.iter().map(|e| e.id).eq(expected.iter().copied()));
            assert_eq!(tab.active_sketch(), Some(sketch));
            assert_eq!(
                g.elements[at].name,
                if at == 3 {
                    "Bottom edge-copy1"
                } else {
                    "Bottom edge-copy2"
                }
            );
            tab.selection = vec![ElementRef {
                sketch,
                element: projected,
            }];
        }
    }

    #[test]
    fn paste_above_a_child_uses_the_front_profile() {
        let (mut app, sketch, edges) = outline_app(&egui::Context::default());
        let tab = &mut app.tabs[0];
        let Project { pages, ids, .. } = &mut tab.project;
        let all: Vec<_> = edges.iter().map(|r| r.element).collect();
        let first = pages[0].create_profile(ids, sketch, &all).unwrap();
        pages[0].create_profile(ids, sketch, &all[..2]).unwrap();
        let g = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        g.element_mut(first).unwrap().fill = Some([9; 4]);
        let copy = g.extract(&[all[0]]);
        g.add_circle(ids, Point::default(), 1.).unwrap();
        for edge in [edges[3], edges[0]] {
            let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
            let anchor = g.profiles_of(edge.element).last().unwrap().id;
            let mut expected = g.elements.clone();
            tab.selection = vec![edge];
            paste_into(tab, &copy).unwrap();
            let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
            let at = expected.iter().position(|e| e.id == anchor).unwrap() + 1;
            expected.insert(at, g.element(tab.selection[0].element).unwrap().clone());
            assert_eq!(g.elements, expected);
        }
    }

    #[test]
    fn paste_replaces_one_suffix_and_fills_each_gap() {
        let mut tab = Tab::new(Project::new("Paste"));
        let sketch = tab.active_sketch().unwrap();
        let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        for name in ["A-copy2", "A-copy4"] {
            let id = g
                .add_circle(&mut tab.project.ids, Point::default(), 1.)
                .unwrap();
            g.element_mut(id).unwrap().name = name.into();
        }
        let mut copy = g.extract(&g.rows());
        copy.elements[0].name = format!("A-copy{}", "9".repeat(10000));
        paste_into(&mut tab, &copy).unwrap();
        let again = sketchanova_io::geometry_from_text(&copy_text(&tab).unwrap())
            .unwrap()
            .unwrap();
        paste_into(&mut tab, &again).unwrap();
        let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
        assert_eq!(
            g.elements
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            [
                "A-copy2", "A-copy4", "A-copy1", "A-copy3", "A-copy5", "A-copy6"
            ]
        );
    }

    #[test]
    fn paste_numbers_the_copies_across_the_page() {
        let mut tab = Tab::new(Project::new("Paste"));
        let Project { pages, ids, .. } = &mut tab.project;
        let first = pages[0].sketches()[0].sketch.id;
        let [second, third] = ["B", "C"].map(|name| {
            let sketch = sketchanova_doc::Sketch::new(ids, name);
            let id = sketch.id;
            pages[0]
                .layers
                .push(sketchanova_doc::TreeNode::Sketch(sketch));
            id
        });
        pages[0].group_sketches(&[second, third], ids).unwrap();
        let g = &mut pages[0].sketch_mut(first).unwrap().geometry;
        let profile = g
            .add_rectangle(ids, Point::default(), Point::new(40., 20.))
            .unwrap();
        let copy = g.extract(&[profile]);
        let page = tab.project.add_page();
        let other = tab.project.pages[page].sketches()[0].sketch.id;
        for (page, sketch, number) in [
            (0, second, 1),
            (0, first, 2),
            (0, third, 3),
            (page, other, 1),
        ] {
            tab.show_page(page);
            tab.selected_nodes = [sketch].into();
            paste_into(&mut tab, &copy).unwrap();
            let g = &tab.project.pages[page].sketch(sketch).unwrap().geometry;
            let names = g.elements[g.elements.len() - 5..].iter().map(|e| &e.name);
            let expected = copy.elements.iter();
            assert!(
                names.eq(expected
                    .map(|e| format!("{}-copy{number}", e.name))
                    .collect::<Vec<_>>()
                    .iter())
            );
        }
    }

    #[test]
    fn paste_keeps_the_profile_hole_and_dimensions_in_one_step() {
        use sketchanova_sketch::Ref;
        let mut tab = Tab::new(Project::sample("Paste"));
        let sketch = sketch_id(&tab, 0, "Outline");
        let g = &mut tab.project.pages[0].sketch_mut(sketch).unwrap().geometry;
        g.add_circle(&mut tab.project.ids, Point::new(100., 100.), 5.)
            .unwrap();
        let (element, _) = g.create_profile(&mut tab.project.ids, &g.rows()).unwrap();
        g.element_mut(element).unwrap().fill = Some([10, 20, 30, 255]);
        g.constraints
            .iter_mut()
            .find(|c| c.kind.is_dimension())
            .unwrap()
            .place = Some([12., 34.]);
        tab.selection = vec![ElementRef { sketch, element }];
        assert!(tab.record().is_ok());
        let before = tab.project.clone();
        let copy = sketchanova_io::geometry_from_text(&copy_text(&tab).unwrap())
            .unwrap()
            .unwrap();
        paste_into(&mut tab, &copy).unwrap();
        assert_eq!(tab.selection.len(), 1);
        let pasted = tab.selection[0].element;
        assert!(tab.record().is_ok());
        assert_eq!(tab.history.undo_name(), Some("Paste"));
        tab.project.validate().unwrap();
        let g = &tab.project.pages[0].sketch(sketch).unwrap().geometry;
        let new = g.extract(&[pasted]);
        let mut ids = BTreeMap::new();
        assert_eq!(copy.points.len(), new.points.len());
        for (a, b) in copy.points.iter().zip(&new.points) {
            assert_ne!(a.id, b.id);
            assert_eq!(a.pos, b.pos);
            ids.insert(a.id, b.id);
        }
        assert_eq!(copy.elements.len(), new.elements.len());
        for (a, b) in copy.elements.iter().zip(&new.elements) {
            assert_ne!(a.id, b.id);
            assert_eq!(b.name, format!("{}-copy1", a.name));
            assert_eq!(a.fill, b.fill);
            assert!(a.shape.points().iter().map(|p| ids[p]).eq(b.shape.points()));
            ids.insert(a.id, b.id);
        }
        let profile = new.element(pasted).unwrap();
        assert!(
            copy.element(element)
                .unwrap()
                .members()
                .iter()
                .map(|id| ids[id])
                .eq(profile.members().iter().copied())
        );
        let rings = new.rings(profile, 96).unwrap();
        assert_eq!(rings.len(), 2);
        assert_eq!(
            rings,
            copy.rings(copy.element(element).unwrap(), 96).unwrap()
        );
        assert_eq!(copy.constraints.len(), new.constraints.len());
        for (a, b) in copy.constraints.iter().zip(&new.constraints) {
            assert_ne!(a.id, b.id);
            assert_eq!(a.kind, b.kind);
            assert_eq!(a.place, b.place);
            assert!(
                a.refs
                    .iter()
                    .map(|r| match r {
                        Ref::Point(id) => Ref::Point(ids[id]),
                        Ref::Element(id) => Ref::Element(ids[id]),
                    })
                    .eq(b.refs.iter().copied())
            );
        }
        let mut edited = g.clone();
        edited.element_mut(element).unwrap().name = profile.name.clone();
        assert_eq!(edited.extract(&[pasted]), new);
        edited.element_mut(element).unwrap().fill = None;
        edited
            .delete_element(&mut sketchanova_sketch::Ids::default(), element)
            .unwrap();
        assert_eq!(edited.extract(&[pasted]), new);
        tab.step(false).unwrap();
        assert_eq!(tab.project.pages, before.pages);
    }

    #[test]
    fn a_paste_clears_the_selected_nodes() {
        let mut tab = Tab::new(Project::sample("Paste"));
        let holes = sketch_id(&tab, 0, "Holes");
        let geometry = tab.project.pages[0].sketch(holes).unwrap().geometry.clone();
        let element = geometry.elements[0].id;
        tab.selected_nodes.insert(holes);
        paste_into(&mut tab, &geometry.extract(&[element])).unwrap();
        assert_eq!(tab.selection.len(), 1);
        assert!(tab.selected_nodes.is_empty());
    }

    /// Spec 021, FR-016 and FR-017. Spec 022, FR-019.
    #[test]
    fn the_delete_key_deletes_the_selection_at_once() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        frame_events(&mut app, &ctx, vec![]);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let key = |app: &mut SketchApp, key| {
            frame_events(app, &ctx, vec![key_event(key, true)]);
            frame_events(app, &ctx, vec![key_event(key, false)])
        };
        let elements = |app: &SketchApp| {
            let sketches = app.tabs[0].project.pages[0].sketches();
            let all = sketches.iter().flat_map(|v| &v.sketch.geometry.elements);
            all.filter(|e| !e.is_composed()).count()
        };
        let start = elements(&app);
        let start_project = app.tabs[0].project.clone();
        // No selection: nothing occurs.
        key(&mut app, egui::Key::Delete);
        assert!(app.modal.is_none() && !app.tabs[0].changed());

        // One element goes away at once.
        let ids: Vec<Id> = {
            let geometry = &app.tabs[0].project.pages[0].sketch(holes).unwrap().geometry;
            geometry.elements.iter().map(|e| e.id).collect()
        };
        let of = |i: usize| ElementRef {
            sketch: holes,
            element: ids[i],
        };
        app.tabs[0].selection = vec![of(0)];
        key(&mut app, egui::Key::Backspace);
        assert!(app.modal.is_none());
        assert_eq!(elements(&app), start - 1);
        assert!(app.tabs[0].selection.is_empty());

        // Two elements also go away at once, as one step.
        app.tabs[0].selection = vec![of(1), of(2)];
        key(&mut app, egui::Key::Delete);
        assert!(app.modal.is_none());
        assert_eq!(elements(&app), start - 3);
        assert!(app.tabs[0].selection.is_empty());

        // A text field with the focus keeps the key.
        app.tabs[0].project = start_project;
        app.tabs[0].selected_nodes = BTreeSet::from([holes]);
        app.ribbon.focus_search = true;
        frame_events(&mut app, &ctx, vec![]);
        frame_events(&mut app, &ctx, vec![]);
        assert!(ctx.text_edit_focused());
        key(&mut app, egui::Key::Backspace);
        assert!(app.modal.is_none());
        assert_eq!(elements(&app), start);
    }

    #[test]
    fn a_refused_deletion_gives_the_reason_and_changes_nothing() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        frame_events(&mut app, &ctx, vec![]);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        app.tabs[0].project.pages[0]
            .sketch_mut(holes)
            .unwrap()
            .locked = true;
        let before = app.tabs[0].project.clone();
        app.tabs[0].selected_nodes = BTreeSet::from([holes]);
        app.request_delete();
        let why = "\"Holes\" is locked. Unlock it first.";
        assert_eq!(app.ribbon.notice.as_deref(), Some(why));
        assert!(app.modal.is_none());
        assert_eq!(app.tabs[0].project, before);
        assert_eq!(app.tabs[0].selected_nodes, BTreeSet::from([holes]));
    }

    #[test]
    fn a_deleted_sketch_stops_its_line() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let holes = sketch_id(&app.tabs[0], 0, "Holes");
        let page = app.tabs[0].project.pages[0].id;
        app.tabs[0].active_sketches.insert(page, holes);
        app.ribbon.start_command(LINE);
        frame_events(&mut app, &ctx, vec![]);
        assert_eq!(app.draw_tool.as_ref().unwrap().target.sketch_id, holes);
        app.tabs[0].selected_nodes = BTreeSet::from([holes]);
        delete_now(&mut app);
        frame_events(&mut app, &ctx, vec![]);
        let target = app.draw_tool.as_ref().map(|line| line.target.sketch_id);
        assert_ne!(target, Some(holes));
        assert!(app.tabs[0].active_sketch().is_some());
        app.tabs[0].project.validate().unwrap();
    }

    #[derive(Default)]
    struct MemoryStorage(BTreeMap<String, String>);

    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    /// The keys change the interface size, a restart keeps it, and the project stays the same
    /// (spec 017, FR-017 and FR-018).
    #[test]
    fn interface_size_follows_the_keys_and_a_restart() {
        use eframe::App;
        let press = |app: &mut SketchApp, ctx: &egui::Context, key| {
            let event = egui::Event::Key {
                key,
                pressed: true,
                physical_key: None,
                modifiers: egui::Modifiers::COMMAND,
                repeat: false,
            };
            frame_events(app, ctx, vec![event]);
            // egui applies a new size at the start of the subsequent frame.
            frame_events(app, ctx, vec![]);
            frame_events(app, ctx, vec![]);
            // Not from the context: the test gives a fixed window in points.
            (app.interface_size * 100.0).round()
        };
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        assert_eq!(press(&mut app, &ctx, egui::Key::Plus), 110.0);
        assert_eq!(press(&mut app, &ctx, egui::Key::Equals), 120.0);
        assert_eq!(press(&mut app, &ctx, egui::Key::Minus), 110.0);
        assert!((ctx.zoom_factor() - 1.1).abs() < 1e-4);
        assert!(!app.tabs[0].changed());

        let mut storage = MemoryStorage::default();
        app.save(&mut storage);
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, Some(&storage));
        frame_events(&mut app, &ctx, vec![]);
        frame_events(&mut app, &ctx, vec![]);
        assert!((ctx.zoom_factor() - 1.1).abs() < 1e-4);
        assert_eq!(press(&mut app, &ctx, egui::Key::Num0), 100.0);
    }

    /// Each hit area has 28 × 28 points, is in the window and overlaps no other control
    /// (spec 017, SC-002 and SC-004).
    #[test]
    fn hit_areas_are_large_and_separate() {
        use eframe::App;
        for size in [[960.0, 600.0], [1440.0, 900.0]] {
            let wide = cards::LAYERS_WIDTH;
            for (workspace, tab, tool, pages, layers) in [
                (0, 0, None, 1, wide),
                (0, 1, None, 1, wide),
                (1, 0, None, 1, wide),
                (1, 0, Some("SVG"), 1, wide),
                (0, 0, None, 3, wide),
                (0, 0, None, 30, wide),
                (0, 0, None, 30, 240.0),
            ] {
                let ctx = egui::Context::default();
                let mut app = SketchApp::new(&ctx, None);
                app.layers_width = layers;
                while app.tabs[0].project.pages.len() < pages {
                    app.tabs[0].project.add_page();
                }
                // The text selection of a label is not a control.
                ctx.global_style_mut(|s| s.interaction.selectable_labels = false);
                app.ribbon.set_workspace(workspace);
                app.ribbon.set_tab(tab);
                if let Some(tool) = tool {
                    app.ribbon.start_command(tool);
                }
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size.into());
                let mut position = None;
                let mut chevrons = Vec::new();
                // The coordinates show numbers with the pointer on the canvas.
                let canvas = egui::pos2(size[0] / 2.0, size[1] * 0.7);
                for _ in 0..4 {
                    let input = egui::RawInput {
                        events: vec![egui::Event::PointerMoved(canvas)],
                        screen_rect: Some(screen),
                        ..Default::default()
                    };
                    let mut frame = eframe::Frame::_new_kittest();
                    let mut out = ctx.run_ui(input, |ui| app.ui(ui, &mut frame));
                    out.textures_delta.clear();
                    let caret = scene_tree_icons::Role::Caret
                        .texture_at(&ctx, scene_tree_icons::CARET_SIZE)
                        .unwrap()
                        .id();
                    chevrons = out
                        .shapes
                        .iter()
                        .filter_map(|s| match &s.shape {
                            egui::Shape::Mesh(mesh) if mesh.texture_id == caret => {
                                Some(mesh.calc_bounds().center())
                            }
                            _ => None,
                        })
                        .collect();
                    position = out.shapes.iter().find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text().starts_with("X ") => {
                            Some(t.visual_bounding_rect())
                        }
                        _ => None,
                    });
                }
                // The coordinates in the view bar are not a control (defect page-strip-overlap).
                let position = position.unwrap();
                assert!(screen.contains_rect(position), "{position} at {size:?}");
                assert!(position.width() > 80.0, "no numbers in {position}");
                let rects: Vec<Vec<(egui::Rect, egui::Rect)>> = ctx.viewport(|v| {
                    v.prev_pass
                        .widgets
                        .layers()
                        .map(|(_, widgets)| {
                            widgets
                                .iter()
                                .filter(|w| w.sense.senses_click() && w.interact_rect.is_positive())
                                .map(|w| (w.rect, w.interact_rect))
                                .collect()
                        })
                        .collect()
                });
                assert!(rects.iter().flatten().count() > 20);
                for sketch in rects {
                    for (i, (full, a)) in sketch.iter().enumerate() {
                        // The cards and the canvas are not controls of the strip.
                        assert!(
                            !a.intersects(position) || a.width() > 290.0,
                            "{a} covers the coordinates at {size:?} with {pages} pages, {tool:?}"
                        );
                        // The count pill and the row grip have one side of 22 points (FR-009).
                        // The scroll bar and the edge of the Layers card are exceptions.
                        let side = full.width().min(full.height());
                        let edge = (side - T.card_gap).abs() < 0.1 && full.height() > 100.0;
                        if edge || side == ctx.global_style().spacing.scroll.bar_width {
                            continue;
                        }
                        // The mode chevron has a width of 24 points (spec 040, decision 13).
                        let chevron = full.size() == egui::vec2(24., 60.)
                            && chevrons.iter().any(|p| p.distance(full.center()) < 1.);
                        assert!(
                            side >= 27.9 || (side - 22.0).abs() < 0.1 || chevron,
                            "{full} is small at {size:?}, {workspace} {tab}"
                        );
                        assert!(
                            screen.x_range().contains(full.left())
                                && screen.x_range().contains(full.right()),
                            "{full} is outside {size:?}"
                        );
                        assert!(
                            screen.y_range().contains(a.top())
                                && screen.y_range().contains(a.bottom()),
                            "{a} is above or below {size:?}"
                        );
                        // A scroll area cuts the part that is not visible.
                        for (_, b) in &sketch[i + 1..] {
                            let common = a.intersect(*b);
                            let apart = common.width() <= 0.5 || common.height() <= 0.5;
                            let nested =
                                a.expand(0.5).contains_rect(*b) || b.expand(0.5).contains_rect(*a);
                            assert!(apart || nested, "{a} and {b} overlap at {size:?}");
                        }
                    }
                }
            }
        }
    }

    pub(super) fn click(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn svg_shows_the_export_panel_until_the_tool_stops() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let texts = |out: &egui::FullOutput| -> Vec<(String, egui::Pos2)> {
            out.shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some((
                        t.galley.text().to_owned(),
                        t.visual_bounding_rect().center(),
                    )),
                    _ => None,
                })
                .collect()
        };
        let find = |out: &egui::FullOutput, text: &str| {
            texts(out).into_iter().find(|t| t.0 == text).map(|t| t.1)
        };
        let open = |app: &mut SketchApp| {
            app.ribbon.set_workspace(1);
            app.ribbon.start_command(export::SVG);
            frame_events(app, &ctx, vec![]);
            frame_events(app, &ctx, vec![])
        };
        let before = app.tabs[0].project.clone();

        let out = open(&mut app);
        assert!(find(&out, "Export…").is_some());
        let cancel = find(&out, "Cancel").unwrap();
        frame_events(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(cancel), click(cancel, true)],
        );
        frame_events(&mut app, &ctx, vec![click(cancel, false)]);
        assert_eq!(app.ribbon.tool, None);
        let out = frame_events(&mut app, &ctx, vec![]);
        assert_eq!(find(&out, "Export…"), None);

        open(&mut app);
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        assert_eq!(app.ribbon.tool, None);

        open(&mut app);
        app.ribbon.set_workspace(0);
        let out = frame_events(&mut app, &ctx, vec![]);
        assert_eq!(find(&out, "Export…"), None);
        assert_eq!(app.tabs[0].project, before);
        assert!(!app.tabs[0].changed());
    }

    #[test]
    fn selection_and_deselection_keep_the_standard_pointer() {
        for snap in [false, true] {
            let ctx = egui::Context::default();
            let mut app = SketchApp::new(&ctx, None);
            app.tabs[0] = Tab::new(Project::new("Test"));
            app_frame(&mut app, &ctx, None);
            let hit = egui::pos2(640.0, 400.0);
            let empty = egui::pos2(640.0, 450.0);
            app.tabs[0].view.snap_grid = false;
            frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(hit)]);
            let point = app.tabs[0].view.cursor_mm.unwrap();
            app.ribbon.start_command(LINE);
            app.sync_draw_tool();
            app.place_draw_point(Point::new(point.x - 5.0, point.y));
            app.place_draw_point(Point::new(point.x + 5.0, point.y));
            app.stop_tool();
            app.tabs[0].view.snap_grid = snap;

            for (pos, expected) in [(hit, 1), (empty, 0)] {
                let previous = app.tabs[0].selection.len();
                for (events, count) in [
                    (vec![egui::Event::PointerMoved(pos)], previous),
                    (vec![click(pos, true)], previous),
                    (vec![click(pos, false)], expected),
                    (vec![], expected),
                ] {
                    let output = frame_events(&mut app, &ctx, events);
                    assert_eq!(
                        output.platform_output.cursor_icon,
                        egui::CursorIcon::Default
                    );
                    assert_eq!(canvas::tests::cross_count(&output), 0);
                    assert_eq!(app.tabs[0].selection.len(), count);
                }
            }
        }
    }

    #[track_caller]
    fn assert_cursor(output: &egui::FullOutput, tool: Option<&str>, ctx: &egui::Context) {
        let expected = if tool.is_some() {
            egui::CursorIcon::None
        } else {
            egui::CursorIcon::Default
        };
        assert_eq!(output.platform_output.cursor_icon, expected);
        assert_eq!(
            canvas::tests::cross_count(output),
            usize::from(tool.is_some())
        );
        let line = scene_tree_icons::Role::Line.texture(ctx).unwrap().id();
        let centre = canvas::tests::cross_centres(output).next();
        let badges = output.shapes.iter().filter(|shape| {
            matches!(&shape.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == line
                && centre.is_some_and(|p| mesh.calc_bounds().center().distance(p) < 40.0))
        });
        assert_eq!(badges.count(), usize::from(tool == Some(LINE)));
        if tool == Some("Project") {
            let icon = catalogue::CATALOGUE[0].find("Project").unwrap().icon;
            let icon = scene_tree_icons::texture(ctx, icon, scene_tree_icons::SIZE)
                .unwrap()
                .id();
            let centre = centre.unwrap();
            assert_eq!(
                output
                    .shapes
                    .iter()
                    .filter(|shape| {
                        matches!(&shape.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == icon
                    && mesh.calc_bounds().center().distance(centre) < 40.0)
                    })
                    .count(),
                1
            );
        }
    }

    #[test]
    fn cursor_follows_tool_changes_without_pointer_motion() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let pos = egui::pos2(640.0, 400.0);
        app_frame(&mut app, &ctx, None);
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
        app.ribbon.start_command(LINE);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(LINE), &ctx);
        frame_events(&mut app, &ctx, vec![click(pos, true)]);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![click(pos, false)]),
            Some(LINE),
            &ctx,
        );
        let end = pos + egui::vec2(40.0, 30.0);
        frame_events(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(end), click(end, true)],
        );
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![click(end, false)]),
            Some(LINE),
            &ctx,
        );
        assert!(app.tabs[0].changed());
        app.stop_tool();
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);

        app.ribbon.start_command(LINE);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(LINE), &ctx);
        app.ribbon.query = "project".into();
        app.ribbon.focus_search = true;
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![key_event(egui::Key::Enter, true)]),
            None,
            &ctx,
        );
        assert_eq!(app.ribbon.tool, Some("Project"));
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Enter, false)]);
        // The canvas accepts the choice at once (spec 024, FR-001).
        let sketch = sketch_id(&app.tabs[0], 0, "Construction");
        let output = frame_events(&mut app, &ctx, vec![]);
        assert_cursor(&output, Some("Project"), &ctx);
        assert_eq!(canvas::tests::cross_centres(&output).next(), Some(end));
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]),
            None,
            &ctx,
        );
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, false)]);
        app.ribbon.start_command("Project");
        frame_events(&mut app, &ctx, vec![]);
        let Some((_, TreeTool::Project(tool))) = &mut app.tree_tool else {
            panic!("The Project tool must be active.");
        };
        let page = &app.tabs[0].project.pages[0];
        tool.click(page, layers::Item::Node(sketch), layers::Pick::Only, &[]);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some("Project"), &ctx);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![key_event(egui::Key::Enter, true)]),
            None,
            &ctx,
        );
        assert!(app.tree_tool.is_none());
        app.ribbon.start_command(RECTANGLE);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(RECTANGLE), &ctx);
        app.ribbon.start_command(ARC);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(ARC), &ctx);
        app.ribbon.start_command("Polygon");
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some("Polygon"), &ctx);
        for label in [INSERT, "Spline"] {
            app.ribbon.start_command(label);
            assert_eq!(app.ribbon.tool, Some(label));
            assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        }
        app.ribbon.start_command(LINE);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(LINE), &ctx);
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, false)]);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]),
            None,
            &ctx,
        );
    }

    #[test]
    fn controls_and_missing_hover_keep_the_system_cursor() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        app_frame(&mut app, &ctx, None);
        app.ribbon.start_command(LINE);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        app.tabs[0].view.snap_grid = false;
        let gap = egui::pos2(60.0, 700.0);
        let card = egui::pos2(70.0, 270.0);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(gap)]),
            Some(LINE),
            &ctx,
        );
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(card)]),
            None,
            &ctx,
        );
        let pos = egui::pos2(640.0, 550.0);
        frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
        let popup = egui::Id::unique("cursor test popup");
        egui::Popup::open_id(&ctx, popup);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        egui::Popup::close_all(&ctx);
        app.about_open = true;
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        app.about_open = false;
        app.modal = Some(Modal::Info("Test".to_owned()));
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]),
            None,
            &ctx,
        );
        assert!(app.modal.is_none());
        // The modal backdrop owns the pointer until egui clears its layer.
        frame_events(&mut app, &ctx, vec![]);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(LINE), &ctx);
        app.ribbon.focus_search = true;
        frame_events(&mut app, &ctx, vec![]);
        assert!(!app.ribbon.search_open());
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![egui::Event::Text("segment".into())]),
            None,
            &ctx,
        );
        assert!(app.ribbon.search_open());
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, false)]);
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]),
            None,
            &ctx,
        );
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(LINE), &ctx);
    }

    #[test]
    fn cursor_requires_approval_to_start_line_on_a_hidden_sketch() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let target = app.draw_target().unwrap();
        let sketch = app.tabs[0].project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap();
        sketch.visible = false;
        sketch.locked = true;
        app_frame(&mut app, &ctx, None);
        let pos = egui::pos2(640.0, 550.0);
        app.ribbon.start_command(LINE);
        assert!(app.ribbon.tool.is_none());
        assert_cursor(
            &frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]),
            None,
            &ctx,
        );

        app.tabs[0].project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap()
            .locked = false;
        app_frame(&mut app, &ctx, None);
        app.ribbon.start_command(LINE);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), None, &ctx);
        assert!(
            matches!(app.modal.take(), Some(Modal::ShowSketch(pending, _)) if pending == target)
        );
        app.show_draw_target(target, DrawKind::Line);
        assert_cursor(&frame_events(&mut app, &ctx, vec![]), Some(LINE), &ctx);
    }

    #[test]
    fn snap_centre_under_a_card_leaves_the_system_pointer_visible() {
        // The row of the page tabs, and the panel.
        for y in [271.0, 304.0] {
            let ctx = egui::Context::default();
            let mut app = plate_app(&ctx, None);
            app_frame(&mut app, &ctx, None);
            let card = egui::pos2(70.0, y);
            // To the right of the hit area of the card edge.
            let gap = egui::pos2(297.0, y);
            app.tabs[0].view.snap_grid = false;
            app.ribbon.start_command(LINE);
            let pos = egui::pos2(300.0, y);
            let output = frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)]);
            assert_cursor(&output, Some(LINE), &ctx);
            let view = &mut app.tabs[0].view;
            let raw = view.cursor_mm.unwrap();
            let delta = card - pos;
            view.center -= egui::vec2(
                raw.x as f32 + delta.x / view.zoom,
                raw.y as f32 - delta.y / view.zoom,
            );
            view.grid_mm = 1000.0;
            view.snap_grid = true;
            assert_cursor(
                &frame_events(&mut app, &ctx, vec![egui::Event::PointerMoved(gap)]),
                None,
                &ctx,
            );
            assert_eq!(app.tabs[0].view.cursor_mm, Some(Point::default()));
        }
    }

    #[test]
    fn escape_dismisses_show_without_a_visibility_change() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let target = app.draw_target().unwrap();
        app.tabs[0].project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap()
            .visible = false;
        let before = app.tabs[0].project.clone();
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        assert!(matches!(app.modal, Some(Modal::ShowSketch(..))));
        app_frame(&mut app, &ctx, None);
        app_frame(&mut app, &ctx, Some((egui::Key::Escape, true)));
        assert!(app.modal.is_none());
        assert!(app.draw_tool.is_none());
        assert_eq!(app.tabs[0].project, before);
    }

    #[test]
    fn show_requires_the_original_target_and_can_be_cancelled() {
        let mut app = plate_app(&egui::Context::default(), None);
        let target = app.draw_target().unwrap();
        let sketch = app.tabs[0].project.pages[0]
            .sketch_mut(target.sketch_id)
            .unwrap();
        sketch.visible = false;
        let before = app.tabs[0].project.clone();
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        assert!(app.draw_tool.is_none());
        assert!(app.ribbon.tool.is_none());
        assert!(matches!(app.modal, Some(Modal::ShowSketch(t, _)) if t == target));
        app.modal.take();
        assert_eq!(app.tabs[0].project, before);
        app.activate_project(1);
        app.show_draw_target(target, DrawKind::Line);
        assert_eq!(app.tabs[0].project, before);
        app.activate_project(0);
        app.show_draw_target(target, DrawKind::Line);
        assert!(app.draw_tool.is_some());
        assert_eq!(app.ribbon.tool, Some(LINE));
        app.stop_draw(None);
        assert!(
            app.tabs[0].project.pages[0]
                .sketch(target.sketch_id)
                .unwrap()
                .visible
        );
        assert_eq!(app.tabs[0].project.ids, before.ids);
    }

    #[test]
    fn draw_tool_drops_stale_points_and_preserves_a_replacement_tool() {
        let mut app = SketchApp::new(&egui::Context::default(), None);
        let first = Point::default();
        let second = Point::new(1.0, 2.0);
        for label in [LINE, RECTANGLE, ARC, "Polygon"] {
            for change in [
                "sketch", "page", "project", "tool", "hide", "lock", "delete",
            ] {
                app.activate_project(0);
                app.tabs[0] = Tab::new(Project::sample("Test"));
                app.ribbon.start_command(label);
                app.sync_draw_tool();
                app.place_draw_point(first);
                let target = app.draw_target().unwrap();
                let page = &mut app.tabs[0].project.pages[0];
                match change {
                    "page" => app.tabs[0].show_page(1),
                    "sketch" => {
                        let other = page.sketches()[1].sketch.id;
                        app.tabs[0].active_sketches.insert(target.page_id, other);
                    }
                    "project" => app.activate_project(1),
                    "tool" => app.ribbon.start_command("Spline"),
                    "hide" => page.sketch_mut(target.sketch_id).unwrap().visible = false,
                    "lock" => page.sketch_mut(target.sketch_id).unwrap().locked = true,
                    "delete" => page.delete_sketch(target.sketch_id).unwrap(),
                    _ => panic!(),
                }
                let before = app.tabs[app.active].project.clone();
                app.place_draw_point(second);
                assert!(app.draw_tool.is_none());
                assert_eq!(app.tabs[app.active].project, before);
                assert_eq!(app.ribbon.tool, (change == "tool").then_some("Spline"));
                if matches!(change, "hide" | "lock" | "delete") {
                    assert!(app.ribbon.notice.is_some());
                }
            }
        }
    }
    #[test]
    fn line_survives_an_earlier_close_and_stops_before_tab_replacement() {
        let mut app = SketchApp::new(&egui::Context::default(), None);
        app.activate_project(1);
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        app.place_draw_point(Point::default());
        let target = app.draw_target().unwrap();
        app.request_close(0);
        assert_eq!(app.draw_target(), Some(DrawTarget { tab: 0, ..target }));
        assert_eq!(
            app.draw_tool.as_ref().unwrap().target,
            app.draw_target().unwrap()
        );
        app.close_project(1);
        app.close_project(0);
        assert_eq!(app.active, 0);
        assert!(app.draw_tool.is_none());
        let before = app.tabs[0].project.clone();
        app.place_draw_point(Point::new(1.0, 2.0));
        assert_eq!(app.tabs[0].project, before);

        app.tabs = vec![Tab::new(Project::new("One")), Tab::new(Project::new("Two"))];
        let first = app.draw_target().unwrap();
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        app.place_draw_point(Point::default());
        app.close_project(0);
        assert_eq!(app.draw_target(), Some(first));
        app.place_draw_point(Point::new(1.0, 2.0));
        assert!(!app.tabs[0].changed());
        assert!(app.draw_tool.is_none());
    }

    #[test]
    fn line_preserves_selection_and_changes_the_project_only_on_commit() {
        let mut app = plate_app(&egui::Context::default(), None);
        let sketch = app.tabs[0].active_sketch().unwrap();
        let element = app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry
            .elements[0]
            .id;
        let selection = vec![ElementRef { sketch, element }];
        app.tabs[0].selection = selection.clone();
        let a = Point::new(-6.0, 4.0);
        let b = Point::new(9.0, 11.0);
        let saved = sketchanova_io::to_json(&app.tabs[0].project).unwrap();
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        app.place_draw_point(a);
        assert_eq!(app.tabs[0].selection, selection);
        assert!(!app.tabs[0].changed());
        assert_eq!(
            sketchanova_io::to_json(&app.tabs[0].project).unwrap(),
            saved
        );
        app.place_draw_point(b);
        assert!(app.tabs[0].changed());
        assert_eq!(app.tabs[0].selection, selection);
        // Line stays active, and the next line starts at the end of the last line (spec 029).
        let next = app.draw_tool.as_ref().unwrap();
        assert_eq!(next.preview(a), Some([b, a]));
        assert_eq!(app.ribbon.tool, Some(LINE));
        app.stop_tool();
        assert!(app.draw_tool.is_none());
        assert_eq!(app.ribbon.tool, None);
    }

    #[test]
    fn a_failed_line_keeps_the_project_and_the_tool() {
        let mut app = SketchApp::new(&egui::Context::default(), None);
        app.tabs[0] = Tab::new(Project::new("Test"));
        app.tabs[0].project.ids.next = u64::MAX;
        let before = app.tabs[0].project.clone();
        app.ribbon.start_command(LINE);
        app.sync_draw_tool();
        app.place_draw_point(Point::default());
        app.place_draw_point(Point::new(1.0, 2.0));
        assert_eq!(app.tabs[0].project, before);
        assert!(app.draw_tool.is_some());
        assert_eq!(
            app.ribbon.notice.as_deref(),
            Some("The project has no space for three new IDs.")
        );
        // The first point stays. The next good line removes the message.
        app.tabs[0].project.ids.next = 100;
        app.place_draw_point(Point::new(1.0, 2.0));
        assert_ne!(app.tabs[0].project, before);
        assert_eq!(app.ribbon.notice, None);
    }

    use super::*;

    /// The id of the sketch `name` of page `page`.
    fn sketch_id(tab: &Tab, page: usize, name: &str) -> Id {
        tab.project.pages[page]
            .sketches()
            .iter()
            .find(|v| v.sketch.name == name)
            .unwrap()
            .sketch
            .id
    }

    #[test]
    fn copy_then_paste_two_times_gives_two_copies_and_a_locked_sketch_refuses() {
        let mut tab = Tab::new(Project::sample("t"));
        let holes = sketch_id(&tab, 0, "Holes");
        let geometry = &tab.project.pages[0].sketch(holes).unwrap().geometry;
        tab.selection = geometry
            .elements
            .iter()
            .map(|e| ElementRef {
                sketch: holes,
                element: e.id,
            })
            .collect();
        let text = copy_text(&tab).unwrap();
        let copy = sketchanova_io::geometry_from_text(&text).unwrap().unwrap();
        // The projected edge does not come along (FR-028).
        assert_eq!(copy.elements.len(), 4);

        tab.show_page(1);
        let mark = sketch_id(&tab, 1, "Mark");
        tab.active_sketches.insert(tab.project.pages[1].id, mark);
        let before = tab.project.pages[1]
            .sketch(mark)
            .unwrap()
            .geometry
            .elements
            .len();
        paste_into(&mut tab, &copy).unwrap();
        let first = tab.selection.clone();
        paste_into(&mut tab, &copy).unwrap();
        assert_eq!(first.len(), 4);
        assert!(first.iter().all(|r| !tab.selection.contains(r)));
        let after = &tab.project.pages[1].sketch(mark).unwrap().geometry;
        assert_eq!(after.elements.len(), before + 8);
        assert_eq!(tab.project.validate(), Ok(()));

        tab.project.pages[1].sketch_mut(mark).unwrap().locked = true;
        let locked = tab.project.clone();
        assert_eq!(paste_into(&mut tab, &copy), Err(SketchError::LockedSketch));
        assert_eq!(tab.project, locked);
    }

    #[test]
    fn lock_reason_for_each_state() {
        use Guarded::*;
        let stop = Some("Stop the active tool first.");
        let locked = Some("The active sketch is locked.");
        let p = Some(ToolKind::Project);
        assert_eq!(lock_reason(None, false, SketchTool), None);
        assert_eq!(lock_reason(p, true, SketchTool), locked);
        assert_eq!(lock_reason(None, false, TreeChange), None);
        assert_eq!(lock_reason(p, false, TreeChange), stop);
        assert_eq!(lock_reason(p, false, PageChange), stop);
        assert_eq!(lock_reason(p, false, OtherPage), stop);
        assert_eq!(lock_reason(None, true, OtherPage), None);
    }

    #[test]
    fn a_projection_goes_away_only_for_one_projected_element() {
        let mut tab = Tab::new(Project::sample("t"));
        let page = &tab.project.pages[0];
        let refs: Vec<ElementRef> = page
            .sketches()
            .iter()
            .flat_map(|v| {
                v.sketch.geometry.elements.iter().map(|e| ElementRef {
                    sketch: v.sketch.id,
                    element: e.id,
                })
            })
            .collect();
        let projected = *refs
            .iter()
            .find(|&&r| page.element(r).is_some_and(|(_, e)| e.link.is_some()))
            .unwrap();
        let plain = refs[0];
        tab.selection = vec![projected];
        let link = page.element(projected).and_then(|(_, e)| e.link).unwrap();
        assert_eq!(selected_projection(&tab), Some((projected.sketch, link)));
        tab.selection = vec![plain];
        assert!(selected_projection(&tab).is_none());
        tab.selection = vec![projected, plain];
        assert!(selected_projection(&tab).is_none());
    }

    #[test]
    fn page_after_delete_picks_next_then_previous() {
        // The current page is deleted: the next page, else the previous one.
        assert_eq!(page_after_delete(1, 1, 3), 1);
        assert_eq!(page_after_delete(2, 2, 3), 1);
        // A different page is deleted: the current page stays the same page.
        assert_eq!(page_after_delete(2, 0, 3), 1);
        assert_eq!(page_after_delete(0, 2, 3), 0);
    }

    #[test]
    fn delete_page_lock_for_each_state() {
        assert_eq!(
            delete_page_lock(1, None),
            Some("A project must have one or more pages.")
        );
        assert_eq!(delete_page_lock(2, None), None);
        assert_eq!(
            delete_page_lock(2, Some(ToolKind::Project)),
            Some("Stop the active tool first.")
        );
    }

    #[test]
    fn changed_follows_the_saved_copy() {
        let mut tab = Tab::new(Project::sample("t"));
        assert!(!tab.changed());
        tab.project.pages[0].name.push('x');
        assert!(tab.changed());
        tab.saved = tab.project.clone();
        assert!(!tab.changed());
    }

    #[test]
    fn save_path_gets_the_extension_once() {
        let p = PathBuf::from;
        // The table "File names" of specification 018, the name that the user types.
        for (typed, result) in [
            ("/a/Part", "/a/Part.sketchanova"),
            ("/a/Part.sketchcraft", "/a/Part.sketchcraft"),
            ("/a/Part.v2", "/a/Part.v2.sketchanova"),
            ("/a/Part.SketchaNova", "/a/Part.SketchaNova"),
            ("/a/Part.SKETCHCRAFT", "/a/Part.SKETCHCRAFT"),
            ("/a/Part.sketchanova", "/a/Part.sketchanova"),
        ] {
            assert_eq!(project_path(p(typed)), p(result), "{typed}");
        }
        assert_eq!(with_extension(p("/a/b.SVG"), "svg"), p("/a/b.SVG"));
    }

    #[test]
    fn save_as_proposes_the_name_with_the_new_extension() {
        let mut tab = Tab::new(Project::sample("Plate"));
        assert_eq!(proposed_file_name(&tab), "Plate.sketchanova");
        for (path, proposed) in [
            ("/a/Part.sketchcraft", "Part.sketchanova"),
            ("/a/Part.sketchanova", "Part.sketchanova"),
            ("/a/Part.v2.sketchcraft", "Part.v2.sketchanova"),
        ] {
            tab.path = Some(PathBuf::from(path));
            assert_eq!(proposed_file_name(&tab), proposed);
        }
        assert_eq!(FILE_FILTER.1, ["sketchanova", "sketchcraft"]);
    }

    #[test]
    fn an_added_extension_does_not_replace_a_file_without_a_question() {
        let dir = std::env::temp_dir().join(format!("sketchanova-ask-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let existing = dir.join("Part.sketchanova");
        std::fs::write(&existing, "old").unwrap();
        // The application adds the extension: the window opens again with the full name.
        let mut windows = Vec::new();
        let path = export::ask_new_path(project_path, |again| {
            windows.push(again.map(std::path::Path::to_path_buf));
            Some(again.map_or_else(|| dir.join("Part"), std::path::Path::to_path_buf))
        });
        assert_eq!(path, Some(existing.clone()));
        assert_eq!(windows, [None, Some(existing.clone())]);
        // The user cancels the second window.
        let cancelled = export::ask_new_path(project_path, |again| {
            again.is_none().then(|| dir.join("Part"))
        });
        assert_eq!(cancelled, None);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.join("missing"), dir.join("Link.sketchanova")).unwrap();
            let link = export::ask_new_path(project_path, |again| {
                again.is_none().then(|| dir.join("Link"))
            });
            assert_eq!(link, None, "a link to a missing file needs a question");
        }
        // The system asked already if the user typed the full name. A new file needs no question.
        for typed in [existing, dir.join("New")] {
            let mut count = 0;
            let path = export::ask_new_path(project_path, |_| {
                count += 1;
                Some(typed.clone())
            });
            assert_eq!(path, Some(project_path(typed.clone())));
            assert_eq!(count, 1);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_writes_an_old_file_to_the_same_path() {
        let dir = std::env::temp_dir().join(format!("sketchanova-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Part.sketchcraft");
        std::fs::write(&file, "old").unwrap();
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0].path = Some(file.clone());
        assert!(matches!(app.save_tab(0, false), Ok(true)));
        let opened = sketchanova_io::open(&file).unwrap();
        assert_eq!(opened.project, app.tabs[0].project);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn shift_click_adds_and_removes() {
        let r = |n| ElementRef {
            sketch: Id(1),
            element: Id(n),
        };
        let mut sel = Vec::new();
        select(&mut sel, Some(r(1)), false);
        select(&mut sel, Some(r(2)), true);
        assert_eq!(sel, vec![r(1), r(2)]);
        select(&mut sel, Some(r(1)), true);
        assert_eq!(sel, vec![r(2)]);
        select(&mut sel, None, true);
        assert_eq!(sel, vec![r(2)]);
        select(&mut sel, None, false);
        assert!(sel.is_empty());
    }

    /// The centres of the images in `output` that use the texture of `role`.
    fn role_images(
        output: &egui::FullOutput,
        ctx: &egui::Context,
        role: scene_tree_icons::Role,
    ) -> Vec<egui::Pos2> {
        let id = role.texture(ctx).map(|handle| handle.id());
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == id => {
                    Some(mesh.calc_bounds().center())
                }
                _ => None,
            })
            .collect()
    }

    /// Moves the pointer to `pos` and returns the output of the last of three frames.
    fn hover_at(app: &mut SketchApp, ctx: &egui::Context, pos: egui::Pos2) -> egui::FullOutput {
        frame_events(app, ctx, vec![egui::Event::PointerMoved(pos)]);
        frame_events(app, ctx, vec![]);
        frame_events(app, ctx, vec![])
    }

    /// The meshes of the size of a hand.
    fn hand_images(output: &egui::FullOutput) -> Vec<&egui::epaint::Mesh> {
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Mesh(mesh)
                    if (mesh.calc_bounds().width() - 20.0).abs() < 0.01
                        && (mesh.calc_bounds().height() - 20.0).abs() < 0.01 =>
                {
                    Some(mesh.as_ref())
                }
                _ => None,
            })
            .collect()
    }

    /// A pointer on the grab area of the lowest Layers row.
    fn grab_pos(app: &mut SketchApp, ctx: &egui::Context) -> egui::Pos2 {
        frame_events(app, ctx, vec![]);
        let output = frame_events(app, ctx, vec![]);
        role_images(&output, ctx, scene_tree_icons::Role::Grip)
            .into_iter()
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .expect("a grip icon")
    }

    #[test]
    fn hand_cursor_replaces_the_system_hand() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let pos = grab_pos(&mut app, &ctx);
        let output = hover_at(&mut app, &ctx, pos);
        assert_eq!(output.platform_output.cursor_icon, egui::CursorIcon::None);
        assert_eq!(hand_images(&output).len(), 2);
    }

    #[test]
    fn default_cursor_stays_the_system_arrow() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let output = hover_at(&mut app, &ctx, egui::pos2(640.0, 4.0));
        assert_eq!(
            output.platform_output.cursor_icon,
            egui::CursorIcon::Default
        );
        assert!(hand_images(&output).is_empty());
    }

    #[test]
    fn new_app_uses_the_fallback_pointer_colours() {
        let ctx = egui::Context::default();
        let app = SketchApp::new(&ctx, None);
        assert_eq!(app.pointer_colours, hand_cursor::PointerColours::default());
    }

    #[test]
    fn hand_uses_the_pointer_colours() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let green = egui::Color32::from_rgb(0, 255, 0);
        app.pointer_colours.fill = green;
        let pos = grab_pos(&mut app, &ctx);
        let output = hover_at(&mut app, &ctx, pos);
        let hands = hand_images(&output);
        assert_eq!(hands.len(), 2);
        assert_eq!(hands[0].vertices[0].color, green);
        assert_eq!(hands[1].vertices[0].color, app.pointer_colours.outline);
    }

    #[test]
    fn tab_edge_follows_the_active_project_without_system_fonts() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0].project.name = "Gehäuse – Lüftungsöffnung".into();
        for active in [0, 1, 2] {
            app.activate_project(active);
            let out = frame_events(&mut app, &ctx, vec![]);
            let close = role_images(&out, &ctx, scene_tree_icons::Role::Close);
            let edges: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Vec(parts) => parts.iter().find_map(|p| match p {
                        egui::Shape::Rect(r) if r.fill == T.selection_edge => Some(r.rect),
                        _ => None,
                    }),
                    _ => None,
                })
                .collect();
            assert_eq!(edges.len(), 1);
            assert_eq!(edges[0].height(), 2.);
            assert!(edges[0].x_range().contains(close[active].x));
            assert!(out.shapes.iter().any(|entry|matches!(&entry.shape,egui::Shape::Text(t)
                if t.galley.text()=="Gehäuse – Lüftungsöffnung ●" && t.galley.job.sections[0].format.font_id==theme::display(13.))));
        }
    }

    #[test]
    fn tab_bar_shows_icons_not_text_glyphs() {
        use scene_tree_icons::Role;
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        let output = frame_events(&mut app, &ctx, vec![]);
        let close = role_images(&output, &ctx, Role::Close);
        let add = role_images(&output, &ctx, Role::Add);
        assert_eq!(close.len(), app.tabs.len());
        assert!(!add.is_empty());
        let in_bar = |pos: egui::Pos2| (pos.y - close[0].y).abs() < 6.0;
        for shape in &output.shapes {
            if let egui::Shape::Text(text) = &shape.shape {
                let centre = text.pos + text.galley.size() / 2.0;
                assert!(
                    !(in_bar(centre) && matches!(text.galley.text(), "+" | "×")),
                    "text glyph in the tab bar"
                );
            }
        }
    }

    #[test]
    fn tree_drag_clears_on_page_switch_and_escape_beats_active_line() {
        let ctx = egui::Context::default();
        let mut app = plate_app(&ctx, None);
        let page_id = app.tabs[0].project.pages[0].id;
        let outline = sketch_id(&app.tabs[0], 0, "Outline");
        app.tabs[0].tree_drag = Some(layers::TreeDrag {
            page: page_id,
            depth: 0,
            start: egui::Pos2::ZERO,
            item: layers::DragItem::Sketch(outline),
            target: None,
        });
        app.tabs[0].show_page(1);
        assert!(app.tabs[0].tree_drag.is_none());
        app.tabs[0].show_page(0);

        // With both an active Line tool and an active layer_drag, Esc cancels layer_drag first.
        app.ribbon.tool = Some(LINE);
        app.sync_draw_tool();
        assert!(app.draw_tool.is_some());
        app.tabs[0].tree_drag = Some(layers::TreeDrag {
            page: page_id,
            depth: 0,
            start: egui::Pos2::ZERO,
            item: layers::DragItem::Sketch(outline),
            target: None,
        });
        let before = app.tabs[0].project.clone();
        let esc = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut out = ctx.run_ui(esc, |ui| {
            let drag_cancelled = app
                .tabs
                .get_mut(app.active)
                .filter(|tab| tab.tree_drag.is_some())
                .is_some_and(|tab| {
                    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                        tab.tree_drag = None;
                        true
                    } else {
                        false
                    }
                });
            assert!(drag_cancelled);
            // Escape is now consumed, so neither ribbon nor line tool sees it on this frame.
            assert!(!ui.input(|i| i.key_pressed(egui::Key::Escape)));
        });
        out.textures_delta.clear();
        assert!(app.tabs[0].tree_drag.is_none());
        assert_eq!(app.ribbon.tool, Some(LINE));
        assert!(app.draw_tool.is_some());
        assert_eq!(app.tabs[0].project, before);
        assert!(!app.tabs[0].changed());
    }

    /// An app with a control point drag in tab 0. The page has one change that the drag made.
    fn app_with_control_drag(ctx: &egui::Context) -> (SketchApp, sketchanova_doc::Page) {
        let mut app = plate_app(ctx, None);
        let tab = &mut app.tabs[0];
        let before = tab.project.pages[0].clone();
        let sketch = tab.active_sketch().unwrap();
        let element = before.sketch(sketch).unwrap().geometry.elements[0].id;
        let target = ElementRef { sketch, element };
        let key = before
            .sketch(sketch)
            .unwrap()
            .geometry
            .control_points(element)[0]
            .key;
        tab.control_drag = Some(control::ControlDrag {
            page: 0,
            sketch,
            grab: control::Grab::Point(target, key),
            press: egui::Pos2::ZERO,
            started: true,
            before: before.clone(),
            tool: None,
        });
        tab.project.pages[0].name.push('x');
        assert!(tab.changed());
        (app, before)
    }

    /// Spec 038, FR-008: discard a command that arrives during a control point drag.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_control_drag_discards_the_system_menu_command() {
        let ctx = egui::Context::default();
        let (mut app, _) = menu_app(&ctx);
        app.set_main_menu(&ctx, settings::MainMenuMode::System);
        let (drag, _) = app_with_control_drag(&ctx);
        app.tabs = drag.tabs;
        let count = app.tabs.len();
        let menu = app.active_menu.as_ref().unwrap();
        let id = menu.id(menu_bar::MenuAction::NewProject);
        assert!(!id.is_empty());
        menu.pending.lock().unwrap().push_back(id);
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs.len(), count);
        assert!(!app.active_menu.as_ref().unwrap().has_pending());
        app.tabs[0].control_drag = None;
        app_frame(&mut app, &ctx, None);
        assert_eq!(app.tabs.len(), count);
        select_item(&mut app, &ctx, menu_bar::MenuAction::NewProject);
        assert_eq!(app.tabs.len(), count + 1);
    }

    #[test]
    fn esc_cancels_the_control_drag_and_restores_the_change_status() {
        let ctx = egui::Context::default();
        let (mut app, before) = app_with_control_drag(&ctx);
        app.ribbon.start_command("Circle");
        assert_eq!(app.ribbon.tool, Some("Circle"));
        // The drag started with this tool active.
        app.tabs[0].control_drag.as_mut().unwrap().tool = Some("Circle");
        frame_events(&mut app, &ctx, vec![key_event(egui::Key::Escape, true)]);
        assert!(app.tabs[0].control_drag.is_none());
        assert_eq!(app.tabs[0].project.pages[0], before);
        assert!(!app.tabs[0].changed());
        // Esc did not also stop the tool in that frame.
        assert_eq!(app.ribbon.tool, Some("Circle"));
    }

    #[test]
    fn page_tab_and_tool_changes_cancel_the_control_drag() {
        let ctx = egui::Context::default();
        let cancelled = |app: &SketchApp, before: &sketchanova_doc::Page, why: &str| {
            assert!(app.tabs[0].control_drag.is_none(), "{why}");
            assert_eq!(&app.tabs[0].project.pages[0], before, "{why}");
            assert!(!app.tabs[0].changed(), "{why}");
        };

        let (mut app, before) = app_with_control_drag(&ctx);
        app.tabs[0].show_page(1);
        cancelled(&app, &before, "page change");

        let (mut app, before) = app_with_control_drag(&ctx);
        app.activate_project(1);
        cancelled(&app, &before, "tab change");

        let (mut app, before) = app_with_control_drag(&ctx);
        app.ribbon.start_command(LINE);
        frame_events(&mut app, &ctx, vec![]);
        assert!(app.draw_tool.is_some());
        cancelled(&app, &before, "tool start");

        // A tool without canvas input also cancels (FR-023).
        let (mut app, before) = app_with_control_drag(&ctx);
        app.ribbon.start_command("Circle");
        frame_events(&mut app, &ctx, vec![]);
        cancelled(&app, &before, "tool start without canvas input");

        let (mut app, before) = app_with_control_drag(&ctx);
        let tab = &mut app.tabs[0];
        let other = sketch_id(tab, 0, "Holes");
        let page = tab.project.pages[0].id;
        tab.active_sketches.insert(page, other);
        frame_events(&mut app, &ctx, vec![]);
        cancelled(&app, &before, "active sketch change");

        let (mut app, before) = app_with_control_drag(&ctx);
        app.about_open = true;
        frame_events(&mut app, &ctx, vec![]);
        cancelled(&app, &before, "blocked canvas");
    }

    #[test]
    fn paste_and_delete_are_skipped_during_a_control_drag() {
        let ctx = egui::Context::default();
        let (mut app, _) = app_with_control_drag(&ctx);
        let drag = app.tabs[0].control_drag.as_ref().unwrap();
        let control::Grab::Point(target, _) = drag.grab else {
            panic!("a control point drag");
        };
        app.tabs[0].selection = vec![target];
        let text = copy_text(&app.tabs[0]).unwrap();
        // The drag itself moves a point, so compare the elements.
        let elements = |app: &SketchApp| {
            let geometry = &app.tabs[0].project.pages[0].sketches()[0].sketch.geometry;
            geometry.elements.clone()
        };
        let before = elements(&app);
        // The button is down during a drag.
        let mut events = click_events(egui::pos2(640.0, 700.0), true);
        events.push(egui::Event::Paste(text));
        events.push(key_event(egui::Key::Delete, true));
        frame_events(&mut app, &ctx, events);
        assert!(app.modal.is_none());
        assert!(app.tabs[0].control_drag.is_some());
        assert_eq!(elements(&app), before);
        assert_eq!(app.tabs[0].selection, vec![target]);
    }

    /// Spec 031, FR-011: one circle is a profile already, and two circles can be a ring.
    #[test]
    fn create_profile_needs_two_closed_shapes() {
        let mut project = Project::new("Ring");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let Project { pages, ids, .. } = &mut project;
        let g = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let circles = [9.0, 4.0].map(|r| g.add_circle(ids, Point::default(), r).unwrap());
        let line = g.add_line(ids, Point::default(), Point::new(1.0, 0.0));
        let line = line.unwrap();
        let mut tab = Tab::new(project);
        for (ids, permitted) in [
            (vec![circles[0]], false),
            (circles.to_vec(), true),
            (vec![line], true),
        ] {
            tab.selection = ids
                .into_iter()
                .map(|element| ElementRef { sketch, element })
                .collect();
            let actions = actions(&tab.project.pages[0], &tab.selection);
            let refused = actions
                .refused
                .iter()
                .find(|r| r.0 == catalogue::CREATE_PROFILE);
            assert_eq!(refused.is_none(), permitted);
            assert!(refused.is_none_or(|r| r.1.contains("closed already")));
            let shown = actions.menu.contains(&catalogue::CREATE_PROFILE);
            assert_eq!(shown, permitted);
        }
    }

    #[test]
    fn arc_placement_records_one_step_makes_automatic_profiles_and_asks_for_open_profiles() {
        let ctx = egui::Context::default();
        let mut app = SketchApp::new(&ctx, None);
        app.tabs[0] = Tab::new(Project::new("Slot"));
        app.settings.auto_profile = true;
        app.settings.connect_points = true;
        let sketch = app.tabs[0].active_sketch().unwrap();
        app.ribbon.start_command(LINE);
        app_frame(&mut app, &ctx, None);
        draw_to(&mut app, &ctx, sketch, Point::new(0.0, 0.0));
        draw_to(&mut app, &ctx, sketch, Point::new(40.0, 0.0));
        app.draw_tool.as_mut().unwrap().end_series();
        draw_to(&mut app, &ctx, sketch, Point::new(0.0, 20.0));
        draw_to(&mut app, &ctx, sketch, Point::new(40.0, 20.0));

        app.ribbon.start_command(ARC);
        app_frame(&mut app, &ctx, None);
        draw_to(&mut app, &ctx, sketch, Point::new(40.0, 0.0));
        draw_to(&mut app, &ctx, sketch, Point::new(40.0, 20.0));
        draw_to(&mut app, &ctx, sketch, Point::new(50.0, 10.0));
        assert_eq!(app.step_names()[0], Some(ARC));
        assert_eq!(app.ribbon.tool, Some(ARC));

        app.ribbon
            .set_mode(crate::draw_tool::ARC, ArcMode::FromCentre.name());
        app_frame(&mut app, &ctx, None);
        draw_to(&mut app, &ctx, sketch, Point::new(0.0, 10.0));
        draw_to(&mut app, &ctx, sketch, Point::new(0.0, 20.0));
        draw_to(&mut app, &ctx, sketch, Point::new(0.0, 0.0));
        assert!(app.modal.is_none());
        let g = &app.tabs[0].project.pages[0]
            .sketch(sketch)
            .unwrap()
            .geometry;
        let profiles: Vec<_> = g.elements.iter().filter(|e| e.is_composed()).collect();
        assert_eq!(profiles.len(), 1);
        assert!(g.loops(profiles[0].members()).is_closed());

        // An open profile asks before an arc closes it, and the tool stays active.
        let (mut app, profile, [a, _, c]) = open_angle(&ctx, false);
        app.ribbon.start_command(ARC);
        app_frame(&mut app, &ctx, None);
        draw_to(&mut app, &ctx, profile.sketch, c);
        draw_to(&mut app, &ctx, profile.sketch, a);
        draw_to(&mut app, &ctx, profile.sketch, Point::new(120.0, 130.0));
        assert!(matches!(app.modal, Some(Modal::CloseProfile(_))));
        choose_dialog(&mut app, &ctx, "Close Profile");
        assert_eq!(app.ribbon.tool, Some(ARC));
        assert!(app.draw_tool.is_some());
        let (s, p) = app.tabs[0].project.pages[0].element(profile).unwrap();
        assert!(s.geometry.loops(p.members()).is_closed());
    }
}
