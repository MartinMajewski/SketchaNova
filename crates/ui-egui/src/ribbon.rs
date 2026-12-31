//! The ribbon: the tabs of the current workspace, their categories and the promoted commands.
//! The commands come from `catalogue.rs`. Placeholder commands only become the active tool.
use crate::catalogue::{CATALOGUE, Category, Command, Context, Kind, RibbonTab, Status, Workspace};
use crate::scene_tree_icons as icons;
use crate::search::{Hit, search};
use crate::theme::DARK as T;
use egui::{RichText, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The maximum number of promoted commands in a category (FR-006).
const MAX_PROMOTED: usize = 4;
/// The maximum number of search results in the result card.
const MAX_HITS: usize = 8;

/// The ribbon settings that the application keeps after a restart (FR-006, FR-002).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RibbonPrefs {
    pub workspace: String,
    pub modes: BTreeMap<String, String>,
    pub polygon_sides: i32,
    /// Workspace name → name of the last open fixed tab.
    pub last_tab: BTreeMap<String, String>,
    /// "Workspace/Tab/Category" → promoted labels, oldest pin first.
    pub pins: BTreeMap<String, Vec<String>>,
}

impl Default for RibbonPrefs {
    fn default() -> Self {
        Self {
            workspace: String::new(),
            modes: BTreeMap::new(),
            polygon_sides: 6,
            last_tab: BTreeMap::new(),
            pins: BTreeMap::new(),
        }
    }
}

pub struct RibbonState {
    pub workspace: usize,
    /// The last open fixed tab of each workspace (an index into `Workspace::tabs`).
    pub tab: Vec<usize>,
    pub context: Option<Context>,
    /// True when the contextual tab is open. A click on a fixed tab sets it to false.
    on_context: bool,
    /// The active tool. `None` = the selection state.
    pub tool: Option<&'static str>,
    /// The active sketch is locked: the Sketch tab commands are disabled (spec 004, FR-069).
    pub sketch_locked: bool,
    pub restart_draw: bool,
    pub prefs: RibbonPrefs,
    /// A message for the user, for example after a fifth pin.
    pub notice: Option<String>,
    pub(super) warning: Option<crate::constraint_marks::Warning>,
    /// The refusal causes that were dark at the pointer press that closed their warning.
    pub(super) dark_causes: std::collections::BTreeSet<sketchanova_sketch::Id>,
    /// The action that the application must do (spec 019, research R8).
    pub action: Option<&'static str>,
    /// The actions that the selection does not permit, with the reason. The application sets it
    /// before each frame.
    pub refused: Vec<(&'static str, &'static str)>,
    /// The text in the command search field.
    pub query: String,
    /// True when the search field must get the focus in the next frame (FR-012).
    pub focus_search: bool,
    /// The top of a category menu: the ribbon card bottom of the last frame, with a margin.
    pub menu_top: f32,
}

impl Default for RibbonState {
    fn default() -> Self {
        Self::from_prefs(RibbonPrefs::default())
    }
}

fn first_fixed(ws: &Workspace) -> usize {
    ws.tabs
        .iter()
        .position(|t| t.context.is_none())
        .unwrap_or(0)
}

fn key(ws: &Workspace, tab: &RibbonTab, cat: &Category) -> String {
    format!("{}/{}/{}", ws.name, tab.name, cat.name)
}

impl RibbonState {
    /// Unknown workspace, tab or command names in `prefs` are ignored.
    pub fn from_prefs(mut prefs: RibbonPrefs) -> Self {
        prefs.polygon_sides = prefs.polygon_sides.clamp(3, 64);
        let workspace = CATALOGUE
            .iter()
            .position(|w| w.name == prefs.workspace)
            .unwrap_or(0);
        let tab = CATALOGUE
            .iter()
            .map(|w| {
                prefs
                    .last_tab
                    .get(w.name)
                    .and_then(|name| {
                        w.tabs
                            .iter()
                            .position(|t| t.context.is_none() && t.name == name)
                    })
                    .unwrap_or_else(|| first_fixed(w))
            })
            .collect();
        let mut state = Self {
            workspace,
            tab,
            context: None,
            on_context: false,
            tool: None,
            sketch_locked: false,
            restart_draw: false,
            prefs,
            notice: None,
            warning: None,
            dark_causes: Default::default(),
            action: None,
            refused: Vec::new(),
            query: String::new(),
            focus_search: false,
            menu_top: 0.0,
        };
        state.move_pins();
        state
    }

    /// Puts each saved pin into the category that has its command now (spec 017, FR-027). A
    /// second run changes nothing.
    fn move_pins(&mut self) {
        let old = "Sketching/Sketch/Align";
        if let Some(pins) = self.prefs.pins.remove(old) {
            let new = "Sketching/Sketch/Arrange".to_owned();
            self.prefs.pins.entry(new).or_insert(pins);
        }
        let mut moved = Vec::new();
        for ws in CATALOGUE {
            for (tab, cat) in ws
                .tabs
                .iter()
                .flat_map(|t| t.categories.iter().map(move |c| (t, c)))
            {
                let Some(pins) = self.prefs.pins.get_mut(&key(ws, tab, cat)) else {
                    continue;
                };
                pins.retain(|label| {
                    let home = ws.commands().find(|(_, _, c)| c.label == label);
                    let stays = home.is_none_or(|(_, c, _)| std::ptr::eq(c, cat));
                    if let (false, Some((t, c, cmd))) = (stays, home) {
                        moved.push((key(ws, t, c), c, cmd.label));
                    }
                    stays
                });
            }
        }
        for (key, cat, label) in moved {
            self.pin(&key, cat, label);
        }
        self.notice = None;
    }

    /// The value to save. It has the current workspace and the last tab of each workspace.
    pub fn to_prefs(&self) -> RibbonPrefs {
        let mut prefs = self.prefs.clone();
        prefs.workspace = self.ws().name.to_owned();
        prefs.last_tab = CATALOGUE
            .iter()
            .zip(&self.tab)
            .filter_map(|(w, &i)| Some((w.name.to_owned(), w.tabs.get(i)?.name.to_owned())))
            .collect();
        prefs
    }

    // The catalogue tests make sure that workspace 0 and tab 0 exist.
    pub fn ws(&self) -> &'static Workspace {
        CATALOGUE.get(self.workspace).unwrap_or(&CATALOGUE[0])
    }

    /// The contextual tab of the active context, if the current workspace has one.
    fn contextual_tab(&self) -> Option<&'static RibbonTab> {
        let c = self.context?;
        self.ws().tabs.iter().find(|t| t.context == Some(c))
    }

    /// The tab that shows its categories.
    pub fn open_tab(&self) -> &'static RibbonTab {
        let ws = self.ws();
        match self.contextual_tab() {
            Some(t) if self.on_context => t,
            _ => self
                .tab
                .get(self.workspace)
                .and_then(|&i| ws.tabs.get(i))
                .unwrap_or(&ws.tabs[0]),
        }
    }

    /// A placeholder tool becomes the active tool. A placeholder action only sets a notice,
    /// because it has no effect yet. A "Coming later" command does nothing.
    pub fn start_command(&mut self, label: &str) {
        self.warning = None;
        self.notice = None;
        let Some(cmd) = self.ws().find(label) else {
            return;
        };
        if let Some(why) = self.locked(cmd) {
            self.notice = Some(why.to_owned());
            return;
        }
        match (cmd.status, cmd.kind) {
            (Status::Placeholder | Status::Implemented, Kind::Tool) => self.tool = Some(cmd.label),
            (Status::Implemented, Kind::Action) => self.action = Some(cmd.label),
            (Status::Placeholder, Kind::Action) => {
                self.notice = Some(format!("{}: placeholder action, no change.", cmd.label));
            }
            (Status::ComingLater, _) => {}
        }
    }

    /// A click on a command of the ribbon. A click on the active draw tool stops it (spec 005,
    /// FR-009).
    fn press(&mut self, cmd: &Command) {
        let draws = |ws: &Workspace| {
            let mut all = ws.commands();
            all.any(|(_, cat, c)| cat.name == "Draw" && std::ptr::eq(c, cmd))
        };
        if self.tool == Some(cmd.label) && draws(self.ws()) {
            self.stop_tool();
        } else {
            self.start_command(cmd.label);
        }
    }

    pub fn mode(&self, cmd: &Command) -> Option<&'static crate::catalogue::ToolMode> {
        let saved = self.prefs.modes.get(cmd.label);
        cmd.modes
            .iter()
            .find(|m| saved.is_some_and(|s| s == m.name))
            .or_else(|| cmd.modes.first())
    }

    pub fn icon(&self, cmd: &Command) -> &'static str {
        self.mode(cmd).map_or(cmd.icon, |m| m.icon)
    }

    pub fn set_mode(&mut self, tool: &str, mode: &str) {
        self.prefs.modes.insert(tool.into(), mode.into());
    }

    pub fn draw_kind(&self) -> Option<crate::draw_tool::DrawKind> {
        let mode = self.ws().find(self.tool?).and_then(|cmd| self.mode(cmd));
        crate::draw_tool::DrawKind::in_mode(self.tool, mode.map(|m| m.name))
    }

    /// The active tool, if it is in the Analyse tab (FR-016).
    pub fn analyse_tool(&self) -> Option<&'static Command> {
        let label = self.tool?;
        self.ws()
            .commands()
            .find(|(t, _, c)| t.name == "Analyse" && c.label == label)
            .map(|(_, _, c)| c)
    }

    /// True if `cmd` is in the Sketch tab, so it changes the active sketch.
    pub fn changes_sketch(&self, cmd: &Command) -> bool {
        self.ws()
            .commands()
            .any(|(t, _, c)| t.name == "Sketch" && std::ptr::eq(c, cmd))
    }

    /// Why `cmd` is disabled now, if it is (FR-069; spec 019, FR-025).
    pub(crate) fn locked(&self, cmd: &Command) -> Option<&'static str> {
        crate::lock_reason(None, self.sketch_locked, crate::Guarded::SketchTool)
            .filter(|_| self.changes_sketch(cmd))
            .or_else(|| {
                let refused = self.refused.iter().find(|(label, _)| *label == cmd.label);
                refused.map(|(_, why)| *why)
            })
    }

    fn class_colour(&self, cmd: &Command) -> Option<egui::Color32> {
        self.ws()
            .commands()
            .find(|(_, _, c)| std::ptr::eq(*c, cmd))
            .and_then(|(_, cat, _)| category_mark(cat.name))
    }

    /// The colours of the icon and of the label (spec 017, FR-021 to FR-023). A command that
    /// comes later keeps its class colour with less strength, and its label is grey. The button
    /// fades all colours of a disabled command.
    pub(crate) fn tints(&self, cmd: &Command) -> Tints {
        let class = self.class_colour(cmd);
        if cmd.status == Status::ComingLater {
            let icon = class.map_or(T.border_control, crate::theme::later);
            (Some(icon), Some(T.border_control))
        } else if self.tool == Some(cmd.label) && self.locked(cmd).is_none() {
            (Some(T.reference_edge), Some(T.reference_edge))
        } else {
            (class, None)
        }
    }

    /// A command in a menu or in the search results.
    pub fn command_row(&self, ui: &egui::Ui, cmd: &Command) -> egui::Button<'static> {
        let (icon, text) = self.tints(cmd);
        let mut label = RichText::new(cmd.label);
        if let Some(color) = text {
            label = label.color(color);
        }
        egui::Button::new((icons::atom(ui, self.icon(cmd), icons::SIZE, icon), label))
    }

    pub fn stop_tool(&mut self) {
        self.tool = None;
    }

    /// A workspace change stops the active tool. The last tab of the new workspace opens.
    pub fn set_workspace(&mut self, i: usize) {
        if i < CATALOGUE.len() {
            self.stop_tool();
            self.workspace = i;
        }
    }

    pub fn set_tab(&mut self, i: usize) {
        let fixed = self.ws().tabs.get(i).is_some_and(|t| t.context.is_none());
        if let (true, Some(slot)) = (fixed, self.tab.get_mut(self.workspace)) {
            *slot = i;
            self.on_context = false;
        }
    }

    /// The contextual tab shows at the right of the fixed tabs and opens (FR-010).
    // shortcut: no text edit exists, the text tool spec calls start_context and stop_context.
    #[cfg_attr(not(test), expect(dead_code, reason = "the text tool spec calls it"))]
    pub fn start_context(&mut self, c: Context) {
        self.context = Some(c);
        self.on_context = true;
    }

    /// The contextual tab goes away, and the last fixed tab opens again.
    #[cfg_attr(not(test), expect(dead_code, reason = "the text tool spec calls it"))]
    pub fn stop_context(&mut self) {
        self.context = None;
        self.on_context = false;
    }

    /// The promoted commands of a category: the pins of the user, or the catalogue default.
    pub fn promoted(&self, key: &str, cat: &'static Category) -> Vec<&'static Command> {
        let find = |l: &str| cat.commands.iter().find(|c| c.label == l);
        match self.prefs.pins.get(key) {
            Some(pins) => pins.iter().filter_map(|l| find(l)).collect(),
            None => cat.promoted.iter().filter_map(|l| find(l)).collect(),
        }
    }

    fn pins(&self, key: &str, cat: &'static Category) -> Vec<String> {
        self.promoted(key, cat)
            .iter()
            .map(|c| c.label.to_owned())
            .collect()
    }

    /// A fifth pin removes the oldest pin and sets a notice.
    pub fn pin(&mut self, key: &str, cat: &'static Category, label: &str) {
        let mut pins = self.pins(key, cat);
        if pins.iter().any(|p| p == label) || !cat.commands.iter().any(|c| c.label == label) {
            return;
        }
        pins.push(label.to_owned());
        if pins.len() > MAX_PROMOTED {
            let old = pins.remove(0);
            self.notice = Some(format!(
                "{old} is not pinned now. A category shows 4 commands."
            ));
        }
        self.prefs.pins.insert(key.to_owned(), pins);
    }

    pub fn unpin(&mut self, key: &str, cat: &'static Category, label: &str) {
        let mut pins = self.pins(key, cat);
        pins.retain(|p| p != label);
        self.prefs.pins.insert(key.to_owned(), pins);
    }

    pub fn reset(&mut self, key: &str) {
        self.prefs.pins.remove(key);
    }
}

/// How a category shows when the ribbon does not have sufficient width (FR-011).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Full,
    IconsOnly,
    /// One button that opens the category menu.
    Collapsed,
}

/// First hide the labels from the right, one category at a time. Then collapse categories from
/// the right (spec 017, FR-011).
pub fn fit_categories(full: &[f32], icons: &[f32], collapsed: &[f32], available: f32) -> Vec<Mode> {
    let mut modes = vec![Mode::Full; full.len()];
    let mut total: f32 = full.iter().sum();
    for (mode, from, to) in [
        (Mode::IconsOnly, full, icons),
        (Mode::Collapsed, icons, collapsed),
    ] {
        for i in (0..modes.len()).rev() {
            if total <= available {
                return modes;
            }
            total += to[i] - from[i];
            modes[i] = mode;
        }
    }
    modes
}

/// The width of a category with buttons of the minimum width `min`. A text wider than `min`
/// makes its button wider.
fn category_width(texts: &[f32], min: f32) -> f32 {
    texts.iter().map(|&t| min.max(t)).sum::<f32>()
        + texts.len().saturating_sub(1) as f32 * BUTTON_GAP
}

const BUTTON_FULL: Vec2 = Vec2::new(60.0, 60.0);
/// The icon with the horizontal button padding.
const BUTTON_ICON: Vec2 = Vec2::new(icons::RIBBON_SIZE + 20.0, 60.0);
/// The horizontal item spacing of the theme.
const BUTTON_GAP: f32 = 8.0;
const CHEVRON: f32 = 24.;
#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeAction {
    None,
    Toggle,
    Open,
    Click,
}
const MARK: Vec2 = Vec2::new(19., 4.);
const GAP: f32 = 7.;

fn category_mark(name: &str) -> Option<egui::Color32> {
    match name {
        "Draw" => Some(T.geometry_icon),
        "Modify" => Some(T.modify_icon),
        "Constrain" => Some(T.constraint_icon),
        "Arrange" => Some(T.arrange_icon),
        "Insert" => Some(T.insert_icon),
        "Measure" | "Check" => Some(T.utility_icon),
        _ => None,
    }
}

fn category_button(ui: &egui::Ui, name: &str) -> egui::containers::menu::MenuButton<'static> {
    let mut atoms = egui::Atoms::new((
        RichText::new(name).size(13.).color(T.text_dim),
        icons::caret(ui),
    ));
    if let Some(color) = category_mark(name) {
        atoms.push_left(egui::Atom::paint(MARK, move |ui, args| {
            ui.painter().rect_filled(args.rect, 2, color);
        }));
    }
    let button = egui::containers::menu::MenuButton::from_button(
        egui::Button::new(atoms)
            .gap(GAP)
            .frame_when_inactive(false)
            .wrap_mode(egui::TextWrapMode::Extend),
    );
    if name == "Draw" {
        button.config(
            egui::containers::menu::MenuConfig::default()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
        )
    } else {
        button
    }
}

impl RibbonState {
    /// The tabs and the categories. The workspace button is a separate card (FR-021).
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.tabs_and_categories(ui);
    }

    /// The icon and the name of the current workspace. A click opens the workspace list.
    pub fn workspace_button(&mut self, ui: &mut egui::Ui) {
        let ws = self.ws();
        let atom = (
            stacked(ui, ws.icon, icons::WORKSPACE_SIZE, ws.name, (None, None)),
            icons::caret(ui),
        );
        // The card is already the frame of this button.
        let button = egui::Button::new(atom).frame_when_inactive(false);
        let menu = egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| {
            crate::theme::menu_space(ui);
            let size = egui::TextStyle::Button.resolve(ui.style()).size;
            for (i, w) in CATALOGUE.iter().enumerate() {
                let current = i == self.workspace;
                let mark = if current {
                    icons::Role::Current.atom(ui, None)
                } else {
                    egui::Atom::paint(Vec2::splat(icons::SIZE), |_: &egui::Ui, _| {})
                };
                let atoms = (
                    mark,
                    icons::atom(ui, w.icon, icons::SIZE, None),
                    RichText::new(w.name).font(crate::theme::display(size)),
                );
                let response = ui.add(egui::Button::selectable(current, atoms));
                crate::theme::decorate(ui, &response, current);
                if response.clicked() {
                    self.set_workspace(i);
                    ui.close();
                }
                ui.label(RichText::new(w.description).small().color(T.text_dim));
            }
        });
        // The painted text is not in the accessibility data.
        menu.0.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), ws.name)
        });
        crate::theme::decorate(ui, &menu.0, false);
    }

    fn search_disabled(&self, command: &Command) -> Option<&'static str> {
        self.locked(command)
            .or((command.status == Status::ComingLater).then_some("Coming later"))
    }

    fn search_enter(&self, hits: &[Hit]) -> Option<&'static str> {
        hits.iter()
            .find(|hit| hit.command.status != Status::ComingLater)
            .filter(|hit| self.search_disabled(hit.command).is_none())
            .map(|hit| hit.command.label)
    }

    pub fn search_open(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// The search field and its result card. A lock blocks Enter for the highest ranked tool.
    fn search_field(&mut self, ui: &mut egui::Ui) {
        let glass = icons::Role::Search.atom(ui, Some(T.text_dim));
        let field = ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .prefix(glass)
                .align(egui::Align2::LEFT_CENTER)
                .hint_text(format!(
                    "Search  {}",
                    crate::canvas::command_key(ui, egui::Key::K)
                ))
                .desired_width(220.0),
        );
        if std::mem::take(&mut self.focus_search) {
            field.request_focus();
        }
        crate::theme::decorate(ui, &field, false);
        let hits = search(&self.query, self.ws());
        let (enter, escape) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if escape && (field.lost_focus() || self.search_open()) {
            self.query.clear();
            return;
        }
        let mut start = None;
        if field.lost_focus() && enter {
            start = self.search_enter(&hits);
        }
        // The card stays open while the field has text, so that a click on a result arrives.
        if self.search_open() {
            let results = egui::Area::new(egui::Id::unique("search_results"))
                .order(egui::Order::Foreground)
                .pivot(egui::Align2::RIGHT_TOP)
                .fixed_pos(field.rect.right_bottom() + egui::vec2(0.0, 6.0))
                .show(ui.ctx(), |ui| {
                    crate::cards::card_frame().show(ui, |ui| {
                        // The results are the entries of a menu (spec 027, FR-013).
                        crate::theme::menu_space(ui);
                        ui.set_width(340.0);
                        if hits.is_empty() {
                            ui.label(RichText::new("No command found").color(T.text_dim));
                        }
                        for h in hits.iter().take(MAX_HITS) {
                            let later = h.command.status == Status::ComingLater;
                            let r = ui.horizontal(|ui| {
                                let disabled = self.search_disabled(h.command);
                                let r = ui
                                    .add_enabled(
                                        disabled.is_none(),
                                        self.command_row(ui, h.command).frame_when_inactive(false),
                                    )
                                    .on_disabled_hover_text(disabled.unwrap_or_default());
                                let active = self.tool == Some(h.command.label)
                                    && disabled.is_none()
                                    && !later;
                                crate::theme::decorate(ui, &r, active);
                                let place = format!("{} › {}", h.tab, h.category);
                                let place = if later {
                                    format!("{place} · Coming later")
                                } else {
                                    place
                                };
                                ui.label(RichText::new(place).small().color(T.text_dim));
                                r
                            });
                            if r.inner.clicked() {
                                start = Some(h.command.label);
                            }
                        }
                    });
                });
            if results.response.clicked_elsewhere() && field.clicked_elsewhere() {
                self.query.clear();
            }
        }
        if let Some(label) = start {
            self.start_command(label);
            self.query.clear();
        }
    }

    fn tabs_and_categories(&mut self, ui: &mut egui::Ui) {
        let ws = self.ws();
        ui.horizontal(|ui| {
            let open = self.open_tab();
            for (i, t) in ws.tabs.iter().enumerate() {
                if t.context.is_none() {
                    let active = std::ptr::eq(t, open);
                    let response = ui.selectable_label(active, t.name);
                    crate::theme::decorate(ui, &response, active);
                    if response.clicked() {
                        self.set_tab(i);
                    }
                }
            }
            // The contextual tab has the `contextual` mark (FR-010).
            if let Some(t) = self.contextual_tab() {
                let size = egui::TextStyle::Button.resolve(ui.style()).size;
                let text = RichText::new(t.name)
                    .font(crate::theme::display(size))
                    .color(T.contextual);
                let response = ui.selectable_label(self.on_context, text);
                crate::theme::decorate(ui, &response, self.on_context);
                if response.clicked() {
                    self.on_context = true;
                }
            }
            if let Some(n) = &self.notice {
                ui.label(RichText::new(n).small().color(T.text_dim));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.search_field(ui);
            });
        });
        ui.add_space(2.0);

        let tab = self.open_tab();
        let promoted: Vec<_> = tab
            .categories
            .iter()
            .map(|cat| self.promoted(&key(ws, tab, cat), cat))
            .collect();
        // A long label makes its button wider than the minimum size.
        let pad = 2.0 * ui.spacing().button_padding.x;
        let label = |text: &str| {
            ui.ctx().fonts_mut(|f| {
                f.layout_no_wrap(text.to_owned(), egui::FontId::proportional(13.0), T.text)
                    .size()
                    .x
            }) + pad
        };
        let collapsed: Vec<_> = tab
            .categories
            .iter()
            .map(|cat| {
                let mark = if category_mark(cat.name).is_some() {
                    MARK.x + GAP
                } else {
                    0.
                };
                label(cat.name) + GAP + icons::CARET_SIZE + mark
            })
            .collect();
        let width = |labels: bool| -> Vec<f32> {
            promoted
                .iter()
                .zip(&collapsed)
                .map(|(cmds, &title)| {
                    let texts: Vec<f32> = if labels {
                        cmds.iter().map(|c| label(c.label)).collect()
                    } else {
                        vec![0.0; cmds.len()]
                    };
                    let min = if labels { BUTTON_FULL.x } else { BUTTON_ICON.x };
                    let extra =
                        cmds.iter().filter(|c| !c.modes.is_empty()).count() as f32 * CHEVRON;
                    (category_width(&texts, min) + extra).max(title)
                })
                .collect()
        };
        let modes = fit_categories(
            &width(true),
            &width(false),
            &collapsed,
            ui.available_width()
                - collapsed.len().saturating_sub(1) as f32
                    * (2. * ui.spacing().item_spacing.x + 6.),
        );
        ui.horizontal(|ui| {
            for (i, ((cat, cmds), mode)) in
                tab.categories.iter().zip(promoted).zip(modes).enumerate()
            {
                if i > 0 {
                    ui.add(egui::Separator::default().spacing(6.));
                }
                let k = key(ws, tab, cat);
                if mode == Mode::Collapsed {
                    let (response, _) =
                        category_button(ui, cat.name).ui(ui, |ui| self.category_menu(ui, &k, cat));
                    crate::theme::decorate(ui, &response, false);
                    continue;
                }
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        for cmd in cmds {
                            self.command_button(ui, cmd, mode == Mode::Full);
                        }
                    });
                    let (response, _) =
                        category_button(ui, cat.name).ui(ui, |ui| self.category_menu(ui, &k, cat));
                    crate::theme::decorate(ui, &response, false);
                });
            }
        });
    }

    fn command_button(
        &mut self,
        ui: &mut egui::Ui,
        cmd: &'static Command,
        labels: bool,
    ) -> egui::Response {
        let locked = self.locked(cmd);
        let selected =
            self.tool == Some(cmd.label) && locked.is_none() && cmd.status != Status::ComingLater;
        let size = if labels { BUTTON_FULL } else { BUTTON_ICON };
        let tints = self.tints(cmd);
        let atom = if labels {
            stacked(ui, self.icon(cmd), icons::RIBBON_SIZE, cmd.label, tints)
        } else {
            icons::atom(ui, self.icon(cmd), icons::RIBBON_SIZE, tints.0)
        };
        let button = egui::Button::selectable(selected, atom);
        let button = if selected {
            button.fill(T.row_hover_fill)
        } else {
            button
        };
        let gap = ui.spacing().item_spacing.x;
        if !cmd.modes.is_empty() {
            ui.spacing_mut().item_spacing.x = 0.;
        }
        let response = ui
            .add_enabled(locked.is_none(), button.min_size(size))
            .on_hover_text(tooltip(cmd))
            .on_disabled_hover_text(format!("{}\n{}", tooltip(cmd), locked.unwrap_or_default()));
        if let Some(reason) = locked
            && response.contains_pointer()
            && ui.input(|i| i.pointer.primary_pressed())
        {
            self.notice = Some(reason.to_owned());
        }
        // The painted text is not in the accessibility data.
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, response.enabled(), selected, cmd.label)
        });
        ui.spacing_mut().item_spacing.x = gap;
        if cmd.modes.is_empty() {
            if response.clicked() {
                self.press(cmd);
            }
        } else {
            let action = self.mode_trigger(ui, cmd, &response);
            let mut popup = egui::Popup::from_response(&response).open_memory(None);
            let was_open = popup.is_open();
            let id = popup.get_id();
            match action {
                ModeAction::Toggle => egui::Popup::toggle_id(ui.ctx(), id),
                ModeAction::Open => egui::Popup::open_id(ui.ctx(), id),
                ModeAction::Click if was_open => egui::Popup::close_id(ui.ctx(), id),
                ModeAction::Click => self.press(cmd),
                ModeAction::None => {}
            }
            let open = !was_open && popup.is_open();
            // The release after a long press can still count as an outside click.
            popup = popup.close_behavior(if response.contains_pointer() {
                egui::PopupCloseBehavior::IgnoreClicks
            } else {
                egui::PopupCloseBehavior::CloseOnClickOutside
            });
            popup.show(|ui| {
                if self.mode_buttons(ui, cmd, open) {
                    ui.close();
                }
            });
        }
        crate::theme::decorate(ui, &response, selected);
        response
    }

    /// The press and the release can arrive in different frames of the input queue.
    fn mode_trigger(
        &mut self,
        ui: &mut egui::Ui,
        cmd: &'static Command,
        main: &egui::Response,
    ) -> ModeAction {
        let locked = self.locked(cmd);
        let name = format!("{} modes", cmd.label);
        let arrow = ui
            .add_enabled_ui(locked.is_none(), |ui| {
                let (rect, r) = ui.allocate_exact_size(
                    egui::vec2(CHEVRON, main.rect.height()),
                    egui::Sense::click(),
                );
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, r.enabled(), &name));
                if r.hovered() {
                    ui.painter().rect_filled(rect, 3, T.row_hover_fill);
                }
                if let Some(texture) = icons::Role::Caret.texture_at(ui.ctx(), icons::CARET_SIZE) {
                    icons::paint(
                        ui.painter(),
                        egui::Rect::from_center_size(rect.center(), Vec2::splat(icons::CARET_SIZE)),
                        &texture,
                        T.text_dim,
                    );
                }
                crate::theme::decorate(ui, &r, false);
                r.on_hover_text(&name)
                    .on_disabled_hover_text(locked.unwrap_or_default())
            })
            .inner;
        let id = main.id.with("mode press");
        let (now, pressed, down, released) = ui.input(|i| {
            (
                i.time,
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
            )
        });
        let mut start = ui.data(|d| d.get_temp::<f64>(id));
        if pressed && main.is_pointer_button_down_on() && locked.is_none() {
            start = Some(now);
            ui.data_mut(|d| d.insert_temp(id, now));
        }
        if (pressed && arrow.is_pointer_button_down_on()) || (arrow.clicked() && !released) {
            return ModeAction::Toggle;
        }
        if let Some(time) = start {
            let inside = main.contains_pointer() && locked.is_none();
            let left = 0.5 - (now - time);
            if !inside || left <= 0. || !down {
                ui.data_mut(|d| d.remove::<f64>(id));
                if inside && left <= 0. {
                    return ModeAction::Open;
                } else if inside && main.clicked() {
                    return ModeAction::Click;
                }
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        } else if main.clicked() && !released {
            return ModeAction::Click;
        }
        ModeAction::None
    }

    fn mode_buttons(&mut self, ui: &mut egui::Ui, cmd: &'static Command, focus: bool) -> bool {
        let locked = self.locked(cmd);
        let current = self.mode(cmd);
        let mut selected = false;
        ui.horizontal(|ui| {
            for mode in cmd.modes {
                let active = current.is_some_and(|m| m.name == mode.name);
                let icon = icons::atom(ui, mode.icon, icons::RIBBON_SIZE, self.class_colour(cmd));
                let button = egui::Button::selectable(active, icon).min_size(Vec2::splat(44.));
                let r = ui
                    .add_enabled(locked.is_none(), button)
                    .on_hover_text(format!("{}\n{}", mode.name, mode.description))
                    .on_disabled_hover_text(locked.unwrap_or_default());
                r.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Button, r.enabled(), active, mode.name)
                });
                if active && (focus || ui.input(|i| i.pointer.primary_released())) {
                    r.request_focus();
                }
                crate::theme::decorate(ui, &r, active);
                if r.clicked() {
                    self.set_mode(cmd.label, mode.name);
                    self.start_command(cmd.label);
                    self.restart_draw = true;
                    selected = true;
                }
            }
        });
        selected
    }

    /// A long menu scrolls, so that it opens under the ribbon in a small window.
    fn category_menu(&mut self, ui: &mut egui::Ui, key: &str, cat: &'static Category) {
        let max_height = ui.ctx().content_rect().bottom() - self.menu_top;
        egui::ScrollArea::vertical()
            .max_height(max_height.max(120.0))
            .show(ui, |ui| self.category_menu_rows(ui, key, cat));
    }

    fn category_menu_rows(&mut self, ui: &mut egui::Ui, key: &str, cat: &'static Category) {
        crate::theme::menu_space(ui);
        let pinned: Vec<_> = self.promoted(key, cat).iter().map(|c| c.label).collect();
        let mut heading = None;
        for cmd in cat.commands {
            if cmd.heading != heading {
                heading = cmd.heading;
                ui.separator();
                if let Some(h) = heading {
                    let size = egui::TextStyle::Small.resolve(ui.style()).size;
                    ui.label(
                        RichText::new(h)
                            .font(crate::theme::display(size))
                            .color(T.text_dim),
                    );
                }
            }
            let mut action = ModeAction::None;
            ui.horizontal(|ui| {
                let is_pinned = pinned.contains(&cmd.label);
                let (role, color) = if is_pinned {
                    (icons::Role::Pinned, T.selection_edge)
                } else {
                    (icons::Role::Pin, T.text_dim)
                };
                let tip = if is_pinned {
                    "Unpin from the ribbon"
                } else {
                    "Pin to the ribbon"
                };
                let pin_btn = icons::icon_button(ui, role, color, tip).on_hover_text(tip);
                if pin_btn.clicked() {
                    ui.close();
                    if is_pinned {
                        self.unpin(key, cat, cmd.label);
                    } else {
                        self.pin(key, cat, cmd.label);
                    }
                }
                let locked = self.locked(cmd);
                let active = self.tool == Some(cmd.label)
                    && locked.is_none()
                    && cmd.status != Status::ComingLater;
                let gap = ui.spacing().item_spacing.x;
                if !cmd.modes.is_empty() {
                    ui.spacing_mut().item_spacing.x = 0.;
                }
                let row = ui
                    .add_enabled(locked.is_none(), self.command_row(ui, cmd))
                    .on_hover_text(tooltip(cmd))
                    .on_disabled_hover_text(locked.unwrap_or_default());
                crate::theme::decorate(ui, &row, active);
                ui.spacing_mut().item_spacing.x = gap;
                if cmd.modes.is_empty() {
                    if row.clicked() {
                        self.press(cmd);
                        ui.close();
                    }
                } else {
                    action = self.mode_trigger(ui, cmd, &row);
                }
                if let Some(s) = cmd.shortcut {
                    ui.label(RichText::new(s).small().color(T.text_dim));
                }
            });
            if !cmd.modes.is_empty() {
                // Keep the choices inside the category so the two menus share one popup.
                let id = ui.make_persistent_id(("modes", cmd.label));
                let pass = ui.ctx().cumulative_pass_nr();
                let was_open = ui
                    .data(|d| d.get_temp::<u64>(id))
                    .is_some_and(|last| last + 1 >= pass);
                let escape = was_open
                    && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
                let open = match action {
                    ModeAction::Toggle => !was_open,
                    ModeAction::Open => true,
                    ModeAction::Click => {
                        if !was_open {
                            self.press(cmd);
                            ui.close();
                        }
                        false
                    }
                    ModeAction::None => was_open,
                };
                if open && !escape {
                    ui.data_mut(|d| d.insert_temp(id, pass));
                    if self.mode_buttons(ui, cmd, !was_open) {
                        ui.close();
                    }
                } else {
                    ui.data_mut(|d| d.remove::<u64>(id));
                }
            }
        }
        ui.separator();
        let reset = ui.button("Reset category");
        crate::theme::decorate(ui, &reset, false);
        if reset.clicked() {
            self.reset(key);
            ui.close();
        }
    }
}

/// The colour of an icon and of its label. `None` = the text colour of the button.
type Tints = (Option<egui::Color32>, Option<egui::Color32>);

/// An icon with its text below, as wide as the text.
fn stacked(
    ui: &egui::Ui,
    svg: &'static str,
    icon: f32,
    text: &str,
    (icon_tint, text_tint): Tints,
) -> egui::Atom<'static> {
    let texture = icons::texture(ui.ctx(), svg, icon);
    let name = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(13.0),
        egui::Color32::PLACEHOLDER,
    );
    let below = icon + 6.0;
    let size = egui::vec2(name.size().x.max(icon), below + name.size().y);
    let normal = ui.visuals().override_text_color;
    egui::Atom::paint(size, move |ui, args| {
        let color = |tint: Option<_>| tint.or(normal).unwrap_or(args.fallback_text_color);
        let top = args.rect.center_top();
        let image =
            egui::Rect::from_min_size(top - egui::vec2(icon / 2.0, 0.0), egui::Vec2::splat(icon));
        if let Some(texture) = &texture {
            icons::paint(ui.painter(), image, texture, color(icon_tint));
        }
        ui.painter().galley(
            top + egui::vec2(-name.size().x / 2.0, below),
            name.clone(),
            color(text_tint),
        );
    })
}

fn tooltip(cmd: &Command) -> String {
    let mut t = format!("{}\n{}", cmd.label, cmd.description);
    if let Some(s) = cmd.shortcut {
        t.push_str(&format!("\nShortcut: {s}"));
    }
    if cmd.status == Status::ComingLater {
        t.push_str("\nComing later");
    }
    t
}

#[cfg(test)]
mod tests {

    #[test]
    fn lock_reason_matches_at_all_line_entry_points() {
        let mut ribbon = RibbonState {
            sketch_locked: true,
            ..RibbonState::default()
        };
        let (draw, _) = draw();
        let line = ribbon.ws().find("Line").unwrap();
        assert!(draw.promoted.contains(&line.label));
        let hits = search("line", ribbon.ws());
        assert_eq!(hits[0].command.label, line.label);
        assert_eq!(ribbon.locked(line), Some("The active sketch is locked."));
        assert_eq!(ribbon.search_disabled(hits[0].command), ribbon.locked(line));
        let mut hits = hits;
        static UNLOCKED: Command = Command {
            modes: &[],
            label: "Measure",
            icon: "",
            description: "",
            kind: Kind::Tool,
            shortcut: None,
            synonyms: &[],
            heading: None,
            status: Status::Implemented,
            input: &[],
        };
        hits.insert(
            1,
            Hit {
                tab: "Analyse",
                category: "",
                command: &UNLOCKED,
            },
        );
        assert!(ribbon.search_disabled(&UNLOCKED).is_none());
        assert_eq!(ribbon.search_enter(&hits), None);
        ribbon.start_command(line.label);
        assert_eq!(ribbon.tool, None);
        assert_eq!(ribbon.notice.as_deref(), ribbon.locked(line));

        ribbon.sketch_locked = false;
        assert_eq!(ribbon.search_enter(&hits), Some("Line"));
    }

    #[test]
    fn ribbon_and_search_start_line() {
        let (category, _) = draw();
        let mut ribbon = RibbonState::default();
        ribbon.start_command(category.promoted[0]);
        assert_eq!(ribbon.tool, Some("Line"));
        ribbon.stop_tool();
        let hits = search("segment", ribbon.ws());
        ribbon.start_command(hits[0].command.label);
        assert_eq!(ribbon.tool, Some("Line"));
    }

    use super::*;

    #[test]
    fn each_workspace_button_has_its_icon() {
        for (i, ws) in CATALOGUE.iter().enumerate() {
            let ctx = egui::Context::default();
            let mut ribbon = RibbonState::default();
            ribbon.set_workspace(i);
            let out = ribbon_frame(&ctx, 1.0, vec![], |ui| ribbon.workspace_button(ui));
            let icon = icons::texture(&ctx, ws.icon, icons::WORKSPACE_SIZE).unwrap();
            assert_eq!(
                texture_rect(&out, icon.id()).size(),
                Vec2::splat(icons::WORKSPACE_SIZE)
            );
        }
    }

    #[test]
    fn a_state_colour_has_priority_over_the_class_colour() {
        let mut ribbon = RibbonState::default();
        let tints = |ribbon: &RibbonState, label| ribbon.tints(ribbon.ws().find(label).unwrap());
        for (label, class) in [
            ("Line", T.geometry_icon),
            ("Trim", T.modify_icon),
            ("Coincident", T.constraint_icon),
            ("Move", T.arrange_icon),
            ("Project", T.insert_icon),
        ] {
            assert_eq!(tints(&ribbon, label), (Some(class), None), "{label}");
        }
        let later = (
            Some(crate::theme::later(T.geometry_icon)),
            Some(T.border_control),
        );
        assert_eq!(tints(&ribbon, "Ellipse"), later);
        ribbon.tool = Some("Line");
        let active = (Some(T.reference_edge), Some(T.reference_edge));
        assert_eq!(tints(&ribbon, "Line"), active);
        ribbon.sketch_locked = true;
        assert_eq!(tints(&ribbon, "Line"), (Some(T.geometry_icon), None));
        assert_eq!(tints(&ribbon, "Ellipse"), later);
        // The Exporting categories have no class (FR-028).
        ribbon.set_workspace(1);
        assert_eq!(tints(&ribbon, "SVG"), (None, None));
        let grey = Some(T.border_control);
        assert_eq!(tints(&ribbon, "DXF"), (grey, grey));
    }

    fn texture_rect(output: &egui::FullOutput, id: egui::TextureId) -> egui::Rect {
        let meshes: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id == id => Some(mesh.calc_bounds()),
                _ => None,
            })
            .collect();
        assert_eq!(meshes.len(), 1);
        meshes[0]
    }

    fn ribbon_frame(
        ctx: &egui::Context,
        density: f32,
        events: Vec<egui::Event>,
        show: impl FnMut(&mut egui::Ui),
    ) -> egui::FullOutput {
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(density);
        let mut output = ctx.run_ui(input, show);
        output.textures_delta.clear();
        output
    }

    #[test]
    fn marks_survive_width_changes() {
        for density in [1., 2.] {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx, &T);
            let mut ribbon = RibbonState::default();
            for (index, marks) in [
                (0, [T.geometry_icon, T.constraint_icon]),
                (1, [T.utility_icon; 2]),
            ] {
                ribbon.set_tab(index);
                for width in [2100., 820., 500., 2100.] {
                    let output = ribbon_frame(&ctx, density, vec![], |ui| {
                        ui.set_width(width);
                        ribbon.show(ui);
                    });
                    let bars: Vec<_> = output
                        .shapes
                        .iter()
                        .filter_map(|s| match &s.shape {
                            egui::Shape::Rect(r)
                                if marks.contains(&r.fill) && r.rect.size() == MARK =>
                            {
                                Some(r.fill)
                            }
                            _ => None,
                        })
                        .collect();
                    assert_eq!(bars, marks, "{density} {index} {width}");
                }
            }
        }
    }

    #[test]
    fn marks_open_the_category_menu() {
        for density in [1., 2.] {
            for name in ["Draw", "Constrain", "Measure", "Check"] {
                let ctx = egui::Context::default();
                crate::theme::apply(&ctx, &T);
                let mut target = egui::Rect::NOTHING;
                let mut show = |ui: &mut egui::Ui| {
                    target = category_button(ui, name)
                        .ui(ui, |ui| {
                            ui.label("Menu");
                        })
                        .0
                        .rect;
                };
                let out = ribbon_frame(&ctx, density, vec![], &mut show);
                let mark = out
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Rect(r) if Some(r.fill) == category_mark(name) => Some(r.rect),
                        _ => None,
                    })
                    .unwrap();
                assert_eq!(mark.size(), MARK);
                let pos = mark.center();
                for pressed in [true, false] {
                    ribbon_frame(
                        &ctx,
                        density,
                        vec![
                            egui::Event::PointerMoved(pos),
                            super::super::tests::click(pos, pressed),
                        ],
                        &mut show,
                    );
                }
                assert!(target.contains_rect(mark));
                assert!(egui::Popup::is_any_open(&ctx));
            }
        }
    }

    #[test]
    fn active_tool_fill() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, &T);
        let cmd = CATALOGUE[0].find("Line").unwrap();
        let mut ribbon = RibbonState::default();
        for density in [1., 2.] {
            for labels in [false, true] {
                let mut pos = egui::Pos2::ZERO;
                ribbon_frame(&ctx, density, vec![], |ui| {
                    pos = ribbon.command_button(ui, cmd, labels).rect.center();
                });
                for (tool, fill) in [(None, T.panel_raised), (Some(cmd.label), T.row_hover_fill)] {
                    ribbon.tool = tool;
                    let out =
                        ribbon_frame(&ctx, density, vec![egui::Event::PointerMoved(pos)], |ui| {
                            ribbon.command_button(ui, cmd, labels);
                        });
                    assert!(out.shapes.iter().any(
                            |entry| matches!(&entry.shape,egui::Shape::Rect(r) if r.fill==fill && r.rect.contains(pos))
                        ));
                }
            }
        }
    }

    #[test]
    fn promoted_and_pinned_images_share_the_button_response() {
        let (draw, key) = draw();
        for density in [1.0, 2.0] {
            for (label, role) in [("Line", icons::Role::Line), ("Point", icons::Role::Point)] {
                for labels in [false, true] {
                    let ctx = egui::Context::default();
                    let mut ribbon = RibbonState::default();
                    if label == "Point" {
                        ribbon.pin(&key, draw, label);
                    }
                    let command = ribbon
                        .promoted(&key, draw)
                        .into_iter()
                        .find(|c| c.label == label)
                        .unwrap();
                    let mut button = egui::Rect::NOTHING;
                    let output = ribbon_frame(&ctx, density, vec![], |ui| {
                        button = ribbon.command_button(ui, command, labels).rect;
                    });
                    let icon = texture_rect(
                        &output,
                        role.texture_at(&ctx, icons::RIBBON_SIZE).unwrap().id(),
                    );
                    assert!(button.contains_rect(icon));
                    assert_eq!(icon.size(), egui::Vec2::splat(icons::RIBBON_SIZE));
                    let minimum = if labels { BUTTON_FULL } else { BUTTON_ICON };
                    assert!(button.width() >= minimum.x && button.height() >= minimum.y);
                    let mut targets = vec![icon.center()];
                    if labels {
                        let text = output
                            .shapes
                            .iter()
                            .find_map(|shape| match &shape.shape {
                                egui::Shape::Text(text) if text.galley.text() == label => {
                                    Some(text.visual_bounding_rect())
                                }
                                _ => None,
                            })
                            .unwrap();
                        assert!(button.contains_rect(text));
                        assert!(text.top() >= icon.bottom());
                        targets.push(text.center());
                    }
                    for locked in [false, true] {
                        ribbon.sketch_locked = locked;
                        for &point in &targets {
                            ribbon.stop_tool();
                            for pressed in [true, false] {
                                ribbon_frame(
                                    &ctx,
                                    density,
                                    vec![
                                        egui::Event::PointerMoved(point),
                                        super::super::tests::click(point, pressed),
                                    ],
                                    |ui| {
                                        ribbon.command_button(ui, command, labels);
                                    },
                                );
                            }
                            assert_eq!(ribbon.tool, (!locked).then_some(label));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn line_row_accepts_image_and_label_clicks_in_menu_and_search() {
        let (draw, key) = draw();
        for density in [1.0, 2.0] {
            for search in [false, true] {
                for locked in [false, true] {
                    for click_image in [false, true] {
                        let ctx = egui::Context::default();
                        let mut ribbon = RibbonState {
                            sketch_locked: locked,
                            query: if search { "line".into() } else { String::new() },
                            ..Default::default()
                        };
                        let mut show = |ui: &mut egui::Ui| {
                            if search {
                                crate::card(
                                    ui.ctx(),
                                    "ribbon",
                                    egui::Rect::from_min_size(
                                        egui::pos2(1000.0, 40.0),
                                        egui::vec2(260.0, 45.0),
                                    ),
                                    false,
                                    |ui| ribbon.search_field(ui),
                                );
                            } else {
                                ribbon.category_menu_rows(ui, &key, draw);
                            }
                        };
                        ribbon_frame(&ctx, density, vec![], &mut show);
                        let output = ribbon_frame(&ctx, density, vec![], &mut show);
                        let icon = texture_rect(
                            &output,
                            icons::Role::Line
                                .texture_at(&ctx, icons::SIZE)
                                .unwrap()
                                .id(),
                        );
                        let point = if click_image {
                            icon.center()
                        } else {
                            output
                                .shapes
                                .iter()
                                .find_map(|shape| match &shape.shape {
                                    egui::Shape::Text(text) if text.galley.text() == "Line" => {
                                        Some(text.visual_bounding_rect().center())
                                    }
                                    _ => None,
                                })
                                .unwrap()
                        };
                        ribbon_frame(
                            &ctx,
                            density,
                            vec![egui::Event::PointerMoved(point)],
                            &mut show,
                        );
                        for pressed in [true, false] {
                            ribbon_frame(
                                &ctx,
                                density,
                                vec![
                                    egui::Event::PointerMoved(point),
                                    super::super::tests::click(point, pressed),
                                ],
                                &mut show,
                            );
                        }
                        assert_eq!(
                            ribbon.tool,
                            (!locked).then_some("Line"),
                            "{density} search={search} locked={locked} image={click_image} point={point:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn draw_menu_and_search_use_the_mode_and_four_tree_textures() {
        let (draw, key) = draw();
        for density in [1.0, 2.0] {
            let ctx = egui::Context::default();
            let mut ribbon = RibbonState::default();
            let menu = ribbon_frame(&ctx, density, vec![], |ui| {
                ribbon.category_menu_rows(ui, &key, draw)
            });
            let mut point_icon = None;
            for (label, role) in [
                ("Point", icons::Role::Point),
                ("Line", icons::Role::Line),
                ("Circle", icons::Role::Circle),
                ("Arc", icons::Role::Arc),
                ("Polygon", icons::Role::Polygon),
            ] {
                let id = if matches!(label, "Arc" | "Polygon") {
                    let arc = ribbon.ws().find(label).unwrap();
                    let texture = icons::texture(&ctx, arc.modes[0].icon, icons::SIZE).unwrap();
                    assert_ne!(
                        texture.id(),
                        role.texture_at(&ctx, icons::SIZE).unwrap().id()
                    );
                    texture.id()
                } else {
                    role.texture_at(&ctx, icons::SIZE).unwrap().id()
                };
                let icon = texture_rect(&menu, id);
                if label == "Point" {
                    point_icon = Some(icon);
                }
                ribbon.query = label.into();
                // Give the result card a frame to determine its size.
                for _ in 0..2 {
                    ribbon_frame(&ctx, density, vec![], |ui| ribbon.search_field(ui));
                }
                let results = ribbon_frame(&ctx, density, vec![], |ui| ribbon.search_field(ui));
                assert_eq!(texture_rect(&results, id).size(), icon.size());
            }
            let point_icon = point_icon.unwrap();
            let pin_id = icons::Role::Pin.texture(&ctx).unwrap().id();
            let pin = menu
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Mesh(mesh) if mesh.texture_id == pin_id => {
                        Some(mesh.calc_bounds().center())
                    }
                    _ => None,
                })
                .find(|p| (p.y - point_icon.center().y).abs() < 3.0)
                .unwrap();
            ribbon_frame(&ctx, density, vec![], |ui| {
                ribbon.category_menu_rows(ui, &key, draw)
            });
            for pressed in [true, false] {
                ribbon_frame(
                    &ctx,
                    density,
                    vec![
                        egui::Event::PointerMoved(pin),
                        super::super::tests::click(pin, pressed),
                    ],
                    |ui| ribbon.category_menu_rows(ui, &key, draw),
                );
            }
            assert!(
                ribbon
                    .promoted(&key, draw)
                    .iter()
                    .any(|cmd| cmd.label == "Point")
            );
            assert_eq!(ribbon.tool, None);
        }
    }

    fn draw() -> (&'static Category, String) {
        let ws = &CATALOGUE[0];
        let tab = &ws.tabs[0];
        let cat = &tab.categories[0];
        (cat, key(ws, tab, cat))
    }

    #[test]
    fn a_second_click_stops_only_a_draw_tool() {
        let mut s = RibbonState::default();
        for (label, after) in [("Line", None), ("Trim", Some("Trim"))] {
            let cmd = s.ws().find(label).unwrap();
            s.press(cmd);
            assert_eq!(s.tool, Some(label));
            s.press(cmd);
            assert_eq!(s.tool, after);
        }
    }

    #[test]
    fn placeholder_starts_and_escape_stops() {
        let mut s = RibbonState::default();
        s.start_command("Spline");
        assert_eq!(s.tool, Some("Spline"));
        s.start_command("Trim");
        assert_eq!(s.tool, Some("Trim"));
        s.stop_tool();
        assert_eq!(s.tool, None);
    }

    #[test]
    fn analyse_tool_replaces_the_selection_settings() {
        let mut s = RibbonState::default();
        s.start_command("Line");
        assert!(s.analyse_tool().is_none());
        // No Analyse tool can start yet ("Coming later"), thus set the tool directly.
        s.tool = Some("Measure");
        assert_eq!(s.analyse_tool().map(|c| c.label), Some("Measure"));
        s.stop_tool();
        assert!(s.analyse_tool().is_none());
    }

    #[test]
    fn coming_later_does_not_start() {
        let mut s = RibbonState::default();
        s.start_command("Line");
        s.start_command("Ellipse");
        assert_eq!(s.tool, Some("Line"));
        s.start_command("No Such Command");
        assert_eq!(s.tool, Some("Line"));
        s.start_command("Union");
        assert_eq!(s.tool, Some("Line"));
        assert!(s.notice.is_some());
    }

    #[test]
    fn workspace_change_stops_the_tool_and_keeps_the_last_tab() {
        let mut s = RibbonState::default();
        s.set_tab(1);
        s.start_command("Line");
        s.set_workspace(1);
        assert_eq!((s.tool, s.open_tab().name), (None, "Export"));
        s.set_workspace(0);
        assert_eq!(s.open_tab().name, "Analyse");
        s.set_workspace(9);
        assert_eq!(s.workspace, 0);
    }

    #[test]
    fn contextual_tab_opens_and_closes() {
        let mut s = RibbonState::default();
        s.set_tab(1);
        s.start_context(Context::TextEdit);
        assert_eq!(s.open_tab().name, "Text");
        s.set_tab(0);
        assert_eq!(s.open_tab().name, "Sketch");
        s.stop_context();
        assert_eq!(s.open_tab().name, "Sketch");
        s.start_context(Context::TextEdit);
        s.stop_context();
        assert_eq!(s.open_tab().name, "Sketch");
        s.set_tab(2); // The contextual tab is not a fixed tab.
        assert_eq!(s.tab[0], 0);
    }

    #[test]
    fn fifth_pin_removes_the_oldest_pin() {
        let (cat, k) = draw();
        let mut s = RibbonState::default();
        s.pin(&k, cat, "Polygon");
        let labels: Vec<_> = s.promoted(&k, cat).iter().map(|c| c.label).collect();
        assert_eq!(labels, ["Rectangle", "Circle", "Arc", "Polygon"]);
        assert!(s.notice.is_some());
    }

    #[test]
    fn unpin_reset_and_unknown_labels() {
        let (cat, k) = draw();
        let mut s = RibbonState::default();
        s.unpin(&k, cat, "Line");
        assert_eq!(s.promoted(&k, cat).len(), 3);
        s.pin(&k, cat, "Unknown");
        assert_eq!(s.promoted(&k, cat).len(), 3);
        s.reset(&k);
        assert_eq!(s.promoted(&k, cat).len(), 4);
        s.prefs
            .pins
            .insert(k.clone(), vec!["Line".into(), "Old Name".into()]);
        assert_eq!(s.promoted(&k, cat).len(), 1);
    }

    #[test]
    fn arc_images_use_the_draw_colour_and_the_active_and_disabled_colours() {
        let ctx = egui::Context::default();
        ctx.global_style_mut(|s| s.animation_time = 0.01);
        let mut state = RibbonState::default();
        let cmd = state.ws().find("Arc").unwrap();
        let (cat, key) = draw();
        for mode in [
            crate::draw_tool::ArcMode::ThreePoints,
            crate::draw_tool::ArcMode::FromCentre,
        ] {
            state.set_mode(crate::draw_tool::ARC, mode.name());
            for (active, locked) in [(false, false), (true, false), (false, true)] {
                state.tool = active.then_some("Arc");
                state.sketch_locked = locked;
                let expected = if locked {
                    T.geometry_icon
                        .gamma_multiply(ctx.global_style().visuals.disabled_alpha())
                } else if active {
                    T.reference_edge
                } else {
                    T.geometry_icon
                };
                let check = |output: &egui::FullOutput, svg, size, expected: egui::Color32| {
                    let id = icons::texture(&ctx, svg, size).unwrap().id();
                    let colors: Vec<_> = output
                        .shapes
                        .iter()
                        .filter_map(|s| match &s.shape {
                            egui::Shape::Mesh(m) if m.texture_id == id => Some(m.vertices[0].color),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(
                        colors,
                        [expected],
                        "{mode:?} active {active} locked {locked}"
                    );
                };
                for labels in [false, true] {
                    let out = ribbon_frame(&ctx, 1., vec![], |ui| {
                        state.command_button(ui, cmd, labels);
                    });
                    check(&out, state.icon(cmd), icons::RIBBON_SIZE, expected);
                }
                let out = ribbon_frame(&ctx, 1., vec![], |ui| {
                    state.mode_buttons(ui, cmd, false);
                });
                for m in cmd.modes {
                    check(
                        &out,
                        m.icon,
                        icons::RIBBON_SIZE,
                        if locked { expected } else { T.geometry_icon },
                    );
                }
                let out = ribbon_frame(&ctx, 1., vec![], |ui| {
                    state.category_menu_rows(ui, &key, cat)
                });
                check(&out, state.icon(cmd), icons::SIZE, expected);
                state.query = "Arc".into();
                for _ in 0..3 {
                    ribbon_frame(&ctx, 1., vec![], |ui| state.search_field(ui));
                }
                let out = ribbon_frame(&ctx, 1., vec![], |ui| state.search_field(ui));
                check(&out, state.icon(cmd), icons::SIZE, expected);
                state.query.clear();
            }
        }
    }

    #[test]
    fn polygon_modes_keep_the_arc_mode() {
        use crate::draw_tool::{ARC, ArcMode, DrawKind, POLYGON, TO_CORNER, TO_SIDE};
        use sketchanova_doc::PolygonCircle;
        let mut state = RibbonState::default();
        state.set_mode(ARC, ArcMode::FromCentre.name());
        for (name, mode) in [
            ("unknown", PolygonCircle::Outer),
            (TO_SIDE, PolygonCircle::Inner),
            (TO_CORNER, PolygonCircle::Outer),
        ] {
            state.set_mode(POLYGON, name);
            let mut next = RibbonState::from_prefs(state.to_prefs());
            next.start_command(POLYGON);
            assert_eq!(next.draw_kind(), Some(DrawKind::Polygon(mode)));
            let cmd = next.ws().find(POLYGON).unwrap();
            assert_eq!(
                cmd.modes.iter().map(|m| m.name).collect::<Vec<_>>(),
                [TO_CORNER, TO_SIDE]
            );
            assert_ne!(cmd.modes[0].icon, cmd.modes[1].icon);
            assert_eq!(next.class_colour(cmd), Some(T.geometry_icon));
            next.start_command(ARC);
            assert_eq!(next.draw_kind(), Some(DrawKind::Arc(ArcMode::FromCentre)));
        }
    }

    #[test]
    fn arc_mode_survives_a_restart_and_defaults_to_three_points() {
        use crate::draw_tool::{ARC, ArcMode, DrawKind};
        for name in [None, Some("Old mode"), Some("From Centre")] {
            let mut prefs = RibbonPrefs::default();
            if let Some(name) = name {
                prefs.modes.insert(ARC.into(), name.into());
            }
            let mut ribbon = RibbonState::from_prefs(prefs);
            ribbon.start_command(ARC);
            let mode = if name == Some("From Centre") {
                ArcMode::FromCentre
            } else {
                ArcMode::ThreePoints
            };
            assert_eq!(ribbon.draw_kind(), Some(DrawKind::Arc(mode)));
            ribbon.set_mode(crate::draw_tool::ARC, ArcMode::FromCentre.name());
            let mut next = RibbonState::from_prefs(ribbon.to_prefs());
            next.start_command(ARC);
            assert_eq!(next.draw_kind(), Some(DrawKind::Arc(ArcMode::FromCentre)));
            let cmd = next.ws().find(ARC).unwrap();
            assert_eq!(cmd.modes.len(), 2);
            assert_ne!(cmd.modes[0].icon, cmd.modes[1].icon);
            assert!(cmd.modes.iter().all(|m| m.description.starts_with("Click")));
            assert!(next.ws().find("Line").unwrap().modes.is_empty());
        }
    }

    #[test]
    fn prefs_round_trip_and_unknown_names() {
        let mut s = RibbonState::default();
        s.set_tab(1);
        s.set_workspace(1);
        let prefs = s.to_prefs();
        let t = RibbonState::from_prefs(prefs);
        assert_eq!((t.workspace, t.tab[0]), (1, 1));

        let bad = RibbonPrefs {
            workspace: "Nothing".into(),
            last_tab: [("Sketching".into(), "Text".into())].into(),
            ..Default::default()
        };
        let t = RibbonState::from_prefs(bad);
        assert_eq!((t.workspace, t.tab[0]), (0, 0));
    }

    #[test]
    fn marks_and_measured_boundaries() {
        for (name, expected) in [
            ("Draw", T.geometry_icon),
            ("Constrain", T.constraint_icon),
            ("Check", T.utility_icon),
            ("Measure", T.utility_icon),
        ] {
            assert_eq!(category_mark(name), Some(expected));
        }
        assert_eq!(category_mark("Modify"), Some(T.modify_icon));
        let fit = |w| fit_categories(&[140.; 2], &[100.; 2], &[45., 82.], w);
        assert_eq!(fit(182.), [Mode::IconsOnly, Mode::Collapsed]);
        assert_eq!(fit(181.), [Mode::Collapsed; 2]);
    }

    #[test]
    fn long_labels_make_a_category_wider() {
        let short = category_width(&[30.0, 40.0], BUTTON_FULL.x);
        assert_eq!(short, 2.0 * BUTTON_FULL.x + BUTTON_GAP);
        // "Horizontal / Vertical" is wider than the minimum button.
        assert_eq!(
            category_width(&[30.0, 140.0], BUTTON_FULL.x),
            short - BUTTON_FULL.x + 140.0
        );
    }

    #[test]
    fn fit_hides_labels_then_collapses_from_the_right() {
        let full = [100.0, 100.0, 100.0];
        let icons = [60.0, 60.0, 60.0];
        assert_eq!(
            fit_categories(&full, &icons, &[30.; 3], 300.0),
            [Mode::Full; 3]
        );
        // The labels go away from the right (spec 017, FR-011).
        assert_eq!(
            fit_categories(&full, &icons, &[30.; 3], 260.0),
            [Mode::Full, Mode::Full, Mode::IconsOnly]
        );
        assert_eq!(
            fit_categories(&full, &icons, &[30.; 3], 200.0),
            [Mode::IconsOnly; 3]
        );
        assert_eq!(
            fit_categories(&full, &icons, &[30.; 3], 160.0),
            [Mode::IconsOnly, Mode::IconsOnly, Mode::Collapsed]
        );
        assert_eq!(
            fit_categories(&full, &icons, &[30.; 3], 10.0),
            [Mode::Collapsed; 3]
        );
    }

    #[test]
    fn saved_pins_go_with_their_commands() {
        let pins = |entries: &[(&str, &[&str])]| -> BTreeMap<String, Vec<String>> {
            entries
                .iter()
                .map(|(k, v)| {
                    let labels = v.iter().map(|l| (*l).to_owned()).collect();
                    (format!("Sketching/Sketch/{k}"), labels)
                })
                .collect()
        };
        let load = |pins| {
            RibbonState::from_prefs(RibbonPrefs {
                pins,
                ..Default::default()
            })
            .to_prefs()
            .pins
        };
        let new = load(pins(&[
            ("Align", &["Mirror", "Align"]),
            ("Modify", &["Trim", "Rotate", "Gone"]),
            ("Draw", &["Line", "Reference Image"]),
        ]));
        let expected = pins(&[
            ("Arrange", &["Mirror", "Align", "Rotate"]),
            ("Modify", &["Trim", "Gone"]),
            ("Draw", &["Line"]),
            (
                "Insert",
                &["Insert from Sketch", "Project", "Reference Image"],
            ),
        ]);
        assert_eq!(new, expected);
        assert_eq!(load(new), expected);
        assert!(load(BTreeMap::new()).is_empty());
    }

    #[test]
    fn active_tabs_tools_contextual_headings_and_search_focus_glow() {
        let (draw, key) = draw();
        let display_family = crate::theme::display(13.).family;
        for density in [1.0, 2.0] {
            let ctx = egui::Context::default();
            ctx.set_fonts(crate::theme::fonts(&[]));
            crate::theme::apply(&ctx, &T);
            let mut ribbon = RibbonState::default();
            ribbon.start_command("Line");

            // Active Sketch tab and active Line tool keep their glow when the pointer moves away.
            let out = ribbon_frame(
                &ctx,
                density,
                vec![egui::Event::PointerMoved(egui::Pos2::ZERO)],
                |ui| {
                    ui.set_width(1200.0);
                    ribbon.show(ui);
                },
            );
            let edges: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.stroke.color == T.selection_edge => Some(r.rect),
                    _ => None,
                })
                .collect();
            assert_eq!(edges.len(), 2, "density={density}");
            let text_center = |out: &egui::FullOutput, label: &str| {
                out.shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            Some(t.visual_bounding_rect().center())
                        }
                        _ => None,
                    })
                    .unwrap()
            };
            let line_pos = texture_rect(
                &out,
                icons::Role::Line
                    .texture_at(&ctx, icons::RIBBON_SIZE)
                    .unwrap()
                    .id(),
            )
            .center();
            assert!(
                edges
                    .iter()
                    .any(|r| r.contains(text_center(&out, "Sketch")))
            );
            assert!(edges.iter().any(|r| r.contains(line_pos)));

            // Hovering an inactive tool adds no glow; cancelling Line removes its glow.
            let circle_pos = texture_rect(
                &out,
                icons::Role::Circle
                    .texture_at(&ctx, icons::RIBBON_SIZE)
                    .unwrap()
                    .id(),
            )
            .center();
            let hovered = ribbon_frame(
                &ctx,
                density,
                vec![egui::Event::PointerMoved(circle_pos)],
                |ui| {
                    ui.set_width(1200.0);
                    ribbon.show(ui);
                },
            );
            let hover_edges = hovered
                .shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == T.selection_edge))
                .count();
            assert_eq!(hover_edges, 2);

            ribbon.stop_tool();
            ribbon.focus_search = true;
            let focused_search = ribbon_frame(&ctx, density, vec![], |ui| {
                ui.set_width(1200.0);
                ribbon.show(ui);
            });
            // Active Sketch tab + focused Search field, plus one focus outline on Search.
            let search_edges = focused_search
                .shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == T.selection_edge))
                .count();
            let search_outlines = focused_search
                .shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == T.text))
                .count();
            assert_eq!(search_edges, 2);
            assert_eq!(search_outlines, 1);

            // Contextual tab uses Oxanium SemiBold with T.contextual and takes the tab glow.
            ribbon.start_context(Context::TextEdit);
            let ctx_out = ribbon_frame(&ctx, density, vec![], |ui| {
                // Move focus away from Search by not requesting it and clicking Text tab.
                ui.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
                ui.set_width(1200.0);
                ribbon.show(ui);
            });
            assert!(ctx_out.shapes.iter().any(|s| matches!(
                &s.shape,
                egui::Shape::Text(t)
                    if t.galley.text() == "Text"
                        && t.galley.job.sections[0].format.font_id.family == display_family
                        && t.galley.job.sections[0].format.color == T.contextual
            )));
            let ctx_edges: Vec<_> = ctx_out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.stroke.color == T.selection_edge => Some(r.rect),
                    _ => None,
                })
                .collect();
            assert_eq!(ctx_edges.len(), 1);
            assert!(ctx_edges[0].contains(text_center(&ctx_out, "Text")));

            // Category menu section headings use Oxanium SemiBold.
            let menu_out = ribbon_frame(&ctx, density, vec![], |ui| {
                ribbon.category_menu_rows(ui, &key, draw);
            });
            assert!(menu_out.shapes.iter().any(|s| matches!(
                &s.shape,
                egui::Shape::Text(t)
                    if draw.commands.iter().filter_map(|c| c.heading).any(|h| h == t.galley.text())
                        && t.galley.job.sections[0].format.font_id.family == display_family
            )));
        }
    }
    #[test]
    fn the_mode_mark_follows_the_saved_choice_without_focus() {
        let ctx = egui::Context::default();
        let mut state = RibbonState::default();
        let cmd = state.ws().find("Arc").unwrap();
        for mode in [
            crate::draw_tool::ArcMode::ThreePoints,
            crate::draw_tool::ArcMode::FromCentre,
        ] {
            state.set_mode(crate::draw_tool::ARC, mode.name());
            let out = ribbon_frame(&ctx, 1., vec![], |ui| {
                state.mode_buttons(ui, cmd, false);
            });
            let current = texture_rect(
                &out,
                icons::texture(&ctx, state.icon(cmd), icons::RIBBON_SIZE)
                    .unwrap()
                    .id(),
            );
            let marks: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.stroke.color == T.selection_edge => Some(r.rect),
                    _ => None,
                })
                .collect();
            assert_eq!(marks.len(), 1);
            assert!(marks[0].contains_rect(current));
        }
    }

    #[test]
    fn the_chevron_width_changes_the_label_and_icon_limits() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, &T);
        let mut state = RibbonState::default();
        let (_, key) = draw();
        let line = state.ws().find("Line").unwrap();
        let mut limit = |last: &str, labels: bool| {
            state.prefs.pins.insert(
                key.clone(),
                ["Line", "Rectangle", "Circle", last]
                    .map(str::to_owned)
                    .to_vec(),
            );
            let (mut low, mut high) = (400, 1800);
            while high - low > 1 {
                let width = (high + low) / 2;
                let out = ribbon_frame(&ctx, 1., vec![], |ui| {
                    ui.set_width(width as f32);
                    state.show(ui);
                });
                let id = icons::texture(&ctx, line.icon, icons::RIBBON_SIZE)
                    .unwrap()
                    .id();
                let shown = out.shapes.iter().any(|s| match &s.shape {
                    egui::Shape::Mesh(m) => !labels && m.texture_id == id,
                    egui::Shape::Text(t) => labels && t.galley.text() == "Line",
                    _ => false,
                });
                if shown {
                    high = width;
                } else {
                    low = width;
                }
            }
            high
        };
        for labels in [false, true] {
            assert_eq!(limit("Arc", labels) - limit("Text", labels), 24);
        }
    }
}
