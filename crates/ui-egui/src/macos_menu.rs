//! The macOS menu bar (spec 038, contracts/menu.md). [`model`] makes the menu as data from
//! [`MENUS`](crate::menu_bar::MENUS), [`NativeMenu`] decides what changes, and [`Host`] shows it.
//! The tests use their own host, because `AppKit` works only on the main thread.
use crate::menu_bar::{self, Entry, MENUS, Menu, MenuAction};
use crate::settings::MainMenuMode;
use egui::{Key, KeyboardShortcut};
use muda::MenuEvent;
use muda::accelerator::{Accelerator, Code, Key as MudaKey, KeyAccelerator, Modifiers};
use objc2_app_kit::NSApplication;
use objc2_foundation::MainThreadMarker;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Item {
    label: String,
    /// `None` for a command that comes later.
    action: Option<MenuAction>,
    enabled: bool,
    shortcut: Option<KeyboardShortcut>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Item(Item),
    Submenu(String, Vec<Node>),
    Separator,
}

/// The menus of the menu bar: title and content.
pub(crate) type Model = Vec<(String, Vec<Node>)>;

/// The menu data for `menus`. During the edit of a text, Undo, Redo, Copy and Paste have no key, so that the
/// text field gets it (FR-008).
pub(crate) fn model(
    menus: &[Menu],
    enabled: &dyn Fn(MenuAction) -> bool,
    steps: [Option<&str>; 2],
    editing: bool,
) -> Model {
    fn nodes(
        entries: &[Entry],
        enabled: &dyn Fn(MenuAction) -> bool,
        steps: [Option<&str>; 2],
        editing: bool,
    ) -> Vec<Node> {
        use MenuAction::*;
        entries
            .iter()
            .map(|entry| match entry {
                Entry::Separator => Node::Separator,
                Entry::Submenu { label, entries } => {
                    Node::Submenu((*label).to_owned(), nodes(entries, enabled, steps, editing))
                }
                Entry::Command {
                    label,
                    action,
                    shortcut,
                } => Node::Item(Item {
                    // The usual macOS names (FR-002).
                    label: match action {
                        Some(About) => "About SketchaNova".to_owned(),
                        Some(Settings) => "Settings…".to_owned(),
                        Some(Quit) => "Quit SketchaNova".to_owned(),
                        Some(a) => menu_bar::label(label, *a, steps),
                        None => (*label).to_owned(),
                    },
                    action: *action,
                    enabled: action.is_some_and(enabled),
                    shortcut: shortcut
                        .filter(|_| !(editing && action.is_some_and(MenuAction::edits_text))),
                }),
            })
            .collect()
    }
    menus
        .iter()
        .map(|menu| {
            let content = nodes(menu.entries, enabled, steps, editing);
            (menu.title.to_owned(), content)
        })
        .collect()
}

/// The items of the menus in their order. The position of an item is the number in its id.
fn items(model: &Model) -> Vec<&Item> {
    fn add<'a>(nodes: &'a [Node], out: &mut Vec<&'a Item>) {
        for node in nodes {
            match node {
                Node::Item(item) => out.push(item),
                Node::Submenu(_, nodes) => add(nodes, out),
                Node::Separator => {}
            }
        }
    }
    let mut out = Vec::new();
    for (_, nodes) in model {
        add(nodes, &mut out);
    }
    out
}

/// True if only labels and enabled states differ. `muda` cannot remove a key from an item, so a
/// change of a key needs a new menu.
fn same_shape(a: &Model, b: &Model) -> bool {
    fn nodes(a: &[Node], b: &[Node]) -> bool {
        a.len() == b.len()
            && a.iter().zip(b).all(|pair| match pair {
                (Node::Item(a), Node::Item(b)) => a.action == b.action && a.shortcut == b.shortcut,
                (Node::Submenu(a, x), Node::Submenu(b, y)) => a == b && nodes(x, y),
                (Node::Separator, Node::Separator) => true,
                _ => false,
            })
    }
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.0 == b.0 && nodes(&a.1, &b.1))
}

fn item_id(generation: u64, position: usize) -> String {
    format!("{generation}:{position}")
}

/// What shows the menu.
pub(crate) trait Host {
    /// Makes a new menu and shows it. The item at position `n` gets the id of `generation` and `n`.
    /// The menu before stays alive until [`Host::keep`] or [`Host::restore`].
    fn install(&mut self, model: &Model, generation: u64) -> Result<(), String>;
    /// The titles of the installed menu bar.
    fn titles(&self) -> Vec<String>;
    fn keep(&mut self);
    fn restore(&mut self);
    fn set_item(&mut self, position: usize, label: &str, enabled: bool);
}

/// The ids of the selected menu items, in their order. The menu handler fills it.
pub(crate) type Queue = Arc<Mutex<VecDeque<String>>>;

pub(crate) struct NativeMenu {
    host: Box<dyn Host>,
    installed: Model,
    /// Item id to command. An id of an earlier installation is not in it.
    items: HashMap<String, MenuAction>,
    generation: u64,
    pub pending: Queue,
    commands: VecDeque<MenuAction>,
    /// The command that ended the edit precedes later window input.
    pub after_edit: bool,
    /// The window had the focus in the last frame.
    focused: bool,
    /// A failure that waits for its message.
    error: Option<String>,
    /// The update in the last frame failed, and its message exists.
    failed: bool,
}

/// True if the installed bar has each expected title one time and in order. `AppKit` can add more.
fn shows(installed: &[String], model: &Model) -> bool {
    let expected: Vec<&String> = model.iter().map(|(title, _)| title).collect();
    installed
        .iter()
        .filter(|title| expected.contains(title))
        .eq(expected.iter().copied())
}

impl NativeMenu {
    pub fn new(host: Box<dyn Host>, pending: Queue) -> Self {
        Self {
            host,
            installed: Model::new(),
            items: HashMap::new(),
            generation: 0,
            pending,
            commands: VecDeque::new(),
            after_edit: false,
            focused: false,
            error: None,
            failed: false,
        }
    }

    /// Shows `model`. If this fails, the menu before stays.
    pub fn show(&mut self, model: Model) -> Result<(), String> {
        if model == self.installed {
            return Ok(());
        }
        if same_shape(&model, &self.installed) {
            let old = items(&self.installed);
            for (n, (new, old)) in items(&model).into_iter().zip(old).enumerate() {
                if new != old {
                    self.host.set_item(n, &new.label, new.enabled);
                }
            }
        } else {
            // A menu that fails also uses its ids up, so that no later menu has them.
            self.collect_commands();
            self.generation += 1;
            let generation = self.generation;
            self.host.install(&model, generation)?;
            if !shows(&self.host.titles(), &model) {
                self.host.restore();
                return Err("macOS does not show the menus of SketchaNova.".to_owned());
            }
            self.host.keep();
            self.items = items(&model)
                .iter()
                .enumerate()
                .filter_map(|(n, item)| Some((item_id(generation, n), item.action?)))
                .collect();
        }
        self.installed = model;
        Ok(())
    }

    /// At a new focus, a menu that is not correct any more is installed again (FR-001).
    pub fn focus(&mut self, focused: bool) {
        if focused && !self.focused && !shows(&self.host.titles(), &self.installed) {
            let model = std::mem::take(&mut self.installed);
            // The next `show` reports a failure.
            let _ = self.show(model);
        }
        self.focused = focused;
    }

    /// Resolve all selected items before a change of focus replaces the menu ids.
    pub fn collect_commands(&mut self) -> bool {
        if let Ok(mut pending) = self.pending.lock() {
            self.commands.extend(
                pending
                    .drain(..)
                    .filter_map(|id| self.items.get(&id).copied()),
            );
        }
        self.commands.front().is_some_and(|a| !a.edits_text())
    }

    pub fn next(&mut self) -> Option<MenuAction> {
        self.collect_commands();
        self.commands.pop_front()
    }

    pub fn has_pending(&self) -> bool {
        !self.commands.is_empty() || self.pending.lock().is_ok_and(|p| !p.is_empty())
    }

    pub fn discard(&mut self) {
        self.commands.clear();
        self.after_edit = false;
        if let Ok(mut pending) = self.pending.lock() {
            pending.clear();
        }
    }

    /// The id of the installed item of the command.
    #[cfg(test)]
    pub fn id(&self, action: MenuAction) -> String {
        let found = self.items.iter().find(|(_, a)| **a == action);
        found.map(|(id, _)| id.clone()).unwrap_or_default()
    }

    /// True if the menu has a key for the command. The window then ignores this key.
    pub fn owns(&self, action: MenuAction) -> bool {
        items(&self.installed)
            .iter()
            .any(|item| item.action == Some(action) && item.shortcut.is_some())
    }
}

enum Keys {
    Physical(Accelerator),
    Logical(KeyAccelerator),
}

/// The key equivalent of a menu shortcut. All menu shortcuts have the Command key.
fn keys(shortcut: KeyboardShortcut) -> Option<Keys> {
    let mut mods = Modifiers::META;
    if shortcut.modifiers.shift {
        mods |= Modifiers::SHIFT;
    }
    let code = match shortcut.logical_key {
        Key::C => Code::KeyC,
        Key::V => Code::KeyV,
        Key::Comma => Code::Comma,
        Key::Minus => Code::Minus,
        Key::Num0 => Code::Digit0,
        Key::N => Code::KeyN,
        Key::O => Code::KeyO,
        Key::Q => Code::KeyQ,
        Key::S => Code::KeyS,
        Key::W => Code::KeyW,
        Key::Z => Code::KeyZ,
        Key::Plus => {
            let plus = MudaKey::Character("+".to_owned());
            return Some(Keys::Logical(KeyAccelerator::new(mods, plus)));
        }
        _ => return None,
    };
    Some(Keys::Physical(Accelerator::new(mods, code)))
}

struct Shown {
    menu: muda::Menu,
    items: Vec<muda::MenuItem>,
}

pub(crate) struct MudaHost {
    mtm: MainThreadMarker,
    current: Option<Shown>,
    previous: Option<Shown>,
    former_handler: Option<muda::MenuEventHandler>,
}

impl MudaHost {
    /// Takes the menu events of the process. A selection wakes the application.
    pub fn new(mtm: MainThreadMarker, ctx: egui::Context, pending: Queue) -> Self {
        let former_handler =
            MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
                if let Ok(mut pending) = pending.lock() {
                    pending.push_back(event.id.0);
                }
                ctx.request_repaint();
            })));
        Self {
            mtm,
            current: None,
            previous: None,
            former_handler,
        }
    }
}

impl Drop for MudaHost {
    fn drop(&mut self) {
        MenuEvent::set_event_handler(self.former_handler.take());
    }
}

fn build(model: &Model, generation: u64) -> Result<Shown, muda::Error> {
    fn fill(
        menu: &muda::Submenu,
        nodes: &[Node],
        generation: u64,
        out: &mut Vec<muda::MenuItem>,
    ) -> Result<(), muda::Error> {
        for node in nodes {
            match node {
                Node::Separator => menu.append(&muda::PredefinedMenuItem::separator())?,
                Node::Submenu(title, nodes) => {
                    let submenu = muda::Submenu::new(title, true);
                    menu.append(&submenu)?;
                    fill(&submenu, nodes, generation, out)?;
                }
                Node::Item(item) => {
                    let id = item_id(generation, out.len());
                    let native = muda::MenuItem::with_id(id, &item.label, item.enabled, None);
                    match item.shortcut.and_then(keys) {
                        Some(Keys::Physical(keys)) => native.set_accelerator(Some(keys))?,
                        Some(Keys::Logical(keys)) => native.set_key_accelerator(Some(keys))?,
                        None => {}
                    }
                    menu.append(&native)?;
                    out.push(native);
                }
            }
        }
        Ok(())
    }
    let menu = muda::Menu::new();
    let mut out = Vec::new();
    for (title, nodes) in model {
        let submenu = muda::Submenu::new(title, true);
        menu.append(&submenu)?;
        fill(&submenu, nodes, generation, &mut out)?;
    }
    Ok(Shown { menu, items: out })
}

impl Host for MudaHost {
    fn install(&mut self, model: &Model, generation: u64) -> Result<(), String> {
        let shown = build(model, generation).map_err(|e| e.to_string())?;
        shown.menu.init_for_nsapp();
        self.previous = self.current.replace(shown);
        Ok(())
    }

    fn titles(&self) -> Vec<String> {
        let Some(bar) = NSApplication::sharedApplication(self.mtm).mainMenu() else {
            return Vec::new();
        };
        (0..bar.numberOfItems())
            .filter_map(|i| Some(bar.itemAtIndex(i)?.submenu()?.title().to_string()))
            .collect()
    }

    fn keep(&mut self) {
        self.previous = None;
    }

    fn restore(&mut self) {
        // The drop of the menu that failed removes it from the application.
        self.current = self.previous.take();
        if let Some(shown) = &self.current {
            shown.menu.init_for_nsapp();
        }
    }

    fn set_item(&mut self, position: usize, label: &str, enabled: bool) {
        if let Some(item) = self.current.as_ref().and_then(|s| s.items.get(position)) {
            item.set_text(label);
            item.set_enabled(enabled);
        }
    }
}

/// The message about a menu that macOS does not show.
fn failure(error: &str) -> String {
    format!("SketchaNova cannot change the macOS menu bar. {error}")
}

/// The part of the application that uses the menu.
impl crate::SketchApp {
    /// Installs the menu. Without the main thread, the window menu stays the only menu.
    pub(crate) fn install_menu(&mut self, ctx: &egui::Context) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let pending = Queue::default();
        let host = MudaHost::new(mtm, ctx.clone(), pending.clone());
        self.active_menu = Some(NativeMenu::new(Box::new(host), pending));
        // The application menu first: it stays if the full menu fails.
        self.sync_menu(ctx);
        if self.settings.main_menu == MainMenuMode::System {
            self.set_main_menu(ctx, MainMenuMode::System);
        }
    }

    fn menu_model(&self, ctx: &egui::Context, mode: MainMenuMode) -> Model {
        let menus = match mode {
            MainMenuMode::Integrated => &MENUS[..1],
            MainMenuMode::System => MENUS,
        };
        let editing = ctx.text_edit_focused()
            || self
                .tabs
                .get(self.active)
                .is_some_and(|t| t.name_edit.is_some());
        let window = crate::window_at_standard(ctx);
        let enabled = |a: MenuAction| {
            !(editing && a.edits_text())
                && !self.menu_blocked(a)
                && self.why_disabled(a, window).is_none()
        };
        model(menus, &enabled, self.step_names(), editing)
    }

    /// Moves the main menu. The setting changes only if macOS shows the new menu (FR-010).
    pub(crate) fn set_main_menu(&mut self, ctx: &egui::Context, mode: MainMenuMode) {
        let model = self.menu_model(ctx, mode);
        let Some(menu) = &mut self.active_menu else {
            return;
        };
        match menu.show(model) {
            Ok(()) => {
                self.effective_mode = mode;
                self.settings.main_menu = mode;
                egui::Popup::close_all(ctx);
                ctx.request_repaint();
            }
            Err(error) => menu.error = Some(failure(&error)),
        }
    }

    pub(crate) fn settings_window(&mut self, ctx: &egui::Context) {
        let mut mode = self.effective_mode;
        crate::settings::window(ctx, &mut self.settings_open, &mut self.settings, |ui| {
            crate::heading(ui, "Main menu");
            let values = [
                (MainMenuMode::Integrated, "Integrated"),
                (MainMenuMode::System, "System"),
            ];
            let tip = "Integrated: the menus are in the window. System: the menus are in the \
                       macOS menu bar.";
            crate::controls::value_group(ui, &mut mode, &values, tip);
        });
        if mode != self.effective_mode {
            self.set_main_menu(ctx, mode);
        }
    }

    /// True if a window that is open stops the command from the system menu.
    fn menu_blocked(&self, action: MenuAction) -> bool {
        match &self.modal {
            // The question has one exception for Undo (FR-008).
            Some(crate::Modal::CloseProfile(_)) => action != MenuAction::Undo,
            Some(_) => true,
            // About, Settings and Glossary ask for no decision.
            None => self.window_open() && action != MenuAction::Quit,
        }
    }

    /// Runs one command from the system menu, if the current state permits it. A command that the
    /// state does not permit goes away.
    pub(crate) fn run_menu_command(&mut self, ctx: &egui::Context, busy: bool, editing: bool) {
        let Some(menu) = &mut self.active_menu else {
            return;
        };
        // A command that ended a number edit already waited for its turn.
        if !std::mem::take(&mut menu.after_edit)
            && (!self.input.is_empty()
                || ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)))))
        {
            ctx.request_repaint();
            return;
        }
        let Some(action) = menu.next() else {
            return;
        };
        ctx.request_repaint();
        let history = matches!(action, MenuAction::Undo | MenuAction::Redo);
        let dragging = self
            .tabs
            .get(self.active)
            .is_some_and(|t| t.tree_drag.is_some() || t.control_drag.is_some());
        let window = crate::window_at_standard(ctx);
        if busy
            || dragging
            || editing && action.edits_text()
            || self.menu_blocked(action)
            || self.why_disabled(action, window).is_some()
        {
            return;
        }
        // As a click in the window menu, the command ends the edit of a name.
        if !history && let Some(tab) = self.tabs.get_mut(self.active) {
            tab.end_name_edit();
        }
        egui::Popup::close_all(ctx);
        self.apply(action, ctx);
    }

    /// Shows the current state in the system menu. It is the last step of a frame.
    pub(crate) fn sync_menu(&mut self, ctx: &egui::Context) {
        if self.active_menu.is_none() {
            return;
        }
        let model = self.menu_model(ctx, self.effective_mode);
        let focused = ctx.input(|i| i.viewport().focused) == Some(true);
        let Some(menu) = &mut self.active_menu else {
            return;
        };
        menu.focus(focused);
        match menu.show(model) {
            Ok(()) => menu.failed = false,
            Err(error) => {
                if !std::mem::replace(&mut menu.failed, true) {
                    menu.error = Some(failure(&error));
                }
                // The full menu is not available: the window gets its menus back (FR-010). The
                // saved choice stays.
                if self.effective_mode == MainMenuMode::System {
                    self.effective_mode = MainMenuMode::Integrated;
                    ctx.request_repaint();
                }
            }
        }
        let Some(menu) = &mut self.active_menu else {
            return;
        };
        if self.modal.is_none()
            && let Some(error) = menu.error.take()
        {
            self.modal = Some(crate::Modal::Error(error));
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::menu_bar::MENUS;

    /// A host with no `AppKit`. It records the calls and can fail.
    #[derive(Default)]
    pub(crate) struct FakeState {
        pub titles: Vec<String>,
        previous: Vec<String>,
        pub installs: usize,
        pub updates: Vec<(usize, String, bool)>,
        pub fail_build: bool,
        /// The system shows only the first menu of a new bar.
        pub fail_titles: bool,
    }

    #[derive(Clone, Default)]
    pub(crate) struct Fake(pub std::rc::Rc<std::cell::RefCell<FakeState>>);

    impl Host for Fake {
        fn install(&mut self, model: &Model, _: u64) -> Result<(), String> {
            let state = &mut *self.0.borrow_mut();
            if state.fail_build {
                return Err("no menu".to_owned());
            }
            state.installs += 1;
            state.previous = std::mem::take(&mut state.titles);
            state.titles = model.iter().map(|(t, _)| t.clone()).collect();
            if state.fail_titles {
                state.titles.truncate(1);
            }
            Ok(())
        }
        fn titles(&self) -> Vec<String> {
            self.0.borrow().titles.clone()
        }
        fn keep(&mut self) {}
        fn restore(&mut self) {
            let state = &mut *self.0.borrow_mut();
            state.titles = state.previous.clone();
        }
        fn set_item(&mut self, position: usize, label: &str, enabled: bool) {
            let update = (position, label.to_owned(), enabled);
            self.0.borrow_mut().updates.push(update);
        }
    }

    fn native() -> (NativeMenu, Fake) {
        let fake = Fake::default();
        let menu = NativeMenu::new(Box::new(fake.clone()), Queue::default());
        (menu, fake)
    }

    fn select(menu: &NativeMenu, id: &str) {
        menu.pending.lock().unwrap().push_back(id.to_owned());
    }

    #[test]
    fn the_application_menu_has_the_usual_names_and_keys() {
        let model = model(&MENUS[..1], &|_| true, [None; 2], false);
        let got: Vec<_> = items(&model)
            .iter()
            .map(|i| (i.label.as_str(), i.enabled, i.shortcut.is_some()))
            .collect();
        assert_eq!(
            got,
            [
                ("About SketchaNova", true, false),
                ("Settings…", true, true),
                ("Update", false, false),
                ("Quit SketchaNova", true, true),
            ]
        );
    }

    #[test]
    fn each_menu_shortcut_has_a_key_equivalent() {
        let full = model(MENUS, &|_| true, [None; 2], false);
        let shortcuts: Vec<_> = items(&full).iter().filter_map(|i| i.shortcut).collect();
        assert_eq!(shortcuts.len(), 14);
        assert!(shortcuts.into_iter().all(|s| keys(s).is_some()));
    }

    #[test]
    fn events_come_in_order_and_unknown_and_old_ids_do_nothing() {
        use MenuAction::*;
        let (mut menu, _) = native();
        menu.show(model(&MENUS[..1], &|_| true, [None; 2], false))
            .unwrap();
        assert!(menu.owns(Quit) && menu.owns(Settings) && !menu.owns(Save));
        for id in ["1:3", "junk", "1:99", "1:2", "1:0"] {
            select(&menu, id);
        }
        assert_eq!(menu.next(), Some(Quit));
        assert_eq!(menu.next(), Some(About));
        assert_eq!(menu.next(), None);
        // A new installation: the ids of the menu before do nothing.
        menu.show(model(MENUS, &|_| true, [None; 2], false))
            .unwrap();
        select(&menu, "1:3");
        assert_eq!(menu.next(), None);
    }

    #[test]
    fn only_changed_items_change_and_a_change_of_keys_makes_a_new_menu() {
        let (mut menu, fake) = native();
        let full = |steps, editing| model(MENUS, &|_| true, steps, editing);
        menu.show(full([None; 2], false)).unwrap();
        menu.show(full([None; 2], false)).unwrap();
        menu.show(full([Some("Line"), None], false)).unwrap();
        assert_eq!(fake.0.borrow().installs, 1);
        let updates = fake.0.borrow().updates.clone();
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].1, "Undo Line");
        menu.show(full([Some("Line"), None], true)).unwrap();
        assert_eq!(fake.0.borrow().installs, 2);
        assert!(!menu.owns(MenuAction::Undo));
    }
}
