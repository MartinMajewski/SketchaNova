//! The main menu bar: application and project commands (spec 003).
//! This is the source of `specs/003-main-menu/contracts/menu-bar.md`. Change both in the same
//! commit. Sketch and export commands go into the ribbon, not here (FR-017).
use crate::scene_tree_icons::{MARK, MARK_SMALL, NO_TINT, atom};
use crate::theme::DARK as T;
use egui::{Button, Key, KeyboardShortcut, Modifiers, RichText};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    About,
    Settings,
    NewProject,
    Open,
    Save,
    SaveAs,
    DeletePage,
    CloseProject,
    Undo,
    Redo,
    Copy,
    Paste,
    LargerInterface,
    SmallerInterface,
    StandardInterface,
    Glossary,
    Quit,
}

impl MenuAction {
    pub(crate) fn edits_text(self) -> bool {
        matches!(self, Self::Undo | Self::Redo | Self::Copy | Self::Paste)
    }
}

pub enum Entry {
    /// `action: None` = "Coming later": disabled, and the shortcut does nothing (FR-007, FR-013).
    Command {
        label: &'static str,
        action: Option<MenuAction>,
        shortcut: Option<KeyboardShortcut>,
    },
    Submenu {
        label: &'static str,
        entries: &'static [Entry],
    },
    Separator,
}

pub struct Menu {
    pub title: &'static str,
    pub entries: &'static [Entry],
}

/// The side of the mark in About, in points (spec 018).
const ABOUT_MARK_SIZE: f32 = 56.0;

const LATER: &str = "Coming later";

const fn cmd(label: &'static str, action: Option<MenuAction>, key: Option<Key>) -> Entry {
    let shortcut = match key {
        Some(k) => Some(KeyboardShortcut::new(Modifiers::COMMAND, k)),
        None => None,
    };
    Entry::Command {
        label,
        action,
        shortcut,
    }
}

/// A command with `Cmd/Ctrl+Shift+key`.
const fn cmd_shift(label: &'static str, action: MenuAction, key: Key) -> Entry {
    Entry::Command {
        label,
        action: Some(action),
        shortcut: Some(KeyboardShortcut::new(
            Modifiers::COMMAND.plus(Modifiers::SHIFT),
            key,
        )),
    }
}

use Entry::Separator as SEP;
use MenuAction::*;

pub const MENUS: &[Menu] = &[
    Menu {
        title: "SketchaNova",
        entries: &[
            cmd("About", Some(About), None),
            SEP,
            cmd("Settings", Some(Settings), Some(Key::Comma)),
            cmd("Update", None, None),
            SEP,
            cmd("Quit", Some(Quit), Some(Key::Q)),
        ],
    },
    Menu {
        title: "Project",
        entries: &[
            cmd("New", Some(NewProject), Some(Key::N)),
            cmd("Open…", Some(Open), Some(Key::O)),
            Entry::Submenu {
                label: "Open Recent",
                entries: &[cmd("No recent projects", None, None)],
            },
            SEP,
            cmd("Save", Some(Save), Some(Key::S)),
            cmd_shift("Save As…", SaveAs, Key::S),
            SEP,
            cmd("Project Settings", None, None),
            SEP,
            cmd("Delete Current Page", Some(DeletePage), None),
            SEP,
            cmd("Close Project", Some(CloseProject), Some(Key::W)),
        ],
    },
    Menu {
        title: "Edit",
        entries: &[
            cmd("Undo", Some(Undo), Some(Key::Z)),
            cmd_shift("Redo", Redo, Key::Z),
            SEP,
            cmd("Copy", Some(Copy), Some(Key::C)),
            cmd("Paste", Some(Paste), Some(Key::V)),
        ],
    },
    Menu {
        title: "View",
        entries: &[
            cmd("Larger Interface", Some(LargerInterface), Some(Key::Plus)),
            cmd(
                "Smaller Interface",
                Some(SmallerInterface),
                Some(Key::Minus),
            ),
            cmd(
                "Standard Interface Size",
                Some(StandardInterface),
                Some(Key::Num0),
            ),
        ],
    },
    Menu {
        title: "Window",
        entries: &[cmd(LATER, None, None)],
    },
    Menu {
        title: "Help",
        entries: &[cmd("Glossary", Some(Glossary), None)],
    },
];

/// Why an enabled command is disabled now, if it is. The caller knows the state.
pub type Disabled<'a> = &'a dyn Fn(MenuAction) -> Option<&'static str>;

/// The text of a command. Undo and Redo show the name of their step. The two menu locations use it.
pub(crate) fn label(label: &str, action: MenuAction, steps: [Option<&str>; 2]) -> String {
    let step = match action {
        Undo => steps[0],
        Redo => steps[1],
        _ => None,
    };
    match step {
        Some(name) => format!("{label} {name}"),
        None => label.to_owned(),
    }
}

/// The mark and the name, as the first menu title shows them.
fn logo(ui: &egui::Ui, name: &str) -> (egui::Atom<'static>, RichText) {
    let size = egui::TextStyle::Button.resolve(ui.style()).size;
    let mark = atom(ui, MARK_SMALL, crate::scene_tree_icons::SIZE, Some(NO_TINT));
    let name = RichText::new(name)
        .font(crate::theme::display(size))
        .color(T.accent);
    (mark, name)
}

/// The menu bar. `steps` has the names of the steps for Undo and Redo. The result is the command
/// that the user selected in this frame. `build` shows at the right end if it fits (spec 034).
/// If `system` is true, the macOS menu bar has the menus and the window shows only the mark and
/// the name (spec 038, FR-006).
pub fn show(
    ui: &mut egui::Ui,
    disabled: Disabled<'_>,
    steps: [Option<&str>; 2],
    build: &str,
    system: bool,
) -> Option<MenuAction> {
    let mut action = None;
    egui::MenuBar::new().ui(ui, |ui| {
        ui.spacing_mut().button_padding = crate::theme::TEXT_SPACE;
        let menus = if system {
            // No control: it has no click area and no keyboard focus.
            let name = MENUS[0].title;
            let label = Button::new(logo(ui, name))
                .frame(false)
                .sense(egui::Sense::hover());
            // A button with no frame has no padding, but the name stays at its position.
            ui.add_space(crate::theme::TEXT_SPACE.x);
            ui.add(label)
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name));
            &[]
        } else {
            MENUS
        };
        for (i, menu) in menus.iter().enumerate() {
            let add =
                |ui: &mut egui::Ui| add_entries(ui, menu.entries, disabled, steps, &mut action);
            // The first title is the logo (FR-001a): the mark and the name.
            let response = if i == 0 {
                ui.menu_button(logo(ui, menu.title), add).response
            } else {
                // A short title also gets the minimum hit area (spec 017, FR-009).
                let button = Button::new(menu.title).min_size(egui::vec2(28.0, 0.0));
                egui::containers::menu::MenuButton::from_button(button)
                    .ui(ui, add)
                    .0
            };
            crate::theme::decorate(ui, &response, false);
        }
        let label = egui::WidgetText::from(RichText::new(build).color(T.text_dim)).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        );
        if label.size().x + ui.spacing().item_spacing.x <= ui.available_width() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(label).selectable(false));
            });
        }
    });
    action
}

fn add_entries(
    ui: &mut egui::Ui,
    entries: &[Entry],
    disabled: Disabled<'_>,
    steps: [Option<&str>; 2],
    action: &mut Option<MenuAction>,
) {
    crate::theme::menu_space(ui);
    for entry in entries {
        match entry {
            Entry::Separator => {
                ui.separator();
            }
            Entry::Submenu { label, entries } => {
                let response = ui
                    .menu_button(*label, |ui| {
                        add_entries(ui, entries, disabled, steps, action)
                    })
                    .response;
                crate::theme::decorate(ui, &response, false);
            }
            Entry::Command {
                label,
                action: Some(a),
                shortcut,
            } => {
                let mut button = Button::new(self::label(label, *a, steps));
                if let Some(s) = shortcut {
                    button = button.shortcut_text(crate::theme::shortcut_label(ui.ctx(), s));
                }
                let why = disabled(*a);
                let response = ui
                    .add_enabled(why.is_none(), button)
                    .on_disabled_hover_text(why.unwrap_or_default());
                crate::theme::decorate(ui, &response, false);
                if response.clicked() {
                    *action = Some(*a);
                    ui.close();
                }
            }
            Entry::Command { label, .. } => {
                let response = ui
                    .add_enabled(false, Button::new(*label))
                    .on_disabled_hover_text(LATER);
                crate::theme::decorate(ui, &response, false);
            }
        }
    }
}

/// All commands of `entries` and their submenus, with their action and shortcut.
fn commands(
    entries: &[Entry],
    out: &mut Vec<(&'static str, Option<MenuAction>, Option<KeyboardShortcut>)>,
) {
    for entry in entries {
        match entry {
            Entry::Command {
                label,
                action,
                shortcut,
            } => out.push((label, *action, *shortcut)),
            Entry::Submenu { entries, .. } => commands(entries, out),
            Entry::Separator => {}
        }
    }
}

fn all_commands() -> Vec<(&'static str, Option<MenuAction>, Option<KeyboardShortcut>)> {
    let mut all = Vec::new();
    for menu in MENUS {
        commands(menu.entries, &mut all);
    }
    all
}

/// The search and interface shortcuts also work outside the menu.
pub(crate) fn ends_edit(key: Key, modifiers: Modifiers) -> bool {
    if matches!(key, Key::K | Key::Equals) {
        return true;
    }
    all_commands().iter().any(|(_, action, shortcut)| {
        action.is_some_and(|a| !a.edits_text())
            && shortcut
                .is_some_and(|s| key == s.logical_key && modifiers.matches_logically(s.modifiers))
    })
}

/// Consumes the shortcut of one enabled command and gives its action (FR-012, FR-013). During the
/// edit of a text, Undo, Redo, Copy and Paste stay for the text field (spec 022, FR-014). `owned` is true for a
/// command whose shortcut the system menu handles (spec 038, FR-008).
pub fn shortcuts(
    ctx: &egui::Context,
    editing: bool,
    owned: &dyn Fn(MenuAction) -> bool,
) -> Option<MenuAction> {
    let mut all = all_commands();
    all.retain(|(_, a, _)| {
        !(editing && a.is_some_and(MenuAction::edits_text) || a.is_some_and(owned))
    });
    let ctrl_y = !editing && !ctx.os().is_mac();
    // `Cmd+S` also matches `Cmd+Shift+S`, so the shortcuts with Shift go first.
    all.sort_by_key(|(_, _, s)| !s.is_some_and(|s| s.modifiers.shift));
    ctx.input_mut(|i| {
        all.iter()
            .find_map(|(_, action, shortcut)| match (action, shortcut) {
                (Some(a), Some(s)) if i.consume_shortcut(s) => Some(*a),
                _ => None,
            })
            // On a US keyboard, `+` is Shift and `=`. Users press the key with no Shift.
            .or_else(|| {
                i.consume_key(Modifiers::COMMAND, Key::Equals)
                    .then_some(LargerInterface)
            })
            .or_else(|| (ctrl_y && i.consume_key(Modifiers::COMMAND, Key::Y)).then_some(Redo))
    })
}

/// The About window (FR-011). Close, Esc or a click outside closes it.
pub fn about(ctx: &egui::Context, open: &mut bool, build: &str) {
    if !*open {
        return;
    }
    let response = egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
        let heading_size = egui::TextStyle::Heading.resolve(ui.style()).size;
        ui.horizontal(|ui| {
            // The mark is decoration: the name beside it is the text for screen readers.
            let mark = atom(ui, MARK, ABOUT_MARK_SIZE, Some(NO_TINT));
            ui.add(egui::WidgetAtom::new(mark));
            ui.label(
                RichText::new("SketchaNova")
                    .font(crate::theme::display(heading_size))
                    .color(T.accent),
            );
        });
        ui.label(format!("Version {build}"));
        ui.label("Code licence: MIT or Apache-2.0");
        ui.label("Name, mark and icons: LICENSE-BRAND");
        ui.label("See the NOTICE file.");
        let licence = ui.collapsing("Oxanium font licence", |ui| {
            ui.set_width(420.);
            egui::ScrollArea::vertical()
                .max_height(240.)
                .show(ui, |ui| {
                    ui.label(include_str!("../../../assets/fonts/oxanium/OFL.txt"));
                });
        });
        crate::theme::decorate(ui, &licence.header_response, false);
        ui.add_space(8.0);
        let close = ui.button("Close");
        crate::theme::decorate(ui, &close, false);
        close.clicked()
    });
    if response.inner || response.should_close() {
        *open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line per menu: the title, then the entries. `-` is a separator, `>` a submenu.
    fn outline(entries: &[Entry]) -> Vec<String> {
        entries
            .iter()
            .map(|e| match e {
                Entry::Command { label, .. } => (*label).to_owned(),
                Entry::Submenu { label, entries } => {
                    format!("{label} > {}", outline(entries).join(", "))
                }
                Entry::Separator => "-".to_owned(),
            })
            .collect()
    }

    #[test]
    fn only_project_and_interface_commands_end_a_number_edit() {
        for (_, action, shortcut) in all_commands() {
            if let (Some(action), Some(s)) = (action, shortcut) {
                assert_eq!(
                    ends_edit(s.logical_key, s.modifiers),
                    !action.edits_text(),
                    "{action:?}"
                );
            }
        }
        for key in [Key::A, Key::X, Key::ArrowLeft, Key::ArrowRight] {
            assert!(!ends_edit(key, Modifiers::COMMAND));
        }
    }

    #[test]
    fn menus_agree_with_the_contract() {
        let got: Vec<String> = MENUS
            .iter()
            .map(|m| format!("{}: {}", m.title, outline(m.entries).join(" | ")))
            .collect();
        assert_eq!(
            got,
            [
                "SketchaNova: About | - | Settings | Update | - | Quit",
                "Project: New | Open… | Open Recent > No recent projects | - | Save | Save As… | - | Project Settings | - | Delete Current Page | - | Close Project",
                "Edit: Undo | Redo | - | Copy | Paste",
                "View: Larger Interface | Smaller Interface | Standard Interface Size",
                "Window: Coming later",
                "Help: Glossary",
            ]
        );
    }

    #[test]
    fn only_these_commands_have_an_action() {
        let enabled: Vec<_> = all_commands()
            .into_iter()
            .filter_map(|(label, action, _)| action.map(|a| (label, a)))
            .collect();
        assert_eq!(
            enabled,
            [
                ("About", About),
                ("Settings", Settings),
                ("Quit", Quit),
                ("New", NewProject),
                ("Open…", Open),
                ("Save", Save),
                ("Save As…", SaveAs),
                ("Delete Current Page", DeletePage),
                ("Close Project", CloseProject),
                ("Undo", Undo),
                ("Redo", Redo),
                ("Copy", Copy),
                ("Paste", Paste),
                ("Larger Interface", LargerInterface),
                ("Smaller Interface", SmallerInterface),
                ("Standard Interface Size", StandardInterface),
                ("Glossary", Glossary)
            ]
        );
    }

    #[test]
    fn shortcuts_are_unique_and_not_reserved() {
        let keys: Vec<_> = all_commands().into_iter().filter_map(|c| c.2).collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(k), "duplicate shortcut {k:?}");
            // Reserved by the search and the ribbon (FR-014). `S` is reserved with no modifier.
            assert!(k.modifiers.command);
            assert_ne!(k.logical_key, Key::K);
            assert_ne!(k.logical_key, Key::Escape);
        }
        assert_eq!(keys.len(), 14);
    }

    #[test]
    fn no_empty_menu_and_no_separator_at_an_end() {
        fn check(entries: &[Entry]) {
            assert!(!entries.is_empty());
            assert!(!matches!(entries.first(), Some(Entry::Separator)));
            assert!(!matches!(entries.last(), Some(Entry::Separator)));
            for e in entries {
                if let Entry::Submenu { entries, .. } = e {
                    check(entries);
                }
            }
        }
        for menu in MENUS {
            check(menu.entries);
        }
    }

    fn text_rect(output: &egui::FullOutput, label: &str) -> egui::Rect {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => Some(t.visual_bounding_rect()),
                _ => None,
            })
            .unwrap()
    }

    const BUILD: &str = "0.1.0-20261228104500";

    /// Spec 034, FR-004 and FR-005.
    #[test]
    fn the_build_label_is_in_about_and_at_the_right_end_if_it_fits() {
        let run = |width: f32| {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx, &T);
            let mut open = true;
            let mut frame = || {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 400.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    show(ui, &|_| None, [None; 2], BUILD, false);
                    about(ui.ctx(), &mut open, BUILD);
                });
                out.textures_delta.clear();
                out
            };
            frame();
            frame()
        };
        let has_label = |out: &egui::FullOutput| {
            out.shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == BUILD))
        };
        let wide = run(960.0);
        text_rect(&wide, &format!("Version {BUILD}"));
        let label = text_rect(&wide, BUILD);
        assert!(label.right() > 940.0 && label.right() <= 960.0, "{label:?}");
        let help = text_rect(&wide, "Help");
        assert!(help.right() < label.left());
        // No space for the label: it is absent, and the menus do not move.
        let narrow = run(help.right() + 60.0);
        assert!(!has_label(&narrow));
        assert_eq!(text_rect(&narrow, "Help"), help);
    }

    #[test]
    fn the_logo_menu_shows_the_mark_and_has_the_name_and_the_focus() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let run = |events: Vec<egui::Event>| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    show(ui, &|_| None, [None; 2], BUILD, false);
                },
            );
            out.textures_delta.clear();
            out
        };
        run(vec![]);
        let out = run(vec![egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        // The mark has its own colours, so its mesh has a neutral tint.
        assert!(out.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Mesh(mesh) if mesh.vertices.iter().all(|v| v.color == NO_TINT)
        )));
        let update = out.platform_output.accesskit_update.unwrap();
        let (_, node) = update
            .nodes
            .iter()
            .find(|(id, _)| *id == update.focus)
            .unwrap();
        assert_eq!(node.label(), Some("SketchaNova"));
    }

    /// Spec 038, FR-006: the mark, the name and the build label stay. No menu control stays.
    #[test]
    fn the_system_mode_bar_is_a_static_name_at_the_same_position() {
        let run = |system: bool, width: f32, events: Vec<egui::Event>, ctx: &egui::Context| {
            let mut height = 0.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 400.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                show(ui, &|_| None, [None; 2], BUILD, system);
                height = ui.min_rect().height();
            });
            out.textures_delta.clear();
            (out, height)
        };
        let has = |out: &egui::FullOutput, label: &str| {
            out.shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label))
        };
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, &T);
        ctx.enable_accesskit();
        run(false, 960.0, vec![], &ctx);
        let (window, window_height) = run(false, 960.0, vec![], &ctx);
        run(true, 960.0, vec![], &ctx);
        let (system, system_height) = run(true, 960.0, vec![], &ctx);
        assert_eq!(window_height, system_height);
        for label in ["SketchaNova", BUILD] {
            assert_eq!(text_rect(&window, label), text_rect(&system, label));
        }
        for title in ["Project", "Edit", "View", "Window", "Help"] {
            assert!(has(&window, title) && !has(&system, title), "{title}");
        }
        // A click at the old positions opens nothing, and Tab finds no control.
        for label in ["SketchaNova", "Project"] {
            let pos = text_rect(&window, label).center();
            for pressed in [true, false] {
                let click = egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                run(
                    true,
                    960.0,
                    vec![egui::Event::PointerMoved(pos), click],
                    &ctx,
                );
            }
            assert!(!egui::Popup::is_any_open(&ctx), "{label}");
        }
        let tab = egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        run(true, 960.0, vec![tab], &ctx);
        assert_eq!(ctx.memory(egui::Memory::focused), None);
        // A narrow window keeps the name and has no space for the build label.
        let narrow = run(true, 200.0, vec![], &ctx).0;
        assert!(has(&narrow, "SketchaNova") && !has(&narrow, BUILD));
    }

    #[test]
    fn brand_titles_use_semibold_and_menu_focus_skips_disabled_entries() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::fonts(&[]));
        crate::theme::apply(&ctx, &T);
        let mut open = true;
        let mut first_bar = ctx.run_ui(egui::RawInput::default(), |ui| {
            show(ui, &|_| None, [None; 2], BUILD, false);
            about(ui.ctx(), &mut open, BUILD);
        });
        first_bar.textures_delta.clear();
        let mut bar = ctx.run_ui(egui::RawInput::default(), |ui| {
            show(ui, &|_| None, [None; 2], BUILD, false);
            about(ui.ctx(), &mut open, BUILD);
        });
        bar.textures_delta.clear();
        let display_family = crate::theme::display(13.).family;
        let brand_fonts: Vec<_> = bar
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "SketchaNova" => {
                    Some(t.galley.job.sections[0].format.font_id.family.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(brand_fonts.len(), 2);
        assert!(brand_fonts.iter().all(|f| *f == display_family));
        assert!(bar.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Text(t)
                if t.galley.text() == "Project"
                    && t.galley.job.sections[0].format.font_id.family
                        == egui::FontFamily::Proportional
        )));

        // Move focus through menu entries: only the focused enabled entry gets glow and outline.
        let run_entries = |events: Vec<egui::Event>| {
            let mut action = None;
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    add_entries(
                        ui,
                        MENUS[1].entries,
                        &|a| (a == DeletePage).then_some("Locked"),
                        [None; 2],
                        &mut action,
                    );
                },
            );
            out.textures_delta.clear();
            out
        };
        let initial = run_entries(vec![]);
        let disabled_pos = text_rect(&initial, "Project Settings").center();
        let hovered_disabled = run_entries(vec![egui::Event::PointerMoved(disabled_pos)]);
        assert!(!hovered_disabled.shapes.iter().any(|s| matches!(
            &s.shape,
            egui::Shape::Rect(r) if r.stroke.color == T.selection_edge
        )));

        let tab_event = || egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let first = run_entries(vec![tab_event()]);
        let new_rect = text_rect(&first, "New");
        let edges_first: Vec<_> = first
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.stroke.color == T.selection_edge => Some(r.rect),
                _ => None,
            })
            .collect();
        let outlines_first: Vec<_> = first
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.stroke.color == T.text => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(edges_first.len(), 1);
        assert_eq!(outlines_first.len(), 1);
        assert!(edges_first[0].contains(new_rect.center()));

        let second = run_entries(vec![tab_event()]);
        let open_rect = text_rect(&second, "Open…");
        let edges_second: Vec<_> = second
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.stroke.color == T.selection_edge => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(edges_second.len(), 1);
        assert!(edges_second[0].contains(open_rect.center()));
        assert!(!edges_second[0].contains(new_rect.center()));
    }
}
